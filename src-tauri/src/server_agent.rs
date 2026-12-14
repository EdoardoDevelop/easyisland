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

/// Photos of the server's chat (easymemory agente.rs `foto_valide`): how many and how big.
const MAX_PHOTOS: usize = 6;
const MAX_PHOTO: u64 = 5 * 1024 * 1024;

/// An attached photo the server takes: JPEG, PNG, GIF or WebP by their first
/// bytes, 5 MB at most (only the start of the file is read).
fn sendable(path: &str) -> bool {
    use std::io::Read;
    if !crate::thumbs::is_picture(path) || std::fs::metadata(path).map_or(true, |m| m.len() > MAX_PHOTO) {
        return false;
    }
    let mut head = [0u8; 12];
    if std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_err() {
        return false;
    }
    head.starts_with(&[0xFF, 0xD8, 0xFF])
        || head.starts_with(&[0x89, b'P', b'N', b'G'])
        || head.starts_with(b"GIF8")
        || (&head[..4] == b"RIFF" && &head[8..12] == b"WEBP")
}

/// Its name and its bytes in base64, for the question's `foto`.
fn photo_of(name: &str, path: &str) -> Option<Value> {
    sendable(path).then(|| std::fs::read(path).ok()).flatten().map(|bytes| json!({ "nome": name, "dati": crate::claude::base64_for(&bytes) }))
}

/// The attached photos that go to the server with the question.
fn photos(context: Option<&ChatContext>) -> Vec<Value> {
    let mut out = Vec::new();
    for (part, _) in crate::claude::parts(context) {
        if let ChatContext::File { name, path } = part {
            if out.len() < MAX_PHOTOS {
                out.extend(photo_of(&name, &path));
            }
        }
    }
    out
}

