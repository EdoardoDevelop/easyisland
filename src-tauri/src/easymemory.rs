// The link to easymemory, the group's own memory service on the VPS (Edoardo,
// 27 Nov 2026). Contract: `easymemory/docs/api.md` in its own repository.
//
//   * The address is a setting (`easymemory_url`); this EasyIsland's token
//     lives in Gestione credenziali («easymemory-token»), one per PC.
//   * «Crea il gruppo» (installation code printed by the service), «Entra»
//     (invitation code), invitations, «Scollega» of a PC or a whole person:
//     everyone in the group is an administrator.
//   * Listening: a long poll on `/eventi`, with growing waits without network
//     (log::Retry). A 401 stops it until the address or the token change.
//     The areas (personal memory, shared memory, catalogue) are read again
//     from their `rev` when an event names them; `azzera` reads all again.
//
// Nothing here writes to the memory folder: the personal sync and the shared
// memory are their own modules and hang on `changed` below.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use crate::i18n::{t, tf};
use crate::log;

const TOKEN_KEY: &str = "easymemory-token";
/// Seconds the server may hold `/eventi` open.
const WAIT_SECS: u64 = 50;

#[derive(Clone)]
pub(crate) struct Server {
    pub(crate) url: String,
    pub(crate) token: String,
}

/// A refused request: the HTTP status, the server's sentence for the user,
/// and the whole answer (a 409 carries `attuale`, a 422 `righe`, and the
/// fixed word in `codice`).
#[derive(Debug)]
pub(crate) struct ApiError {
    pub(crate) status: u16,
    pub(crate) text: String,
    pub(crate) body: Value,
}

impl ApiError {
    fn net(text: String) -> Self {
        ApiError { status: 0, text, body: Value::Null }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Named {
    #[serde(default)]
    pub id: String,
    #[serde(default, alias = "nome")]
    pub name: String,
    /// A person who left the group (`uscita`).
    #[serde(default, alias = "uscita", skip_serializing_if = "Option::is_none")]
    pub left: Option<Value>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Link {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub pc: String,
}

/// What the settings page shows.
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub url: String,
    pub token: bool,
    pub connected: bool,
    pub error: Option<String>,
    pub group: String,
    pub person: Named,
    pub link: Link,
    pub people: Vec<Named>,
    pub my_links: Vec<Value>,
    /// This PC's name as it is proposed for a new link.
    pub pc_default: String,
}

static STATUS: Mutex<Info> = Mutex::new(Info {
    url: String::new(),
    token: false,
    connected: false,
    error: None,
    group: String::new(),
    person: Named { id: String::new(), name: String::new(), left: None },
    link: Link { id: String::new(), pc: String::new() },
    people: Vec::new(),
    my_links: Vec::new(),
    pc_default: String::new(),
});
/// Bumped by every change of address or token: the loop starts over.
static GEN: AtomicU64 = AtomicU64::new(0);
/// The token was refused (401): no more tries until it changes.
static REFUSED: AtomicBool = AtomicBool::new(false);
static APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();

// ── Address and token ─────────────────────────────────────────────────────────

/// The address as typed («https://host:8443/easymemory», with or without
/// `/api/v1`) → the API's base. Plain http only to this PC (tests).
pub(crate) fn api_base(typed: &str) -> Option<String> {
    let url = typed.trim().trim_end_matches('/');
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split(['/', ':']).next().unwrap_or_default();
    if host.is_empty() || rest.contains(char::is_whitespace) {
        return None;
    }
    if url.starts_with("http://") && !matches!(host, "127.0.0.1" | "localhost") {
        return None;
    }
    if url.ends_with("/api/v1") {
        return Some(url.to_string());
    }
    let has_path = rest.contains('/');
    Some(if has_path { format!("{url}/api/v1") } else { format!("{url}/easymemory/api/v1") })
}

fn typed_url(app: &AppHandle) -> String {
    app.try_state::<crate::Shared>().map(|s| s.settings.lock().unwrap().easymemory_url.clone()).unwrap_or_default()
}

fn server_for(app: &AppHandle) -> Option<Server> {
    let url = api_base(&typed_url(app))?;
    let token = crate::secrets::get(TOKEN_KEY)?.trim().to_string();
    (!token.is_empty()).then_some(Server { url, token })
}

/// The server while this PC is linked and the token works (the sync modules).
pub(crate) fn connected() -> Option<Server> {
    let app = APP.get()?;
    STATUS.lock().unwrap().connected.then(|| server_for(app)).flatten()
}

/// The server of this PC's link, also while it cannot be reached.
pub(crate) fn link_server() -> Option<Server> {
    server_for(APP.get()?)
}

/// This person's name in the group, "" when not linked.
pub(crate) fn person_name() -> String {
    STATUS.lock().unwrap().person.name.clone()
}

/// The people of the group (still in it): (id, name).
pub(crate) fn status_people() -> Vec<(String, String)> {
    STATUS.lock().unwrap().people.iter().filter(|p| p.left.is_none()).map(|p| (p.id.clone(), p.name.clone())).collect()
}

pub(crate) fn app() -> Option<&'static AppHandle> {
    APP.get()
}

/// This PC's link id, "" when not linked.
pub(crate) fn link_id() -> String {
    STATUS.lock().unwrap().link.id.clone()
}

/// This person's id in the group, "" when not linked.
pub(crate) fn person_id() -> String {
    STATUS.lock().unwrap().person.id.clone()
}

fn pc_default() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_default()
}

