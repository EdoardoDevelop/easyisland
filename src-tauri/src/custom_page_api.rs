// What the page of a personal integration may use beyond its own records
// (Edoardo, 28 Nov 2026: «le integrazioni devono avere accesso e senza
// limitazioni su tutto», as Claude's artifacts that became apps):
//   - `ask`: a question to the chat's engine, the answer back to the page;
//   - `tool`: any tool of EasyIsland's chat (agent.rs), the read-only ones at
//     once, the others after Consenti / Nega in the island, the same card the
//     chat shows (CLAUDE.md: never send, delete or run without a click);
//   - `query`: records searched, filtered, sorted and paged here, of this
//     integration or of any other;
//   - `pick_file` / `save_file`: Windows' own Open and Save dialogs;
//   - versions of the description, kept before every change.

use serde_json::{json, Map, Value};
use tauri::AppHandle;

use crate::i18n::{t, tf};

/// A question from the page: the chat's engine, in a conversation of its own.
pub async fn ask(app: &AppHandle, id: &str, question: &str, context: &Value) -> Result<String, String> {
    let c = crate::custom::get(id).ok_or(t("Integrazione non trovata."))?;
    if question.trim().is_empty() {
        return Err(t("La domanda è vuota.").into());
    }
    let engine = app.try_state::<crate::Shared>().map(|s| s.settings.lock().unwrap().chat_engine.clone()).unwrap_or_default();
    let ctx = if context.is_null() { String::new() } else { format!("\n\n{}\n{}", t("Dati della pagina:"), serde_json::to_string_pretty(context).unwrap_or_default().chars().take(60_000).collect::<String>()) };
    let prompt = tf(
        "Domanda dalla pagina dell'integrazione «{name}» di EasyIsland. Rispondi solo con quello che la pagina deve mostrare, senza preamboli.{ctx}\n\n{q}",
        &[("name", &c.name), ("ctx", &ctx), ("q", &question.trim())],
    );
    let reply = crate::consult::one_turn(app, &engine, prompt).await?;
    Ok(crate::consult::clean_reply(&reply).unwrap_or_default())
}

use tauri::Manager;

/// A tool of the chat from the page: read-only at once, the rest after the
/// user's Consenti in the island (or a rule they allowed for good).
pub async fn tool(app: &AppHandle, id: &str, name: &str, args: &Value) -> Result<String, String> {
    let c = crate::custom::get(id).ok_or(t("Integrazione non trovata."))?;
    let name = name.trim().trim_start_matches("mcp__easyisland__");
    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
        return Err(t("Nome di strumento non valido.").into());
    }
    if !crate::claude_cli::agent_read_only().contains(&name) {
        let payload = json!({
            "hook_event_name": "PermissionRequest",
            "easyisland_chat": true,
            "easyisland_engine": "integrazione",
            "easyisland_from": c.name,
            "tool_name": format!("mcp__easyisland__{name}"),
            "tool_input": args,
        });
        let decision = crate::pipe::request_decision(app, payload).await;
        if !matches!(decision.as_deref(), Some("allow" | "always")) {
            return Err(t("L'utente ha negato questa azione.").into());
        }
    }
    crate::log::line(format!("integrazione {}: strumento {name}", c.id));
    let out = crate::agent::call(app, name, args).await;
    let text = out.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
    if out.get("ok").and_then(Value::as_bool) == Some(true) {
        Ok(text)
    } else {
        Err(text)
    }
}

/// Records searched here: `of` (another integration, "" = this one), `q`
/// (words in any value), `where` ({campo: valore}, equal ignoring case),
/// `sort` (a field, or created/updated), `desc`, `offset`, `limit` (≤ 1000).
pub fn query(id: &str, opts: &Value) -> Result<Value, String> {
    let of = opts.get("of").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(id);
    if crate::custom::get(of).is_none() {
        return Err(tf("Integrazione «{id}» non trovata.", &[("id", &of)]));
    }
    let fold = |s: &str| s.to_lowercase();
    let text_of = |v: &Value| match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let words: Vec<String> = opts.get("q").and_then(Value::as_str).unwrap_or_default().split_whitespace().map(fold).collect();
    let wanted: Map<String, Value> = opts.get("where").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut rows: Vec<crate::custom::Record> = crate::custom::records(of)
        .into_iter()
        .filter(|r| {
            wanted.iter().all(|(k, v)| r.values.get(k).is_some_and(|x| fold(&text_of(x)) == fold(&text_of(v))))
                && (words.is_empty() || {
                    let all = fold(&r.values.values().map(text_of).collect::<Vec<_>>().join(" "));
                    words.iter().all(|w| all.contains(w.as_str()))
                })
        })
        .collect();
    let sort = opts.get("sort").and_then(Value::as_str).unwrap_or("created").to_string();
    let key = |r: &crate::custom::Record| -> (Option<f64>, String) {
        let v = match sort.as_str() {
            "created" => Value::String(r.created.clone()),
            "updated" => Value::String(r.updated.clone()),
            f => r.values.get(f).cloned().unwrap_or(Value::Null),
        };
        (v.as_f64(), fold(&text_of(&v)))
    };
    rows.sort_by(|a, b| {
        let (ka, kb) = (key(a), key(b));
        match (ka.0, kb.0) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
            _ => ka.1.cmp(&kb.1),
        }
    });
    if opts.get("desc").and_then(Value::as_bool) == Some(true) {
        rows.reverse();
    }
    let total = rows.len();
    let offset = opts.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = opts.get("limit").and_then(Value::as_u64).unwrap_or(200).clamp(1, 1000) as usize;
    let items: Vec<Value> = rows.into_iter().skip(offset).take(limit).map(|r| serde_json::to_value(r).unwrap_or(Value::Null)).collect();
    Ok(json!({ "total": total, "items": items }))
}

