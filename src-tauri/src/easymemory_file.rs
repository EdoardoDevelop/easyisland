// Files sent to collaborators through easymemory (Edoardo, 29 Nov 2026: «manca
// l'invio di file ai collaboratori tramite easymemory»; server: easymemory
// `src/file.rs`, contract in its docs/api.md).
//
// Sending: from the Vassoio («Invia a…»), Impostazioni → Condivisione → File
// or the chat (`easymemory_send_file`, Consenti/Nega). The file goes up in the
// server's parts (8 MB) with its SHA-256; a part refused out of order (409)
// resumes from the bytes the server has. To people of the group, the whole
// group ("*") or «i miei PC» (this person's own id: their other PCs).
//
// Receiving: on the event "file" (and when the link comes up, for what came
// while this PC was off) the list is read; a file for this person, not sent
// from this PC and not taken here yet comes down in parts, is checked, and
// lands in the Vassoio already pinned (Edoardo: «i file ricevuti nel vassoio
// devono rimanere e non si devono cancellare dopo un riavvio»), with who sent
// it and the note (`files::set_received`). Up to `AUTO_MAX` on its own; a
// bigger one asks with a card («Scarica» / «Non ora», once) and stays in
// Condivisione → File. Then «preso»: the sender sees who has it.

use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use reqwest::Method;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

use crate::easymemory::{self, Server};
use crate::i18n::{t, tf};

/// Bigger than this, a received file waits for a click.
const AUTO_MAX: u64 = 25 * 1024 * 1024;
/// The server's part when it does not say.
const PART: u64 = 8 * 1024 * 1024;

/// Files coming down now (one at a time each).
static TAKING: Mutex<Option<HashSet<String>>> = Mutex::new(None);
/// Only one look at the list at a time.
static PULLING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A server from before the files (404 on /file): said plainly.
fn said(e: easymemory::ApiError) -> String {
    if e.status == 404 {
        t("Il servizio easymemory del gruppo non ha ancora l'invio dei file: va aggiornato.").into()
    } else {
        e.text
    }
}

fn srv() -> Result<Server, String> {
    easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory: collegalo in Impostazioni → Condivisione.").to_string())
}

/// `easymemory-file` for the Vassoio and Impostazioni: what is moving and how far.
fn progress(app: &AppHandle, key: &str, name: &str, done: u64, total: u64, state: &str, error: &str) {
    let _ = app.emit("easymemory-file", json!({ "key": key, "name": name, "done": done, "total": total, "state": state, "error": error }));
}

/// SHA-256 of a file on disk, read a MB at a time.
fn hash_of(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = crate::local_model::Sha256::new()?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(buf.get(..n).unwrap_or_default());
    }
    Ok(h.hex())
}

fn read_part(path: &Path, from: u64, len: u64) -> Result<Vec<u8>, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    f.seek(SeekFrom::Start(from)).map_err(|e| e.to_string())?;
    let mut b = vec![0u8; len as usize];
    f.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// The bytes the server has, from a 409's answer.
fn here(e: &easymemory::ApiError) -> Option<u64> {
    (e.status == 409).then(|| e.body.get("ricevuti").and_then(Value::as_u64)).flatten()
}