fn version() -> String {
    APP.get().map(|a| a.package_info().version.to_string()).unwrap_or_default()
}

// ── Requests ──────────────────────────────────────────────────────────────────

fn client(secs: u64) -> Result<reqwest::Client, ApiError> {
    reqwest::Client::builder().timeout(Duration::from_secs(secs)).build().map_err(|e| ApiError::net(e.to_string()))
}

fn net_error(e: &reqwest::Error) -> ApiError {
    ApiError::net(if e.is_timeout() {
        t("easymemory non ha risposto in tempo.").into()
    } else if e.is_connect() {
        t("easymemory non raggiungibile: controlla l'indirizzo e la rete.").into()
    } else {
        tf("easymemory: {err}", &[("err", &e.to_string())])
    })
}

async fn answer(resp: reqwest::Response) -> Result<Value, ApiError> {
    let status = resp.status().as_u16();
    let retry_after = resp.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<u64>().ok());
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        return Ok(body);
    }
    let said = body.get("errore").and_then(Value::as_str).unwrap_or_default().to_string();
    let text = match status {
        401 => t("Questo PC non è più collegato a easymemory: entra di nuovo con un invito.").to_string(),
        429 => tf("easymemory: troppe richieste, riprovo tra {s} secondi.", &[("s", &retry_after.unwrap_or(60))]),
        _ if !said.is_empty() => said,
        _ => tf("easymemory ha risposto {status}.", &[("status", &status)]),
    };
    let mut body = body;
    if let (Some(s), Some(o)) = (retry_after, body.as_object_mut()) {
        o.insert("retry_after".into(), json!(s));
    }
    Err(ApiError { status, text, body })
}

/// One call: method, path below the API's base, an optional JSON body.
pub(crate) async fn call(srv: &Server, method: reqwest::Method, path: &str, body: Option<&Value>, secs: u64) -> Result<Value, ApiError> {
    let mut req = client(secs)?
        .request(method, format!("{}{path}", srv.url))
        .bearer_auth(&srv.token)
        .header("X-EasyIsland-Versione", version());
    if let Some(b) = body {
        req = req.json(b);
    }
    let resp = req.send().await.map_err(|e| net_error(&e))?;
    let out = answer(resp).await;
    if matches!(&out, Err(e) if e.status == 401) {
        refused();
    }
    out
}

/// A file of the catalogue, as bytes.
pub(crate) async fn call_bytes(srv: &Server, path: &str, max: usize) -> Result<Vec<u8>, ApiError> {
    let resp = client(120)?
        .get(format!("{}{path}", srv.url))
        .bearer_auth(&srv.token)
        .header("X-EasyIsland-Versione", version())
        .send()
        .await
        .map_err(|e| net_error(&e))?;
    if !resp.status().is_success() {
        return Err(answer(resp).await.err().unwrap_or_else(|| ApiError::net(t("easymemory: risposta inattesa.").into())));
    }
    let bytes = resp.bytes().await.map_err(|e| net_error(&e))?;
    if bytes.len() > max {
        return Err(ApiError::net(t("easymemory: file troppo grande.").into()));
    }
    Ok(bytes.to_vec())
}

