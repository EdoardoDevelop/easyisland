//! `easyisland-hook mcp` — EasyIsland as an MCP server (stdio) for the chat.
//!
//! Claude Code starts it for EasyIsland's own chat (see claude_cli.rs in the
//! app). It speaks JSON-RPC 2.0, one message per line, and knows the list of
//! tools by itself; every call is handed to the app over the same named pipe
//! as the hooks (`EasyIslandTool`), and the app's one-line JSON answer becomes
//! the tool result. The app decides nothing about permissions: Claude Code
//! asks the island (Consenti / Nega) before any tool that is not pre-allowed.
//!
//! When EasyIsland is closed every call fails with a clear message; nothing
//! here can hang Claude Code for longer than CALL_BUDGET.

use std::io::{BufRead, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{json, Value};

/// A quick action may run a script for up to 5 minutes and preview_wait wait
/// up to 10 (preview.rs MAX_WAIT); past this we give up.
const CALL_BUDGET: Duration = Duration::from_secs(630);
const PROTOCOL: &str = "2025-06-18";

use crate::tool_list::tools;

/// The tools the chat uses most (12 Nov 2026, the laptop over 10 days: of 124
/// ToolSearch steps, 94 loaded these three). Their schemas cost ~1k tokens a
/// step; each ToolSearch saved is a step of the whole context (30k and more).
// memory_note no more (13 Nov 2026): EasyIsland writes the memory after the
// answer (memory_learn.rs); the chat uses it only when asked to remember.
const ALWAYS_LOADED: &[&str] = &["memory_search", "memory_page"];

/// Started by EasyIsland's own chat (Claude Code there runs with
/// EASYISLAND_INTERNAL): the chat is already in the island, a card would
/// cover it, so `show_card` is only for Claude Code elsewhere.
fn in_chat() -> bool {
    std::env::var_os("EASYISLAND_INTERNAL").is_some() || std::env::var_os("EASYISLAND_AGY_CHAT").is_some()
}

/// A tool Antigravity may use without asking (`mcp__easyisland__<name>`):
/// the read-only ones but `show_card`, which waits for a click.
pub fn allowed_without_asking(tool_name: &str) -> bool {
    tool_name
        .strip_prefix("mcp__easyisland__")
        .is_some_and(|name| name != "show_card" && tools().iter().any(|t| t.0 == name && t.3))
}

/// The tools offered here.
fn offered() -> Vec<(&'static str, &'static str, Value, bool)> {
    let chat = in_chat();
    // The remote PC (remote_*) is the chat's only: never Claude Code elsewhere.
    // The memory is there too since 1 Dec 2026 (Edoardo: «continuare ad
    // utilizzare anche claude ma con l'aggiunta di easyisland sopratutto
    // riguardo la memoria»), searched only when needed (`instructions`), never
    // put in front of the session.
    tools().into_iter().filter(|t| if chat { t.0 != "show_card" } else { !t.0.starts_with("remote_") && !inside_task(t.0) }).collect()
}

/// The tools a task uses on itself (tasks.rs): only in the app's own turns.
fn inside_task(name: &str) -> bool {
    matches!(name, "task_plan" | "task_step" | "task_note" | "task_ask" | "task_done" | "task_delegate" | "team_call" | "team_wait")
}

/// Names of the tools that change nothing (or nothing that matters). The app
/// pre-allows the same list (claude_cli.rs `agent_read_only`); the rest wait
/// for Consenti / Nega in the island.
#[cfg(test)]
fn read_only_tools() -> Vec<&'static str> {
    tools().into_iter().filter(|t| t.3).map(|t| t.0).collect()
}

/// What a tool answers: its text, and an image first when there is one (a
/// screenshot of the Anteprima: seen in the same step, not read from a file).
fn content(text: String, image: Option<(String, String)>) -> Value {
    match image {
        Some((data, mime)) => json!([{ "type": "image", "data": data, "mimeType": mime }, { "type": "text", "text": text }]),
        None => json!([{ "type": "text", "text": text }]),
    }
}

