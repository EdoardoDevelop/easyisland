//! The «Server» engine (10 Dec 2026): the chat's turn goes to the agent on the
//! group's easymemory server (its `agente` API), which runs Claude Code there
//! with the person's own account and their memory, also with this PC off.
//! The conversation lives on the server; its id is kept as the chat's CLI
//! session. Text arrives live with long polls. Stopping the chat stops the
//! server's turn. Files of this PC: small text files go inline, the rest is
//! only named (the server cannot read this PC).

use std::path::Path;

use serde_json::{json, Value};

use crate::claude::{Chat, ChatContext, ChatReply};
use crate::easymemory::{self, Server};
use crate::i18n::{t, tf};

const MAX_FILE: u64 = 200_000;

fn prompt(query: &str, context: Option<&ChatContext>) -> String {
    let mut out = String::new();
    for (part, _) in crate::claude::parts(context) {
        match part {
            ChatContext::File { name, path } => {
                let p = Path::new(&path);
                let small = std::fs::metadata(p).map(|m| m.is_file() && m.len() <= MAX_FILE).unwrap_or(false);
                match small.then(|| std::fs::read_to_string(p).ok()).flatten() {
                    Some(text) => out.push_str(&tf("File allegato «{name}»:\n\n{text}\n\n", &[("name", &name), ("text", &text)])),
                    None => out.push_str(&tf("(Allegato «{name}» sul PC dell'utente: dal server non si legge.)\n\n", &[("name", &name)])),
                }
            }
            ChatContext::Text { label, text } => out.push_str(&format!("{label}:\n\n{text}\n\n")),
            ChatContext::Window { app_name, title, url, .. } => {
                out.push_str(&tf("Finestra sul PC dell'utente: {app} — {title}", &[("app", &app_name), ("title", &title)]));
                if let Some(u) = url {
                    out.push_str(&format!(" ({u})"));
                }
                out.push_str("\n\n");
            }
            ChatContext::Files { .. } => {}
        }
    }
    out.push_str(query);
    out
}

/// Stops the server's turn if the chat's turn is dropped before the end.
struct StopOnDrop {
    srv: Server,
    conv: String,
    done: bool,
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        let (srv, path) = (self.srv.clone(), format!("/agente/conversazioni/{}/ferma", self.conv));
        tauri::async_runtime::spawn(async move {
            let _ = easymemory::call(&srv, reqwest::Method::POST, &path, Some(&json!({})), 15).await;
        });
    }
}

fn last_answer(v: &Value) -> Option<(String, Option<String>)> {
    let m = v.get("messaggi")?.as_array()?.last()?;
    (m.get("ruolo")?.as_str()? == "agente").then(|| {
        (m.get("testo").and_then(Value::as_str).unwrap_or("").to_string(), m.get("errore").and_then(Value::as_str).map(str::to_string))
    })
}

pub async fn send(chat: &Chat, query: String, context: Option<ChatContext>, on_text: &(dyn Fn(&str) + Sync)) -> Result<ChatReply, String> {
    let srv = easymemory::connected().ok_or_else(|| t("Il motore «Server» usa easymemory: collega prima EasyIsland al gruppo (Impostazioni → Condivisione).").to_string())?;
    let text = prompt(&query, context.as_ref());
    let start = |e: easymemory::ApiError| match e.body.get("codice").and_then(Value::as_str) {
        Some("senza_account") => t("Sul server manca il tuo account: apri il pannello di easymemory → Agente e collegalo (claude setup-token).").to_string(),
        Some("agente_assente") => t("L'agente non è acceso sul server di easymemory.").to_string(),
        _ => e.text,
    };
    let conv = match chat.cli_session() {
        Some(id) => {
            let r = easymemory::call(&srv, reqwest::Method::POST, &format!("/agente/conversazioni/{id}/turno"), Some(&json!({ "testo": text })), 30).await;
            match r {
                Ok(_) => id,
                // The conversation was deleted on the server: a new one.
                Err(e) if e.status == 404 => new_conversation(&srv, chat, &text).await.map_err(start)?,
                Err(e) => return Err(start(e)),
            }
        }
        None => new_conversation(&srv, chat, &text).await.map_err(start)?,
    };
    let mut guard = StopOnDrop { srv: srv.clone(), conv: conv.clone(), done: false };
    let mut version = 0u64;
    let mut failures = 0;
    let mut asked: Vec<String> = Vec::new();
    loop {
        let path = format!("/agente/conversazioni/{conv}?dopo={version}");
        let v = match easymemory::call(&srv, reqwest::Method::GET, &path, None, 40).await {
            Ok(v) => {
                failures = 0;
                v
            }
            Err(e) if e.status == 404 => {
                guard.done = true;
                return Err(t("La conversazione è stata tolta dal server.").into());
            }
            Err(e) => {
                failures += 1;
                if failures > 6 {
                    return Err(tf("Il server non risponde più: {e}", &[("e", &e.text)]).into());
                }
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                continue;
            }
        };
        version = v.get("versione").and_then(Value::as_u64).unwrap_or(version);
        match v.get("in_corso").filter(|x| !x.is_null()) {
            Some(live) => {
                let t = live.get("testo").and_then(Value::as_str).unwrap_or("");
                if !t.is_empty() {
                    on_text(t);
                }
                // A command on the server waits for the yes: Consenti / Nega in the island.
                if let Some(p) = live.get("permesso").filter(|x| !x.is_null()) {
                    let id = p.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                    if !id.is_empty() && !asked.contains(&id) {
                        asked.push(id.clone());
                        let yes = ask_command(p).await;
                        let body = json!({ "id": id, "consenti": yes });
                        let _ = easymemory::call(&srv, reqwest::Method::POST, &format!("/agente/conversazioni/{conv}/permesso"), Some(&body), 20).await;
                    }
                }
            }
            None => {
                if let Some((text, error)) = last_answer(&v) {
                    guard.done = true;
                    return match error {
                        Some(e) if text.trim().is_empty() => Err(e),
                        Some(e) => Ok(ChatReply { text: format!("{text}\n\n⚠ {e}") }),
                        None => Ok(ChatReply { text }),
                    };
                }
            }
        }
        // Not more than about two requests a second while text streams in.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
}

/// The island's card for a command of the agent on the server.
async fn ask_command(p: &Value) -> bool {
    let Some(app) = easymemory::app() else { return false };
    let command: String = p.get("comando").and_then(Value::as_str).unwrap_or_default().chars().take(800).collect();
    let why = p.get("descrizione").and_then(Value::as_str).unwrap_or_default();
    let text = tf("Comando sul server:\n{command}\n{why}", &[("command", &command), ("why", &why)]);
    let allow = t("Consenti").to_string();
    matches!(
        crate::moments::ask_card(app, t("Agente sul server"), &text, "info", vec![allow.clone(), t("Nega").into()], std::time::Duration::from_secs(400)).await,
        Some(crate::moments::CardAnswer::Chose(c)) if c == allow
    )
}

async fn new_conversation(srv: &Server, chat: &Chat, text: &str) -> Result<String, easymemory::ApiError> {
    let v = easymemory::call(srv, reqwest::Method::POST, "/agente/conversazioni", Some(&json!({ "motore": "claude", "testo": text, "origine": "easyisland" })), 30).await?;
    let id = v.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    chat.set_cli_session(Some(id.clone()));
    Ok(id)
}
