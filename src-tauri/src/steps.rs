// The chat's step lines ("> ⚙ Cerca nella memoria · `fatture Rossi`") for
// EasyIsland's own tools and the other MCP tools, in words instead of tool
// names. Every engine uses them (claude_cli.rs, opencode.rs, claude.rs,
// antigravity.rs), so the island and Telegram show the same lines.

use crate::i18n::t;
use serde_json::Value;

/// What an EasyIsland tool does, as the user reads it.
fn phrase(tool: &str) -> Option<&'static str> {
    Some(match tool {
        "get_foreground_app" => t("Guarda quale programma è in primo piano"),
        "list_status" => t("Legge lo stato del PC e dei servizi"),
        "list_quick_actions" => t("Guarda le azioni rapide"),
        "run_quick_action" => t("Esegue un'azione rapida"),
        "quick_action_create" => t("Crea un'azione rapida"),
        "quick_action_update" => t("Modifica un'azione rapida"),
        "quick_action_delete" => t("Elimina un'azione rapida"),
        "open_app" => t("Apre un programma"),
        "open_url" => t("Apre un link"),
        "chat_start" => t("Propone una conversazione a parte"),
        "rdm_search" => t("Cerca in Remote Desktop Manager"),
        "ticket_search" => t("Cerca nei ticket"),
        "ticket_read" => t("Legge un ticket"),
        "rdm_open" => t("Apre una connessione in RDM"),
        "dvc_vaults" | "dvc_entries" | "dvc_folder_id" | "dvc_show" => t("Legge Devolutions Cloud"),
        "dvc_password_list_preview" => t("Prepara una lista password"),
        "dvc_new_password_list" => t("Crea una lista password in Devolutions Cloud"),
        "dvc_new_credential" => t("Crea una credenziale in Devolutions Cloud"),
        "dvc_entry_preview" => t("Prepara una voce di Devolutions Cloud"),
        "dvc_new_entry" => t("Crea una voce in Devolutions Cloud"),
        "read_clipboard" => t("Legge gli appunti"),
        "write_clipboard" => t("Copia negli appunti"),
        "show_notice" => t("Mostra un avviso nell'isola"),
        "show_card" => t("Mostra una scheda nell'isola"),
        "add_to_tray" => t("Mette un file nel Vassoio"),
        "list_work_folder" => t("Guarda la cartella di lavoro"),
        "move_to_work_folder" => t("Sposta un file nella cartella di lavoro"),
        "media_status" => t("Guarda cosa sta suonando"),
        "media_control" => t("Comanda la musica"),
        "list_uploaded_files" => t("Guarda i file ricevuti"),
        "notion_map" => t("Legge la struttura di Notion"),
        "notion_search" => t("Cerca in Notion"),
        "notion_read" => t("Legge una pagina di Notion"),
        "notion_query" => t("Legge le righe di un database di Notion"),
        "notion_add_row" => t("Aggiunge una riga in Notion"),
        "notion_update_row" => t("Aggiorna una riga in Notion"),
        "notion_delete_row" => t("Mette una riga di Notion nel cestino"),
        "remote_status" => t("Controlla il PC remoto"),
        "remote_run" => t("Esegue un comando sul PC remoto"),
        "pc_check" => t("Controlla il PC"),
        "memory_search" => t("Cerca nella memoria"),
        "memory_note" => t("Si annota qualcosa nella memoria"),
        "memory_page" => t("Legge una pagina della memoria"),
        "memory_path" => t("Cerca come sono collegate due pagine"),
        "memory_page_write" => t("Scrive una pagina della memoria"),
        "memory_inbox" => t("Guarda le fonti da leggere"),
        "memory_inbox_done" => t("Segna una fonte come letta"),
        "memory_check" => t("Controlla la memoria"),
        "memory_check_ok" => t("Lascia una segnalazione del controllo"),
        "memory_forget" => t("Toglie un ricordo"),
        "todo_list" => t("Legge le attività di To Do"),
        "todo_add" => t("Aggiunge un'attività a To Do"),
        "mail_draft" => t("Prepara una mail in Outlook, da inviare tu"),
        "todo_update" => t("Aggiorna un'attività di To Do"),
        "list_automations" => t("Guarda le automazioni"),
        "create_automation" => t("Crea un'automazione"),
        "set_automation_enabled" => t("Accende o spegne un'automazione"),
        "get_settings" => t("Legge le impostazioni"),
        "set_setting" => t("Cambia un'impostazione"),
        "task_create" => t("Crea un compito"),
        "task_list" => t("Guarda i compiti"),
        "task_plan" => t("Prepara il piano del compito"),
        "task_step" => t("Segna un passo del compito come fatto"),
        "task_note" => t("Prende nota per il compito"),
        "task_ask" => t("Ti fa una domanda sul compito"),
        "task_done" => t("Chiude il compito"),
        "task_delegate" | "team_call" => t("Affida una parte del lavoro a un altro motore"),
        "team_wait" => t("Aspetta il risultato degli altri motori"),
        "skill_list" => t("Guarda le abilità"),
        "skill_read" => t("Legge un'abilità"),
        "skill_save" => t("Salva un'abilità"),
        "document_read" => t("Legge un documento"),
        "document_templates" => t("Guarda i modelli di documento"),
        "document_template_add" => t("Aggiunge un modello di documento"),
        "document_create" => t("Crea un documento Word"),
        "sheet_create" => t("Crea un foglio Excel"),
        "parallel_work" => t("Lavora su più pezzi insieme"),
        "sheet_edit" => t("Aggiorna un foglio Excel"),
        "document_pdf" => t("Trasforma un documento in PDF"),
        "pdf_merge" => t("Unisce dei PDF"),
        "pdf_split" => t("Divide un PDF"),
        "island_layout" => t("Guarda i pulsanti e le schede dell'isola"),
        "island_layout_set" => t("Cambia i pulsanti e le schede dell'isola"),
        "island_layout_undo" => t("Annulla l'ultima modifica all'isola"),
        "custom_create" => t("Crea un'integrazione personale"),
        "custom_update" => t("Modifica un'integrazione personale"),
        "custom_list" => t("Guarda le integrazioni personali"),
        "artifact_list" => t("Cerca gli artefatti sul PC"),
        "easymemory_send_file" => t("Invia un file ai collaboratori"),
        "artifact_import" => t("Converte un artefatto in integrazione"),
        "custom_get" => t("Legge un'integrazione personale"),
        "custom_preview" => t("Prova il documento di un'integrazione"),
        "custom_view" => t("Apre un'integrazione nell'Anteprima"),
        "custom_records" => t("Legge i dati di un'integrazione"),
        "custom_fetch" => t("Aggiorna i dati di un'integrazione"),
        "custom_call" => t("Usa un'integrazione personale"),
        "custom_add_record" => t("Aggiunge un dato a un'integrazione"),
        "preview_open" => t("Apre nell'Anteprima"),
        "preview_read" => t("Legge l'Anteprima"),
        "preview_snapshot" => t("Guarda la pagina nell'Anteprima"),
        "preview_wait" => t("Aspetta nella pagina"),
        "preview_network" => t("Controlla le richieste della pagina"),
        "preview_screenshot" => t("Fotografa l'Anteprima"),
        "preview_console" => t("Legge la console della pagina"),
        "preview_resize" => t("Cambia le misure dell'Anteprima"),
        "preview_click" => t("Clicca nella pagina"),
        "preview_type" => t("Scrive nella pagina"),
        "preview_scroll" => t("Scorre la pagina"),
        "preview_find" => t("Cerca nella pagina"),
        "preview_save_images" => t("Scarica le foto nel Vassoio"),
        "preview_login" => t("Entra nel sito con una password salvata"),
        "portal_list" => t("Guarda i portali dei fornitori"),
        "portal_save" => t("Impara un portale"),
        "portal_search" => t("Cerca nei portali dei fornitori"),
        "preview_extract" => t("Legge i prodotti della pagina"),
        "preview_steps" => t("Fa più passi nella pagina"),
        "preview_act" => t("Usa mouse e tastiera nella pagina"),
        "preview_upload" => t("Carica file nella pagina"),
        "desktop_windows" => t("Guarda le finestre aperte"),
        "desktop_snapshot" => t("Legge una finestra"),
        "desktop_find" => t("Cerca in una finestra"),
        "desktop_screenshot" => t("Fotografa una finestra"),
        "desktop_click" => t("Clicca in un programma"),
        "desktop_type" => t("Scrive in un programma"),
        "desktop_drag" => t("Trascina in un programma"),
        "desktop_scroll" => t("Scorre in un programma"),
        _ => return None,
    })
}