/// Asks the app to run one tool. Ok(text, image) or Err(message for the model).
fn call_app(tool: &str, arguments: &Value) -> Result<(String, Option<(String, String)>), String> {
    let line = format!(
        "{}\n",
        json!({ "hook_event_name": "EasyIslandTool", "tool": tool, "arguments": arguments,
            // The chat conversation that started this engine: its Anteprima tabs (preview.rs CONV).
            "conv": std::env::var("EASYISLAND_CONV").unwrap_or_default() })
    );
    let (tx, rx) = mpsc::channel::<Option<String>>();
    std::thread::spawn(move || {
        let answer = (|| {
            let mut pipe = crate::connect()?;
            pipe.write_all(line.as_bytes()).ok()?;
            pipe.flush().ok()?;
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                match pipe.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&chunk[..n]);
                        if buf.contains(&b'\n') {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            Some(String::from_utf8_lossy(&buf).trim().to_string())
        })();
        let _ = tx.send(answer);
    });
    let reply = match rx.recv_timeout(CALL_BUDGET) {
        Ok(Some(r)) if !r.is_empty() => r,
        Ok(_) => return Err("EasyIsland non è in esecuzione o non ha risposto.".into()),
        Err(_) => return Err("EasyIsland non ha risposto in tempo.".into()),
    };
    let v: Value = serde_json::from_str(&reply).map_err(|_| "Risposta non valida da EasyIsland.".to_string())?;
    let text = v.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
    if v.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        let image = v.get("image").and_then(Value::as_str).filter(|d| !d.is_empty()).map(|d| {
            (d.to_string(), v.get("mime").and_then(Value::as_str).unwrap_or("image/png").to_string())
        });
        Ok((text, image))
    } else {
        Err(if text.is_empty() { "Errore sconosciuto.".into() } else { text })
    }
}

fn result(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// The answer to one request; None for notifications.
pub fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let version = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL)
                .to_string();
            result(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "easyisland", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "Strumenti di EasyIsland sul PC dell'utente: avvisi e card nell'isola (show_notice, show_card con pulsanti), il Vassoio dei file (add_to_tray, list_uploaded_files), la cartella di lavoro (list_work_folder, move_to_work_folder), i documenti Word e PDF: leggerli, creare .docx anche dai modelli dell'utente con preventivi calcolati, farne il PDF con Word, unire e dividere i PDF, leggere, creare e aggiornare i fogli Excel (document_read, document_templates, document_template_add, document_create, document_pdf, pdf_merge, pdf_split, sheet_create, sheet_edit), aprire programmi e link, eseguire, creare e cambiare le sue azioni rapide (quick_action_create, quick_action_update, quick_action_delete), leggere lo stato di PC, rete, meteo, posta e ticket, gestire appunti e musica, leggere e scrivere nel Notion dell'utente con il collegamento di EasyIsland (notion_map, notion_search, notion_read, notion_query, notion_add_row, notion_update_row, notion_delete_row), le attività di Microsoft To Do da Outlook classico (todo_list, todo_add, todo_update), le mail preparate in Outlook e lasciate da inviare all'utente (mail_draft), il controllo di un PC, questo o uno della rete, in una volta sola (pc_check), nella chat il PC remoto collegato in «Accesso remoto» (remote_status, remote_run) e la memoria della chat: note, pagine collegate, fonti da leggere e controllo (memory_search, memory_note, memory_page, memory_path, memory_page_write, memory_inbox, memory_inbox_done, memory_check, memory_forget), la finestra Anteprima accanto alla chat, per file e pagine web: aprire, vedere la pagina con i riferimenti degli elementi, leggere, aspettare, rete, fotografare, console, dimensioni da telefono, cliccare, scrivere, scorrere, tasti e mouse, caricare file nei campi (preview_open, preview_snapshot, preview_find, preview_extract, preview_read, preview_wait, preview_network, preview_screenshot, preview_console, preview_resize, preview_click, preview_type, preview_scroll, preview_act, preview_steps, preview_upload), i programmi di Windows letti come dai lettori di schermo o fotografati anche dietro le altre finestre, e usati senza muovere il mouse dell'utente o, quando serve, con mouse e tastiera veri per un attimo (desktop_windows, desktop_snapshot, desktop_find, desktop_screenshot, desktop_click, desktop_type, desktop_drag, desktop_scroll), i portali dei fornitori insegnati dall'utente per cercare prodotti e prezzi (portal_list, portal_search, portal_save) l'accesso ai siti senza vedere le password, con quelle salvate dall'utente nell'Anteprima o con Devolutions (preview_login) e le foto dei prodotti nel Vassoio (preview_save_images), i compiti, obiettivi che EasyIsland porta avanti da solo nel tempo (task_create, task_list), più pezzi indipendenti di un lavoro fatti nello stesso momento da più aiutanti in sola lettura (parallel_work), le abilità dell'utente, procedure da seguire (skill_list, skill_read, skill_save), i pulsanti e le schede che l'utente vuole nell'isola aperta, con azioni da elenco fisso e blocchi che mostrano app installate, finestre, azioni rapide, file di una cartella o recenti, Vassoio, appunti, progetti di VS Code, schede delle integrazioni personali, pagine di Notion, valori e grafici del PC, e un footer in tre zone (sinistra, centro, destra) con pulsanti e valori (island_layout, island_layout_set, island_layout_undo), e le integrazioni personali, create a parole: moduli con campi e calcoli, cruscotti di dati letti da servizi, collegamenti ad API con chiavi, documenti e azioni (custom_create, custom_update, custom_list, custom_get, custom_preview, custom_view, custom_records, custom_add_record, custom_fetch, custom_call). Le azioni che cambiano qualcosa chiedono conferma all'utente. La memoria dell'utente (clienti, persone, siti, apparati, procedure, decisioni e preferenze passate) si cerca con memory_search, e si legge una pagina con memory_page, solo quando la richiesta ne ha bisogno, non a ogni domanda; si scrive (memory_note) solo se l'utente chiede di ricordare qualcosa."
            }))
        }
        "ping" => result(id, json!({})),
        "tools/list" => {
            let list: Vec<Value> = offered()
                .into_iter()
                .map(|(name, description, schema, read_only)| {
                    let mut tool = json!({
                        "name": name,
                        "description": description,
                        "inputSchema": schema,
                        "annotations": { "readOnlyHint": read_only }
                    });
                    // Claude Code (2.1.285+) defers MCP tools behind ToolSearch: one
                    // more step, the whole chat re-read. These load at once.
                    if ALWAYS_LOADED.contains(&name) {
                        tool["_meta"] = json!({ "anthropic/alwaysLoad": true });
                    }
                    tool
                })
                .collect();
            result(id, json!({ "tools": list }))
        }
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            if !offered().iter().any(|t| t.0 == name) {
                return Some(error(id, -32602, &format!("Strumento sconosciuto: {name}")));
            }
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let (text, image, is_error) = match call_app(name, &args) {
                Ok((t, image)) => (t, image, false),
                Err(e) => (e, None, true),
            };
            result(id, json!({ "content": content(text, image), "isError": is_error }))
        }
        _ => error(id, -32601, &format!("Metodo non supportato: {method}")),
    })
}