/// Raw bytes up (a part of a file sent to collaborators, easymemory_file.rs).
pub(crate) async fn call_raw(srv: &Server, method: reqwest::Method, path: &str, bytes: Vec<u8>, secs: u64) -> Result<Value, ApiError> {
    let resp = client(secs)?
        .request(method, format!("{}{path}", srv.url))
        .bearer_auth(&srv.token)
        .header("X-EasyIsland-Versione", version())
        .header("Content-Type", "application/octet-stream")
        .body(bytes)
        .send()
        .await
        .map_err(|e| net_error(&e))?;
    let out = answer(resp).await;
    if matches!(&out, Err(e) if e.status == 401) {
        refused();
    }
    out
}

const CRLF: &str = "\r\n";

/// A `multipart/form-data` body made here (reqwest without its multipart
/// feature): JSON parts and file parts.
pub(crate) async fn call_multipart(srv: &Server, method: reqwest::Method, path: &str, parts: &[(String, Option<String>, Vec<u8>)]) -> Result<Value, ApiError> {
    let boundary = format!("easyisland-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let mut body: Vec<u8> = Vec::new();
    for (name, file, bytes) in parts {
        body.extend_from_slice(format!("--{boundary}{CRLF}").as_bytes());
        match file {
            Some(f) => body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{f}\"{CRLF}Content-Type: application/octet-stream{CRLF}{CRLF}").as_bytes(),
            ),
            None => body.extend_from_slice(format!("Content-Disposition: form-data; name=\"{name}\"{CRLF}Content-Type: application/json{CRLF}{CRLF}").as_bytes()),
        }
        body.extend_from_slice(bytes);
        body.extend_from_slice(CRLF.as_bytes());
    }
    body.extend_from_slice(format!("--{boundary}--{CRLF}").as_bytes());
    let resp = client(300)?
        .request(method, format!("{}{path}", srv.url))
        .bearer_auth(&srv.token)
        .header("X-EasyIsland-Versione", version())
        .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
        .body(body)
        .send()
        .await
        .map_err(|e| net_error(&e))?;
    answer(resp).await
}

/// A call without a token (`/entra`, `/gruppo`).
async fn call_open(url: &str, path: &str, body: &Value) -> Result<Value, ApiError> {
    let resp = client(20)?
        .post(format!("{url}{path}"))
        .header("X-EasyIsland-Versione", version())
        .json(body)
        .send()
        .await
        .map_err(|e| net_error(&e))?;
    answer(resp).await
}

/// Text for a query string.
pub(crate) fn query(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// ── State ─────────────────────────────────────────────────────────────────────

/// Where the listening was left, per server: the last event and each area's rev.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Cursors {
    #[serde(default)]
    pub(crate) events: i64,
    #[serde(default)]
    pub(crate) personale: i64,
    #[serde(default)]
    pub(crate) condivisa: i64,
    #[serde(default)]
    pub(crate) catalogo: i64,
}

fn cursor_file() -> std::path::PathBuf {
    crate::settings::local_dir().join("easymemory").join("cursori.json")
}