/// The argument that says on what: a title, a search, a name…
fn subject(input: &Value) -> String {
    const KEYS: [&str; 14] = ["title", "name", "query", "target", "question", "text", "note", "prompt", "url", "path", "app", "key", "engine", "result"];
    let found = KEYS.iter().find_map(|k| input.get(*k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()));
    let first = found.unwrap_or_default().lines().next().unwrap_or_default();
    let mut out: String = first.chars().take(80).collect();
    if first.chars().count() > 80 {
        out.push('…');
    }
    out.replace('`', "'")
}

/// preview_wait in words: how long, and for what («fino a 10 min · Complete»).
fn wait_what(input: &Value) -> String {
    let secs = match input.get("minutes").and_then(Value::as_f64).filter(|m| *m > 0.0) {
        Some(m) => (m * 60.0).round() as u64,
        None => input.get("timeout").and_then(Value::as_u64).unwrap_or(10),
    }
    .clamp(1, 600);
    let time = if secs >= 60 && secs % 60 == 0 { format!("{} min", secs / 60) } else if secs >= 60 { format!("{} min {} s", secs / 60, secs % 60) } else { format!("{secs} s") };
    let s = |k: &str| input.get(k).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty());
    let cond = s("text").map(|v| format!("«{v}»"))
        .or_else(|| s("text_gone").map(|v| crate::i18n::tf("che sparisca «{t}»", &[("t", &v)])))
        .or_else(|| s("selector").map(String::from))
        .or_else(|| input.get("changed").and_then(Value::as_bool).filter(|c| *c).map(|_| t("che la pagina cambi").to_string()));
    let mut out = match cond {
        Some(c) => format!("{} {time} · {}", t("fino a"), c.chars().take(60).collect::<String>()),
        None => time,
    };
    out = out.replace('`', "'");
    out
}