fn prompt(query: &str, context: Option<&ChatContext>) -> String {
    let mut out = String::new();
    let mut sent = 0;
    for (part, _) in crate::claude::parts(context) {
        match part {
            // A photo goes as a photo (`photos`): the engine on the server opens it.
            ChatContext::File { path, .. } if sent < MAX_PHOTOS && sendable(&path) => sent += 1,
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

/// The server's engines (easymemory agente.rs MOTORI).
pub const ENGINES: &[(&str, &str)] = &[("claude", "Claude Code"), ("codex", "Codex"), ("antigravity", "Antigravity")];

/// The chat's pick for the server: "engine" or "engine:model" (`claude:opus`).
pub fn split_pick(picked: Option<&str>) -> (&'static str, String) {
    let p = picked.unwrap_or("").trim();
    let (e, m) = p.split_once(':').unwrap_or((p, ""));
    let engine = ENGINES.iter().find(|x| x.0 == e).map_or("claude", |x| x.0);
    (engine, m.to_string())
}

/// The models the server offers for one of its engines (`/agente/modelli`).
pub async fn models(engine: &str) -> Result<Vec<crate::openai::ModelOption>, String> {
    let srv = easymemory::connected().ok_or_else(|| t("Il motore «Server» usa easymemory: collega prima EasyIsland al gruppo (Impostazioni → Condivisione).").to_string())?;
    let v = easymemory::call(&srv, reqwest::Method::GET, &format!("/agente/modelli/{}", split_pick(Some(engine)).0), None, 40).await.map_err(|e| e.text)?;
    Ok(v.get("modelli").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|m| m.get("id").and_then(Value::as_str)).map(|id| crate::openai::ModelOption { id: id.to_string(), price: None, cost: None }).collect())
}

pub async fn send(chat: &Chat, query: String, context: Option<ChatContext>, auto: bool, picked: Option<&str>, on_text: &(dyn Fn(&str) + Sync)) -> Result<ChatReply, String> {
    let (engine, model) = split_pick(picked);
    let effort = chat.effort().filter(|e| ["low", "medium", "high", "xhigh", "max"].contains(&e.as_str())).unwrap_or_default();
    // The chat's mode, in the server's words (easymemory agente.rs MODALITA).
    let mode = if auto {
        "automatica"
    } else {
        match chat.mode().as_deref() {
            Some("acceptEdits") => "accetta",
            Some("plan") => "piano",
            _ => "manuale",
        }
    };
    let srv = easymemory::connected().ok_or_else(|| t("Il motore «Server» usa easymemory: collega prima EasyIsland al gruppo (Impostazioni → Condivisione).").to_string())?;
    let text = prompt(&query, context.as_ref());
    let foto = photos(context.as_ref());
    let start = |e: easymemory::ApiError| match e.body.get("codice").and_then(Value::as_str) {
        Some("senza_account") => t("Sul server manca il tuo account: apri il pannello di easymemory → Agente e collegalo (claude setup-token).").to_string(),
        Some("agente_assente") => t("L'agente non è acceso sul server di easymemory.").to_string(),
        _ => e.text,
    };
    // The conversation on the server is of one engine: "engine:id"; another engine picked = a new one.
    let session = chat.cli_session().and_then(|s| {
        let (e, id) = s.split_once(':').unwrap_or(("claude", s.as_str()));
        (e == engine).then(|| id.to_string())
    });
    let choices = json!({ "modalita": mode, "modello": model, "impegno": effort });
    let conv = match session {
        Some(id) => {
            let r = easymemory::call(&srv, reqwest::Method::POST, &format!("/agente/conversazioni/{id}/turno"), Some(&json!({ "testo": text, "foto": foto, "modalita": mode, "modello": model, "impegno": effort })), 60).await;
            match r {
                Ok(_) => id,
                // The conversation was deleted on the server: a new one.
                Err(e) if e.status == 404 => new_conversation(&srv, chat, &text, &foto, engine, &choices).await.map_err(start)?,
                Err(e) => return Err(start(e)),
            }
        }
        None => new_conversation(&srv, chat, &text, &foto, engine, &choices).await.map_err(start)?,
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

/// The island's card for what the agent on the server waits for: a command,
/// a change to a file, a tool, or the plan of «Piano» (Procedi / Continua a pianificare).
async fn ask_command(p: &Value) -> bool {
    let Some(app) = easymemory::app() else { return false };
    let what: String = p.get("comando").and_then(Value::as_str).unwrap_or_default().chars().take(1500).collect();
    let why = p.get("descrizione").and_then(Value::as_str).unwrap_or_default();
    let kind = p.get("tipo").and_then(Value::as_str).unwrap_or("comando");
    let (title, text, yes, no) = match kind {
        "piano" => (t("Il piano dell'agente sul server"), what.clone(), t("Procedi"), t("Continua a pianificare")),
        "modifica" => (t("Agente sul server"), tf("Modifica sul server:\n{what}\n{why}", &[("what", &what), ("why", &why)]), t("Consenti"), t("Nega")),
        "strumento" => (t("Agente sul server"), tf("Strumento sul server:\n{what}", &[("what", &what)]), t("Consenti"), t("Nega")),
        _ => (t("Agente sul server"), tf("Comando sul server:\n{command}\n{why}", &[("command", &what), ("why", &why)]), t("Consenti"), t("Nega")),
    };
    let yes = yes.to_string();
    matches!(
        crate::moments::ask_card(app, title, &text, "info", vec![yes.clone(), no.into()], std::time::Duration::from_secs(400)).await,
        Some(crate::moments::CardAnswer::Chose(c)) if c == yes
    )
}

/// Claude Code's session file sent along when it is at most this big (the
/// server takes requests up to 22 MB, base64 included).
const MAX_SESSION: u64 = 15 * 1024 * 1024;

/// «Continua sul server» (13/12/2026, Edoardo: a session begun in EasyIsland
/// goes on on easymemory): the conversation `log_id` of the history goes to the
/// agent on the server, with its messages (shown in the panel), its story as
/// text and, for Claude Code, its session file, so the server resumes it with
/// all the context. A copy on the «Server» engine joins the history and goes on
/// there; the original stays. (new history id, conversation id on the server)
pub async fn import(log_id: &str) -> Result<(String, String), String> {
    let (engine, title, lines, session) = crate::chat_log::for_server(log_id).ok_or_else(|| t("Questa conversazione non c'è più.").to_string())?;
    if engine == "server" {
        return Err(t("Questa conversazione è già sul server.").into());
    }
    if lines.is_empty() {
        return Err(t("La conversazione è ancora vuota.").into());
    }
    let srv = easymemory::connected().ok_or_else(|| t("Il motore «Server» usa easymemory: collega prima EasyIsland al gruppo (Impostazioni → Condivisione).").to_string())?;
    let keep = lines.len().saturating_sub(400);
    let messages: Vec<Value> = lines
        .iter()
        .skip(keep)
        .map(|l| json!({ "ruolo": if l.role == "user" { "persona" } else { "agente" }, "testo": l.content }))
        .collect();
    let mut body = json!({ "motore": "claude", "titolo": title, "messaggi": messages, "contesto": crate::chat_log::story(&lines) });
    // Claude Code's own session: tools, files read and all, not only the text.
    if engine == "subscription" && !session.is_empty() {
        let file = crate::desktop::session_file(&session).filter(|f| std::fs::metadata(f).is_ok_and(|m| m.len() <= MAX_SESSION));
        if let Some(bytes) = file.and_then(|f| std::fs::read(f).ok()) {
            body["sessione"] = json!({ "id": session, "dati": crate::custom_page_api::b64(&bytes) });
        }
    }
    let v = easymemory::call(&srv, reqwest::Method::POST, "/agente/conversazioni/importa", Some(&body), 90).await.map_err(|e| match e.status {
        404 => t("Il server di easymemory non ha ancora «Continua sul server»: va aggiornato.").to_string(),
        _ => e.text,
    })?;
    let conv = v.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(|| t("Il server non ha dato la conversazione.").to_string())?.to_string();
    crate::log::line(format!("chat: conversazione continuata sul server ({conv}, sessione {})", if v["sessione"] == true { "ripresa" } else { "come testo" }));
    let copy = crate::chat_log::server_copy(log_id, &format!("claude:{conv}")).ok_or_else(|| t("Questa conversazione non c'è più.").to_string())?;
    Ok((copy, conv))
}

async fn new_conversation(srv: &Server, chat: &Chat, text: &str, foto: &[Value], engine: &str, choices: &Value) -> Result<String, easymemory::ApiError> {
    let mut body = json!({ "motore": engine, "testo": text, "foto": foto, "origine": "easyisland" });
    if let (Some(b), Some(c)) = (body.as_object_mut(), choices.as_object()) {
        b.extend(c.clone());
    }
    let v = easymemory::call(srv, reqwest::Method::POST, "/agente/conversazioni", Some(&body), 60).await?;
    let id = v.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    chat.set_cli_session(Some(format!("{engine}:{id}")));
    Ok(id)
}
