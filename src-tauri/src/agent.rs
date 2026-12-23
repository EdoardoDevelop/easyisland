// The tools Claude can use from EasyIsland's own chat (the `easyisland` MCP
// server, `easyisland-hook mcp`, which hands every call to us over the pipe).
//
// Permissions are not decided here: Claude Code pre-allows only the read-only
// tools (claude_cli.rs `agent_read_only`) and asks the island — Consenti /
// Nega — before every other call. What is decided here is what a tool can do
// at all: no arbitrary commands (only the user's own quick actions), links
// only http(s), nothing that sends mail or deletes.

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use crate::island::WINDOW_LABEL;

static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// One-line JSON answer for the pipe: {"ok": bool, "text": "…"}.
pub async fn call(app: &AppHandle, tool: &str, args: &Value) -> Value {
    let start = std::time::Instant::now();
    let out = match crate::permits::run_reversible(app, tool, args).await {
        Some(out) => out,
        None => {
            let out = run(app, tool, args).await;
            // What changed something goes in «Cosa ho fatto» (permits.rs), without Annulla.
            if let Ok(text) = &out {
                if !crate::claude_cli::agent_read_only().contains(&tool) && tool != "show_card" && tool != "read_clipboard" && !tool.starts_with("preview_") {
                    crate::permits::record(app, tool, text, None);
                }
            }
            out
        }
    };
    let size = out.as_ref().map_or_else(|e| e.chars().count(), |t| t.chars().count());
    crate::log::line(format!("agent {tool} {} ms, {size} caratteri{}", start.elapsed().as_millis(), if out.is_err() { ", errore" } else { "" }));
    // A password given to preview_login stays out of the recipes, kept on disk.
    let mut seen = args.clone();
    if tool == "preview_login" {
        crate::chat_login::mask(&mut seen);
    }
    crate::recipes::saw(tool, &seen, out.is_ok());
    match out {
        // A screenshot of the Anteprima or of a window rides as an image (easyisland-hook mcp).
        Ok(text) if tool.starts_with("preview_") || tool.starts_with("desktop_") => match crate::preview::take_shot(&text) {
            Some(png) => json!({ "ok": true, "text": text, "image": png, "mime": "image/png" }),
            None => json!({ "ok": true, "text": text }),
        },
        Ok(text) => json!({ "ok": true, "text": text }),
        Err(text) => json!({ "ok": false, "text": text }),
    }
}

/// A read for the smistatore (router.rs): only its own list of tools, and not
/// seen by the recipes (the engine did not call it).
pub(crate) async fn read(app: &AppHandle, tool: &str, args: &Value) -> Result<String, String> {
    if !crate::router::READS.contains(&tool) {
        return Err(format!("{tool}: non è una lettura"));
    }
    let start = std::time::Instant::now();
    let out = run(app, tool, args).await;
    crate::log::line(format!("smistatore {tool} {} ms{}", start.elapsed().as_millis(), if out.is_err() { ", errore" } else { "" }));
    out
}

fn arg<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or_default().trim()
}

fn settings(app: &AppHandle) -> Result<crate::settings::Settings, String> {
    app.try_state::<crate::Shared>()
        .map(|s| s.settings.lock().unwrap().clone())
        .ok_or_else(|| "EasyIsland non è pronto.".to_string())
}

/// Changes the settings like a save from the settings window: on disk, and
/// sent to both windows.
pub(crate) fn update_settings(app: &AppHandle, change: impl FnOnce(&mut crate::settings::Settings)) -> Result<(), String> {
    let shared = app.try_state::<crate::Shared>().ok_or("EasyIsland non è pronto.")?;
    let updated = {
        let mut s = shared.settings.lock().unwrap();
        change(&mut s);
        s.clone()
    };
    crate::settings::save(&updated).map_err(|e| format!("Impostazioni non salvate: {e}"))?;
    crate::threecx::settings_saved(&updated);
    let _ = app.emit("settings-changed", updated);
    Ok(())
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// What a probe integration is called in the island.
fn probe_name(id: &str) -> &'static str {
    match id {
        "integration_system" => "Stato del PC",
        "integration_security" => "Sicurezza",
        "integration_network" => "Rete",
        "integration_weather" => "Meteo",
        "integration_outlook" => "Outlook",
        "integration_zammad" => "Ticket Zammad",
        "integration_claude_usage" => "Consumo",
        _ => "Widget",
    }
}