/// The integrations there are, for a page that reads the others' records.
pub fn integrations() -> Value {
    Value::Array(crate::custom::list().into_iter().map(|c| json!({ "id": c.id, "name": c.name, "fields": c.fields.iter().map(|f| json!({ "id": f.id, "label": f.label, "kind": f.kind })).collect::<Vec<_>>() })).collect())
}

const MAX_FILE: u64 = 25 * 1024 * 1024;

/// «Scegli un file» from the page: Windows' dialog, the file back as base64
/// (≤ 25 MB) with its name, size and type.
pub fn pick_file(accept: &[String]) -> Result<Option<Value>, String> {
    let picked = crate::workdir::pick_file_of(&t("Scegli un file"), &t("File"), accept)?;
    let Some(path) = picked.into_iter().next() else { return Ok(None) };
    let meta = std::fs::metadata(&path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_FILE {
        return Err(t("Il file è troppo grande (massimo 25 MB).").into());
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let ext = std::path::Path::new(&name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    Ok(Some(json!({ "name": name, "path": path, "size": bytes.len(), "type": mime_of(&ext), "base64": b64(&bytes) })))
}

/// «Salva…» from the page: Windows' Save dialog, then the bytes (or the text).
pub fn save_file(name: &str, text: Option<&str>, bytes: Option<Vec<u8>>) -> Result<Option<String>, String> {
    let name: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')).collect();
    let name = if name.trim().is_empty() { "file.txt".to_string() } else { name };
    match (text, bytes) {
        (_, Some(b)) => crate::workdir::save_bytes(&name, &b, &t("Salva il file")),
        (Some(s), None) => crate::workdir::save_bytes(&name, s.as_bytes(), &t("Salva il file")),
        (None, None) => Err(t("Niente da salvare.").into()),
    }
}

fn mime_of(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" | "log" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "html" | "htm" => "text/html",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "application/octet-stream",
    }
}

pub(crate) fn b64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk.first().copied().unwrap_or(0), chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(A[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

// ── Versions of a description ───────────────────────────────────────────────

const KEEP_VERSIONS: usize = 30;

fn versions_dir(id: &str) -> std::path::PathBuf {
    crate::custom::dir().join(".versioni").join(id)
}

/// Before a description changes: the one on disk, dated (the last 30 kept).
pub fn keep_version(id: &str, old: &[u8]) {
    let dir = versions_dir(id);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(dir.join(format!("{}.json", crate::hooks::stamp())), old);
    let mut all: Vec<_> = std::fs::read_dir(&dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    all.sort();
    while all.len() > KEEP_VERSIONS {
        let first = all.remove(0);
        let _ = std::fs::remove_file(first);
    }
}

/// The versions kept, newest first: { stamp, size, page }.
pub fn versions(id: &str) -> Vec<Value> {
    let mut all: Vec<_> = std::fs::read_dir(versions_dir(id)).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    all.sort();
    all.reverse();
    all.into_iter()
        .filter_map(|p| {
            let stamp = p.file_stem()?.to_string_lossy().to_string();
            let text = std::fs::read_to_string(&p).ok()?;
            let v: Value = serde_json::from_str(&text).ok()?;
            Some(json!({ "stamp": stamp, "size": text.len(), "page": v.get("page").and_then(Value::as_str).map_or(0, str::len), "name": v.get("name").cloned().unwrap_or(Value::Null) }))
        })
        .collect()
}

/// «Ripristina»: that version back (the current one kept as a version first).
pub fn restore(app: &AppHandle, id: &str, stamp: &str) -> Result<(), String> {
    if !stamp.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(t("Versione non valida.").into());
    }
    let text = std::fs::read_to_string(versions_dir(id).join(format!("{stamp}.json"))).map_err(|_| t("Versione non trovata."))?;
    let c: crate::custom::Custom = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if c.id != id {
        return Err(t("Versione non valida.").into());
    }
    crate::custom::save(app, c, false).map(|_| ())
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_like_the_standard() {
        assert_eq!(super::b64(b""), "");
        assert_eq!(super::b64(b"f"), "Zg==");
        assert_eq!(super::b64(b"fo"), "Zm8=");
        assert_eq!(super::b64(b"foo"), "Zm9v");
        assert_eq!(super::b64(b"foobar"), "Zm9vYmFy");
    }
}