/// Sends a file of this PC. `to`: person ids, "*" (the whole group) or this person's id (their other PCs).
pub async fn send(app: &AppHandle, path: &str, to: &[String], note: &str) -> Result<String, String> {
    let srv = srv()?;
    let p = PathBuf::from(path);
    let meta = std::fs::metadata(&p).map_err(|_| t("File non trovato."))?;
    if meta.is_dir() {
        // A folder goes as a ZIP of it (Esplora file → «Invia a un collaboratore…»),
        // made in local_dir\easymemory\in-uscita and gone once sent.
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "cartella".into());
        let out = crate::settings::local_dir().join("easymemory").join("in-uscita");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let zip = out.join(format!("{name}.zip"));
        let zs = zip.to_string_lossy().to_string();
        progress(app, &format!("su:{zs}"), &format!("{name}.zip"), 0, 1, "prepara", "");
        crate::zip::pack(path, &zs).await?;
        let sent = Box::pin(send(app, &zs, to, note)).await;
        let _ = std::fs::remove_file(&zip);
        return sent;
    }
    if !meta.is_file() {
        return Err(t("Si possono inviare solo file, non cartelle.").into());
    }
    let size = meta.len();
    if size == 0 {
        return Err(t("Il file è vuoto.").into());
    }
    if to.is_empty() {
        return Err(t("Scegli a chi inviarlo.").into());
    }
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let key = format!("su:{path}");
    progress(app, &key, &name, 0, size, "prepara", "");
    let hp = p.clone();
    let hash = tauri::async_runtime::spawn_blocking(move || hash_of(&hp)).await.map_err(|e| e.to_string())??;
    let created = easymemory::call(&srv, Method::POST, "/file", Some(&json!({ "nome": name, "dimensione": size, "impronta": hash, "a": to, "nota": note })), 30)
        .await
        .map_err(said)?;
    let id = created.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let part = created.get("parte").and_then(Value::as_u64).filter(|n| *n > 0).unwrap_or(PART);
    let mut sent = 0u64;
    let mut tries = 0;
    let fail = |e: String| {
        progress(app, &key, &name, 0, size, "errore", &e);
        e
    };
    while sent < size {
        let len = part.min(size - sent);
        let rp = p.clone();
        let from = sent;
        let bytes = tauri::async_runtime::spawn_blocking(move || read_part(&rp, from, len)).await.map_err(|e| e.to_string())?.map_err(&fail)?;
        match easymemory::call_raw(&srv, Method::PUT, &format!("/file/{id}/parti/{}", sent / part), bytes, 180).await {
            Ok(v) => {
                sent = v.get("ricevuti").and_then(Value::as_u64).unwrap_or(sent + len);
                tries = 0;
                progress(app, &key, &name, sent, size, "invio", "");
            }
            Err(e) => {
                tries += 1;
                if let Some(n) = here(&e) {
                    sent = n;
                } else if tries > 4 || matches!(e.status, 400 | 401 | 403 | 404 | 413) {
                    return Err(fail(e.text));
                } else {
                    tokio::time::sleep(Duration::from_secs(2 * tries)).await;
                }
                if tries > 6 {
                    return Err(fail(e.text));
                }
            }
        }
    }
    match easymemory::call(&srv, Method::POST, &format!("/file/{id}/fine"), None, 180).await {
        Ok(_) => {}
        Err(e) => return Err(fail(e.text)),
    }
    progress(app, &key, &name, size, size, "fatto", "");
    crate::log::line(format!("easymemory: inviato un file ({size} byte)"));
    Ok(id)
}

/// The list as the server gives it (Impostazioni → Condivisione → File).
pub async fn list() -> Result<Value, String> {
    let srv = srv()?;
    easymemory::call(&srv, Method::GET, "/file", None, 30).await.map_err(said)
}

pub async fn remove(id: &str) -> Result<(), String> {
    let srv = srv()?;
    easymemory::call(&srv, Method::DELETE, &format!("/file/{}", easymemory::query(id)), None, 30).await.map_err(|e| e.text)?;
    Ok(())
}

/// For this person and still to take on this PC.
fn for_me(f: &Value, me: &str) -> bool {
    if f.get("mio").and_then(Value::as_bool) == Some(true) || f.get("preso_qui").and_then(Value::as_bool) == Some(true) {
        return false;
    }
    let from_me = f.pointer("/da/id").and_then(Value::as_str) == Some(me);
    f.get("a").and_then(Value::as_array).is_some_and(|a| {
        a.iter().any(|x| match x.get("id").and_then(Value::as_str) {
            // The whole group: not to the sender's own other PCs.
            Some("*") => !from_me,
            Some(id) => id == me,
            None => false,
        })
    })
}