/// add_to_tray, with the name the file got in the Vassoio (permits.rs «Annulla»).
pub(crate) async fn add_to_tray(app: &AppHandle, args: &Value) -> Result<(String, String), String> {
    let path = arg(args, "path").trim_matches('"').to_string();
    if path.is_empty() {
        return Err("Manca path.".into());
    }
    let meta = std::fs::metadata(&path).map_err(|e| format!("File non leggibile: {e}"))?;
    if meta.is_dir() {
        return Err("Solo file, non cartelle (comprimile prima in uno ZIP).".into());
    }
    if meta.len() > 2 * 1024 * 1024 * 1024 {
        return Err("Il file supera 2 GB.".into());
    }
    let file = tauri::async_runtime::spawn_blocking(move || crate::files::ingest(&path)).await.map_err(|e| e.to_string())??;
    crate::moments::emit(app, json!({ "kind": "tray", "name": file.name, "path": file.path, "size": file.size }));
    // The Vassoio open on screen shows it at once.
    let _ = app.emit("inbox-changed", ());
    Ok((format!("«{}» è nel Vassoio di EasyIsland ({}).", file.name, file.path), file.name))
}

/// move_to_work_folder, with where the file went (relative to the work
/// folder) and whether it was a copy (permits.rs «Annulla»).
pub(crate) async fn move_to_work_folder(app: &AppHandle, args: &Value) -> Result<(String, String, bool), String> {
    let name = arg(args, "name").to_string();
    if name.is_empty() {
        return Err("Manca name.".into());
    }
    let folder = arg(args, "folder").to_string();
    let copy = args.get("copy").and_then(Value::as_bool).unwrap_or(false);
    let app2 = app.clone();
    let rel = tauri::async_runtime::spawn_blocking(move || crate::workdir::from_inbox(&app2, &name, &folder, copy))
        .await
        .map_err(|e| e.to_string())??;
    let path = crate::workdir::path_of(app, &rel)?;
    Ok((format!("Fatto: {}", path.display()), rel, copy))
}

/// Several at once (12 Nov 2026): `queries` of memory_search, `titles` of
/// memory_page, `notes` of memory_note. In a week on the laptop 52 searches and
/// 52 pages came one after the other, each a step that re-reads the whole chat.
/// Each item → (label, the arguments of one ordinary call).
fn batch_of(tool: &str, args: &Value) -> Option<Vec<(String, Value)>> {
    let (list, one) = match tool {
        "memory_search" => ("queries", "query"),
        "memory_page" => ("titles", "title"),
        "memory_note" => ("notes", "text"),
        _ => return None,
    };
    let many = args.get(list)?.as_array()?;
    let mut items: Vec<String> = Vec::new();
    let first = arg(args, one).trim();
    if !first.is_empty() {
        items.push(first.to_string());
    }
    for v in many.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).take(10) {
        if !items.iter().any(|x| x == v) {
            items.push(v.to_string());
        }
    }
    if items.is_empty() {
        return None;
    }
    Some(items.into_iter().map(|item| {
        let mut a = args.clone();
        if let Some(o) = a.as_object_mut() {
            o.remove(list);
            o.insert(one.into(), Value::String(item.clone()));
        }
        (item, a)
    }).collect())
}

