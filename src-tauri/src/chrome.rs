// chrome.rs — the user's own Chrome for the chat (1 Dec 2026, Edoardo: the
// collaborators let an assistant use their own browser a lot; «e invece utilizzare» Microsoft's
// «Playwright Extension», mmlmfjhmonkocbjadbfplnigmagldckm on the Chrome Web
// Store, Apache-2.0). No extension of ours, no store account.
//
// - The extension is a WebSocket client; EasyIsland is the relay it connects
//   to (`connect.html?mcpRelayUrl=ws://127.0.0.1:<port>/extension/<id>`),
//   as Playwright's own relay (crExtensionRelay.ts), protocol 2. Only that
//   path, only from the extension's own origin, only on 127.0.0.1.
// - Without the extension's code (token) Chrome shows its approval page, where
//   the user picks the tabs (or none: a new tab). The code skips it; it lives
//   in Windows' Credential Manager (`chrome-extension-token`), never on disk.
// - Requests `{id, method, params}` with positional params (chrome.debugger.*,
//   chrome.tabs.create/remove); answers `{id, result}` / `{id, error}`; events
//   `{method, params}`: the tabs given (chrome.tabs.onCreated, before
//   extension.initialized), closed (onRemoved), detached (debugger.onDetach).
// - What the chat does there goes through the Anteprima's tools (preview.rs:
//   tabs with `chrome`), so the same guards: Consenti/Nega for clicks and keys
//   by site, never purchases. Cookies, permissions and downloads are refused by
//   the extension itself (cdpPolicy.ts).

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};

use crate::i18n::{t, tf};

pub const EXTENSION_ID: &str = "mmlmfjhmonkocbjadbfplnigmagldckm";
pub const STORE_URL: &str = "https://chromewebstore.google.com/detail/playwright-extension/mmlmfjhmonkocbjadbfplnigmagldckm";
pub const TOKEN_KEY: &str = "chrome-extension-token";
const PROTOCOL: &str = "2";
/// The user approving the connection on Chrome's page.
const APPROVAL: Duration = Duration::from_secs(120);
/// One answer of the extension.
const ANSWER: Duration = Duration::from_secs(30);
/// A message, at most (a screenshot in base64).
const MAX_MESSAGE: usize = 64 * 1024 * 1024;

pub struct Link {
    /// Frames to write, already made.
    out: mpsc::UnboundedSender<Vec<u8>>,
    pending: Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>,
    next: AtomicU64,
    /// Tabs the extension gave us (tabId → Tab: id, url, title…).
    tabs: Mutex<HashMap<i64, Value>>,
    attached: Mutex<HashSet<i64>>,
    ready: Mutex<Option<oneshot::Sender<()>>>,
    closed: std::sync::atomic::AtomicBool,
    /// Why the extension closed the link (its close frame's reason), if it said.
    why: Mutex<Option<String>>,
}

static LINK: Mutex<Option<Arc<Link>>> = Mutex::new(None);
static CONNECTING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn link() -> Option<Arc<Link>> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).clone().filter(|l| !l.closed.load(Ordering::SeqCst))
}

/// Connected now (Impostazioni, the chat's hint).
pub fn connected() -> bool {
    link().is_some()
}

// ── Chrome ───────────────────────────────────────────────────────────────────

/// chrome.exe: Windows' «App Paths», else the usual folders.
pub fn chrome_exe() -> Option<std::path::PathBuf> {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let read = |root: HKEY| -> Option<String> {
        let mut buf = vec![0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        unsafe {
            RegGetValueW(root, w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe"), None, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size))
                .ok()
                .ok()?;
        }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(buf.get(..n)?))
    };
    let mut found: Vec<std::path::PathBuf> = [read(HKEY_CURRENT_USER), read(HKEY_LOCAL_MACHINE)].into_iter().flatten().map(Into::into).collect();
    for base in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Ok(b) = std::env::var(base) {
            found.push(std::path::Path::new(&b).join("Google\\Chrome\\Application\\chrome.exe"));
        }
    }
    found.into_iter().find(|p| p.is_file())
}

/// Opens an address in the user's Chrome (a new tab of the window in use).
fn open_in_chrome(url: &str) -> Result<(), String> {
    let exe = chrome_exe().ok_or_else(|| t("Google Chrome non è installato su questo PC.").to_string())?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(url);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.spawn().map(|_| ()).map_err(|e| tf("Chrome non si apre: {e}", &[("e", &e)]))
}