fn seen_file(url: &str) -> PathBuf {
    let tag: String = crate::msgraph::sha256(url.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect();
    crate::settings::local_dir().join("easymemory").join(format!("file-chiesti-{tag}.json"))
}

/// Big files already offered with a card: asked once.
fn asked(url: &str) -> HashSet<String> {
    std::fs::read_to_string(seen_file(url)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn mark_asked(url: &str, id: &str) {
    let mut s = asked(url);
    s.insert(id.to_string());
    if let Some(dir) = seen_file(url).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(seen_file(url), serde_json::to_string(&s).unwrap_or_default());
}

/// Reads the list and takes what is for this PC (event "file", link up).
pub async fn pull(app: AppHandle) {
    let _one = PULLING.lock().await;
    let Ok(srv) = srv() else { return };
    let me = easymemory::person_id();
    if me.is_empty() {
        return;
    }
    let Ok(v) = easymemory::call(&srv, Method::GET, "/file", None, 30).await else { return };
    let _ = app.emit("easymemory-file", json!({ "state": "elenco" }));
    let files: Vec<Value> = v.get("file").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().filter(|f| for_me(f, &me)).collect();
    let offered = asked(&srv.url);
    for f in files {
        let id = f.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        let size = f.get("dimensione").and_then(Value::as_u64).unwrap_or(0);
        if size <= AUTO_MAX {
            if let Err(e) = take(&app, &f).await {
                crate::log::line(format!("easymemory: file non ricevuto: {e}"));
            }
        } else if !offered.contains(&id) {
            mark_asked(&srv.url, &id);
            let app = app.clone();
            tauri::async_runtime::spawn(async move { offer(&app, f).await });
        }
    }
}

fn who(f: &Value) -> String {
    f.pointer("/da/nome").and_then(Value::as_str).unwrap_or("?").to_string()
}

/// A big file: a card, «Scarica» takes it now.
async fn offer(app: &AppHandle, f: Value) {
    let name = f.get("nome").and_then(Value::as_str).unwrap_or_default();
    let size = f.get("dimensione").and_then(Value::as_u64).unwrap_or(0);
    let note = f.get("nota").and_then(Value::as_str).unwrap_or_default();
    let mut text = tf("«{name}», {mb} MB. Lo trovi anche in Impostazioni → Condivisione → File.", &[("name", &name), ("mb", &format!("{:.0}", size as f64 / 1_048_576.0))]);
    if !note.is_empty() {
        text = format!("«{note}»\n{text}");
    }
    let title = tf("{who} ti ha mandato un file", &[("who", &who(&f))]);
    let answer = crate::moments::ask_card(app, &title, &text, "info", vec![t("Scarica").into(), t("Non ora").into()], Duration::from_secs(600)).await;
    if matches!(answer, Some(crate::moments::CardAnswer::Chose(c)) if c == t("Scarica")) {
        if let Err(e) = take(app, &f).await {
            crate::automations::notice(app, &t("File non ricevuto"), &e, "error");
        }
    }
}

/// Takes one file by id (Impostazioni «Scarica»).
pub async fn take_id(app: &AppHandle, id: &str) -> Result<String, String> {
    let srv = srv()?;
    let f = easymemory::call(&srv, Method::GET, &format!("/file/{}", easymemory::query(id)), None, 30).await.map_err(|e| e.text)?;
    take(app, &f).await
}

/// Down in parts, checked, into the Vassoio pinned; the sender is told. The name in the Vassoio.
async fn take(app: &AppHandle, f: &Value) -> Result<String, String> {
    let srv = srv()?;
    let id = f.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let name = f.get("nome").and_then(Value::as_str).unwrap_or("file").to_string();
    let size = f.get("dimensione").and_then(Value::as_u64).unwrap_or(0);
    let hash = f.get("impronta").and_then(Value::as_str).unwrap_or_default().to_string();
    let part = f.get("parte").and_then(Value::as_u64).filter(|n| *n > 0).unwrap_or(PART);
    {
        let mut busy = TAKING.lock().unwrap();
        if !busy.get_or_insert_with(HashSet::new).insert(id.clone()) {
            return Err(t("Sta già arrivando.").into());
        }
    }
    let out = take_inner(app, &srv, &id, &name, size, &hash, part, f).await;
    if let Some(b) = TAKING.lock().unwrap().as_mut() {
        b.remove(&id);
    }
    out
}

#[allow(clippy::too_many_arguments)]
async fn take_inner(app: &AppHandle, srv: &Server, id: &str, name: &str, size: u64, hash: &str, part: u64, f: &Value) -> Result<String, String> {
    let key = format!("giu:{id}");
    let dir = crate::files::inbox_dir();
    let tmp_dir = crate::settings::local_dir().join("easymemory").join("in-arrivo");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let tmp = tmp_dir.join(format!("{}.part", id.replace(|c: char| !c.is_ascii_alphanumeric() && c != '_', "")));
    let fail = |e: String| {
        progress(app, &key, name, 0, size, "errore", &e);
        e
    };
    let mut out = std::fs::File::create(&tmp).map_err(|e| fail(e.to_string()))?;
    let mut h = crate::local_model::Sha256::new()?;
    let mut got = 0u64;
    let mut n = 0u64;
    let mut tries = 0;
    while got < size {
        match easymemory::call_bytes(srv, &format!("/file/{id}/parti/{n}"), part as usize + 16).await {
            Ok(b) => {
                if b.is_empty() {
                    return Err(fail(t("easymemory: risposta inattesa.").into()));
                }
                out.write_all(&b).map_err(|e| fail(e.to_string()))?;
                h.update(&b);
                got += b.len() as u64;
                n += 1;
                tries = 0;
                progress(app, &key, name, got, size, "ricezione", "");
            }
            Err(e) => {
                tries += 1;
                if tries > 4 || matches!(e.status, 401 | 403 | 404) {
                    drop(out);
                    let _ = std::fs::remove_file(&tmp);
                    return Err(fail(e.text));
                }
                tokio::time::sleep(Duration::from_secs(2 * tries)).await;
            }
        }
    }
    drop(out);
    if h.hex() != hash {
        let _ = std::fs::remove_file(&tmp);
        return Err(fail(t("Il file è arrivato rovinato: riprova.").into()));
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = crate::files::unique_dest(&dir, name);
    if std::fs::rename(&tmp, &dest).is_err() {
        std::fs::copy(&tmp, &dest).map_err(|e| fail(e.to_string()))?;
        let _ = std::fs::remove_file(&tmp);
    }
    if let Ok(file) = std::fs::File::options().write(true).open(&dest) {
        let _ = file.set_modified(std::time::SystemTime::now());
    }
    let in_tray = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| name.to_string());
    let from = who(f);
    let note = f.get("nota").and_then(Value::as_str).unwrap_or_default();
    // Pinned: a received file stays until the user takes it away.
    let _ = crate::files::set_kept(&in_tray, true);
    let _ = crate::files::set_received(&in_tray, &from, note);
    let _ = easymemory::call(srv, Method::POST, &format!("/file/{id}/preso"), None, 30).await;
    progress(app, &key, name, size, size, "ricevuto", "");
    let _ = app.emit("inbox-changed", ());
    let mut text = tf("«{name}» è nel Vassoio.", &[("name", &in_tray)]);
    if !note.is_empty() {
        text = format!("«{note}»\n{text}");
    }
    crate::automations::notice(app, &tf("{who} ti ha mandato un file", &[("who", &from)]), &text, "ok");
    crate::log::line(format!("easymemory: ricevuto un file ({size} byte)"));
    Ok(in_tray)
}

/// The people the chat may name (`easymemory_send_file`): names → ids.
fn ids_for(names: &[String]) -> Result<Vec<String>, String> {
    let st = easymemory::status_people();
    let me = easymemory::person_id();
    let mut out = Vec::new();
    for raw in names {
        let n = raw.trim().to_lowercase();
        let id = match n.as_str() {
            "*" | "gruppo" | "tutti" | "tutto il gruppo" | "group" | "everyone" => "*".to_string(),
            "me" | "io" | "i miei pc" | "miei pc" | "my pcs" => me.clone(),
            _ => st
                .iter()
                .find(|(id, name)| name.to_lowercase() == n || id.to_lowercase() == n)
                .or_else(|| st.iter().find(|(_, name)| name.to_lowercase().starts_with(&n)))
                .map(|(id, _)| id.clone())
                .ok_or_else(|| tf("«{name}» non è nel gruppo. Ci sono: {list}.", &[("name", raw), ("list", &st.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", "))]))?,
        };
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// `easymemory_send_file` (after Consenti): a path or a Vassoio name, to people by name.
pub async fn tool_send(app: &AppHandle, args: &Value) -> Result<String, String> {
    let s = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let raw = s("path");
    if raw.is_empty() {
        return Err(t("path: il file da inviare (percorso o nome nel Vassoio).").into());
    }
    let path = if Path::new(&raw).is_absolute() { PathBuf::from(&raw) } else { crate::files::inbox_path(&raw)? };
    let to: Vec<String> = match args.get("to") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(x)) => x.split([',', ';']).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    if to.is_empty() {
        return Err(t("to: a chi (nomi del gruppo, «i miei PC» o «gruppo»).").into());
    }
    let ids = ids_for(&to)?;
    send(app, &path.to_string_lossy(), &ids, &s("note")).await?;
    Ok(tf("Inviato «{name}» a {to}: lo ricevono nel Vassoio.", &[("name", &path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), ("to", &to.join(", "))]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_takes_what() {
        let f = |a: Value, da: &str, mio: bool, preso: bool| json!({ "a": a, "da": { "id": da }, "mio": mio, "preso_qui": preso });
        assert!(for_me(&f(json!([{ "id": "p_me" }]), "p_mario", false, false), "p_me"));
        assert!(!for_me(&f(json!([{ "id": "p_luca" }]), "p_mario", false, false), "p_me"));
        assert!(for_me(&f(json!([{ "id": "*" }]), "p_mario", false, false), "p_me"));
        assert!(!for_me(&f(json!([{ "id": "*" }]), "p_me", false, false), "p_me"), "the group: not to my own other PCs");
        assert!(for_me(&f(json!([{ "id": "p_me" }]), "p_me", false, false), "p_me"), "«i miei PC»");
        assert!(!for_me(&f(json!([{ "id": "p_me" }]), "p_me", true, false), "p_me"), "sent from this PC");
        assert!(!for_me(&f(json!([{ "id": "p_me" }]), "p_mario", false, true), "p_me"), "already here");
    }
}