pub(crate) fn load_cursors(url: &str) -> Cursors {
    std::fs::read_to_string(cursor_file())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get(url).cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

pub(crate) fn save_cursors(url: &str, change: impl FnOnce(&mut Cursors)) {
    let mut all: Value = std::fs::read_to_string(cursor_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
    if !all.is_object() {
        all = json!({});
    }
    let mut c: Cursors = all.get(url).cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    change(&mut c);
    all[url] = json!(c);
    let file = cursor_file();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if crate::kept::save(&file, all.to_string().as_bytes()).is_err() {
        log::line("easymemory: cursori non salvati");
    }
}

fn set_status(change: impl FnOnce(&mut Info)) {
    let info = {
        let mut st = STATUS.lock().unwrap();
        change(&mut st);
        st.clone()
    };
    if let Some(app) = APP.get() {
        let _ = app.emit("easymemory", info);
    }
}

fn refused() {
    REFUSED.store(true, Ordering::SeqCst);
    set_status(|s| {
        s.connected = false;
        s.error = Some(t("Questo PC non è più collegato a easymemory: entra di nuovo con un invito.").into());
    });
}

/// Address or token changed: the loop reads them again at once.
pub fn restart() {
    REFUSED.store(false, Ordering::SeqCst);
    GEN.fetch_add(1, Ordering::SeqCst);
}

pub fn info(app: &AppHandle) -> Info {
    let mut i = STATUS.lock().unwrap().clone();
    i.url = typed_url(app);
    i.token = crate::secrets::present(TOKEN_KEY);
    i.pc_default = pc_default();
    i
}

/// `/io`: who this link is and who is in the group.
pub(crate) async fn hello(srv: &Server) -> Result<(), ApiError> {
    let me = call(srv, reqwest::Method::GET, "/io", None, 20).await?;
    let person: Named = me.get("persona").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let link: Link = me.get("collegamento").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let people: Vec<Named> = me.get("persone").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let mine: Vec<Value> = me.get("collegamenti_miei").and_then(Value::as_array).cloned().unwrap_or_default();
    let group = me.get("gruppo").map(|g| g.get("nome").and_then(Value::as_str).or(g.as_str()).unwrap_or_default().to_string()).unwrap_or_default();
    set_status(|s| {
        s.connected = true;
        s.error = None;
        s.group = group;
        s.person = person;
        s.link = link;
        s.people = people;
        s.my_links = mine;
    });
    Ok(())
}

// ── Group, invitations, links ─────────────────────────────────────────────────

/// After `POST /gruppo` or `/entra`: the token into Gestione credenziali, the
/// address into the settings, and the listening starts.
fn linked(app: &AppHandle, typed: &str, v: &Value) -> Result<(), String> {
    let token = v.get("gettone").and_then(Value::as_str).filter(|t| !t.is_empty()).ok_or_else(|| t("easymemory non ha dato il gettone."))?;
    crate::secrets::set(TOKEN_KEY, token)?;
    let typed = typed.trim().to_string();
    crate::agent::update_settings(app, |s| s.easymemory_url = typed)?;
    // A new link starts from the beginning of every area.
    if let Some(url) = api_base(&typed_url(app)) {
        save_cursors(&url, |c| *c = Cursors::default());
    }
    restart();
    log::line("easymemory: collegato");
    Ok(())
}

fn check_url(typed: &str) -> Result<String, String> {
    api_base(typed).ok_or_else(|| t("Indirizzo non valido: serve https://… (http solo per 127.0.0.1).").into())
}

pub async fn create_group(app: &AppHandle, typed: &str, code: &str, group: &str, person: &str, pc: &str) -> Result<(), String> {
    let url = check_url(typed)?;
    let pc = if pc.trim().is_empty() { pc_default() } else { pc.trim().to_string() };
    let body = json!({ "codice_installazione": code.trim(), "gruppo": group.trim(), "persona": person.trim(), "pc": pc, "versione_app": version() });
    let v = call_open(&url, "/gruppo", &body).await.map_err(|e| e.text)?;
    linked(app, typed, &v)
}

pub async fn join(app: &AppHandle, typed: &str, code: &str, name: &str, pc: &str) -> Result<(), String> {
    let url = check_url(typed)?;
    let pc = if pc.trim().is_empty() { pc_default() } else { pc.trim().to_string() };
    let mut body = json!({ "codice": code.trim(), "pc": pc, "versione_app": version() });
    if !name.trim().is_empty() {
        body["nome"] = json!(name.trim());
    }
    let v = call_open(&url, "/entra", &body).await.map_err(|e| e.text)?;
    linked(app, typed, &v)
}

fn need(app: &AppHandle) -> Result<Server, String> {
    server_for(app).ok_or_else(|| t("Questo PC non è collegato a easymemory.").into())
}

/// A new invitation: `persona` (a colleague) or `pc` (another PC of mine).
pub async fn invite(app: &AppHandle, kind: &str, name: &str) -> Result<Value, String> {
    let srv = need(app)?;
    let kind = if kind == "pc" { "pc" } else { "persona" };
    let mut body = json!({ "tipo": kind });
    if !name.trim().is_empty() {
        body["nome"] = json!(name.trim());
    }
    call(&srv, reqwest::Method::POST, "/inviti", Some(&body), 20).await.map_err(|e| e.text)
}

pub async fn invites(app: &AppHandle) -> Result<Value, String> {
    let srv = need(app)?;
    call(&srv, reqwest::Method::GET, "/inviti", None, 20).await.map_err(|e| e.text)
}

pub async fn invite_cancel(app: &AppHandle, id: &str) -> Result<(), String> {
    let srv = need(app)?;
    call(&srv, reqwest::Method::DELETE, &format!("/inviti/{}", query(id)), None, 20).await.map(|_| ()).map_err(|e| e.text)
}

/// Unlinks a PC (anyone's: all are administrators). This PC's own: the token
/// goes too, even when the server cannot be reached.
pub async fn unlink(app: &AppHandle, id: &str) -> Result<(), String> {
    let own = id.is_empty() || id == STATUS.lock().unwrap().link.id;
    let id = if id.is_empty() { STATUS.lock().unwrap().link.id.clone() } else { id.to_string() };
    let sent = match server_for(app) {
        Some(srv) if !id.is_empty() => call(&srv, reqwest::Method::DELETE, &format!("/collegamenti/{}", query(&id)), None, 20).await.map(|_| ()),
        _ => Ok(()),
    };
    if own {
        forget_link();
        return Ok(());
    }
    sent.map_err(|e| e.text)?;
    refresh(app).await;
    Ok(())
}

/// A person leaves the group: all their links close; their entries stay.
pub async fn remove_person(app: &AppHandle, id: &str) -> Result<(), String> {
    let srv = need(app)?;
    call(&srv, reqwest::Method::DELETE, &format!("/persone/{}", query(id)), None, 20).await.map_err(|e| e.text)?;
    refresh(app).await;
    Ok(())
}

/// The management page, already signed in (a one-off address, 60 s).
pub async fn panel(app: &AppHandle) -> Result<(), String> {
    let srv = need(app)?;
    let v = call(&srv, reqwest::Method::POST, "/pannello/accesso", None, 20).await.map_err(|e| e.text)?;
    let url = v.get("url").and_then(Value::as_str).unwrap_or_default();
    if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") && !url.starts_with("http://localhost") {
        return Err(t("easymemory non ha dato l'indirizzo del pannello.").into());
    }
    crate::open_url_now(url);
    Ok(())
}

/// The panel straight on conversation `conv` of the Agente (signed in, as `panel`).
pub async fn panel_at(app: &AppHandle, conv: &str) -> Result<(), String> {
    let srv = need(app)?;
    let v = call(&srv, reqwest::Method::POST, "/pannello/accesso", None, 20).await.map_err(|e| e.text)?;
    let url = v.get("url").and_then(Value::as_str).unwrap_or_default();
    if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") && !url.starts_with("http://localhost") {
        return Err(t("easymemory non ha dato l'indirizzo del pannello.").into());
    }
    crate::open_url_now(&format!("{url}&a={}", query(conv)));
    Ok(())
}