/// «Installa» in Impostazioni: the extension's page on the Chrome Web Store, in Chrome.
pub fn open_store() -> Result<(), String> {
    open_in_chrome(STORE_URL)
}

/// The extension's page of clients, where its code is shown to copy.
pub fn open_manage() -> Result<(), String> {
    open_in_chrome(&format!("chrome-extension://{EXTENSION_ID}/manage.html"))
}

/// The connect page: where the extension finds us.
fn connect_url(port: u16, path: &str, token: Option<&str>) -> String {
    let mut u = tauri::Url::parse(&format!("chrome-extension://{EXTENSION_ID}/connect.html")).expect("fixed address");
    {
        let mut q = u.query_pairs_mut();
        q.append_pair("mcpRelayUrl", &format!("ws://127.0.0.1:{port}{path}"));
        q.append_pair("client", &json!({ "name": "EasyIsland" }).to_string());
        q.append_pair("protocolVersion", PROTOCOL);
        q.append_pair("tabGroupTitle", "EasyIsland");
        if let Some(tk) = token {
            q.append_pair("token", tk);
            q.append_pair("background", "true");
        }
    }
    u.to_string()
}

// ── WebSocket, the little we need ────────────────────────────────────────────

fn sha1(data: &[u8]) -> Result<[u8; 20], String> {
    use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA1_ALG_HANDLE};
    let mut out = [0u8; 20];
    let st = unsafe { BCryptHash(BCRYPT_SHA1_ALG_HANDLE, None, data, &mut out) };
    if st.is_ok() {
        Ok(out)
    } else {
        Err("SHA-1".into())
    }
}

/// The handshake's answer key (RFC 6455).
fn accept_key(key: &str) -> Result<String, String> {
    Ok(crate::claude::base64_for(&sha1(format!("{}258EAFA5-E914-47DA-95CA-C5AB0DC85B11", key.trim()).as_bytes())?))
}

/// A frame from the server: never masked.
fn frame(opcode: u8, data: &[u8]) -> Vec<u8> {
    let mut f = vec![0x80 | opcode];
    match data.len() {
        n if n < 126 => f.push(n as u8),
        n if n <= 0xFFFF => {
            f.push(126);
            f.extend_from_slice(&(n as u16).to_be_bytes());
        }
        n => {
            f.push(127);
            f.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    f.extend_from_slice(data);
    f
}

/// Reads one frame: (fin, opcode, payload).
async fn read_frame(r: &mut (impl AsyncReadExt + Unpin)) -> Result<(bool, u8, Vec<u8>), String> {
    let mut head = [0u8; 2];
    r.read_exact(&mut head).await.map_err(|e| e.to_string())?;
    let (fin, opcode, masked) = (head[0] & 0x80 != 0, head[0] & 0x0F, head[1] & 0x80 != 0);
    let len = match head[1] & 0x7F {
        126 => {
            let mut b = [0u8; 2];
            r.read_exact(&mut b).await.map_err(|e| e.to_string())?;
            u16::from_be_bytes(b) as usize
        }
        127 => {
            let mut b = [0u8; 8];
            r.read_exact(&mut b).await.map_err(|e| e.to_string())?;
            u64::from_be_bytes(b) as usize
        }
        n => n as usize,
    };
    if len > MAX_MESSAGE {
        return Err("message too big".into());
    }
    let mut mask = [0u8; 4];
    if masked {
        r.read_exact(&mut mask).await.map_err(|e| e.to_string())?;
    }
    let mut data = vec![0u8; len];
    r.read_exact(&mut data).await.map_err(|e| e.to_string())?;
    if masked {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
    }
    Ok((fin, opcode, data))
}

/// The HTTP upgrade: only our path, only from the extension.
async fn handshake(stream: &mut TcpStream, path: &str) -> Result<(), String> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        if buf.len() > 16 * 1024 {
            return Err("request too big".into());
        }
        stream.read_exact(&mut byte).await.map_err(|e| e.to_string())?;
        buf.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let first = text.lines().next().unwrap_or_default();
    let header = |name: &str| {
        text.lines()
            .find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()))
    };
    let origin_ok = header("origin").is_some_and(|o| o == format!("chrome-extension://{EXTENSION_ID}"));
    if first != format!("GET {path} HTTP/1.1") || !origin_ok {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n").await;
        return Err("not the extension".into());
    }
    let key = header("sec-websocket-key").ok_or("no key")?;
    let answer = format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", accept_key(&key)?);
    stream.write_all(answer.as_bytes()).await.map_err(|e| e.to_string())
}