async fn run(app: &AppHandle, tool: &str, args: &Value) -> Result<String, String> {
    if let Some(items) = batch_of(tool, args) {
        let mut out = Vec::new();
        for (label, one) in items {
            let r = Box::pin(run(app, tool, &one)).await;
            let short: String = label.chars().take(80).collect();
            out.push(format!("## {short}\n{}", r.unwrap_or_else(|e| e)));
        }
        return Ok(out.join("\n\n"));
    }
    // The memory window's living network sees what is read and written.
    match tool {
        "memory_search" => crate::brain::activity(app, "read", arg(args, "query")),
        "memory_page" => crate::brain::activity(app, "read", arg(args, "title")),
        "memory_path" => crate::brain::activity(app, "read", &format!("{} {}", arg(args, "from"), arg(args, "to"))),
        "memory_note" | "memory_page_write" => crate::brain::activity(app, "write", &format!("{} {}", arg(args, "title"), arg(args, "text"))),
        _ => {}
    }
    match tool {
        "get_foreground_app" => {
            let fg = crate::context::foreground().ok_or("Nessuna app in primo piano.")?;
            Ok(pretty(&json!({ "exe": fg.exe, "title": fg.title })))
        }

        "notion_map" => crate::notion_map::tool(arg(args, "database")),
        "notion_search" => crate::notion_tools::search(arg(args, "query")).await,
        "notion_read" => crate::notion_tools::read(arg(args, "page")).await,
        "notion_query" => crate::notion_tools::query(arg(args, "database"), arg(args, "text"), args.get("filter"), args.get("sorts"), args.get("limit").and_then(Value::as_u64)).await,
        "notion_add_row" => crate::notion_tools::add_row(arg(args, "database"), args.get("properties").unwrap_or(&Value::Null)).await,
        "notion_update_row" => crate::notion_tools::update_row(arg(args, "page"), args.get("properties").unwrap_or(&Value::Null)).await,
        "notion_delete_row" => crate::notion_tools::delete_row(arg(args, "page"), args.get("confirmed").and_then(Value::as_bool) == Some(true)).await,
        "remote_status" => crate::remote::status(),
        "pc_check" => crate::pccheck::run(args).await,
        "remote_run" => crate::remote::run(arg(args, "command"), args.get("timeout").and_then(Value::as_u64)).await,
        "memory_search" => own_search(app, arg(args, "query"), arg(args, "month")).await.map(|own| {
            // Then the group's shared memory (easymemory_condivisa.rs), read only.
            let shared = crate::easymemory_condivisa::search(arg(args, "query"));
            // And the records of the integrations (DDT, interventions, quotes…).
            let records = crate::custom::about_text(arg(args, "query"), 12);
            let mut parts: Vec<String> = Vec::new();
            if own != crate::i18n::t("Niente in memoria su questo.") || (shared.is_none() && records.is_none()) {
                parts.push(own);
            }
            parts.extend(shared);
            parts.extend(records);
            parts.join("\n\n")
        }),
        "memory_note" => {
            let r = crate::brain::changed(app, crate::memory::note(arg(args, "text")));
            crate::easymemory_condivisa::saved_note(app, &r);
            // Never cut without a word: the end of a procedure was lost (22 Dec 2026).
            if arg(args, "text").split_whitespace().collect::<Vec<_>>().join(" ").chars().count() > crate::memory::NOTE_CHARS {
                r.map(|said| format!("{said} {}", crate::i18n::tf("Ma era più lunga di {n} caratteri ed è stata tagliata: salva il testo intero in una pagina (memory_page_write, una sezione «## …» per procedura) o in un'abilità (skill_save).", &[("n", &crate::memory::NOTE_CHARS)])))
            } else {
                r
            }
        }
        "memory_page" if args.get("brief").and_then(Value::as_bool) == Some(true) => crate::brain::tool_brief(arg(args, "title")),
        "memory_page" => crate::brain::tool_read(arg(args, "title"))
            .or_else(|e| crate::cc_memory::page(arg(args, "title")).ok_or(e))
            .map(|text| {
                // A customer's page with what the integrations hold about it.
                let title = arg(args, "title");
                match (title.trim().is_empty(), crate::custom::about_text(title, 10)) {
                    (false, Some(records)) => format!("{text}\n\n{records}"),
                    _ => text,
                }
            }),
        "memory_path" => crate::brain::tool_path(arg(args, "from"), arg(args, "to")),
        "memory_page_write" => crate::brain::changed(app, crate::brain::tool_write(arg(args, "title"), arg(args, "text"), arg(args, "version"), arg(args, "source"))).inspect(|_| {
            crate::easymemory_condivisa::saved(app, "pagina", arg(args, "title"), arg(args, "title"));
        }),
        "memory_inbox" => crate::brain::tool_inbox(arg(args, "file")),
        "memory_inbox_done" => crate::brain::changed(app, crate::brain::tool_inbox_done(arg(args, "file"))),
        "memory_check" => Ok(crate::brain::tool_check()),
        "memory_check_ok" => crate::brain::changed(app, crate::brain::tool_check_ok(args)),
        "memory_forget" => crate::brain::changed(app, crate::brain::tool_forget(arg(args, "note"), arg(args, "page"))),
        // Compiti (tasks.rs): the running task's own state; create and list from the chat.
        "task_plan" => crate::tasks::tool_plan(app, args),
        "task_step" => crate::tasks::tool_step(app, args),
        "task_note" => crate::tasks::tool_note(app, args),
        "task_done" => crate::tasks::tool_done(app, args),
        "task_ask" => crate::tasks::tool_ask(app, args).await,
        "task_create" => crate::tasks::tool_create(app, args),
        "task_list" => Ok(crate::tasks::tool_list()),
        // Boxed: the other engine's turn may call these tools again (a cycle of futures).
        "task_delegate" => Box::pin(crate::tasks::tool_delegate(app, args)).await,
        "team_call" => crate::team::tool_call(app, args),
        "team_wait" => crate::team::tool_wait(args).await,
        // consult_engines runs other engines' turns, hence boxed.
        "consult_engines" => Box::pin(crate::consult::tool_engines(app, args)).await,
        // Also other engines' turns.
        "parallel_work" => Box::pin(crate::team::tool_parallel(app, args)).await,
        // Integrazioni personali (custom.rs): create and update ask Consenti / Nega (the preview).
        "document_read" => crate::documents::tool_read(app, args),
        "document_templates" => Ok(crate::docx::template_list()),
        "document_template_add" => crate::documents::tool_template_add(app, args),
        "document_create" => crate::documents::tool_create(app, args).await,
        "document_pdf" => crate::documents::tool_pdf(app, args).await,
        "sheet_create" => crate::documents::tool_sheet_create(app, args).await,
        "sheet_edit" => crate::documents::tool_sheet_edit(app, args).await,
        "pdf_merge" => crate::documents::tool_pdf_merge(app, args).await,
        "pdf_split" => crate::documents::tool_pdf_split(app, args).await,
        // The island built from a JSON (island_layout.rs): set and undo ask Consenti / Nega first.
        "island_layout" => Ok(crate::island_layout::tool_get()),
        "island_layout_set" => crate::island_layout::tool_set(app, args),
        "island_layout_undo" => crate::island_layout::tool_undo(app),
        "custom_create" => crate::custom::tool_create(app, args),
        "custom_update" => crate::custom::tool_update(app, args),
        "custom_list" => Ok(crate::custom::tool_list()),
        "artifact_list" => {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || crate::artifacts::tool_list(&app)).await.map_err(|e| e.to_string())
        }
        "artifact_import" => crate::artifacts::tool_import(app, args),
        "easymemory_send_file" => crate::easymemory_file::tool_send(app, args).await,
        "custom_get" => crate::custom::tool_get(arg(args, "id"), arg(args, "part")),
        "custom_preview" => crate::custom::tool_preview(app, args).await,
        "custom_view" => crate::custom_view::tool_view(app, args),
        "custom_records" => crate::custom::tool_records(arg(args, "id"), arg(args, "query"), args.get("limit").and_then(Value::as_u64).unwrap_or(30) as usize),
        "custom_add_record" => crate::custom::tool_add_record(app, args),
        "custom_fetch" => crate::custom::tool_fetch(arg(args, "id"), arg(args, "source")).await,
        "custom_call" => crate::custom::tool_call(args).await,
        // Abilità (skills.rs): read, list; save asks Consenti / Nega first.
        "skill_read" => crate::skills::tool_read(arg(args, "name")),
        "skill_list" => Ok(crate::skills::tool_list()),
        "skill_save" => crate::skills::tool_save(args),
        "todo_list" => crate::todo::list(args).await,
        "todo_add" => crate::todo::add(args).await,
        "mail_draft" => crate::mail_draft::draft(app, args).await,
        "todo_update" => crate::todo::update(args).await,

        "list_status" => {
            let s = settings(app)?;
            let list: Vec<Value> = crate::widgets::all_widgets(&s)
                .into_iter()
                .map(|w| {
                    let name = if w.name.trim().is_empty() { probe_name(&w.id).to_string() } else { w.name.clone() };
                    match crate::widgets::last_result(&w.id) {
                        Some(r) => json!({
                            "nome": name,
                            "livello": r.level,
                            "riassunto": r.summary,
                            "dettagli": r.fields.iter().map(|f| json!({ f.label.clone(): f.value.clone() })).collect::<Vec<_>>(),
                        }),
                        None => json!({ "nome": name, "riassunto": "in attesa del primo controllo" }),
                    }
                })
                .collect();
            if list.is_empty() {
                return Ok("Nessuna integrazione o widget di controllo acceso (Impostazioni → Integrazioni / Widget).".into());
            }
            Ok(pretty(&Value::Array(list)))
        }

        "list_quick_actions" => {
            let s = settings(app)?;
            let list: Vec<Value> = s
                .actions
                .iter()
                .map(|a| {
                    let kind = a.get("kind").and_then(Value::as_str).unwrap_or_default();
                    let detail = match kind {
                        "url" => a.get("target").cloned().unwrap_or_default(),
                        "app" => json!(format!(
                            "{} {}",
                            a.get("target").and_then(Value::as_str).unwrap_or_default(),
                            a.get("args").and_then(Value::as_str).unwrap_or_default()
                        ).trim().to_string()),
                        "script" => a.get("script").cloned().unwrap_or_default(),
                        "prompt" => a.get("prompt").cloned().unwrap_or_default(),
                        "keys" => a.get("keys").cloned().unwrap_or_default(),
                        _ => Value::Null,
                    };
                    json!({
                        "id": a.get("id"),
                        "nome": a.get("name"),
                        "tipo": match kind { "url" => "link", "app" => "programma", "script" => "script", "prompt" => "domanda alla chat (non eseguibile da qui)", "keys" => "tasti nel programma in primo piano", _ => kind },
                        "dettaglio": detail,
                    })
                })
                .collect();
            if list.is_empty() {
                return Ok("L'utente non ha ancora creato azioni rapide.".into());
            }
            Ok(pretty(&Value::Array(list)))
        }

        "run_quick_action" => {
            let id = arg(args, "id");
            let s = settings(app)?;
            let a = s
                .actions
                .iter()
                .find(|a| a.get("id").and_then(Value::as_str) == Some(id))
                .cloned()
                .ok_or_else(|| format!("Nessuna azione rapida con id «{id}»."))?;
            let get = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let name = get("name");
            match get("kind").as_str() {
                "url" => {
                    let url = get("target");
                    if !(url.starts_with("https://") || url.starts_with("http://")) {
                        return Err("Il link dell'azione non è un indirizzo web.".into());
                    }
                    crate::open_url_now(&url);
                    Ok(format!("Aperto «{name}»."))
                }
                "app" => {
                    crate::actions::open_app(&get("target"), &get("args"))?;
                    Ok(format!("Avviato «{name}»."))
                }
                // Consenti is not «Esegui», and in «Automatica» or «Autonomi» there is
                // not even that: a script that asks goes to the island, whole.
                "script" if crate::actions::script_asks(&a) => {
                    let _ = app.emit_to(crate::island::WINDOW_LABEL, "automation-action", id);
                    Ok(format!("Script «{name}» aperto nell'isola: parte solo quando l'utente preme «Esegui», e l'output non torna qui. Diglielo e non rilanciarlo."))
                }
                "script" => {
                    let run_id = format!("agent-{}", RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
                    let res = crate::actions::run_script(&run_id, &get("shell"), &get("script")).await?;
                    let status = if res.timed_out {
                        "interrotto per tempo scaduto".to_string()
                    } else {
                        format!("terminato con codice {}", res.code.map(|c| c.to_string()).unwrap_or("?".into()))
                    };
                    Ok(format!("Script «{name}» {status}.\nOutput:\n{}", if res.output.is_empty() { "(nessuno)" } else { &res.output }))
                }
                "keys" => {
                    let keys = get("keys");
                    tauri::async_runtime::spawn_blocking(move || crate::context::send_keys(&keys))
                        .await
                        .map_err(|e| e.to_string())??;
                    Ok(format!("Tasti di «{name}» inviati al programma in primo piano."))
                }
                _ => Err("Le azioni di tipo domanda alla chat non si eseguono da qui: chiedi direttamente.".into()),
            }
        }

        // As the settings window does: update_settings saves and tells both
        // windows, so nothing overwrites it afterwards.
        "quick_action_create" => {
            let id = format!("a{}", crate::msgraph::random(6).iter().map(|b| format!("{b:02x}")).collect::<String>());
            let action = crate::actions::quick_from_args(crate::actions::quick_blank(id.clone()), args)?;
            let name = action.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
            update_settings(app, |s| s.actions.push(action))?;
            Ok(format!("Azione rapida «{name}» creata (id {id})."))
        }

        "quick_action_update" => {
            let id = arg(args, "id").to_string();
            let same = |a: &Value| a.get("id").and_then(Value::as_str) == Some(id.as_str());
            let old = settings(app)?.actions.iter().find(|a| same(a)).cloned().ok_or_else(|| format!("Nessuna azione rapida con id «{id}»."))?;
            let action = crate::actions::quick_from_args(old, args)?;
            let name = action.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
            update_settings(app, |s| {
                if let Some(a) = s.actions.iter_mut().find(|a| same(a)) {
                    *a = action;
                }
            })?;
            Ok(format!("Azione rapida «{name}» aggiornata."))
        }

        "quick_action_delete" => {
            let id = arg(args, "id").to_string();
            let same = |a: &Value| a.get("id").and_then(Value::as_str) == Some(id.as_str());
            if !settings(app)?.actions.iter().any(same) {
                return Err(format!("Nessuna azione rapida con id «{id}»."));
            }
            update_settings(app, |s| s.actions.retain(|a| !same(a)))?;
            Ok(format!("Azione rapida {id} eliminata."))
        }

        "open_app" => {
            let target = arg(args, "target");
            if target.is_empty() {
                return Err("Manca il programma da aprire.".into());
            }
            crate::actions::open_app(target, arg(args, "args"))?;
            Ok(format!("Aperto {target}."))
        }

        "rdm_search" => {
            let query = arg(args, "query");
            if query.trim().is_empty() {
                return Err("Manca query.".into());
            }
            let mut lines: Vec<String> = crate::rdm::search(query, 15)
                .into_iter()
                .map(|e| format!("connessione {} «{}» in «{}»{} id {}", e.kind, e.name, e.group, if e.host.is_empty() { String::new() } else { format!(", host {}", e.host) }, e.id))
                .collect();
            let cloud = crate::dvc::search_text(query);
            if !cloud.is_empty() {
                lines.push(format!("Devolutions Cloud:\n{cloud}"));
            }
            Ok(if lines.is_empty() { format!("Nessuna connessione trovata per «{query}» (se l'elenco è vecchio, l'utente preme Sincronizza nella scheda RDM).") } else { lines.join("\n") })
        }

        "ticket_search" => crate::zammad::tool_search(args).await,
        "ticket_read" => crate::zammad::tool_read(args).await,
        "dvc_vaults" => crate::dvc::tool_vaults(),
        "dvc_entries" => crate::dvc::tool_entries(args).await,
        "dvc_folder_id" => crate::dvc::tool_folder_id(args),
        "dvc_show" => crate::dvc::tool_show(args).await,
        "dvc_password_list_preview" => crate::dvc::tool_password_list(args, false).await,
        "dvc_new_password_list" => crate::dvc::tool_password_list(args, true).await,
        "dvc_new_credential" => crate::dvc::tool_new_credential(args).await,
        "dvc_entry_preview" => crate::dvc::tool_new_entry(args, false).await,
        "dvc_new_entry" => crate::dvc::tool_new_entry(args, true).await,

        "rdm_open" => {
            let id = arg(args, "id").trim().trim_matches(['{', '}']).to_string();
            crate::rdm::open(&id)?;
            Ok("Aperta in Remote Desktop Manager.".into())
        }

        // A piece of work in a conversation of its own (allowed on its card): the chat opens it and sends the prompt.
        "chat_start" => {
            let (title, prompt) = (arg(args, "title").trim(), arg(args, "prompt").trim());
            if prompt.is_empty() {
                return Err("Servono le istruzioni (prompt).".into());
            }
            let folder = Some(arg(args, "folder").trim()).filter(|f| !f.is_empty() && std::path::Path::new(f).is_dir());
            let _ = app.emit_to(WINDOW_LABEL, "chat-new", json!({ "title": title.chars().take(80).collect::<String>(), "prompt": prompt, "folder": folder }));
            Ok(format!("Avviata la conversazione «{title}»: va avanti da sola nella chat dell'isola."))
        }

        "open_url" => {
            let url = arg(args, "url");
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("Solo indirizzi http:// o https://.".into());
            }
            crate::open_url_now(url);
            Ok(format!("Aperto {url}."))
        }

        "read_clipboard" => tauri::async_runtime::spawn_blocking(crate::actions::clipboard_text)
            .await
            .ok()
            .flatten()
            .ok_or_else(|| "Negli appunti non c'è testo.".to_string()),

        "write_clipboard" => {
            let text = args.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            if text.is_empty() {
                return Err("Nessun testo da copiare.".into());
            }
            let n = text.chars().count();
            tauri::async_runtime::spawn_blocking(move || crate::actions::set_clipboard_text(&text))
                .await
                .map_err(|e| e.to_string())??;
            Ok(format!("Copiati {n} caratteri negli appunti."))
        }

        "preview_open" | "preview_read" | "preview_snapshot" | "preview_wait" | "preview_network" | "preview_screenshot" | "preview_console" | "preview_resize" | "preview_click" | "preview_type" | "preview_scroll" | "preview_act" | "preview_find" | "preview_steps" | "preview_extract" | "preview_login" | "preview_save_images" | "preview_upload" => {
            crate::preview::tool(app, tool, args).await
        }
        "portal_list" | "portal_save" | "portal_search" => crate::portals::tool(app, tool, args).await,
        "desktop_windows" | "desktop_snapshot" | "desktop_find" | "desktop_screenshot" | "desktop_click" | "desktop_type" => crate::winapps::tool(tool, args).await,
        "desktop_drag" | "desktop_scroll" => crate::winview::act(tool, args).await,
        "show_notice" => {
            let level = match arg(args, "level") {
                "ok" | "warn" | "error" => arg(args, "level"),
                _ => "info",
            };
            let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
            let _ = app.emit_to(WINDOW_LABEL, "hook", json!({
                "hook_event_name": "EasyIslandNotify",
                "title": cut(arg(args, "title"), 120),
                "text": cut(arg(args, "text"), 600),
                "level": level,
                "url": "",
            }));
            Ok("Avviso mostrato.".into())
        }

        "show_card" => {
            let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
            let title = cut(arg(args, "title"), 120);
            if title.is_empty() {
                return Err("Manca title.".into());
            }
            let level = match arg(args, "level") {
                "ok" | "warn" | "error" => arg(args, "level"),
                _ => "info",
            };
            let buttons: Vec<String> = args
                .get("buttons")
                .and_then(Value::as_array)
                .map(|b| b.iter().filter_map(Value::as_str).map(|s| cut(s.trim(), 40)).filter(|s| !s.is_empty()).take(3).collect())
                .unwrap_or_default();
            let wait = args.get("wait_seconds").and_then(Value::as_u64).unwrap_or(120).clamp(5, 300);
            let asks = !buttons.is_empty();
            let answer = crate::moments::ask_card(
                app,
                &title,
                &cut(arg(args, "text"), 1200),
                level,
                buttons,
                std::time::Duration::from_secs(if asks { wait } else { 2 }),
            )
            .await;
            use crate::moments::CardAnswer;
            Ok(match (asks, answer) {
                (false, Some(CardAnswer::Without(r))) if r == "hidden" => "Card non mostrata: l'utente ha le notifiche ridotte o è davanti a un cliente.".into(),
                (false, _) => "Card mostrata.".into(),
                (true, Some(CardAnswer::Chose(c))) => format!("L'utente ha scelto: «{c}»."),
                (true, Some(CardAnswer::Without(r))) if r == "hidden" => "Card non mostrata: l'utente ha le notifiche ridotte o è davanti a un cliente. Chiedi nel terminale.".into(),
                (true, Some(CardAnswer::Without(_))) => "L'utente ha chiuso la card senza scegliere.".into(),
                (true, None) => format!("Nessuna risposta entro {wait} s."),
            })
        }

        "add_to_tray" => add_to_tray(app, args).await.map(|(text, _)| text),

        "move_to_work_folder" => move_to_work_folder(app, args).await.map(|(text, _, _)| text),

        "media_status" => {
            let s = settings(app)?;
            if !s.active_integrations.iter().any(|a| a == crate::media::ID) {
                return Err("L'integrazione Media è spenta (Impostazioni → Integrazioni).".into());
            }
            match crate::media::last() {
                Some(v) if v.get("active").and_then(Value::as_bool) == Some(true) => Ok(pretty(&json!({
                    "titolo": v.get("title"),
                    "artista": v.get("artist"),
                    "album": v.get("album"),
                    "app": v.get("app"),
                    "in_riproduzione": v.get("playing"),
                }))),
                _ => Ok("Niente in riproduzione.".into()),
            }
        }

        "media_control" => {
            let cmd = arg(args, "command");
            if !["toggle", "next", "prev"].contains(&cmd) {
                return Err("Comando: toggle, next o prev.".into());
            }
            crate::media::command(cmd);
            Ok("Fatto.".into())
        }

        "list_uploaded_files" => {
            let files = crate::files::list_inbox();
            if files.is_empty() {
                return Ok("Il Vassoio è vuoto.".into());
            }
            Ok(pretty(&json!(files)))
        }

        "list_work_folder" => {
            let l = crate::workdir::list(app, arg(args, "path"))?;
            Ok(crate::workdir::describe(&l))
        }

        "list_automations" => {
            let s = settings(app)?;
            let list: Vec<String> = s
                .automations
                .iter()
                .filter_map(|v| serde_json::from_value::<crate::automations::Automation>(v.clone()).ok())
                .map(|a| crate::automations::describe(&a))
                .collect();
            if list.is_empty() {
                return Ok("Nessuna automazione.".into());
            }
            Ok(list.join("\n"))
        }

        "create_automation" => {
            let s = settings(app)?;
            let auto = crate::automations::validate(args, &s)?;
            let text = crate::automations::describe(&auto);
            let value = serde_json::to_value(&auto).map_err(|e| e.to_string())?;
            update_settings(app, |s| s.automations.push(value))?;
            Ok(format!("Creata e accesa: {text}. Si vede e si modifica nella finestra Flussi (Impostazioni → Flussi → Modifica)."))
        }

        "set_automation_enabled" => {
            let id = arg(args, "id").to_string();
            let on = args.get("enabled").and_then(Value::as_bool).ok_or("Manca enabled (true/false).")?;
            let mut found = false;
            update_settings(app, |s| {
                for a in s.automations.iter_mut() {
                    if a.get("id").and_then(Value::as_str) == Some(id.as_str()) {
                        a["enabled"] = json!(on);
                        found = true;
                    }
                }
            })?;
            if !found {
                return Err(format!("Nessuna automazione con id «{id}» (vedi list_automations)."));
            }
            Ok(if on { "Automazione accesa.".into() } else { "Automazione spenta.".into() })
        }

        "get_settings" => Ok(pretty(&crate::agent_settings::get(&settings(app)?))),

        "set_setting" => {
            let key = arg(args, "key");
            let value = args.get("value").cloned().unwrap_or(Value::Null);
            crate::agent_settings::set(app, key, &value)
        }

        _ => Err(format!("Strumento sconosciuto: {tool}")),
    }
}

