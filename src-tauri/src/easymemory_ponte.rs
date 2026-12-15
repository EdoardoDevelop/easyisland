// The bridge from the agent on the easymemory server to this PC (10/12/2026,
// stage 3; server side in the easymemory repository, `src/ponte.rs`).
//
// The agent asks to use one of EasyIsland's tools; easymemory sends the event
// `pc_richiesta` to the person's PCs, the first one takes it (`prendi`) and
// shows Consenti / Nega in the island. Nothing runs without the click, in
// any mode; «Consenti le letture per un'ora» lets only the read-only tools go
// without a card for an hour, on this PC, until EasyIsland closes. The tool
// runs through `agent::call`, with all its own bans and cards; a few tools
// never run from the server (BANNED). The tools' list (`__elenco__`) is only
// names and descriptions, given without a card.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::Method;
use serde_json::{json, Value};

use crate::i18n::{t, tf};

/// Never from the server: other remote PCs, engines started from here,
/// passwords typed or copied, files sent to other people.
const BANNED: &[&str] = &[
    "remote_run",
    "remote_status",
    "parallel_work",
    "team_call",
    "team_wait",
    "consult_engines",
    "chat_start",
    "dvc_show",
    "preview_login",
    "easymemory_send_file",
    "write_clipboard",
];

const LIST: &str = "__elenco__";
const CARD_WAIT: Duration = Duration::from_secs(360);

/// Until when the read-only tools go without a card.
static READS_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

fn reads_allowed() -> bool {
    READS_UNTIL.lock().unwrap().is_some_and(|u| Instant::now() < u)
}

/// The event: requests for another PC of the person are left to it.
pub(crate) fn on_request(ev: &Value) {
    let id = ev.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    if id.is_empty() || id.len() > 40 {
        return;
    }
    if let Some(to) = ev.get("collegamento").and_then(Value::as_str) {
        if to != crate::easymemory::link_id() {
            return;
        }
    }
    tauri::async_runtime::spawn(async move { handle(&id).await });
}

async fn answer(srv: &crate::easymemory::Server, id: &str, state: &str, text: &str) {
    let body = json!({ "stato": state, "testo": text });
    if let Err(e) = crate::easymemory::call(srv, Method::POST, &format!("/agente/pc/{id}/esito"), Some(&body), 30).await {
        crate::log::line(format!("ponte {id}: esito non mandato: {}", e.text));
    }
}

fn list_text() -> String {
    let mut out = String::from("Strumenti di EasyIsland su questo PC (nome: descrizione; argomenti):\n");
    for (name, desc, schema, read_only) in crate::claude::tool_list::tools() {
        if BANNED.contains(&name) {
            continue;
        }
        let args: Vec<String> = schema.get("properties").and_then(Value::as_object).map(|p| p.keys().cloned().collect()).unwrap_or_default();
        out.push_str(&format!("- {name}{}: {desc}{}\n", if read_only { " (lettura)" } else { "" }, if args.is_empty() { String::new() } else { format!(" [{}]", args.join(", ")) }));
    }
    out
}

async fn handle(id: &str) {
    let Some(srv) = crate::easymemory::connected() else { return };
    let Some(app) = crate::easymemory::app() else { return };
    // Another PC may have taken it: then nothing to do here.
    let Ok(req) = crate::easymemory::call(&srv, Method::POST, &format!("/agente/pc/{id}/prendi"), None, 20).await else { return };
    let tool = req.get("strumento").and_then(Value::as_str).unwrap_or_default().to_string();
    let args = req.get("argomenti").cloned().filter(Value::is_object).unwrap_or_else(|| json!({}));
    let why = req.get("motivo").and_then(Value::as_str).unwrap_or_default().to_string();
    if tool == LIST {
        return answer(&srv, id, "fatta", &list_text()).await;
    }
    let known = crate::claude::tool_list::tools().into_iter().find(|x| x.0 == tool);
    let Some((_, _, _, read_only)) = known else {
        return answer(&srv, id, "errore", &format!("Strumento sconosciuto su questo PC: {tool}. Vedi pc_strumenti.")).await;
    };
    if BANNED.contains(&tool.as_str()) {
        return answer(&srv, id, "errore", &format!("«{tool}» non si usa dal server.")).await;
    }
    let go = if read_only && reads_allowed() {
        true
    } else {
        let shown: String = {
            let a = serde_json::to_string_pretty(&args).unwrap_or_default();
            if a.chars().count() > 600 { format!("{}…", a.chars().take(600).collect::<String>()) } else { a }
        };
        let text = tf("L'agente sul server vuole usare «{tool}» su questo PC.\n{why}\n\n{args}", &[("tool", &tool), ("why", &why), ("args", &shown)]);
        let allow = t("Consenti").to_string();
        let reads = t("Consenti le letture per un'ora").to_string();
        let mut buttons = vec![allow.clone(), t("Nega").into()];
        if read_only {
            buttons.push(reads.clone());
        }
        match crate::moments::ask_card(app, t("Agente sul server"), &text, "info", buttons, CARD_WAIT).await {
            Some(crate::moments::CardAnswer::Chose(c)) if c == allow => true,
            Some(crate::moments::CardAnswer::Chose(c)) if c == reads => {
                *READS_UNTIL.lock().unwrap() = Some(Instant::now() + Duration::from_secs(3600));
                true
            }
            _ => false,
        }
    };
    if !go {
        return answer(&srv, id, "negata", "").await;
    }
    crate::log::line(format!("ponte: {tool} dal server"));
    let out = crate::agent::call(app, &tool, &args).await;
    let ok = out.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let text = out.get("text").and_then(Value::as_str).unwrap_or_default();
    answer(&srv, id, if ok { "fatta" } else { "errore" }, text).await;
}