// ── The connection ───────────────────────────────────────────────────────────

fn random_hex() -> String {
    use std::hash::BuildHasher;
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let a = std::collections::hash_map::RandomState::new().hash_one(n);
    let b = std::collections::hash_map::RandomState::new().hash_one(n ^ 0x5bd1_e995);
    format!("{a:016x}{b:016x}")
}

/// Connected to the extension, or connects: Chrome opens its page (approval,
/// or none with the code) and the extension calls back.
pub async fn connect() -> Result<Arc<Link>, String> {
    if let Some(l) = link() {
        return Ok(l);
    }
    let _one = CONNECTING.lock().await;
    if let Some(l) = link() {
        return Ok(l);
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let path = format!("/extension/{}", random_hex());
    let token = crate::secrets::get(TOKEN_KEY).map(|t| clean_token(&t)).filter(|t| !t.is_empty());
    let before = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as isize;
    open_in_chrome(&connect_url(port, &path, token.as_deref()))?;
    let out = serve(listener, &path).await;
    // With the code there is nothing to approve and the page closes itself,
    // but Chrome came in front (the command line activates its window): the
    // window the user was in goes back in front (1 Dec 2026).
    if token.is_some() {
        // Chrome activates its window a moment after the page connects.
        for _ in 0..15 {
            tokio::time::sleep(Duration::from_millis(200)).await;
            give_back_focus(before);
        }
    }
    if let Err(e) = &out {
        crate::log::line(format!("chrome: collegamento non riuscito ({}): {e}", if token.is_some() { "con il codice" } else { "con l'approvazione" }));
    }
    out
}

/// The window that was in front before Chrome took it, back in front.
fn give_back_focus(before: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsWindow, SetForegroundWindow};
    if before == 0 {
        return;
    }
    let now = unsafe { GetForegroundWindow() };
    if now.0 as isize == before || crate::context::exe_of(now).as_deref() != Some("chrome.exe") {
        return;
    }
    let prev = HWND(before as *mut _);
    unsafe {
        if !IsWindow(Some(prev)).as_bool() {
            return;
        }
        // Windows lets only the window in front give the front away: for a
        // moment our thread shares Chrome's input, then hands it back.
        use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, GetWindowThreadProcessId};
        let theirs = GetWindowThreadProcessId(now, None);
        let ours = GetCurrentThreadId();
        let joined = theirs != 0 && theirs != ours && AttachThreadInput(ours, theirs, true).as_bool();
        let _ = BringWindowToTop(prev);
        let _ = SetForegroundWindow(prev);
        if joined {
            let _ = AttachThreadInput(ours, theirs, false);
        }
    }
}

/// The code as the extension's «copy» button gives it, «PLAYWRIGHT_MCP_EXTENSION_TOKEN=…»
/// (an environment variable for Node), or bare, with or without quotes: the bare code.
pub fn clean_token(raw: &str) -> String {
    let t = raw.trim();
    let t = t.rsplit_once('=').filter(|(k, _)| k.trim().to_ascii_uppercase().ends_with("EXTENSION_TOKEN")).map(|(_, v)| v).unwrap_or(t);
    t.trim().trim_matches(|c| c == '"' || c == '\'').trim().to_string()
}