#[cfg(test)]
mod tests {
    use super::batch_of;
    use serde_json::json;

    #[test]
    fn several_searches_pages_and_notes_in_one_call() {
        let s = batch_of("memory_search", &json!({ "query": "TTS", "queries": ["openrouter", "TTS", " "], "month": "2026-11" })).unwrap();
        assert_eq!(s.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), ["TTS", "openrouter"]);
        assert_eq!(s[1].1, json!({ "query": "openrouter", "month": "2026-11" }));
        let p = batch_of("memory_page", &json!({ "titles": ["Imec", "Talenti"], "brief": true })).unwrap();
        assert_eq!(p[1].1, json!({ "title": "Talenti", "brief": true }));
        assert_eq!(batch_of("memory_note", &json!({ "notes": ["a", "b"] })).unwrap().len(), 2);
        assert!(batch_of("memory_search", &json!({ "query": "solo" })).is_none());
        assert!(batch_of("custom_get", &json!({ "queries": ["x"] })).is_none());
    }
}

/// memory_search in this PC's memory, then by meaning (memory_meaning.rs) what the words missed.
async fn own_search(app: &tauri::AppHandle, query: &str, month: &str) -> Result<String, String> {
    let (q, m) = (query.to_string(), month.to_string());
    let own = tauri::async_runtime::spawn_blocking(move || crate::memory::search(&q, &m)).await.map_err(|e| e.to_string())??;
    Ok(if month.trim().is_empty() { crate::memory_meaning::with_meaning(app, query, own).await } else { own })
}