fn line(label: &str, what: &str) -> String {
    if what.is_empty() { format!("> ⚙ {label}") } else { format!("> ⚙ {label} · `{what}`") }
}

/// The step line of an MCP tool (`server` as the engine names it, "" when
/// unknown). EasyIsland's in words; any other as its name, its server and
/// what it was asked.
pub fn mcp(server: &str, tool: &str, input: &Value) -> String {
    let mut what = subject(input);
    if tool == "preview_wait" {
        what = wait_what(input);
    }
    if let Some(p) = phrase(tool).filter(|_| server.is_empty() || server.eq_ignore_ascii_case("easyisland")) {
        return line(p, &what);
    }
    let name = tool.replace(['_', '-'], " ");
    let label = if server.is_empty() { name } else { format!("{name} ({server})") };
    line(&label, &what)
}

/// Loading the tools' descriptions (Claude Code's ToolSearch): not a step the user cares about.
pub fn loading_tools() -> String {
    line(t("Prepara gli strumenti"), "")
}

/// The most of each text a change carries to the chat (old and new alike).
const EDIT_CHARS: usize = 8_000;
/// The most changes of one MultiEdit shown.
const EDIT_MAX: usize = 12;

/// A text cut to `EDIT_CHARS` characters; true when it was cut.
fn clip(s: &str) -> (String, bool) {
    if s.chars().count() <= EDIT_CHARS {
        return (s.to_string(), false);
    }
    (s.chars().take(EDIT_CHARS).collect(), true)
}