/// The extension's call on `listener`, then the link once it is ready.
async fn serve(listener: TcpListener, path: &str) -> Result<Arc<Link>, String> {
    let wait = async {
        loop {
            let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
            if handshake(&mut stream, path).await.is_ok() {
                return Ok::<TcpStream, String>(stream);
            }
        }
    };
    let stream = tokio::time::timeout(APPROVAL, wait).await.map_err(|_| {
        t("Chrome non si è collegato: l'estensione «Playwright Extension» è installata e attiva? Se Chrome ha mostrato la pagina di approvazione, va accettata (Impostazioni → Chat → Strumenti e lavoro → Chrome del PC).").to_string()
    })??;
    drop(listener);
    let (ready_tx, ready_rx) = oneshot::channel();
    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let l = Arc::new(Link {
        out: out_tx.clone(),
        pending: Mutex::new(HashMap::new()),
        next: AtomicU64::new(1),
        tabs: Mutex::new(HashMap::new()),
        attached: Mutex::new(HashSet::new()),
        ready: Mutex::new(Some(ready_tx)),
        closed: std::sync::atomic::AtomicBool::new(false),
        why: Mutex::new(None),
    });
    let (mut rd, mut wr) = stream.into_split();
    // Writer: one frame at a time; a pong for each ping goes the same way.
    let pong_tx = out_tx.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(bytes) = out_rx.recv().await {
            if wr.write_all(&bytes).await.is_err() {
                break;
            }
        }
        let _ = wr.write_all(&frame(8, &[])).await;
    });
    let reader = l.clone();
    tauri::async_runtime::spawn(async move {
        let mut message: Vec<u8> = Vec::new();
        loop {
            let Ok((fin, opcode, data)) = read_frame(&mut rd).await else { break };
            match opcode {
                8 => {
                    // Code (2 bytes) and reason: the extension says why, e.g. «User closed the connect page».
                    let reason = String::from_utf8_lossy(data.get(2..).unwrap_or_default()).trim().to_string();
                    if !reason.is_empty() {
                        *reader.why.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason);
                    }
                    break;
                }
                9 => {
                    let _ = pong_tx.send(frame(10, &data));
                    continue;
                }
                10 => continue,
                _ => message.extend_from_slice(&data),
            }
            if message.len() > MAX_MESSAGE {
                break;
            }
            if fin {
                let text = std::mem::take(&mut message);
                match serde_json::from_slice::<Value>(&text) {
                    Ok(v) => on_message(&reader, v),
                    Err(_) => break,
                }
            }
        }
        close(&reader);
    });
    match tokio::time::timeout(APPROVAL, ready_rx).await {
        Ok(Ok(())) => {
            // The link others use only once it is ready (a half-open one is not «connected»).
            *LINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(l.clone());
            crate::log::line(format!("chrome: collegato, {} schede date", l.tabs.lock().map(|t| t.len()).unwrap_or(0)));
            Ok(l)
        }
        // Closed before it was ready (extension 0.7.0, 11 Dec 2026: the approval
        // page closed, or a tab it could not give): said at once, with its reason,
        // not after two minutes of waiting.
        Ok(Err(_)) => {
            let why = l.why.lock().unwrap_or_else(|e| e.into_inner()).clone();
            Err(closed_early(why.as_deref()))
        }
        Err(_) => {
            close(&l);
            Err(t("L'estensione di Chrome si è collegata ma non ha finito di prepararsi.").into())
        }
    }
}

fn close(l: &Link) {
    if l.closed.swap(true, Ordering::SeqCst) {
        return;
    }
    for (_, tx) in l.pending.lock().unwrap_or_else(|e| e.into_inner()).drain() {
        let _ = tx.send(Err(t("Chrome si è scollegato.").into()));
    }
    // A connection still waiting to be ready stops waiting.
    drop(l.ready.lock().unwrap_or_else(|e| e.into_inner()).take());
    match l.why.lock().unwrap_or_else(|e| e.into_inner()).as_deref() {
        Some(why) => crate::log::line(format!("chrome: scollegato ({why})")),
        None => crate::log::line("chrome: scollegato"),
    }
}

/// The extension closed the link before it was ready: what to tell the user.
fn closed_early(why: Option<&str>) -> String {
    match why {
        Some(w) if w.contains("closed the connect page") => {
            t("La pagina di approvazione in Chrome è stata chiusa prima di scegliere una scheda. Riprova e premi il pulsante per collegare, oppure salva il codice dell'estensione così non serve approvare (Impostazioni → Chat → Strumenti e lavoro → Chrome del PC).").to_string()
        }
        Some(w) => tf("L'estensione di Chrome ha chiuso il collegamento: «{why}». Riprova; se si ripete, salva il codice dell'estensione così non serve la pagina di approvazione.", &[("why", &w)]),
        None => t("L'estensione di Chrome ha chiuso il collegamento prima di essere pronta. Riprova; se si ripete, salva il codice dell'estensione così non serve la pagina di approvazione.").to_string(),
    }
}