/// The stdio loop: one JSON-RPC message per line in, one per line out.
pub fn serve() -> i32 {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(line) {
            Ok(Value::Array(batch)) => {
                let replies: Vec<Value> = batch.iter().filter_map(handle).collect();
                (!replies.is_empty()).then(|| Value::Array(replies))
            }
            Ok(msg) => handle(&msg),
            Err(_) => Some(error(Value::Null, -32700, "JSON non valido")),
        };
        if let Some(r) = reply {
            if writeln!(out, "{r}").is_err() || out.flush().is_err() {
                break;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screenshot_comes_as_an_image_then_its_text() {
        let c = content("Schermata: C:/t/a.png".into(), Some(("QUJD".into(), "image/png".into())));
        assert_eq!(c[0]["type"], "image");
        assert_eq!((c[0]["data"].as_str(), c[0]["mimeType"].as_str()), (Some("QUJD"), Some("image/png")));
        assert_eq!(c[1]["text"], "Schermata: C:/t/a.png");
        assert_eq!(content("solo testo".into(), None).as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn lists_tools_and_answers_initialize() {
        let init = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-03-26" } })).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "easyisland");

        let list = handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter()
            .map(|t| t["name"].as_str().unwrap()).collect();
        assert!(names.contains(&"open_app"));
        assert!(names.contains(&"run_quick_action"));
        assert!(names.contains(&"show_card"));
        assert!(names.contains(&"add_to_tray"));

        // Notifications get no answer.
        assert!(handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
        let unknown = handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "nope" })).unwrap();
        assert_eq!(unknown["error"]["code"], -32601);
    }

    #[test]
    fn read_only_split() {
        let ro = read_only_tools();
        assert!(ro.contains(&"list_status"));
        assert!(ro.contains(&"list_work_folder"));
        assert!(!ro.contains(&"move_to_work_folder"));
        assert!(!ro.contains(&"open_app"));
        assert!(!ro.contains(&"run_quick_action"));
        assert!(!ro.contains(&"read_clipboard"));
        assert!(ro.contains(&"get_settings"));
        assert!(!ro.contains(&"set_setting"));
        assert!(ro.contains(&"notion_query"));
        assert!(!ro.contains(&"notion_add_row"));
        assert!(!ro.contains(&"notion_update_row"));
        assert!(!ro.contains(&"notion_delete_row"));
    }

    #[test]
    fn antigravity_asks_only_for_what_changes() {
        assert!(allowed_without_asking("mcp__easyisland__notion_query"));
        assert!(allowed_without_asking("mcp__easyisland__list_status"));
        assert!(!allowed_without_asking("mcp__easyisland__notion_add_row"));
        assert!(!allowed_without_asking("mcp__easyisland__show_card"));
        assert!(!allowed_without_asking("mcp__notion__notion_query"));
        assert!(!allowed_without_asking("run_command"));
    }
}