/// A change to a file as a fenced «modifica» block (26 Nov 2026, Edoardo: the
/// chat shows what an engine changes, as Claude Desktop does): one JSON line
/// with the file, each change's old and new text, `write` for a whole file
/// written. The chat draws it as lines removed and added under the step
/// (core/md-diff.ts); None for any other tool. It reads the input of Claude
/// Code (Edit, MultiEdit, Write), opencode (edit, write: camelCase) and the
/// chat's own terminal (edit_file, write_file).
pub fn edit_block(tool: &str, input: &Value) -> Option<String> {
    let s = |k: &str| input.get(k).and_then(Value::as_str);
    let file = s("file_path").or_else(|| s("filePath")).or_else(|| s("path"))?;
    let mut cut = false;
    let mut pair = |old: &str, new: &str| {
        let (o, a) = clip(old);
        let (n, b) = clip(new);
        cut |= a || b;
        serde_json::json!({ "old": o, "new": n })
    };
    let (edits, write) = match tool {
        "Edit" | "edit" | "edit_file" => {
            let old = s("old_string").or_else(|| s("oldString")).or_else(|| s("old_text"))?;
            let new = s("new_string").or_else(|| s("newString")).or_else(|| s("new_text")).unwrap_or("");
            (vec![pair(old, new)], false)
        }
        "MultiEdit" => {
            let list = input.get("edits").and_then(Value::as_array)?;
            let edits: Vec<Value> = list.iter().take(EDIT_MAX).map(|e| {
                let g = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("");
                pair(g("old_string"), g("new_string"))
            }).collect();
            cut |= list.len() > EDIT_MAX;
            (edits, false)
        }
        "Write" | "write" | "write_file" => (vec![pair("", s("content")?)], true),
        _ => return None,
    };
    let body = serde_json::json!({ "file": file, "edits": edits, "write": write, "cut": cut });
    // One line of JSON: no line of it can close the fence.
    Some(format!("```modifica\n{body}\n```"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn edits_as_blocks() {
        let b = edit_block("Edit", &json!({ "file_path": "C:/a.txt", "old_string": "uno\n```\n", "new_string": "due" })).unwrap();
        assert!(b.starts_with("```modifica\n{") && b.ends_with("}\n```") && b.lines().count() == 3, "{b}");
        let v: Value = serde_json::from_str(b.lines().nth(1).unwrap()).unwrap();
        assert_eq!((v["file"].as_str(), v["edits"][0]["old"].as_str(), v["write"].as_bool()), (Some("C:/a.txt"), Some("uno\n```\n"), Some(false)));
        let w = edit_block("write", &json!({ "filePath": "a.md", "content": "x".repeat(9_000) })).unwrap();
        let v: Value = serde_json::from_str(w.lines().nth(1).unwrap()).unwrap();
        assert_eq!((v["write"].as_bool(), v["cut"].as_bool(), v["edits"][0]["new"].as_str().map(str::len)), (Some(true), Some(true), Some(8_000)));
        assert!(edit_block("edit_file", &json!({ "path": "b.rs", "old_text": "a", "new_text": "b" })).is_some());
        assert!(edit_block("Read", &json!({ "file_path": "C:/a.txt" })).is_none());
        assert!(edit_block("Edit", &json!({ "old_string": "a" })).is_none());
    }

    #[test]
    fn words_for_tools() {
        assert_eq!(mcp("easyisland", "memory_search", &json!({ "query": "fatture Rossi" })), "> ⚙ Cerca nella memoria · `fatture Rossi`");
        assert_eq!(mcp("easyisland", "task_step", &json!({ "index": 2, "done": true })), "> ⚙ Segna un passo del compito come fatto");
        assert_eq!(mcp("Notion notion", "notion-search", &json!({ "query": "verbali" })), "> ⚙ notion search (Notion notion) · `verbali`");
        assert_eq!(mcp("easyisland", "preview_wait", &json!({ "minutes": 10, "text": "Complete" })), "> ⚙ Aspetta nella pagina · `fino a 10 min · «Complete»`");
        assert_eq!(mcp("easyisland", "preview_wait", &json!({ "timeout": 45 })), "> ⚙ Aspetta nella pagina · `45 s`");
        let long = "a".repeat(100);
        assert!(mcp("", "skill_read", &json!({ "name": long })).ends_with("…`"));
    }
}