fn on_message(l: &Link, v: Value) {
    if let Some(id) = v.get("id").and_then(Value::as_u64).filter(|id| *id != 0) {
        if let Some(tx) = l.pending.lock().unwrap_or_else(|e| e.into_inner()).remove(&id) {
            let answer = match v.get("error") {
                Some(e) if !e.is_null() => Err(e.as_str().map(str::to_string).unwrap_or_else(|| e.to_string())),
                _ => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
            };
            let _ = tx.send(answer);
        }
        return;
    }
    let params = v.get("params").cloned().unwrap_or(Value::Null);
    let first = params.get(0).cloned().unwrap_or(Value::Null);
    match v.get("method").and_then(Value::as_str).unwrap_or_default() {
        "chrome.tabs.onCreated" => {
            if let Some(id) = first.get("id").and_then(Value::as_i64) {
                l.tabs.lock().unwrap_or_else(|e| e.into_inner()).insert(id, first);
            }
        }
        "chrome.tabs.onRemoved" => {
            if let Some(id) = first.as_i64() {
                l.tabs.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
                l.attached.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
                crate::preview::chrome_gone(id);
            }
        }
        "chrome.debugger.onDetach" => {
            if let Some(id) = first.get("tabId").and_then(Value::as_i64) {
                l.attached.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            }
        }
        "extension.initialized" => {
            if let Some(tx) = l.ready.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = tx.send(());
            }
        }
        _ => {}
    }
}

async fn send(l: &Link, method: &str, params: Value) -> Result<Value, String> {
    let id = l.next.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = oneshot::channel();
    l.pending.lock().unwrap_or_else(|e| e.into_inner()).insert(id, tx);
    l.out.send(frame(1, json!({ "id": id, "method": method, "params": params }).to_string().as_bytes())).map_err(|_| t("Chrome si è scollegato.").to_string())?;
    match tokio::time::timeout(ANSWER, rx).await {
        Ok(Ok(r)) => r,
        Ok(Err(_)) => Err(t("Chrome si è scollegato.").into()),
        Err(_) => {
            l.pending.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            Err(t("Chrome non ha risposto.").into())
        }
    }
}

// ── What preview.rs uses ─────────────────────────────────────────────────────

/// The tabs the user gave on the approval page, not yet in the Anteprima's list.
pub fn given_tabs() -> Vec<(i64, String, String)> {
    let Some(l) = link() else { return Vec::new() };
    let tabs = l.tabs.lock().unwrap_or_else(|e| e.into_inner());
    tabs.iter()
        .map(|(id, tab)| {
            let s = |k: &str| tab.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            (*id, s("url"), s("title"))
        })
        .collect()
}

/// A new tab in the user's Chrome, behind the one they are looking at: its id.
pub async fn new_tab(url: &str) -> Result<i64, String> {
    let l = connect().await?;
    let tab = send(&l, "chrome.tabs.create", json!([{ "url": url, "active": false }])).await?;
    let id = tab.get("id").and_then(Value::as_i64).ok_or_else(|| t("Chrome non ha aperto la scheda.").to_string())?;
    l.tabs.lock().unwrap_or_else(|e| e.into_inner()).insert(id, tab);
    Ok(id)
}

/// A DevTools protocol call on a tab of Chrome (attached the first time).
pub async fn cdp(tab: i64, method: &str, params: Value) -> Result<Value, String> {
    let l = link().ok_or_else(|| t("Chrome non è collegato: riapri la scheda con preview_open e browser chrome.").to_string())?;
    let attached = l.attached.lock().unwrap_or_else(|e| e.into_inner()).contains(&tab);
    if !attached {
        send(&l, "chrome.debugger.attach", json!([{ "tabId": tab }, "1.3"])).await?;
        l.attached.lock().unwrap_or_else(|e| e.into_inner()).insert(tab);
    }
    send(&l, "chrome.debugger.sendCommand", json!([{ "tabId": tab }, method, params])).await
}

/// The tab's address and title now.
pub async fn tab_info(tab: i64) -> Option<(String, String)> {
    let v = cdp(tab, "Target.getTargetInfo", json!({})).await.ok()?;
    let info = v.get("targetInfo")?;
    let s = |k: &str| info.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    Some((s("url"), s("title")))
}