fn forget_link() {
    let _ = crate::secrets::clear(TOKEN_KEY);
    restart();
    set_status(|s| {
        let pc_default = std::mem::take(&mut s.pc_default);
        *s = Info { pc_default, ..Info::default() };
    });
    log::line("easymemory: questo PC è scollegato");
}

async fn refresh(app: &AppHandle) {
    if let Some(srv) = server_for(app) {
        let _ = hello(&srv).await;
    }
}

// ── Listening ─────────────────────────────────────────────────────────────────

/// A notice on the island (a merge that kept two versions, …).
pub(crate) fn tell(text: &str) {
    if let Some(app) = APP.get() {
        crate::automations::notice(app, &t("Memoria"), text, "warn");
    }
}

/// An area changed on the server (or everything, `None`, after `azzera`).
fn changed(srv: &Server, area: Option<&str>) {
    if area.is_none() {
        // Read every area again from the beginning.
        crate::easymemory_personale::reset(srv);
        crate::easymemory_condivisa::reset(srv);
        crate::easymemory_schede::reset(srv);
        // What was published while this PC was off.
        tauri::async_runtime::spawn(crate::easymemory_catalogo::announce());
        // Files sent to this PC while it was off.
        if let Some(app) = APP.get() {
            tauri::async_runtime::spawn(crate::easymemory_file::pull(app.clone()));
        }
    }
    match area {
        None | Some("personale" | "condivisa") => crate::easymemory_personale::nudge(),
        Some("nota") => {
            if let Some(app) = APP.get() {
                let _ = app.emit("easymemory-note", ());
            }
        }
        Some("catalogo") => {
            if let Some(app) = APP.get() {
                let _ = app.emit("easymemory-catalogo", ());
            }
            tauri::async_runtime::spawn(crate::easymemory_catalogo::announce());
        }
        _ => {}
    }
}