/// Our own tab goes; one the user gave stays open, only detached.
pub async fn release(tab: i64, ours: bool) {
    let Some(l) = link() else { return };
    if ours {
        let _ = send(&l, "chrome.tabs.remove", json!([tab])).await;
    } else if l.attached.lock().unwrap_or_else(|e| e.into_inner()).remove(&tab) {
        let _ = send(&l, "chrome.debugger.detach", json!([{ "tabId": tab }])).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_without_the_variable_name() {
        assert_eq!(clean_token("PLAYWRIGHT_MCP_EXTENSION_TOKEN=Ab-c_9"), "Ab-c_9");
        assert_eq!(clean_token(" \"Ab-c_9\" "), "Ab-c_9");
        assert_eq!(clean_token("Ab-c_9"), "Ab-c_9");
        assert_eq!(clean_token("set PLAYWRIGHT_MCP_EXTENSION_TOKEN=Ab-c_9"), "Ab-c_9");
    }

    #[test]
    fn the_code_has_a_place_in_the_credential_manager() {
        assert!(crate::secrets::KNOWN_KEYS.contains(&TOKEN_KEY));
    }

    #[test]
    fn handshake_key_as_rfc_6455() {
        // The example of RFC 6455, section 1.3.
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ==").unwrap(), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    #[test]
    fn connect_page_carries_relay_and_protocol() {
        let u = connect_url(5555, "/extension/abc", None);
        assert!(u.starts_with("chrome-extension://mmlmfjhmonkocbjadbfplnigmagldckm/connect.html?"));
        assert!(u.contains("mcpRelayUrl=ws%3A%2F%2F127.0.0.1%3A5555%2Fextension%2Fabc"));
        assert!(u.contains("protocolVersion=2"));
        assert!(!u.contains("token="));
        assert!(connect_url(1, "/x", Some("k")).contains("token=k"));
    }

    #[test]
    fn frames_both_ways() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        // A masked client frame, as browsers send.
        let text = b"{\"id\":1}";
        let mask = [1u8, 2, 3, 4];
        let mut f = vec![0x81, 0x80 | text.len() as u8];
        f.extend_from_slice(&mask);
        f.extend(text.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        let (fin, op, data) = rt.block_on(read_frame(&mut &f[..])).unwrap();
        assert!(fin);
        assert_eq!(op, 1);
        assert_eq!(data, text);
        // Ours, long: 16-bit length.
        let long = vec![b'a'; 300];
        let out = frame(1, &long);
        assert_eq!(&out[..4], &[0x81, 126, 1, 44]);
        let (_, _, back) = rt.block_on(read_frame(&mut &out[..])).unwrap();
        assert_eq!(back.len(), 300);
    }

    /// A pretend extension, speaking as Microsoft's does (channel.ts): a stranger
    /// is turned away, the extension's tabs arrive, a command goes and comes back.
    #[test]
    fn talks_with_a_pretend_extension() {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let path = "/extension/prova".to_string();
            let masked = |text: &str| {
                let mask = [9u8, 8, 7, 6];
                let b = text.as_bytes();
                let mut f = vec![0x81u8];
                if b.len() < 126 {
                    f.push(0x80 | b.len() as u8);
                } else {
                    f.push(0x80 | 126);
                    f.extend_from_slice(&(b.len() as u16).to_be_bytes());
                }
                f.extend_from_slice(&mask);
                f.extend(b.iter().enumerate().map(|(i, x)| x ^ mask[i % 4]));
                f
            };
            async fn upgrade(port: u16, path: &str, origin: &str) -> (TcpStream, String) {
                let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
                let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nOrigin: {origin}\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n");
                s.write_all(req.as_bytes()).await.unwrap();
                let mut head = Vec::new();
                let mut b = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    if s.read_exact(&mut b).await.is_err() {
                        break;
                    }
                    head.push(b[0]);
                }
                (s, String::from_utf8_lossy(&head).to_string())
            }
            let ext = async move {
                // A web page or another program: not the extension.
                let (_, refused) = upgrade(port, "/extension/prova", "https://evil.example").await;
                assert!(refused.starts_with("HTTP/1.1 404"), "{refused}");
                let (mut s, ok) = upgrade(port, "/extension/prova", &format!("chrome-extension://{EXTENSION_ID}")).await;
                assert!(ok.contains("101") && ok.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="), "{ok}");
                s.write_all(&masked(r#"{"method":"chrome.tabs.onCreated","params":[{"id":5,"index":0,"windowId":1,"url":"https://gestionale.esempio.it/","title":"Gestionale","active":true,"pinned":false}]}"#)).await.unwrap();
                s.write_all(&masked(r#"{"method":"extension.initialized","params":[]}"#)).await.unwrap();
                // Answers what EasyIsland asks, as the extension would.
                loop {
                    let Ok((_, op, data)) = read_frame(&mut s).await else { break };
                    if op == 8 {
                        break;
                    }
                    let v: Value = serde_json::from_slice(&data).unwrap();
                    let id = v["id"].as_u64().unwrap();
                    let answer = match v["method"].as_str().unwrap() {
                        "chrome.debugger.attach" => json!({ "id": id, "result": {} }),
                        "chrome.debugger.sendCommand" if v["params"][1] == "Runtime.evaluate" && v["params"][0]["tabId"] == 5 => {
                            json!({ "id": id, "result": { "result": { "type": "string", "value": "Gestionale" } } })
                        }
                        _ => json!({ "id": id, "error": "not allowed" }),
                    };
                    s.write_all(&masked(&answer.to_string())).await.unwrap();
                }
            };
            tokio::spawn(ext);
            let l = tokio::time::timeout(Duration::from_secs(10), serve(listener, &path)).await.unwrap().unwrap();
            assert!(l.tabs.lock().unwrap().contains_key(&5));
            assert_eq!(given_tabs(), vec![(5, "https://gestionale.esempio.it/".to_string(), "Gestionale".to_string())]);
            let v = cdp(5, "Runtime.evaluate", json!({ "expression": "document.title", "returnByValue": true })).await.unwrap();
            assert_eq!(v.pointer("/result/value").and_then(Value::as_str), Some("Gestionale"));
            assert!(l.attached.lock().unwrap().contains(&5));
            assert_eq!(cdp(5, "Storage.setCookies", json!({})).await, Err("not allowed".to_string()));
            close(&l);
            assert!(!connected());
        });
    }

    /// The extension closing at once (its approval page closed): an answer
    /// at once with its reason, not two minutes of waiting.
    #[test]
    fn closed_before_ready_says_why() {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let path = "/extension/chiusa".to_string();
            let ext = async move {
                let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
                let req = format!("GET /extension/chiusa HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nOrigin: chrome-extension://{EXTENSION_ID}\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n");
                s.write_all(req.as_bytes()).await.unwrap();
                let mut head = Vec::new();
                let mut b = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && s.read_exact(&mut b).await.is_ok() {
                    head.push(b[0]);
                }
                let mut payload = 1000u16.to_be_bytes().to_vec();
                payload.extend_from_slice(b"User closed the connect page");
                let mask = [1u8, 2, 3, 4];
                let mut f = vec![0x88u8, 0x80 | payload.len() as u8];
                f.extend_from_slice(&mask);
                f.extend(payload.iter().enumerate().map(|(i, x)| x ^ mask[i % 4]));
                s.write_all(&f).await.unwrap();
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            tokio::spawn(ext);
            let out = tokio::time::timeout(Duration::from_secs(5), serve(listener, &path)).await.expect("answer at once");
            let e = out.err().expect("not connected");
            assert!(e.contains("approvazione"), "{e}");
        });
    }

    #[test]
    fn answers_and_events() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let l = Link {
            out: tx,
            pending: Mutex::new(HashMap::new()),
            next: AtomicU64::new(1),
            tabs: Mutex::new(HashMap::new()),
            attached: Mutex::new(HashSet::new()),
            ready: Mutex::new(None),
            closed: std::sync::atomic::AtomicBool::new(false),
            why: Mutex::new(None),
        };
        on_message(&l, json!({ "method": "chrome.tabs.onCreated", "params": [{ "id": 7, "url": "https://a.it/", "title": "A", "index": 0, "windowId": 1, "active": true, "pinned": false }] }));
        assert!(l.tabs.lock().unwrap().contains_key(&7));
        let (atx, mut arx) = oneshot::channel();
        l.pending.lock().unwrap().insert(3, atx);
        on_message(&l, json!({ "id": 3, "error": "Storage.setCookies is not allowed" }));
        assert_eq!(arx.try_recv().unwrap(), Err("Storage.setCookies is not allowed".to_string()));
    }
}