pub fn spawn(app: AppHandle) {
    let _ = APP.set(app.clone());
    crate::easymemory_personale::spawn();
    tauri::async_runtime::spawn(async move {
        let mut retry = log::Retry::default();
        let mut ready_gen = u64::MAX;
        let mut ready_key = String::new();
        loop {
            let gen = GEN.load(Ordering::SeqCst);
            let srv = if REFUSED.load(Ordering::SeqCst) { None } else { server_for(&app) };
            let Some(srv) = srv else {
                if STATUS.lock().unwrap().connected {
                    set_status(|s| s.connected = false);
                }
                ready_gen = u64::MAX;
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            };
            let key = format!("{} {}", srv.url, srv.token);
            if ready_gen != gen || ready_key != key {
                match hello(&srv).await {
                    Ok(()) => {
                        retry.ok("easymemory");
                        ready_gen = gen;
                        ready_key = key;
                        changed(&srv, None);
                    }
                    Err(e) => {
                        let wait = retry.failed("easymemory", &e.text);
                        set_status(|s| {
                            s.connected = false;
                            s.error = Some(e.text.clone());
                        });
                        tokio::time::sleep(wait).await;
                        continue;
                    }
                }
            }
            let from = load_cursors(&srv.url).events;
            let path = format!("/eventi?dopo={from}&attesa={WAIT_SECS}");
            let poll = tokio::spawn({
                let srv = srv.clone();
                async move { call(&srv, reqwest::Method::GET, &path, None, WAIT_SECS + 20).await }
            });
            // Address or token changed while waiting: drop this read, start over.
            while !poll.is_finished() && GEN.load(Ordering::SeqCst) == gen {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            if !poll.is_finished() {
                poll.abort();
                continue;
            }
            let Ok(got) = poll.await else { continue };
            match got {
                Ok(v) => {
                    retry.ok("easymemory");
                    let n = v.get("n").and_then(Value::as_i64).unwrap_or(from);
                    if v.get("azzera").and_then(Value::as_bool) == Some(true) {
                        save_cursors(&srv.url, |c| *c = Cursors { events: n, ..Cursors::default() });
                        changed(&srv, None);
                        continue;
                    }
                    for ev in v.get("eventi").and_then(Value::as_array).cloned().unwrap_or_default() {
                        on_event(&srv, &ev).await;
                    }
                    if n != from {
                        save_cursors(&srv.url, |c| c.events = n);
                    }
                }
                Err(e) if e.status == 401 => {}
                Err(e) => {
                    let wait = e.body.get("retry_after").and_then(Value::as_u64).map(Duration::from_secs).unwrap_or_else(|| retry.failed("easymemory", &e.text));
                    set_status(|s| s.error = Some(e.text.clone()));
                    tokio::time::sleep(wait).await;
                    // After an outage, `/io` again: the group may have changed meanwhile.
                    ready_gen = u64::MAX;
                }
            }
        }
    });
}

async fn on_event(srv: &Server, ev: &Value) {
    match ev.get("tipo").and_then(Value::as_str).unwrap_or_default() {
        area @ ("personale" | "condivisa" | "catalogo" | "nota") => changed(srv, Some(area)),
        "schede" => {
            if ev.get("spazio").and_then(Value::as_str).is_some_and(crate::easymemory_schede::ours) {
                crate::easymemory_personale::nudge();
            }
        }
        "scollegato" => {
            let id = ev.get("id").or_else(|| ev.get("collegamento")).and_then(Value::as_str).unwrap_or_default();
            if !id.is_empty() && id == STATUS.lock().unwrap().link.id {
                forget_link();
                set_status(|s| s.error = Some(t("Questo PC è stato scollegato da easymemory.").into()));
            } else {
                let _ = hello(srv).await;
            }
        }
        "persone" => {
            let _ = hello(srv).await;
        }
        // A file for this person (easymemory_file.rs), or one sent that was taken or removed.
        "file" => {
            if let Some(app) = APP.get() {
                tauri::async_runtime::spawn(crate::easymemory_file::pull(app.clone()));
            }
        }
        // The agent on the server asks to use a tool here (easymemory_ponte.rs).
        "pc_richiesta" => crate::easymemory_ponte::on_request(ev),
        "file_preso" | "file_tolto" => {
            if let Some(app) = APP.get() {
                let _ = app.emit("easymemory-file", json!({ "state": "elenco" }));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::api_base;

    #[test]
    fn addresses() {
        assert_eq!(api_base("https://vps.example.it:8443").as_deref(), Some("https://vps.example.it:8443/easymemory/api/v1"));
        assert_eq!(api_base("https://vps.example.it/easymemory/").as_deref(), Some("https://vps.example.it/easymemory/api/v1"));
        assert_eq!(api_base("https://vps.example.it/easymemory/api/v1").as_deref(), Some("https://vps.example.it/easymemory/api/v1"));
        assert_eq!(api_base("http://127.0.0.1:8090").as_deref(), Some("http://127.0.0.1:8090/easymemory/api/v1"));
        assert_eq!(api_base("http://vps.example.it"), None);
        assert_eq!(api_base("vps.example.it"), None);
        assert_eq!(api_base("https://"), None);
    }
}
