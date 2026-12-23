// «Anteprima» (asked by Edoardo on 26 October 2026: the preview of Claude's
// desktop app, files and browser, next to the chat). A window of its own with
// tabs: a file (Markdown drawn, code with line numbers, the changes since the
// chat touched it, images, CSV; HTML and PDF in the browser) or a web page, in
// a real browser that sits inside the window.
//
// - The window is made when it is first opened and destroyed when closed: no
//   memory, no CPU while it is not there. The tabs live here, in STATE, and
//   come back when it opens again.
// - The window holds two kinds of webviews (Tauri's "unstable" multiwebview):
//   its own page `anteprima-ui` (src/preview/, the only one with EasyIsland's
//   commands: capabilities/default.json lists it by webview label) and one
//   `anteprima-web-<id>` per tab that needs the browser. Those load sites and
//   files and never reach EasyIsland: their origin is not the app's and their
//   window is not in the capabilities.
// - The page tells where the content area is (`preview_layout`); the browser
//   of the active tab is placed there, at the chosen size (Adatta, Desktop,
//   Tablet, Telefono: WebView2's DevTools protocol emulates the device) and
//   colour scheme. Overlays of the page (the dev servers' list) hide it.
// - Console messages and page errors come from the DevTools protocol, the last
//   300 per tab. Screenshots too (Page.captureScreenshot), saved as PNG in the
//   temp folder for the chat engine to read.
// - Files: read here (2 MB of text at most), watched every 800 ms while the
//   window is open. When «Modalità terminale» edits a file (`touched`), its
//   content before the edit is kept for «Modifiche», and the file opens in the
//   preview (Impostazioni → Chat → Anteprima, `chat_preview`).
// - The chat's tools (agent.rs, hook/src/tool_list.rs): preview_open,
//   preview_read, preview_screenshot, preview_console, preview_resize read or
//   show only; preview_click and preview_type act on the page and ask
//   Consenti / Nega like every tool that changes something.
// - Closed stays closed (Edoardo, 21 Nov 2026): what the chat opens while the
//   Anteprima is closed loads in a hidden window of its own (BG) and the tools
//   work there; the Anteprima opened by the user shows those tabs (loaded
//   again). Hidden pages unused for BG_IDLE go; their tabs stay and come back
//   at the next tool.
// - Clicks are checked first (`__eiHit`): hidden, disabled, off screen or
//   covered by something else (a cookie banner, a modal) = not clicked, with
//   what covers it.
// - Frames of other sites and the page's dialogs: preview_page.rs.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, Webview, WebviewBuilder, WebviewUrl};

use crate::i18n::{t, tf};

pub const LABEL: &str = "anteprima";
pub const UI: &str = "anteprima-ui";
const WEB: &str = "anteprima-web-";
/// The hidden window of the tabs the chat uses while the Anteprima is closed.
const BG: &str = "anteprima-fondo";
/// Its size: a desktop's.
const BG_SIZE: (f64, f64) = (1280.0, 800.0);
/// Hidden pages unused this long go (no memory, no CPU for nothing).
const BG_IDLE: Duration = Duration::from_secs(10 * 60);
/// The error of a tool that met a question of the page (preview_page.rs).
const ASKING: &str = "\u{1}asking";
/// preview_upload: files at most, and how big each.
const MAX_UPLOADS: usize = 10;
const MAX_UPLOAD_BYTES: u64 = 200 * 1024 * 1024;
/// Tabs of one conversation, at most: its oldest one that is not active goes.
const MAX_TABS: usize = 12;
/// Console lines kept per tab.
const MAX_CONSOLE: usize = 300;
/// Text of a file shown, at most (bytes).
const MAX_TEXT: u64 = 2 * 1024 * 1024;
/// Images shown, at most (bytes).
const MAX_IMAGE: u64 = 15 * 1024 * 1024;
/// What preview_read gives the chat, at most (characters).
const MAX_READ: usize = 30_000;
/// preview_steps: at most this many in one call, of these tools.
const MAX_STEPS: usize = 15;
const STEP_TOOLS: &[&str] = &[
    "preview_open", "preview_find", "preview_wait", "preview_scroll", "preview_act", "preview_click", "preview_type",
    "preview_read", "preview_snapshot", "preview_network", "preview_console", "preview_extract", "preview_screenshot",
];
/// Steps whose whole answer is kept even in the middle: what they read is the point.
const READS: &[&str] = &["preview_find", "preview_read", "preview_snapshot", "preview_network", "preview_console", "preview_extract"];

static APP: OnceLock<AppHandle> = OnceLock::new();

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: u32,
    /// "web" or "file".
    pub kind: &'static str,
    /// The address or the file's full path.
    pub target: String,
    pub title: String,
    /// A file drawn by the browser (HTML, PDF, SVG).
    pub browser: bool,
    pub loading: bool,
    /// Console errors since the page loaded.
    pub errors: u32,
    /// The chat conversation (the island's `sid`) the tab belongs to, as in
    /// Claude Desktop: the Anteprima shows the tabs of the one on screen.
    #[serde(skip)]
    pub owner: String,
    /// A tab of the user's own Chrome (chrome.rs): its tabId there. Not in
    /// the Anteprima's strip; the tools reach it through the extension.
    #[serde(skip)]
    pub chrome: Option<i64>,
    /// Opened by EasyIsland (closed with it), not one the user gave.
    #[serde(skip)]
    pub ours: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleLine {
    /// log, info, warn, error, debug.
    pub level: String,
    pub text: String,
    pub at: String,
}

#[derive(Clone, Copy, Default)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// fit, desktop, tablet, mobile, or custom.
    pub preset: String,
    pub width: u32,
    pub height: u32,
    /// "" (the page's own), "light" or "dark".
    pub scheme: String,
    /// "fit" (shrunk until it fits: the device's size, or a desktop's 1280 px
    /// without one), "100" (normal size) or "orig" (one page pixel per screen pixel).
    pub zoom: String,
}

impl Default for View {
    fn default() -> Self {
        View { preset: "fit".into(), width: 0, height: 0, scheme: String::new(), zoom: "fit".into() }
    }
}

/// A desktop's width, for «Adatta» without a device: a narrow panel shows the
/// page as on a PC, shrunk, instead of its phone layout.
const DESKTOP_W: f64 = 1280.0;

/// The browser's box in the content area and its zoom, for the view and the
/// screen's scale. The zoom makes the page's own width the device's.
fn frame(r: Rect, v: &View, scale: f64) -> (f64, f64, f64, f64, f64) {
    let device = v.width > 0 && v.height > 0;
    match v.zoom.as_str() {
        "100" | "orig" => {
            let z = if v.zoom == "orig" { 1.0 / scale.max(0.5) } else { 1.0 };
            if !device {
                return (r.x, r.y, r.w, r.h, z);
            }
            // The device at that size, centred, cut by the area when bigger.
            let (w, h) = ((v.width as f64 * z).min(r.w), (v.height as f64 * z).min(r.h));
            (r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h, z)
        }
        _ => {
            if device {
                let (x, y, w, h) = fit(r, v);
                return (x, y, w, h, w / v.width as f64);
            }
            (r.x, r.y, r.w, r.h, (r.w / DESKTOP_W).min(1.0).max(0.25))
        }
    }
}

#[derive(Default)]
struct State {
    tabs: Vec<Tab>,
    /// The active tab of the conversation on screen (`scope`).
    active: u32,
    /// The conversation on screen (island `sid`; "" before the chat says).
    scope: String,
    /// The active tab of each other conversation, for when it comes back.
    actives: HashMap<String, u32>,
    /// The tab each conversation's tools used last (also one in Chrome):
    /// the tools' tab when they name none.
    used: HashMap<String, u32>,
    next: u32,
    rect: Rect,
    /// The page hides the browser while an overlay of its own is open.
    covered: bool,
    /// Where the page is in its window (docked: the island's panel), logical px.
    origin: (f64, f64),
    /// The page is in sight (docked: the island is open on a view with the panel).
    shown: bool,
    view: View,
    console: HashMap<u32, Vec<ConsoleLine>>,
    /// The page's requests (DevTools Network), for preview_network.
    net: HashMap<u32, Vec<Request>>,
    /// A file's text before the chat changed it (for «Modifiche»), by path.
    before: HashMap<String, String>,
    /// Files' last change, for the watcher.
    seen: HashMap<String, SystemTime>,
}

/// One request of a page: failed ones say why (`failed`) or carry a status >= 400.
#[derive(Clone, Default)]
struct Request {
    id: String,
    method: String,
    url: String,
    kind: String,
    status: u16,
    failed: String,
    /// The answer's type (application/json, text/html…).
    mime: String,
    /// When it was sent, and whether it is over (`settle`).
    at: Option<std::time::Instant>,
    done: bool,
}

impl Request {
    fn bad(&self) -> bool {
        !self.failed.is_empty() || self.status >= 400
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State { next: 1, ..Default::default() }));

pub fn init(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

pub(crate) fn app() -> Option<AppHandle> {
    APP.get().cloned()
}

/// When a tool last used a tab's page, seconds since the app started.
static LAST_USE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static STARTED: LazyLock<std::time::Instant> = LazyLock::new(std::time::Instant::now);

fn now_secs() -> u64 {
    STARTED.elapsed().as_secs()
}

/// One browser made at a time (the tools and `sync`, from several threads).
static MAKING: Mutex<()> = Mutex::new(());

/// The hidden window for the tabs while the Anteprima is closed, made the
/// first time; it goes when unused (`BG_IDLE`) or when the Anteprima opens.
fn bg_window(app: &AppHandle) -> Result<tauri::Window, String> {
    if let Some(w) = app.get_window(BG) {
        return Ok(w);
    }
    let w = tauri::window::WindowBuilder::new(app, BG)
        .title(t("Anteprima — EasyIsland"))
        .inner_size(BG_SIZE.0, BG_SIZE.1)
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .decorations(false)
        .build()
        .map_err(|e| e.to_string())?;
    LAST_USE.store(now_secs(), std::sync::atomic::Ordering::Relaxed);
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        let Some(w) = app.get_window(BG) else { return };
        let idle = now_secs().saturating_sub(LAST_USE.load(std::sync::atomic::Ordering::Relaxed));
        if idle >= BG_IDLE.as_secs() {
            crate::log::line("anteprima: pagine nascoste chiuse (non usate)".to_string());
            close_bg(&app, &w);
            return;
        }
    });
    Ok(w)
}

/// The hidden window goes with its pages; the tabs stay in STATE.
fn close_bg(app: &AppHandle, w: &tauri::Window) {
    let ids: Vec<u32> = state().tabs.iter().map(|tb| tb.id).collect();
    for id in &ids {
        close_web(app, *id);
    }
    let _ = w.destroy();
    // Their labels free again before the Anteprima makes them.
    for _ in 0..60 {
        if ids.iter().all(|id| app.get_webview(&web_label(*id)).is_none()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The Anteprima opens: the hidden window's pages move into it, living, with
/// what the chat did there (forms filled, sign-ins, steps of a portal). Loaded
/// again from their address, all of that was lost (15 Dec 2026). One that
/// cannot move is made again by `sync`, as before.
fn bring_bg(app: &AppHandle, bg: &tauri::Window) {
    {
        let _one = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        let Some(win) = host(app).filter(|w| w.label() != BG) else { return };
        let ids: Vec<u32> = state().tabs.iter().map(|tb| tb.id).collect();
        for id in ids {
            let Some(w) = app.get_webview(&web_label(id)).filter(|w| w.window().label() == BG) else { continue };
            // Out of sight until `sync` gives it its place.
            let _ = w.hide();
            if let Err(e) = w.reparent(&win) {
                crate::log::line(format!("anteprima: pagina non spostata, si ricarica: {e}"));
                let _ = w.close();
                continue;
            }
            raise(&w);
        }
    }
    let _ = bg.destroy();
}

/// Above the other pages of its window: one just moved there goes under the
/// window's own page, there but not seen. And WebView2 told of its new window.
fn raise(w: &Webview) {
    let _ = w.with_webview(|pw| unsafe {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
        let controller = pw.controller();
        let mut container = Default::default();
        if controller.ParentWindow(&mut container).is_ok() {
            let _ = SetWindowPos(HWND(container.0), Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        let _ = controller.NotifyParentWindowPositionChanged();
    });
}

/// The tab's page, made when it is not there (the Anteprima closed meanwhile,
/// a hidden page gone unused, a tab never shown): in the Anteprima if open,
/// else in the hidden window, and waited for until loaded (15 s at most).
async fn web_of(app: &AppHandle, id: u32) -> Result<Webview, String> {
    LAST_USE.store(now_secs(), std::sync::atomic::Ordering::Relaxed);
    if let Some(w) = app.get_webview(&web_label(id)) {
        wake(&w, id);
        return Ok(w);
    }
    let no_page = || t("Questa scheda non ha una pagina web aperta.").to_string();
    let tab = state().tabs.iter().find(|tb| tb.id == id && tb.browser).cloned().ok_or_else(no_page)?;
    let made = {
        let _one = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(w) = app.get_webview(&web_label(id)) {
            w
        } else {
            let (win, bounds) = if is_open(app) {
                let win = host(app).ok_or_else(no_page)?;
                let s = state();
                (win, (s.rect.x + s.origin.0, s.rect.y + s.origin.1, s.rect.w.max(1.0), s.rect.h.max(1.0)))
            } else {
                (bg_window(app)?, (0.0, 0.0, BG_SIZE.0, BG_SIZE.1))
            };
            if let Some(tb) = state().tabs.iter_mut().find(|tb| tb.id == id) {
                tb.loading = true;
            }
            let w = make_web(app, &win, &tab, bounds)?;
            // Not the tab in sight: there, but hidden.
            let in_sight = is_open(app) && state().active == id && state().shown;
            if !in_sight && win.label() != BG {
                let _ = w.hide();
                HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).entry(id).or_insert_with(std::time::Instant::now);
            }
            w
        }
    };
    let until = std::time::Instant::now() + Duration::from_secs(15);
    while std::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(300)).await;
        if !state().tabs.iter().find(|tb| tb.id == id).is_some_and(|tb| tb.loading) {
            break;
        }
    }
    Ok(made)
}

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

tokio::task_local! {
    /// The conversation a chat turn works for (lib.rs chat_send, pipe.rs for
    /// the MCP tools: EASYISLAND_CONV): its tools open and use its own tabs.
    pub static CONV: String;
}

/// The conversation a tool works for: the turn's, else the one on screen
/// (a click of the user, Telegram, the shared opencode server).
pub fn owner_now() -> String {
    CONV.try_with(|c| c.clone()).ok().filter(|c| !c.is_empty()).unwrap_or_else(|| state().scope.clone())
}

/// The conversation of the turn that is running here, if any.
pub fn conv_now() -> Option<String> {
    CONV.try_with(|c| c.clone()).ok().filter(|c| !c.is_empty())
}

/// The turn's conversation for an engine's process, so its MCP tools say it.
pub fn conv_env(cmd: &mut tokio::process::Command) {
    if let Ok(c) = CONV.try_with(|c| c.clone()) {
        if !c.is_empty() {
            cmd.env("EASYISLAND_CONV", c);
        }
    }
}

fn active_for(s: &State, owner: &str) -> u32 {
    if owner == s.scope {
        s.active
    } else {
        s.actives.get(owner).copied().unwrap_or(0)
    }
}

fn set_active_for(s: &mut State, owner: &str, id: u32) {
    if owner == s.scope {
        s.active = id;
    } else {
        s.actives.insert(owner.to_string(), id);
    }
}

/// The island shows another conversation: the Anteprima shows its tabs.
pub fn set_scope(app: &AppHandle, sid: &str) {
    if !switch_scope(&mut state(), sid) {
        return;
    }
    sync(app);
    emit_tabs(app);
}

/// `set_scope` on the state: false when it was already that one.
fn switch_scope(s: &mut State, sid: &str) -> bool {
    {
        if s.scope == sid {
            return false;
        }
        // Tabs from before the chat said which conversation (startup): the first one's.
        if s.scope.is_empty() {
            for tb in s.tabs.iter_mut().filter(|tb| tb.owner.is_empty()) {
                tb.owner = sid.to_string();
            }
        } else {
            let (old, id) = (s.scope.clone(), s.active);
            s.actives.insert(old, id);
        }
        s.scope = sid.to_string();
        let mine = |s: &State, id: u32| s.tabs.iter().any(|tb| tb.id == id && tb.owner == sid);
        let kept = s.actives.remove(sid).filter(|id| mine(s, *id));
        s.active = kept.or_else(|| s.tabs.iter().rev().find(|tb| tb.owner == sid).map(|tb| tb.id)).unwrap_or(0);
    }
    true
}

/// A conversation closed in the island: its tabs go.
pub fn forget_owner(app: &AppHandle, sid: &str) {
    if sid.is_empty() {
        return;
    }
    let gone: Vec<u32> = {
        let mut s = state();
        s.actives.remove(sid);
        if s.scope == sid {
            return;
        }
        let ids: Vec<u32> = s.tabs.iter().filter(|tb| tb.owner == sid).map(|tb| tb.id).collect();
        for tb in s.tabs.iter().filter(|tb| tb.owner == sid) {
            if let Some(c) = tb.chrome {
                let ours = tb.ours;
                tauri::async_runtime::spawn(async move { crate::chrome::release(c, ours).await });
            }
        }
        s.tabs.retain(|tb| tb.owner != sid);
        for id in &ids {
            s.console.remove(id);
            s.net.remove(id);
        }
        ids
    };
    for id in gone {
        close_web(app, id);
    }
}

fn web_label(id: u32) -> String {
    format!("{WEB}{id}")
}

fn emit_tabs(app: &AppHandle) {
    let _ = app.emit_to(UI, "preview-tabs", snapshot(app));
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tabs: Vec<Tab>,
    pub active: u32,
    pub view: View,
    /// The page is the island's panel (no frame: the page shows its own ✕).
    pub docked: bool,
    /// Tabs paused while out of sight (`sleep_hidden`): drawn dimmed.
    pub asleep: Vec<u32>,
    /// «Salvare la password?» of the active tab (logins.rs).
    pub offer: Option<crate::logins::Offer>,
}

pub fn snapshot(app: &AppHandle) -> Snapshot {
    let scope = state().scope.clone();
    snapshot_for(app, &scope)
}

/// The tabs of one conversation.
fn snapshot_for(app: &AppHandle, owner: &str) -> Snapshot {
    let docked = docked_now(app);
    let s = state();
    let asleep = ASLEEP.lock().unwrap_or_else(|e| e.into_inner()).iter().copied().collect();
    let tabs = s.tabs.iter().filter(|tb| tb.owner == owner && tb.chrome.is_none()).cloned().collect();
    let active = active_for(&s, owner);
    Snapshot { tabs, active, view: s.view.clone(), docked, asleep, offer: crate::logins::offer_of(active) }
}

/// The page's ✕ (docked: there is no frame), or the other kind chosen.
/// The page and its browsers go; the tabs stay in STATE for next time.
pub fn close_window(app: &AppHandle) {
    if let Some(w) = app.get_window(LABEL) {
        let _ = w.destroy();
        return;
    }
    let ids: Vec<u32> = state().tabs.iter().map(|tb| tb.id).collect();
    for id in ids {
        close_web(app, id);
    }
    if let Some(page) = app.get_webview(UI) {
        let _ = page.close();
    }
    let _ = app.emit_to(crate::island::WINDOW_LABEL, "preview-docked", false);
}

// ── What a target is ─────────────────────────────────────────────────────────

/// An address the browser can open: http(s), or "localhost:3000" and the like.
pub(crate) fn as_url(target: &str) -> Option<String> {
    let t = target.trim();
    let low = t.to_lowercase();
    if low.starts_with("http://") || low.starts_with("https://") {
        return tauri::Url::parse(t).ok().map(|u| u.to_string());
    }
    let local = ["localhost", "127.0.0.1", "[::1]", "0.0.0.0"];
    if local.iter().any(|h| low == *h || low.starts_with(&format!("{h}:")) || low.starts_with(&format!("{h}/"))) {
        return tauri::Url::parse(&format!("http://{}", t.replacen("0.0.0.0", "localhost", 1))).ok().map(|u| u.to_string());
    }
    // "example.com" or "example.com/x": a dot, no spaces, no backslash, not a file here.
    if !t.contains(' ') && !t.contains('\\') && t.contains('.') && !Path::new(t).exists() && !t.starts_with('.') {
        let host = t.split('/').next().unwrap_or_default();
        let tld = host.rsplit('.').next().unwrap_or_default();
        if host.contains('.') && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()) && !is_file_ext(tld) {
            return tauri::Url::parse(&format!("https://{t}")).ok().map(|u| u.to_string());
        }
    }
    None
}

fn is_file_ext(ext: &str) -> bool {
    matches!(
        ext.to_lowercase().as_str(),
        "md" | "txt" | "ts" | "js" | "rs" | "py" | "json" | "html" | "htm" | "css" | "csv" | "pdf" | "png" | "jpg" | "jpeg" | "svg"
            | "gif" | "toml" | "yaml" | "yml" | "xml" | "log" | "ps1" | "bat" | "cmd" | "sh" | "tsx" | "jsx" | "mjs" | "cs" | "java"
            | "go" | "c" | "h" | "cpp" | "hpp" | "sql" | "ini" | "cfg" | "vue" | "svelte" | "php" | "rb" | "lock" | "env"
    )
}

/// A file path from what the chat or the user wrote: absolute, "~\…", or
/// relative to the chat's folder (Modalità terminale), else to the home.
pub fn resolve_path(app: &AppHandle, target: &str) -> PathBuf {
    let t = target.trim().trim_matches('`').trim_matches('"');
    let t = t.strip_prefix("file:///").map(|p| p.replace("%20", " ")).unwrap_or_else(|| t.to_string());
    let home = std::env::var("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    if let Some(rest) = t.strip_prefix("~\\").or_else(|| t.strip_prefix("~/")) {
        return home.join(rest);
    }
    let p = PathBuf::from(&t);
    if p.is_absolute() {
        return p;
    }
    let base = crate::workdir::root(app).unwrap_or(home);
    base.join(p)
}

fn ext_of(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Files the browser draws better than we do.
fn browser_file(path: &Path) -> bool {
    matches!(ext_of(path).as_str(), "html" | "htm" | "pdf" | "svg" | "xhtml")
}

fn file_url(path: &Path) -> Option<tauri::Url> {
    tauri::Url::from_file_path(path).ok()
}

fn file_title(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string())
}

// ── Opening ──────────────────────────────────────────────────────────────────

/// How `open` picks the tab.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// The tab already showing it, else a new one.
    Reuse,
    /// A new tab, always.
    NewTab,
    /// The active web tab navigates (the chat's preview_open), else a new one.
    Active,
}

/// Opens a file or an address in the preview. `reveal`: the window shows
/// (the user asked); else it shows only when already open, and a closed
/// Anteprima stays closed: the tab loads in the hidden window. `focus`: in
/// front of the other windows (a click), or not (a file the chat edited).
pub fn open(app: &AppHandle, target: &str, place: Place, focus: bool, reveal: bool) -> Result<u32, String> {
    let target = target.trim();
    if target.is_empty() {
        return Err(t("Scrivi un indirizzo o il percorso di un file.").into());
    }
    let (kind, full, title, browser) = if let Some(url) = as_url(target) {
        ("web", url.clone(), url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string(), true)
    } else {
        let path = resolve_path(app, target);
        if !path.exists() {
            return Err(tf("Non trovo «{p}».", &[("p", &path.display().to_string())]));
        }
        if path.is_dir() {
            return Err(tf("«{p}» è una cartella: l'anteprima mostra file e pagine web.", &[("p", &path.display().to_string())]));
        }
        let browser = browser_file(&path);
        ("file", path.display().to_string(), file_title(&path), browser)
    };
    let owner = owner_now();
    let id = {
        let mut s = state();
        let current = active_for(&s, &owner);
        let same = s.tabs.iter().find(|tb| tb.owner == owner && tb.kind == kind && tb.target.eq_ignore_ascii_case(&full)).map(|tb| tb.id);
        let active_web = s.tabs.iter().find(|tb| tb.id == current && tb.kind == "web").map(|tb| tb.id);
        match (place, same, active_web) {
            (Place::Reuse, Some(id), _) => {
                set_active_for(&mut s, &owner, id);
                id
            }
            (Place::Active, _, Some(id)) if kind == "web" => {
                if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id) {
                    tb.target = full.clone();
                    tb.title = title.clone();
                    tb.loading = true;
                }
                set_active_for(&mut s, &owner, id);
                drop(s);
                navigate_web(app, id, &full);
                id
            }
            _ => {
                let id = s.next;
                s.next += 1;
                s.tabs.push(Tab { id, kind, target: full.clone(), title, browser, loading: browser, errors: 0, owner: owner.clone(), chrome: None, ours: true });
                set_active_for(&mut s, &owner, id);
                // Too many in this conversation: its oldest that is not this one goes.
                if s.tabs.iter().filter(|tb| tb.owner == owner).count() > MAX_TABS {
                    if let Some(pos) = s.tabs.iter().position(|tb| tb.id != id && tb.owner == owner) {
                        let gone = s.tabs.remove(pos);
                        s.console.remove(&gone.id);
                        s.net.remove(&gone.id);
                        close_web(app, gone.id);
                    }
                }
                id
            }
        }
    };
    state().used.insert(owner.clone(), id);
    // Another conversation's tab (its turn goes on while the user looks at
    // this one): it loads out of sight, the Anteprima stays as it is.
    let on_screen = owner == state().scope;
    if on_screen && (reveal || is_open(app)) {
        show(app, focus)?;
    } else if !is_open(app) {
        bg_window(app)?;
    }
    sync(app);
    emit_tabs(app);
    Ok(id)
}

/// The preview is open: its page exists, in its own window or in the island's.
pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview(UI).is_some()
}

/// The window the Anteprima is drawn in (its own, or the island's when
/// docked), as a raw handle: the owner of a site's question (preview_page.rs).
pub fn shown_hwnd(app: &AppHandle) -> Option<isize> {
    if !is_open(app) {
        return None;
    }
    host(app)?.hwnd().ok().map(|h| h.0 as isize)
}

/// Docked: the page lives in the island's window, as the panel on its right.
fn docked_now(app: &AppHandle) -> bool {
    is_open(app) && app.get_window(LABEL).is_none()
}

/// The window that holds the page and its browsers.
fn host(app: &AppHandle) -> Option<tauri::Window> {
    if let Some(w) = app.get_window(LABEL) {
        return Some(w);
    }
    if is_open(app) {
        return dock_window(app);
    }
    // Closed: the hidden window, when the chat is using tabs.
    app.get_window(BG)
}

fn docked_setting(app: &AppHandle) -> bool {
    app.try_state::<crate::Shared>().map(|sh| sh.settings.lock().unwrap().preview_docked).unwrap_or(false)
}

/// The chat's own window when the chat is popped out (popout.ts, lib.rs
/// popout_window): the docked preview goes there, beside it, as in the island.
static DOCK_IN: Mutex<Option<String>> = Mutex::new(None);

/// Where the docked preview lives: beside the chat, wherever the chat is.
fn dock_window(app: &AppHandle) -> Option<tauri::Window> {
    let away = DOCK_IN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(w) = away.and_then(|label| app.get_window(&label)) {
        return Some(w);
    }
    crate::island::window(app)
}

/// The chat went into the window `label`, or came back to the island (None):
/// a docked preview goes with it, hidden until the new place tells where its
/// panel is (preview_pane).
pub fn chat_dock(app: &AppHandle, label: Option<String>) {
    {
        let mut d = DOCK_IN.lock().unwrap_or_else(|e| e.into_inner());
        if *d == label {
            return;
        }
        *d = label;
    }
    if !docked_now(app) {
        return;
    }
    // Made again there rather than moved (Webview::reparent): a moved page
    // went under the window's own page, there but not seen. The tabs stay.
    let to = dock_window(app).map(|w| w.label().to_string()).unwrap_or_default();
    crate::log::line(format!("anteprima: rifatta in {to}"));
    reopen(app.clone());
}

/// The window that is about to close holds the docked preview: back to the island first.
pub fn window_closing(app: &AppHandle, label: &str) {
    let here = DOCK_IN.lock().unwrap_or_else(|e| e.into_inner()).as_deref() == Some(label);
    if here {
        chat_dock(app, None);
    }
}

/// Closed and made again (the other kind chosen): the new page only once the
/// old one is gone, or its label would still be taken and nothing opened.
fn reopen(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        close_window(&app);
        for _ in 0..60 {
            if !is_open(&app) {
                break;
            }
            let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_millis(50))).await;
        }
        if let Err(e) = show(&app, false) {
            crate::log::line(format!("anteprima: {e}"));
        }
        sync(&app);
        emit_tabs(&app);
    });
}

/// Opens the preview: its window, or (docked) the panel inside the island,
/// made the first time and kept until closed.
pub fn show(app: &AppHandle, focus: bool) -> Result<(), String> {
    let docked = docked_setting(app);
    // The other kind was chosen meanwhile: made again (the tabs stay in STATE).
    if is_open(app) && docked_now(app) != docked {
        reopen(app.clone());
        return Ok(());
    }
    if is_open(app) {
        if docked {
            let _ = app.emit_to(crate::island::WINDOW_LABEL, "preview-docked", true);
        } else if let Some(win) = app.get_window(LABEL) {
            let _ = win.unminimize();
            let _ = win.show();
            if focus {
                let _ = win.set_focus();
            }
        }
        return Ok(());
    }
    let mut ui = WebviewBuilder::new(UI, crate::page_url(app, "anteprima.html"))
        .additional_browser_args(crate::BROWSER_ARGS)
        // Files dropped on the page open in a tab (src/preview/main.ts, drop.rs).
        .disable_drag_drop_handler()
        // A panel beside the chat must not take the keys from its field.
        .focused(focus && !docked);
    if let Some(dir) = crate::webview_dir() {
        ui = ui.data_directory(dir);
    }
    let page = if docked {
        // A panel of the island (island.ts places it): its window holds the page
        // and the browsers, shown where the island says, hidden while it is closed.
        // Beside the chat: in the island, or in the chat's own window.
        let win = dock_window(app).ok_or_else(|| t("L'isola non c'è.").to_string())?;
        {
            let mut s = state();
            s.origin = (0.0, 0.0);
            s.shown = false;
        }
        let page = win.add_child(ui, tauri::LogicalPosition::new(0.0, 0.0), tauri::LogicalSize::new(1.0, 1.0)).map_err(|e| e.to_string())?;
        let _ = page.hide();
        let _ = app.emit_to(crate::island::WINDOW_LABEL, "preview-docked", true);
        page
    } else {
        crate::island::keep_settings_above(app, false);
        let win = tauri::window::WindowBuilder::new(app, LABEL)
            .title(t("Anteprima — EasyIsland"))
            .theme(Some(tauri::Theme::Dark))
            .inner_size(1180.0, 820.0)
            .min_inner_size(560.0, 420.0)
            .resizable(true)
            .focused(focus)
            .center()
            .build()
            .map_err(|e| e.to_string())?;
        {
            let mut s = state();
            s.origin = (0.0, 0.0);
            s.shown = true;
        }
        let size = win.inner_size().map_err(|e| e.to_string())?.to_logical::<f64>(win.scale_factor().unwrap_or(1.0));
        win.add_child(ui.auto_resize(), tauri::LogicalPosition::new(0.0, 0.0), size).map_err(|e| e.to_string())?
    };
    // Dropped files reach the page as HTML5 drops; their paths come from here (drop.rs).
    crate::drop::install_on(app, &page, UI);
    // The pages the chat used while it was closed come here as they are.
    if let Some(bg) = app.get_window(BG) {
        bring_bg(app, &bg);
    }
    watch(app.clone());
    Ok(())
}

/// Impostazioni → Chat → Anteprima changed while it is open: turned off it
/// closes, moved (island / window) it opens again the new way, same tabs.
/// Off the main thread: a save runs there, and making a webview there hangs.
pub fn settings_changed(app: &AppHandle, settings: &crate::settings::Settings) {
    if !is_open(app) {
        return;
    }
    let (on, docked) = (settings.chat_preview, settings.preview_docked);
    if on && docked_now(app) == docked {
        return;
    }
    if on {
        reopen(app.clone());
    } else {
        close_window(app);
    }
}

/// Docked: where the island draws the panel (logical px of its window); a
/// zero width hides the page and its browsers (island closed, other view).
pub fn pane(app: &AppHandle, x: f64, y: f64, w: f64, h: f64) {
    if !docked_now(app) {
        return;
    }
    let Some(page) = app.get_webview(UI) else { return };
    let visible = w > 1.0 && h > 1.0;
    {
        let mut s = state();
        s.origin = (x, y);
        s.shown = visible;
    }
    if visible {
        let _ = page.set_bounds(tauri::Rect { position: tauri::LogicalPosition::new(x, y).into(), size: tauri::LogicalSize::new(w, h).into() });
        let _ = page.show();
    } else {
        let _ = page.hide();
    }
    sync(app);
}

pub fn select(app: &AppHandle, id: u32) {
    {
        let mut s = state();
        if let Some(owner) = s.tabs.iter().find(|tb| tb.id == id).map(|tb| tb.owner.clone()) {
            set_active_for(&mut s, &owner, id);
        }
    }
    sync(app);
    emit_tabs(app);
}

pub fn close_tab(app: &AppHandle, id: u32) {
    {
        let mut s = state();
        let Some(pos) = s.tabs.iter().position(|tb| tb.id == id) else { return };
        let gone = s.tabs.remove(pos);
        s.console.remove(&id);
        s.net.remove(&id);
        if let Some(c) = gone.chrome {
            let ours = gone.ours;
            tauri::async_runtime::spawn(async move { crate::chrome::release(c, ours).await });
        }
        if active_for(&s, &gone.owner) == id {
            // The next of the same conversation, else the one before.
            let same: Vec<(usize, u32)> = s.tabs.iter().enumerate().filter(|(_, tb)| tb.owner == gone.owner).map(|(i, tb)| (i, tb.id)).collect();
            let next = same.iter().find(|(i, _)| *i >= pos).or(same.last()).map(|(_, id)| *id).unwrap_or(0);
            set_active_for(&mut s, &gone.owner, next);
        }
    }
    close_web(app, id);
    sync(app);
    emit_tabs(app);
}

fn close_web(app: &AppHandle, id: u32) {
    if let Some(w) = app.get_webview(&web_label(id)) {
        let _ = w.close();
    }
    crate::preview_page::forget(app, id);
    crate::logins::forget(id);
}

// ── For the saved logins (logins.rs) ─────────────────────────────────────────

/// When a tool last touched each tab's page: clicks, keys, fields.
static DRIVEN: LazyLock<Mutex<HashMap<u32, std::time::Instant>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn drive(id: u32) {
    DRIVEN.lock().unwrap_or_else(|e| e.into_inner()).insert(id, std::time::Instant::now());
}

/// A tool is using the tab now: what happens in the page may not be the user's doing.
pub(crate) fn driven(id: u32) -> bool {
    DRIVEN.lock().unwrap_or_else(|e| e.into_inner()).get(&id).is_some_and(|at| at.elapsed() < Duration::from_secs(3))
}

/// Whether the tab's page is loading; None when the tab has no page now.
pub(crate) fn loading(app: &AppHandle, id: u32) -> Option<bool> {
    app.get_webview(&web_label(id))?;
    state().tabs.iter().find(|tb| tb.id == id).map(|tb| tb.loading)
}

/// `script` in one of the page's script worlds (its execution context): its value.
/// Never makes the page again when it is closed.
pub(crate) async fn eval_in(app: &AppHandle, id: u32, ctx: i64, script: &str) -> Result<Value, String> {
    loading(app, id).ok_or("closed")?;
    let v = cdp_on(app, id, "Runtime.evaluate", json!({ "expression": script, "contextId": ctx, "returnByValue": true })).await?;
    if v.get("exceptionDetails").is_some() {
        return Err("exception".into());
    }
    Ok(v.pointer("/result/value").cloned().unwrap_or(Value::Null))
}

pub(crate) fn offers_changed(app: &AppHandle) {
    emit_tabs(app);
}

/// The page's content area, in logical pixels of the window.
pub fn layout(app: &AppHandle, x: f64, y: f64, w: f64, h: f64, covered: bool) {
    {
        let mut s = state();
        s.rect = Rect { x, y, w: w.max(0.0), h: h.max(0.0) };
        s.covered = covered;
    }
    sync(app);
}

/// Back, forward, reload, or a new address for a web tab.
pub fn nav(app: &AppHandle, id: u32, action: &str) -> Result<(), String> {
    let tab = state().tabs.iter().find(|tb| tb.id == id).cloned().ok_or_else(|| t("Scheda chiusa.").to_string())?;
    if let Some(c) = tab.chrome {
        let (method, params) = match action {
            "back" => ("Runtime.evaluate", json!({ "expression": "history.back()" })),
            "forward" => ("Runtime.evaluate", json!({ "expression": "history.forward()" })),
            "reload" => ("Page.reload", json!({})),
            target => ("Page.navigate", json!({ "url": as_url(target).ok_or_else(|| t("Non è un indirizzo web.").to_string())? })),
        };
        tauri::async_runtime::spawn(async move {
            let _ = crate::chrome::cdp(c, method, params).await;
        });
        return Ok(());
    }
    let label = web_label(id);
    match action {
        "back" | "forward" => {
            let w = app.get_webview(&label).ok_or_else(|| t("Questa scheda non ha una pagina web.").to_string())?;
            let _ = w.eval(if action == "back" { "history.back()" } else { "history.forward()" });
        }
        "reload" => {
            if let Some(w) = app.get_webview(&label) {
                let _ = w.reload();
            } else {
                let _ = app.emit_to(UI, "preview-file", tab.target.clone());
            }
        }
        target => {
            if tab.kind == "web" {
                let url = as_url(target).ok_or_else(|| t("Non è un indirizzo web.").to_string())?;
                {
                    let mut s = state();
                    if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id) {
                        tb.target = url.clone();
                        tb.loading = true;
                    }
                }
                navigate_web(app, id, &url);
                emit_tabs(app);
            } else {
                open(app, target, Place::Reuse, true, is_open(app))?;
            }
        }
    }
    Ok(())
}

fn navigate_web(app: &AppHandle, id: u32, url: &str) {
    match (app.get_webview(&web_label(id)), tauri::Url::parse(url)) {
        (Some(w), Ok(u)) => {
            let _ = w.navigate(u);
        }
        // No page now (closed, gone unused): made there at the next tool (web_of).
        (None, Ok(_)) => {
            if let Some(tb) = state().tabs.iter_mut().find(|tb| tb.id == id && tb.kind == "web") {
                tb.target = url.to_string();
            }
        }
        _ => {}
    }
}

pub fn set_view(app: &AppHandle, preset: &str, width: u32, height: u32, scheme: &str, zoom: &str) {
    {
        let mut s = state();
        if matches!(zoom, "fit" | "100" | "orig") {
            s.view.zoom = zoom.to_string();
        }
        let (w, h) = match preset {
            "desktop" => (1280, 800),
            "tablet" => (768, 1024),
            "mobile" => (375, 812),
            "custom" => (width.clamp(200, 3840), height.clamp(200, 2400)),
            _ => (0, 0),
        };
        s.view.preset = if w == 0 { "fit".into() } else { preset.to_string() };
        s.view.width = w;
        s.view.height = h;
        if matches!(scheme, "" | "light" | "dark") {
            s.view.scheme = scheme.to_string();
        }
    }
    let ids: Vec<u32> = state().tabs.iter().map(|tb| tb.id).collect();
    for id in ids {
        if let Some(w) = app.get_webview(&web_label(id)) {
            emulate(&w);
        }
    }
    sync(app);
    emit_tabs(app);
}

// ── The browser layer ────────────────────────────────────────────────────────

/// Places the active tab's browser on the content area (making it the first
/// time), hides the others. Called after every change, from several threads:
/// one at a time (16 Nov 2026: two at once both found no browser and the
/// second failed with «a webview with label anteprima-web-N already exists»,
/// 23 times on the laptop). A call while one runs is not lost: the running one
/// goes round once more. No lock held: a call from inside cannot hang, and the
/// rounds are counted: one that always asks for another cannot spin.
fn sync(app: &AppHandle) {
    use std::sync::atomic::Ordering::SeqCst;
    static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static AGAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    AGAIN.store(true, SeqCst);
    for _ in 0..4 {
        if RUNNING.swap(true, SeqCst) {
            return;
        }
        let mut rounds = 0;
        while rounds < 4 && AGAIN.swap(false, SeqCst) {
            sync_once(app);
            rounds += 1;
        }
        RUNNING.store(false, SeqCst);
        // Asked while it was finishing: round again, unless another call took it.
        if !AGAIN.load(SeqCst) {
            return;
        }
    }
}

fn sync_once(app: &AppHandle) {
    let Some(win) = host(app) else { return };
    let (tabs, active, rect, covered, view, origin, shown) = {
        let s = state();
        (s.tabs.clone(), s.active, s.rect, s.covered, s.view.clone(), s.origin, s.shown)
    };
    let rect = Rect { x: rect.x + origin.0, y: rect.y + origin.1, ..rect };
    // The hidden window: all of it, as if in sight.
    let (rect, covered, shown) = if win.label() == BG { (Rect { x: 0.0, y: 0.0, w: BG_SIZE.0, h: BG_SIZE.1 }, false, true) } else { (rect, covered, shown) };
    let _one = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    let mut woke = false;
    for tb in &tabs {
        let label = web_label(tb.id);
        let wanted = shown && tb.id == active && tb.browser && rect.w > 1.0 && rect.h > 1.0;
        let existing = app.get_webview(&label);
        if !wanted {
            if let Some(w) = existing {
                let _ = w.hide();
                HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).entry(tb.id).or_insert_with(std::time::Instant::now);
            }
            continue;
        }
        HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).remove(&tb.id);
        // In sight again: WebView2 wakes a paused page by itself when it shows.
        if ASLEEP.lock().unwrap_or_else(|e| e.into_inner()).remove(&tb.id) {
            woke = true;
        }
        let (x, y, w, h, zoom) = frame(rect, &view, win.scale_factor().unwrap_or(1.0));
        // An integration's page (custom_view.rs) is made for the island's card,
        // not for a desktop: «Adatta» shrank it to a quarter in the panel (30 Nov 2026).
        let zoom = if view.zoom == "fit" && view.width == 0 && tb.target.starts_with(crate::custom_view::ORIGIN) { 1.0 } else { zoom };
        let webview = match existing {
            Some(w) => w,
            None => match make_web(app, &win, tb, (x, y, w, h)) {
                Ok(w) => w,
                Err(e) => {
                    crate::log::line(format!("anteprima: browser non creato: {e}"));
                    continue;
                }
            },
        };
        let _ = webview.set_bounds(tauri::Rect { position: tauri::LogicalPosition::new(x, y).into(), size: tauri::LogicalSize::new(w, h).into() });
        let _ = webview.set_zoom(zoom);
        if covered {
            let _ = webview.hide();
        } else {
            let _ = webview.show();
        }
    }
    drop(_one);
    if woke {
        emit_tabs(app);
    }
}

/// Where the browser goes inside the content area: all of it, or the chosen
/// device size scaled down to fit, centred.
fn fit(r: Rect, v: &View) -> (f64, f64, f64, f64) {
    if v.width == 0 || v.height == 0 {
        return (r.x, r.y, r.w, r.h);
    }
    let pad = 12.0;
    let scale = ((r.w - pad * 2.0) / v.width as f64).min((r.h - pad * 2.0) / v.height as f64).min(1.0).max(0.1);
    let (w, h) = (v.width as f64 * scale, v.height as f64 * scale);
    (r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h)
}

fn make_web(app: &AppHandle, win: &tauri::Window, tab: &Tab, bounds: (f64, f64, f64, f64)) -> Result<Webview, String> {
    let url = if tab.kind == "web" {
        tauri::Url::parse(&tab.target).map_err(|e| e.to_string())?
    } else {
        file_url(Path::new(&tab.target)).ok_or_else(|| t("Percorso non valido.").to_string())?
    };
    let id = tab.id;
    let mut b = WebviewBuilder::new(web_label(id), WebviewUrl::External(url))
        .additional_browser_args(crate::BROWSER_ARGS)
        // A page's own drops (an upload field) stay the page's.
        .disable_drag_drop_handler()
        // wry gives a new page the keyboard unless told not to: each page a chat
        // opened, even in the hidden window, took it from the field the user was
        // writing in (Edoardo, 21 Dec 2026).
        .focused(false)
        .on_navigation(|u| matches!(u.scheme(), "http" | "https" | "file" | "about" | "data" | "blob"))
        .on_page_load(move |w, payload| {
            let loading = matches!(payload.event(), tauri::webview::PageLoadEvent::Started);
            let url = payload.url().to_string();
            {
                let mut s = state();
                if loading {
                    s.console.entry(id).or_default().clear();
                    s.net.entry(id).or_default().clear();
                }
                if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id) {
                    tb.loading = loading;
                    if tb.kind == "web" && url.starts_with("http") {
                        tb.target = url;
                    }
                    if loading {
                        tb.errors = 0;
                    }
                }
            }
            if !loading {
                emulate(&w);
            }
            if let Some(app) = APP.get() {
                emit_tabs(app);
            }
        })
        .on_document_title_changed(move |_, title| {
            let title = title.trim().to_string();
            if title.is_empty() {
                return;
            }
            {
                let mut s = state();
                if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id && tb.kind == "web") {
                    tb.title = title.chars().take(80).collect();
                }
            }
            if let Some(app) = APP.get() {
                emit_tabs(app);
            }
        })
        // A link with target=_blank opens in a new tab; window.open gets a
        // window of its own (OPEN_AS_WINDOW gives it a size).
        .initialization_script_for_all_frames(OPEN_AS_WINDOW)
        .on_new_window(|url, features| new_window(url, features));
    if let Some(dir) = crate::webview_dir() {
        b = b.data_directory(dir);
    }
    let w = win
        .add_child(b, tauri::LogicalPosition::new(bounds.0, bounds.1), tauri::LogicalSize::new(bounds.2, bounds.3))
        .map_err(|e| e.to_string())?;
    devtools_and_console(&w, id);
    shortcuts(&w);
    no_autofill(&w);
    start_sleeping(app);
    crate::preview_page::install(&w, id);
    let _ = app;
    Ok(w)
}

// ── Popups (window.open) ─────────────────────────────────────────────────────

/// Label prefix of the popups a page opens: not in the capabilities, so they
/// never reach EasyIsland's commands, like the tabs' browsers.
const POPUP: &str = "anteprima-popup-";

/// Popups open at once: a page that calls window.open in a loop gets no more
/// (review of 16 Nov 2026); a sign-in needs one or two.
const MAX_POPUPS: usize = 5;

/// In every frame of a tab or popup: `window.open` without a size gets one, so
/// it is a popup window (`is_popup`) and the page has its window and
/// `window.opener`, as in a browser. Before (10 Dec 2026, on the laptop, an
/// iDRAC) it became a tab: the page got `null`, as with popups blocked.
/// `_self`, `_parent`, `_top` stay where they are; links are not touched.
const OPEN_AS_WINDOW: &str = r#"(() => {
  const open = window.open;
  if (typeof open !== "function" || open.__ei) return;
  const wrapped = function (url, name, features) {
    const n = typeof name === "string" ? name.toLowerCase() : "";
    let f = typeof features === "string" ? features : "";
    if (n !== "_self" && n !== "_parent" && n !== "_top" && !/(^|,)\s*(width|height|innerwidth|innerheight)\s*=/i.test(f)) {
      const w = Math.round(Math.min(1280, (screen.availWidth || 1280) * 0.8));
      const h = Math.round(Math.min(900, (screen.availHeight || 900) * 0.8));
      f = (f ? f + "," : "") + "width=" + w + ",height=" + h;
    }
    return open.call(this, url, name, f);
  };
  wrapped.__ei = true;
  window.open = wrapped;
})();"#;

/// Popup or tab: a popup is what a page opens with `window.open` giving a
/// size (sign-in with Google/Microsoft, payment pages, "open in a window") or
/// a blank page it then writes into. A plain link with target=_blank has
/// neither and opens in a new tab, as before.
fn is_popup(url: &str, sized: bool) -> bool {
    sized || url.is_empty() || url == "about:blank"
}

/// WebView2 asks for a new window (from a tab's browser or from a popup).
/// Runs on the main thread (wry dispatches it after the event), where the
/// popup window can be built; nothing here emits.
fn new_window(url: tauri::Url, features: tauri::webview::NewWindowFeatures) -> tauri::webview::NewWindowResponse<tauri::Wry> {
    let target = url.to_string();
    let Some(app) = APP.get().cloned() else {
        return tauri::webview::NewWindowResponse::Deny;
    };
    if !is_popup(&target, features.size().is_some()) {
        std::thread::spawn(move || {
            // A page of a closed Anteprima opens its tab behind too.
            let reveal = is_open(&app);
            let _ = open(&app, &target, Place::NewTab, reveal, reveal);
        });
        return tauri::webview::NewWindowResponse::Deny;
    }
    let open_now = app.webview_windows().keys().filter(|l| l.starts_with(POPUP)).count();
    if open_now >= MAX_POPUPS {
        crate::log::line(format!("anteprima: popup rifiutato, già {open_now} aperti ({})", url.host_str().unwrap_or(url.scheme())));
        return tauri::webview::NewWindowResponse::Deny;
    }
    match make_popup(&app, &url, features) {
        Ok(window) => tauri::webview::NewWindowResponse::Create { window },
        Err(e) => {
            crate::log::line(format!("anteprima: popup non aperto: {e}"));
            tauri::webview::NewWindowResponse::Deny
        }
    }
}

/// The popup: a window of its own owned by the Anteprima's (above it, closed
/// with it), with the opener's WebView2 environment, so the same cookies and
/// sign-ins, and `window.opener` kept (WebView2's SetNewWindow). The page
/// loads the URL itself; `window.close()` destroys it (wry).
fn make_popup(app: &AppHandle, url: &tauri::Url, features: tauri::webview::NewWindowFeatures) -> Result<tauri::WebviewWindow, String> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let label = format!("{POPUP}{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let (w, h) = features.size().map(|s| (s.width.max(200.0), s.height.max(150.0))).unwrap_or((520.0, 640.0));
    let place = features.position().is_none();
    let mut b = tauri::WebviewWindowBuilder::new(app, &label, WebviewUrl::External("about:blank".parse::<tauri::Url>().map_err(|e| e.to_string())?))
        .title(t("Anteprima"))
        .inner_size(w, h)
        .min_inner_size(200.0, 150.0)
        .resizable(true)
        .decorations(true)
        .skip_taskbar(false)
        .window_features(features)
        .disable_drag_drop_handler()
        .on_navigation(|u| matches!(u.scheme(), "http" | "https" | "about" | "data" | "blob"))
        .initialization_script_for_all_frames(OPEN_AS_WINDOW)
        .on_new_window(|url, features| new_window(url, features))
        .on_document_title_changed(|w, title| {
            let title: String = title.trim().chars().take(120).collect();
            if !title.is_empty() && title != "about:blank" {
                let _ = w.set_title(&title);
            }
        });
    if let Some(owner) = host(app) {
        if let Ok(hwnd) = owner.hwnd() {
            b = b.owner_raw(hwnd);
        }
        // No position from the page: centred on the Anteprima.
        if place {
            if let (Ok(pos), Ok(size), Ok(scale)) = (owner.outer_position(), owner.outer_size(), owner.scale_factor()) {
                let (ox, oy) = (pos.x as f64 / scale, pos.y as f64 / scale);
                let (ow, oh) = (size.width as f64 / scale, size.height as f64 / scale);
                b = b.position(ox + ((ow - w) / 2.0).max(0.0), oy + ((oh - h) / 2.0).max(0.0));
            }
        }
    } else if place {
        b = b.center();
    }
    let window = b.build().map_err(|e| e.to_string())?;
    // Only the site's name in the log: a sign-in URL carries codes and tokens.
    crate::log::line(format!("anteprima: popup aperto ({}) {}", label, url.host_str().unwrap_or(url.scheme())));
    Ok(window)
}

// ── WebView2: DevTools protocol ──────────────────────────────────────────────

use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use webview2_com::{CallDevToolsProtocolMethodCompletedHandler, DevToolsProtocolEventReceivedEventHandler};
use windows_core_wv2::HSTRING;

/// One DevTools protocol call; the answer (JSON) to `done`, on WebView2's thread.
pub(crate) fn cdp(core: &ICoreWebView2, method: &str, params: &Value, done: impl FnOnce(Result<String, String>) + 'static) {
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |hr, json| {
        done(hr.map(|_| json).map_err(|e| e.message().to_string()));
        Ok(())
    }));
    let r = unsafe { core.CallDevToolsProtocolMethod(&HSTRING::from(method), &HSTRING::from(params.to_string()), &handler) };
    if let Err(e) = r {
        crate::log::line(format!("anteprima: {method}: {e}"));
    }
}

// ── Keys and sleep (ideas of a light WebView2 browser, 30 Nov 2026) ─────────

/// Ctrl+L, Ctrl+T, Ctrl+W and Ctrl+Tab with the keyboard in the page too:
/// WebView2 kept them for itself and the tab strip's shortcuts worked only
/// with the keyboard on the strip. Taken before the page sees them and sent
/// to the Anteprima's page (main.ts `shortcut`), which gets the keyboard for
/// the address. The others (Ctrl+R, F5, Alt+arrows, F12) WebView2 does already.
fn shortcuts(w: &Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_PHYSICAL_KEY_STATUS};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
    let _ = w.with_webview(|pw| unsafe {
        let controller = pw.controller();
        let handler = webview2_com::AcceleratorKeyPressedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            let mut vk = 0u32;
            if args.KeyEventKind(&mut kind).is_err() || args.VirtualKey(&mut vk).is_err() || kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                return Ok(());
            }
            let down = |k: u16| (GetKeyState(k as i32) as u16) & 0x8000 != 0;
            if !down(VK_CONTROL.0) || down(VK_MENU.0) {
                return Ok(());
            }
            let key = match vk {
                0x4C => "l",
                0x54 => "t",
                0x57 => "w",
                0x09 if down(VK_SHIFT.0) => "prev",
                0x09 => "next",
                _ => return Ok(()),
            };
            let _ = args.SetHandled(true);
            // Held down: once, not once per repeat.
            let mut st = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            if args.PhysicalKeyStatus(&mut st).is_ok() && st.WasKeyDown.as_bool() {
                return Ok(());
            }
            if let Some(app) = APP.get() {
                if matches!(key, "l" | "t") {
                    if let Some(ui) = app.get_webview(UI) {
                        let _ = ui.set_focus();
                    }
                }
                let _ = app.emit_to(UI, "preview-key", key);
            }
            Ok(())
        }));
        let mut token = 0i64;
        let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
    });
}

/// WebView2's own list of what was typed in fields (root, mails…) opened
/// over EasyIsland's saved passwords and hid them (Edoardo, 18 Dec 2026):
/// off in the Anteprima, with its own password saving. Ours stays (logins.rs).
fn no_autofill(w: &Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
    use windows_core_wv2::Interface;
    let _ = w.with_webview(|pw| unsafe {
        let Ok(core) = pw.controller().CoreWebView2() else { return };
        let Ok(settings) = core.Settings() else { return };
        if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
            let _ = s4.SetIsGeneralAutofillEnabled(false);
            let _ = s4.SetIsPasswordAutosaveEnabled(false);
        }
    });
}

/// When each tab out of sight was hidden.
static HIDDEN: LazyLock<Mutex<HashMap<u32, std::time::Instant>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Tabs paused by WebView2 (TrySuspend): no timers, no scripts, less memory.
static ASLEEP: LazyLock<Mutex<std::collections::HashSet<u32>>> = LazyLock::new(|| Mutex::new(std::collections::HashSet::new()));
/// A tab out of sight this long is paused.
const SLEEP_AFTER: Duration = Duration::from_secs(5 * 60);

/// Once: every minute, the tabs out of sight for SLEEP_AFTER are paused.
/// WebView2 refuses a page playing sound or holding a lock: it stays awake.
fn start_sleeping(app: &AppHandle) {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        sleep_hidden(&app);
    });
}

fn sleep_hidden(app: &AppHandle) {
    let due: Vec<u32> = {
        let hidden = HIDDEN.lock().unwrap_or_else(|e| e.into_inner());
        let asleep = ASLEEP.lock().unwrap_or_else(|e| e.into_inner());
        hidden.iter().filter(|(id, at)| at.elapsed() >= SLEEP_AFTER && !asleep.contains(id)).map(|(id, _)| *id).collect()
    };
    for id in due {
        let Some(w) = app.get_webview(&web_label(id)) else {
            HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            continue;
        };
        let _ = with_core(&w, move |core| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
            use windows_core_wv2::Interface;
            let Ok(core3) = core.cast::<ICoreWebView2_3>() else { return };
            let done = webview2_com::TrySuspendCompletedHandler::create(Box::new(move |result, ok| {
                // Still out of sight: shown meanwhile, it is awake.
                if result.is_ok() && ok && HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&id) {
                    ASLEEP.lock().unwrap_or_else(|e| e.into_inner()).insert(id);
                    if let Some(app) = APP.get() {
                        emit_tabs(app);
                    }
                }
                Ok(())
            }));
            let _ = core3.TrySuspend(&done);
        });
    }
}

/// A tab out of sight paints nothing, and its screenshot never came (30 Nov
/// 2026, a tab behind the one in sight; so before the pause too). Shown for the
/// capture outside the window's area (a child webview is cut by its window,
/// the user sees nothing), then hidden again (`after_capture`).
async fn paint_for_capture(app: &AppHandle, id: u32) -> bool {
    let hidden = HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&id);
    let covered = { let s = state(); s.covered && s.active == id };
    if !hidden && !covered {
        return false;
    }
    let Some(w) = app.get_webview(&web_label(id)) else { return false };
    let _ = w.set_position(tauri::PhysicalPosition::new(-30000, 0));
    let _ = w.show();
    // A frame or two to paint.
    tokio::time::sleep(Duration::from_millis(250)).await;
    true
}

fn after_capture(app: &AppHandle, id: u32) {
    if let Some(w) = app.get_webview(&web_label(id)) {
        let _ = w.hide();
    }
    // Shown meanwhile (the user picked it): sync puts it back in place.
    sync(app);
}

/// A paused tab a tool is about to use: awake first.
fn wake(w: &Webview, id: u32) {
    if !ASLEEP.lock().unwrap_or_else(|e| e.into_inner()).remove(&id) {
        return;
    }
    let _ = with_core(w, |core| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use windows_core_wv2::Interface;
        if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
            let _ = core3.Resume();
        }
    });
    if let Some(app) = APP.get() {
        emit_tabs(app);
    }
}

fn with_core(w: &Webview, f: impl FnOnce(ICoreWebView2) + Send + 'static) -> Result<(), String> {
    w.with_webview(move |pw| {
        let core = unsafe { pw.controller().CoreWebView2() };
        if let Ok(core) = core {
            f(core);
        }
    })
    .map_err(|e| e.to_string())
}

/// DevTools allowed (the «Strumenti per sviluppatori» button), and the console
/// and page errors collected for the tab.
fn devtools_and_console(w: &Webview, id: u32) {
    let _ = with_core(w, move |core| unsafe {
        if let Ok(settings) = core.Settings() {
            let _ = settings.SetAreDevToolsEnabled(true);
        }
        cdp(&core, "Runtime.enable", &json!({}), |_| {});
        cdp(&core, "Log.enable", &json!({}), |_| {});
        // Bodies kept a while in WebView2's own buffer (20 MB, 5 MB each) for
        // preview_network's `body` and preview_extract; never on disk.
        cdp(&core, "Network.enable", &json!({ "maxTotalBufferSize": 20_000_000, "maxResourceBufferSize": 5_000_000 }), |_| {});
        for event in ["Runtime.consoleAPICalled", "Runtime.exceptionThrown", "Log.entryAdded", "Network.requestWillBeSent", "Network.responseReceived", "Network.loadingFinished", "Network.loadingFailed", "Runtime.bindingCalled"] {
            let Ok(receiver) = core.GetDevToolsProtocolEventReceiver(&HSTRING::from(event)) else { continue };
            let handler = DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut raw = windows_core_wv2::PWSTR::null();
                if args.ParameterObjectAsJson(&mut raw).is_ok() {
                    let json = webview2_com::take_pwstr(raw);
                    if event.starts_with("Network.") {
                        net_event(id, event, &json);
                    } else if event == "Runtime.bindingCalled" {
                        crate::logins::event(id, &json);
                    } else if let Some(line) = console_line(event, &json) {
                        push_console(id, line);
                    }
                }
                Ok(())
            }));
            let mut token = 0i64;
            let _ = receiver.add_DevToolsProtocolEventReceived(&handler, &mut token);
        }
        crate::logins::install(&core);
    });
}

/// A request seen, answered or failed; the last MAX_CONSOLE per tab, no data: URLs.
fn net_event(id: u32, event: &str, json: &str) {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return };
    let str_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let rid = str_of(&v, "requestId");
    let mut s = state();
    let list = s.net.entry(id).or_default();
    match event {
        "Network.requestWillBeSent" => {
            let req = v.get("request").cloned().unwrap_or(Value::Null);
            let url = str_of(&req, "url");
            if url.starts_with("data:") || url.starts_with("blob:") {
                return;
            }
            // A redirect reuses the id: the new address replaces the old one.
            list.retain(|r| r.id != rid);
            list.push(Request { id: rid, method: str_of(&req, "method"), url: url.chars().take(500).collect(), kind: str_of(&v, "type"), at: Some(std::time::Instant::now()), ..Default::default() });
            if list.len() > MAX_CONSOLE {
                let extra = list.len() - MAX_CONSOLE;
                list.drain(..extra);
            }
        }
        "Network.responseReceived" => {
            if let Some(r) = list.iter_mut().find(|r| r.id == rid) {
                r.status = v.get("response").and_then(|x| x.get("status")).and_then(Value::as_u64).unwrap_or(0).min(999) as u16;
                r.mime = v.pointer("/response/mimeType").and_then(Value::as_str).unwrap_or_default().chars().take(80).collect();
            }
        }
        "Network.loadingFinished" => {
            if let Some(r) = list.iter_mut().find(|r| r.id == rid) {
                r.done = true;
            }
        }
        _ => {
            if let Some(r) = list.iter_mut().find(|r| r.id == rid) {
                r.done = true;
                if v.get("canceled").and_then(Value::as_bool).unwrap_or(false) {
                    return;
                }
                r.failed = str_of(&v, "errorText");
                if r.failed.is_empty() {
                    r.failed = "failed".into();
                }
            }
        }
    }
}

/// What the chat is told about the preview in front of a message, when it
/// changed since the last time: the open tabs, the active one, errors.
pub fn hint() -> Option<String> {
    static LAST: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
    let owner = owner_now();
    let app = APP.get()?;
    let open = match app.get_window(LABEL) {
        Some(w) => w.is_visible().unwrap_or(false),
        None => is_open(app) && state().shown,
    };
    let on_screen = owner == state().scope;
    let mine = state().tabs.iter().filter(|tb| tb.owner == owner).count();
    let text = if open && on_screen {
        let s = state();
        match s.tabs.iter().find(|tb| tb.id == s.active) {
            Some(active) => {
                let failed = s.net.get(&active.id).map(|l| l.iter().filter(|r| r.bad()).count()).unwrap_or(0);
                tf("[Anteprima aperta accanto alla chat: {n} schede; attiva la {id} ({kind}) «{title}» — {target}; {e} errori in console, {f} richieste fallite. La puoi usare con gli strumenti preview_* (preview_snapshot per vedere la pagina).]\n\n", &[
                    ("n", &mine.to_string()),
                    ("id", &active.id.to_string()),
                    ("kind", &active.kind),
                    ("title", &active.title),
                    ("target", &active.target),
                    ("e", &active.errors.to_string()),
                    ("f", &failed.to_string()),
                ])
            }
            None => String::new(),
        }
    } else if mine > 0 {
        let n = mine.to_string();
        tf("[Anteprima chiusa: {n} schede aperte dietro, senza finestra; gli strumenti preview_* ci lavorano lo stesso. Non chiedere di aprirla: la apre l'utente se vuole vedere.]\n\n", &[("n", &n)])
    } else {
        String::new()
    };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.iter().any(|(o, t)| *o == owner && *t == text) {
        return None;
    }
    last.retain(|(o, _)| *o != owner);
    last.push((owner, text.clone()));
    if last.len() > 40 {
        last.remove(0);
    }
    (!text.is_empty()).then_some(text)
}

/// A console message, an uncaught error or a browser log entry as one line.
fn console_line(event: &str, json: &str) -> Option<ConsoleLine> {
    let v: Value = serde_json::from_str(json).ok()?;
    let (level, text) = match event {
        "Runtime.consoleAPICalled" => {
            let kind = v.get("type").and_then(Value::as_str).unwrap_or("log");
            let level = match kind {
                "error" | "assert" => "error",
                "warning" => "warn",
                "info" => "info",
                "debug" => "debug",
                _ => "log",
            };
            let parts: Vec<String> = v
                .get("args")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(remote_object).collect())
                .unwrap_or_default();
            (level.to_string(), parts.join(" "))
        }
        "Runtime.exceptionThrown" => {
            let d = v.get("exceptionDetails")?;
            let text = d
                .get("exception")
                .and_then(|e| e.get("description"))
                .and_then(Value::as_str)
                .or_else(|| d.get("text").and_then(Value::as_str))
                .unwrap_or("Errore");
            ("error".to_string(), text.to_string())
        }
        _ => {
            let e = v.get("entry")?;
            let level = match e.get("level").and_then(Value::as_str).unwrap_or("info") {
                "error" => "error",
                "warning" => "warn",
                "verbose" => "debug",
                _ => "info",
            };
            let mut text = e.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            if let Some(url) = e.get("url").and_then(Value::as_str) {
                text = format!("{text} ({url})");
            }
            (level.to_string(), text)
        }
    };
    let at = crate::memory::stamp().chars().skip(11).collect::<String>();
    Some(ConsoleLine { level, text: text.chars().take(4000).collect(), at })
}

fn remote_object(o: &Value) -> String {
    if let Some(v) = o.get("value") {
        return match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
    }
    o.get("description").or_else(|| o.get("unserializableValue")).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn push_console(id: u32, line: ConsoleLine) {
    let error = line.level == "error";
    {
        let mut s = state();
        let list = s.console.entry(id).or_default();
        list.push(line);
        if list.len() > MAX_CONSOLE {
            let extra = list.len() - MAX_CONSOLE;
            list.drain(..extra);
        }
        if error {
            if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id) {
                tb.errors += 1;
            }
        }
    }
    if let Some(app) = APP.get() {
        let _ = app.emit_to(UI, "preview-console", id);
        if error {
            emit_tabs(app);
        }
    }
}

pub fn console(id: u32) -> Vec<ConsoleLine> {
    state().console.get(&id).cloned().unwrap_or_default()
}

pub fn clear_console(app: &AppHandle, id: u32) {
    {
        let mut s = state();
        s.console.remove(&id);
        if let Some(tb) = s.tabs.iter_mut().find(|tb| tb.id == id) {
            tb.errors = 0;
        }
    }
    emit_tabs(app);
}

/// The chosen device size and colour scheme, on one page.
fn emulate(w: &Webview) {
    let view = state().view.clone();
    let _ = with_core(w, move |core| {
        // The page's width comes from the box and the zoom (frame); the phone
        // keeps touch and the mobile flag.
        if view.preset == "mobile" {
            cdp(&core, "Emulation.setDeviceMetricsOverride", &json!({
                "width": 0, "height": 0, "deviceScaleFactor": 0, "mobile": true,
            }), |_| {});
            cdp(&core, "Emulation.setTouchEmulationEnabled", &json!({ "enabled": true }), |_| {});
        } else {
            cdp(&core, "Emulation.clearDeviceMetricsOverride", &json!({}), |_| {});
            cdp(&core, "Emulation.setTouchEmulationEnabled", &json!({ "enabled": false }), |_| {});
        }
        cdp(&core, "Emulation.setEmulatedMedia", &json!({
            "features": [{ "name": "prefers-color-scheme", "value": view.scheme }],
        }), |_| {});
    });
}

pub fn devtools(app: &AppHandle, id: u32) -> Result<(), String> {
    let w = app.get_webview(&web_label(id)).ok_or_else(|| t("Questa scheda non ha una pagina web.").to_string())?;
    with_core(&w, |core| unsafe {
        let _ = core.OpenDevToolsWindow();
    })
}

/// The tab's page (or the preview's own page for a file shown by it) as PNG.
async fn screenshot_of(app: &AppHandle, id: u32) -> Result<Vec<u8>, String> {
    if let Some(c) = chrome_of(id) {
        // A tab behind the user's never sends a frame for the plain capture
        // (it waited 30 s): with the visible part as a clip Chrome draws it.
        let vp = chrome_eval(c, "[scrollX, scrollY, innerWidth, innerHeight]").await?;
        let n: Vec<f64> = serde_json::from_str(&vp).unwrap_or_default();
        let at = |i: usize| n.get(i).copied().unwrap_or(0.0);
        let clip = json!({ "x": at(0), "y": at(1), "width": at(2).max(1.0), "height": at(3).max(1.0), "scale": 1 });
        let v = crate::chrome::cdp(c, "Page.captureScreenshot", json!({ "format": "png", "clip": clip })).await?;
        let data = v.get("data").and_then(Value::as_str).ok_or_else(|| t("Schermata non riuscita.").to_string())?;
        return crate::backup::base64_decode(data).ok_or_else(|| t("Schermata non riuscita.").to_string());
    }
    let browser = state().tabs.iter().any(|tb| tb.id == id && tb.browser);
    let w = if browser { web_of(app, id).await? } else { app.get_webview(UI).ok_or_else(|| t("L'anteprima non è aperta: un file si fotografa solo con l'Anteprima aperta.").to_string())? };
    let (tx, rx) = tokio::sync::oneshot::channel::<Result<String, String>>();
    with_core(&w, move |core| {
        cdp(&core, "Page.captureScreenshot", &json!({ "format": "png" }), move |r| {
            let _ = tx.send(r);
        });
    })?;
    let json = answer_of(id, rx).await??;
    let v: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let data = v.get("data").and_then(Value::as_str).ok_or_else(|| t("Schermata non riuscita.").to_string())?;
    crate::backup::base64_decode(data).ok_or_else(|| t("Schermata non riuscita.").to_string())
}

/// The tabId in the user's Chrome of a tab of ours, if it is one.
fn chrome_of(id: u32) -> Option<i64> {
    state().tabs.iter().find(|tb| tb.id == id).and_then(|tb| tb.chrome)
}

/// A tab of the user's Chrome closed there (chrome.rs): out of the list.
pub fn chrome_gone(tab: i64) {
    state().tabs.retain(|tb| tb.chrome != Some(tab));
}

/// A script on a tab of Chrome: its value as JSON text, as `eval` gives it.
async fn chrome_eval(tab: i64, script: &str) -> Result<String, String> {
    let v = crate::chrome::cdp(tab, "Runtime.evaluate", json!({ "expression": script, "returnByValue": true, "timeout": 14000 })).await?;
    if let Some(e) = v.get("exceptionDetails") {
        let text = e.pointer("/exception/description").or_else(|| e.get("text")).and_then(Value::as_str).unwrap_or("Errore");
        return Err(text.lines().next().unwrap_or_default().to_string());
    }
    Ok(v.pointer("/result/value").map(Value::to_string).unwrap_or_else(|| "null".into()))
}

/// Opens an address in the user's own Chrome for the chat (`browser: chrome`):
/// the conversation's Chrome tab navigates, else a new one behind the user's.
async fn open_chrome(url: &str) -> Result<u32, String> {
    let url = as_url(url).ok_or_else(|| t("In Chrome si aprono solo indirizzi web.").to_string())?;
    let owner = owner_now();
    let reuse = {
        let s = state();
        s.used.get(&owner).and_then(|id| s.tabs.iter().find(|tb| tb.id == *id && tb.chrome.is_some())).map(|tb| (tb.id, tb.chrome.unwrap_or_default()))
    };
    if let Some((id, c)) = reuse {
        crate::chrome::cdp(c, "Page.navigate", json!({ "url": url })).await?;
        if let Some(tb) = state().tabs.iter_mut().find(|tb| tb.id == id) {
            tb.target = url.clone();
        }
        return Ok(id);
    }
    let c = crate::chrome::new_tab(&url).await?;
    let mut s = state();
    let id = s.next;
    s.next += 1;
    let title = url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string();
    s.tabs.push(Tab { id, kind: "web", target: url, title, browser: true, loading: false, errors: 0, owner: owner.clone(), chrome: Some(c), ours: true });
    s.used.insert(owner, id);
    Ok(id)
}

/// The tabs the user gave on Chrome's approval page, as tabs of this conversation.
fn adopt_given() {
    let owner = owner_now();
    let given = crate::chrome::given_tabs();
    let mut s = state();
    for (c, url, title) in given {
        if s.tabs.iter().any(|tb| tb.chrome == Some(c)) || url.starts_with("chrome") {
            continue;
        }
        let id = s.next;
        s.next += 1;
        s.tabs.push(Tab { id, kind: "web", target: url, title, browser: true, loading: false, errors: 0, owner: owner.clone(), chrome: Some(c), ours: false });
    }
}

/// A script on the tab's page; its value as JSON text.
async fn eval(app: &AppHandle, id: u32, script: &str) -> Result<String, String> {
    if let Some(c) = chrome_of(id) {
        return chrome_eval(c, script).await;
    }
    let w = web_of(app, id).await?;
    let (tx, rx) = tokio::sync::oneshot::channel::<String>();
    let tx = Mutex::new(Some(tx));
    w.eval_with_callback(script, move |out| {
        if let Some(tx) = tx.lock().ok().and_then(|mut t| t.take()) {
            let _ = tx.send(out);
        }
    })
    .map_err(|e| e.to_string())?;
    answer_of(id, rx).await
}

/// The page's answer, 15 s at most; a question of the page (confirm, leave
/// the page…) stops every script there until the user answers its card: then
/// at once the ASKING error, which `tool` turns into what to tell the chat.
async fn answer_of<T>(id: u32, mut rx: tokio::sync::oneshot::Receiver<T>) -> Result<T, String> {
    let until = std::time::Instant::now() + Duration::from_secs(15);
    loop {
        match tokio::time::timeout(Duration::from_millis(200), &mut rx).await {
            Ok(Ok(v)) => return Ok(v),
            Ok(Err(_)) => return Err(t("La pagina non ha risposto.").into()),
            Err(_) => {
                if crate::preview_page::waiting(id).is_some() {
                    return Err(format!("{ASKING}{id}"));
                }
                if std::time::Instant::now() >= until {
                    return Err(t("La pagina non ha risposto.").into());
                }
            }
        }
    }
}

/// One DevTools protocol call on the tab's page, waited for: its answer.
async fn cdp_on(app: &AppHandle, id: u32, method: &'static str, params: Value) -> Result<Value, String> {
    if method.starts_with("Input.") {
        drive(id);
    }
    if let Some(c) = chrome_of(id) {
        return crate::chrome::cdp(c, method, params).await;
    }
    let w = web_of(app, id).await?;
    let (tx, rx) = tokio::sync::oneshot::channel::<Result<String, String>>();
    with_core(&w, move |core| {
        cdp(&core, method, &params, move |r| {
            let _ = tx.send(r);
        });
    })?;
    let json = answer_of(id, rx).await??;
    Ok(serde_json::from_str(&json).unwrap_or(Value::Null))
}

/// A script that may wait (fetch, a promise) on the tab's page: its value.
/// eval_with_callback does not wait for promises.
async fn eval_async(app: &AppHandle, id: u32, script: &str) -> Result<Value, String> {
    let v = cdp_on(app, id, "Runtime.evaluate", json!({ "expression": script, "awaitPromise": true, "returnByValue": true, "timeout": 14000 })).await?;
    if let Some(e) = v.get("exceptionDetails") {
        let text = e.pointer("/exception/description").or_else(|| e.get("text")).and_then(Value::as_str).unwrap_or("Errore");
        return Err(text.lines().next().unwrap_or_default().to_string());
    }
    Ok(v.pointer("/result/value").cloned().unwrap_or(Value::Null))
}

// ── Real input (preview_act, preview_scroll): mouse and keyboard as a person ──

/// CDP's modifier bits: Alt 1, Ctrl 2, Meta 4, Shift 8.
fn modifier_bit(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "alt" => Some(1),
        "ctrl" | "control" => Some(2),
        "meta" | "cmd" | "win" => Some(4),
        "shift" => Some(8),
        _ => None,
    }
}

/// A key by name: (key, code, Windows virtual key, text it types).
fn key_of(name: &str) -> Option<(String, String, u32, String)> {
    let k = |key: &str, code: &str, vk: u32, text: &str| Some((key.to_string(), code.to_string(), vk, text.to_string()));
    match name.to_ascii_lowercase().as_str() {
        "enter" | "return" | "invio" => k("Enter", "Enter", 13, "\r"),
        "tab" => k("Tab", "Tab", 9, ""),
        "escape" | "esc" => k("Escape", "Escape", 27, ""),
        "backspace" => k("Backspace", "Backspace", 8, ""),
        "delete" | "del" | "canc" => k("Delete", "Delete", 46, ""),
        "space" | "spazio" => k(" ", "Space", 32, " "),
        "arrowup" | "up" | "su" => k("ArrowUp", "ArrowUp", 38, ""),
        "arrowdown" | "down" | "giu" | "giù" => k("ArrowDown", "ArrowDown", 40, ""),
        "arrowleft" | "left" | "sinistra" => k("ArrowLeft", "ArrowLeft", 37, ""),
        "arrowright" | "right" | "destra" => k("ArrowRight", "ArrowRight", 39, ""),
        "home" => k("Home", "Home", 36, ""),
        "end" => k("End", "End", 35, ""),
        "pageup" => k("PageUp", "PageUp", 33, ""),
        "pagedown" => k("PageDown", "PageDown", 34, ""),
        other => {
            if let Some(n) = other.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=12).contains(n)) {
                let name = format!("F{n}");
                return Some((name.clone(), name, 111 + n, String::new()));
            }
            let mut chars = name.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            let up = c.to_ascii_uppercase();
            let (code, vk) = if up.is_ascii_alphabetic() {
                (format!("Key{up}"), up as u32)
            } else if c.is_ascii_digit() {
                (format!("Digit{c}"), c as u32)
            } else {
                (String::new(), 0)
            };
            Some((c.to_string(), code, vk, c.to_string()))
        }
    }
}

/// "Control+a" → (modifiers, key); None for an unknown key.
fn parse_combo(combo: &str) -> Option<(u32, (String, String, u32, String))> {
    let parts: Vec<&str> = combo.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let (last, mods) = parts.split_last()?;
    let mut bits = 0;
    for m in mods {
        bits |= modifier_bit(m)?;
    }
    let mut key = key_of(last)?;
    // With Ctrl or Alt a letter is a shortcut, not text.
    if bits & 3 != 0 {
        key.3.clear();
    }
    Some((bits, key))
}

async fn press(app: &AppHandle, id: u32, combo: &str) -> Result<(), String> {
    let (mods, (key, code, vk, text)) = parse_combo(combo).ok_or_else(|| tf("Tasto sconosciuto: {k}", &[("k", &combo)]))?;
    let mut down = json!({ "type": if text.is_empty() { "rawKeyDown" } else { "keyDown" }, "modifiers": mods, "key": key, "code": code, "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk });
    if !text.is_empty() {
        down["text"] = json!(text);
        down["unmodifiedText"] = json!(text);
    }
    cdp_on(app, id, "Input.dispatchKeyEvent", down).await?;
    cdp_on(app, id, "Input.dispatchKeyEvent", json!({ "type": "keyUp", "modifiers": mods, "key": key, "code": code, "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk })).await?;
    Ok(())
}

async fn mouse(app: &AppHandle, id: u32, kind: &'static str, x: f64, y: f64, button: &str, clicks: u32) -> Result<(), String> {
    cdp_on(app, id, "Input.dispatchMouseEvent", json!({ "type": kind, "x": x, "y": y, "button": button, "clickCount": clicks, "buttons": if kind == "mousePressed" { 1 } else { 0 } })).await?;
    Ok(())
}

/// Where an element is on the screen (its centre, in CSS pixels of the
/// viewport, after bringing it into view), found like preview_click finds it.
/// With `guard` (a click, a drag) also checked as a person would see it
/// (`__eiHit`): the point is one where it is on top, else no click.
async fn point_of(app: &AppHandle, id: u32, target: &Value, guard: bool) -> Result<(f64, f64, String), String> {
    let act = "(el) => { el.scrollIntoView({block: 'center', inline: 'center'}); const r = el.getBoundingClientRect(); const o = window.__eiOff(el); let x = r.left + r.width / 2, y = r.top + r.height / 2; if (GUARD) { const h = window.__eiHit(el); if (h.why) return { hit: h }; x = h.x; y = h.y; } return [x + o[0], y + o[1], location.href]; }"
        .replace("GUARD", if guard { "true" } else { "false" });
    let (v, frame) = find_eval(app, id, target, &act, false, guard).await?;
    let what = v.get("what").and_then(Value::as_str).unwrap_or_default().to_string();
    if let Some(hit) = v.pointer("/out/hit") {
        return Err(not_clickable(&what, hit));
    }
    let p = v.get("out").and_then(Value::as_array).ok_or_else(|| t("Elemento non trovato nella pagina: se è cambiata (ricaricata, un'altra schermata), guardala di nuovo con preview_snapshot o preview_find.").to_string())?;
    let n = |i: usize| p.get(i).and_then(Value::as_f64).unwrap_or(0.0);
    let (mut x, mut y) = (n(0), n(1));
    // In a frame of another site: where that frame is on the page.
    if frame.is_some() {
        let href = p.get(2).and_then(Value::as_str).unwrap_or_default();
        let off: Value = serde_json::from_str(&eval(app, id, &format!("{FRAMES}window.__eiXOff({})", json!(href))).await?).unwrap_or(Value::Null);
        let o = off.as_array().ok_or_else(|| t("Questo elemento è in una parte della pagina di un altro sito che non trovo sullo schermo: usa preview_click o preview_type.").to_string())?;
        x += o.first().and_then(Value::as_f64).unwrap_or(0.0);
        y += o.get(1).and_then(Value::as_f64).unwrap_or(0.0);
    }
    Ok((x, y, what))
}

/// `body` (an expression using the scripts here) in a frame of another site,
/// numbered `n` (preview_page.rs); null in a frame of the same site as its
/// parent: that one is read with its parent (FRAMES).
fn frame_script(n: u32, body: &str) -> String {
    format!("(() => {{ try {{ if (window.parent !== window && window.parent.document) return null; }} catch (e) {{}} window.__eiX = 'x{n}'; {FRAMES} return {body}; }})()")
}

/// FIND on the tab's page with `act` (a JS function of the element): in the
/// frame of another site its ref names (x2e5), else on the page and, when it
/// has no such element, in those frames. The answer and the frame it was in.
/// An element not there yet, hidden, off or covered is tried again for a
/// moment (17 Dec 2026: one batch in six stopped halfway, often only because
/// the page was still drawing it). `act` runs once: a try that finds nothing
/// or a `hit` has done nothing.
async fn find_eval(app: &AppHandle, id: u32, target: &Value, act: &str, typing: bool, guard: bool) -> Result<(Value, Option<u32>), String> {
    let began = std::time::Instant::now();
    let stops = WAIT_STOPS.load(std::sync::atomic::Ordering::Relaxed);
    loop {
        let (v, frame) = find_once(app, id, target, act, typing, guard).await?;
        let missing = v.get("missing").and_then(Value::as_bool) == Some(true);
        let patience = if missing { FIND_MISSING } else { FIND_BLOCKED };
        let blocked = v.pointer("/out/hit").is_some();
        let stopped = WAIT_STOPS.load(std::sync::atomic::Ordering::Relaxed) != stops;
        if (missing || blocked) && !stopped && began.elapsed() < patience {
            tokio::time::sleep(Duration::from_millis(150)).await;
            continue;
        }
        if missing {
            return Err(v.get("error").and_then(Value::as_str).unwrap_or_default().to_string());
        }
        return Ok((v, frame));
    }
}

/// How long `find_eval` looks for an element that is not there, or that a
/// person could not click yet.
const FIND_MISSING: Duration = Duration::from_millis(3000);
const FIND_BLOCKED: Duration = Duration::from_millis(1500);

/// One try of `find_eval`: an element not found comes back as `missing`.
async fn find_once(app: &AppHandle, id: u32, target: &Value, act: &str, typing: bool, guard: bool) -> Result<(Value, Option<u32>), String> {
    drive(id);
    let call = format!("({FIND})({target}, {act}, {typing}, {guard})");
    let parse = |raw: &str| serde_json::from_str::<Value>(raw).unwrap_or(Value::Null);
    let r = target.get("ref").and_then(Value::as_str).unwrap_or_default().to_string();
    if let Some(n) = crate::preview_page::frame_of_ref(&r) {
        let call2 = call.clone();
        let out = crate::preview_page::eval_frames(app, id, Some(n), move |n| frame_script(n, &call2)).await;
        let v = out.first().map(|(_, raw)| parse(raw)).ok_or_else(|| tf("La parte della pagina con {r} non c'è più: rifai preview_snapshot.", &[("r", &r)]))?;
        if let Some(e) = v.get("error").and_then(Value::as_str) {
            return Err(e.to_string());
        }
        return Ok((v, Some(n)));
    }
    let v = parse(&eval(app, id, &format!("{FRAMES}{call}")).await?);
    if v.get("missing").and_then(Value::as_bool) == Some(true) && r.is_empty() {
        let call2 = call.clone();
        for (n, raw) in crate::preview_page::eval_frames(app, id, None, move |n| frame_script(n, &call2)).await {
            let fv = parse(&raw);
            if fv.get("missing").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            if let Some(e) = fv.get("error").and_then(Value::as_str) {
                return Err(e.to_string());
            }
            return Ok((fv, Some(n)));
        }
    }
    if v.get("missing").and_then(Value::as_bool) == Some(true) {
        return Ok((v, None));
    }
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        return Err(e.to_string());
    }
    Ok((v, None))
}

/// Why a click was not made (`__eiHit`), in words.
fn not_clickable(what: &str, hit: &Value) -> String {
    let what = if what.is_empty() { t("l'elemento").to_string() } else { format!("«{what}»") };
    match hit.get("why").and_then(Value::as_str).unwrap_or_default() {
        "disabled" => tf("Clic non fatto: {w} è disattivato (la pagina non lo fa usare adesso: forse manca un campo da compilare).", &[("w", &what)]),
        "hidden" => tf("Clic non fatto: {w} è nascosto. Guarda la pagina con preview_snapshot: forse va aperto un menu prima.", &[("w", &what)]),
        "offscreen" => tf("Clic non fatto: {w} resta fuori dallo schermo anche scorrendo.", &[("w", &what)]),
        _ => {
            let by = hit.get("by").and_then(Value::as_str).unwrap_or_default();
            tf("Clic non fatto: {w} è coperto da «{b}». Chiudi prima quello (un avviso dei cookie, una finestra) o aspetta che sparisca, poi riprova.", &[("w", &what), ("b", &by)])
        }
    }
}

/// The JS that clicks the element as a person would: only where it is on top.
/// The click itself after the answer: a question of the page (confirm) would
/// stop the script until the user answers it.
const CLICK: &str = "(el) => { el.scrollIntoView({block: 'center', inline: 'center'}); const h = window.__eiHit(el); if (h.why) return { hit: h }; setTimeout(() => el.click(), 0); return 'ok'; }";

/// The element named by ref, selector or text_match in the arguments (prefix
/// "to_" for a drag's end); None when none is given.
fn target_of(args: &Value, prefix: &str) -> Option<Value> {
    let s = |k: &str| args.get(format!("{prefix}{k}")).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let (r, sel, text) = (s("ref"), s("selector"), s("text_match"));
    (!(r.is_empty() && sel.is_empty() && text.is_empty())).then(|| json!({ "ref": r, "selector": sel, "text": text }))
}

/// A point given as x, y (CSS pixels of the viewport, as in preview_screenshot).
fn xy_of(args: &Value, prefix: &str) -> Option<(f64, f64)> {
    let n = |k: &str| args.get(format!("{prefix}{k}")).and_then(Value::as_f64);
    Some((n("x")?, n("y")?))
}

// ── Files ────────────────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    /// text, image, binary, missing, big.
    pub kind: &'static str,
    pub path: String,
    pub name: String,
    pub ext: String,
    pub size: u64,
    pub text: String,
    /// data: URL of an image.
    pub data_url: String,
    /// The text before the chat changed it, when it did.
    pub before: Option<String>,
    /// Last change, seconds since 1970.
    pub modified: u64,
}

pub fn read_file(path: &str) -> FileView {
    let p = PathBuf::from(path);
    let mut out = FileView { path: path.to_string(), name: file_title(&p), ext: ext_of(&p), ..Default::default() };
    let Ok(meta) = std::fs::metadata(&p) else {
        out.kind = "missing";
        return out;
    };
    out.size = meta.len();
    out.modified = meta.modified().ok().and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let image = matches!(out.ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "avif");
    if image {
        if out.size > MAX_IMAGE {
            out.kind = "big";
            return out;
        }
        let mime = match out.ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg".to_string(),
            "ico" => "image/x-icon".to_string(),
            e => format!("image/{e}"),
        };
        return image_view(out, &p, &mime);
    }
    if out.size > MAX_TEXT {
        out.kind = "big";
        return out;
    }
    let Ok(bytes) = std::fs::read(&p) else {
        out.kind = "missing";
        return out;
    };
    // A NUL in the first 8 KB: not text.
    if bytes.iter().take(8192).any(|b| *b == 0) {
        out.kind = "binary";
        return out;
    }
    out.kind = "text";
    out.text = String::from_utf8_lossy(&bytes).into_owned();
    out.before = state().before.get(&key(path)).cloned().filter(|b| *b != out.text);
    out
}

fn image_view(mut out: FileView, p: &Path, mime: &str) -> FileView {
    match std::fs::read(p) {
        Ok(bytes) => {
            out.kind = "image";
            out.data_url = format!("data:{mime};base64,{}", crate::claude::base64_for(&bytes));
        }
        Err(_) => out.kind = "missing",
    }
    out
}

fn key(path: &str) -> String {
    path.replace('/', "\\").to_lowercase()
}

/// The user closed the Anteprima (its ✕, or the chat's button): files the chat
/// edits do not open it again until the user opens something (lib.rs).
static CLOSED_BY_USER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn closed_by_user(closed: bool) {
    CLOSED_BY_USER.store(closed, std::sync::atomic::Ordering::Relaxed);
}

/// «Modalità terminale» is about to change a file (a step of Claude Code or
/// opencode): its text now is the «Modifiche» baseline, and the file opens in
/// the preview when the user wants it.
pub fn touched(path: &str) {
    let Some(app) = APP.get() else { return };
    let full = resolve_path(app, path);
    let k = key(&full.display().to_string());
    {
        let mut s = state();
        if !s.before.contains_key(&k) {
            let text = std::fs::metadata(&full)
                .ok()
                .filter(|m| m.len() <= MAX_TEXT)
                .and_then(|_| std::fs::read(&full).ok())
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default();
            s.before.insert(k, text);
            // A few hundred files at most.
            if s.before.len() > 300 {
                if let Some(first) = s.before.keys().next().cloned() {
                    s.before.remove(&first);
                }
            }
        }
    }
    // By itself only when asked (Impostazioni → Chat), and never after the user
    // closed it, until they open something in it again.
    let wanted = app.try_state::<crate::Shared>().is_some_and(|sh| {
        let s = sh.settings.lock().unwrap();
        s.chat_preview && s.preview_edits
    });
    if !wanted || CLOSED_BY_USER.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    // The edit happens after the permission: open once the file is there.
    let app = app.clone();
    std::thread::spawn(move || {
        for _ in 0..240 {
            if full.is_file() {
                let _ = open(&app, &full.display().to_string(), Place::Reuse, false, true);
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

/// A step line's file ("edit"/"write" of opencode, Edit/Write of Claude Code).
pub fn touched_by(tool: &str, input: &Value) {
    let edits = matches!(tool, "edit" | "write" | "patch" | "multiedit" | "Edit" | "Write" | "MultiEdit" | "NotebookEdit");
    if !edits {
        return;
    }
    let path = ["file_path", "filePath", "path", "notebook_path"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
    if let Some(p) = path {
        // Più motori (team.rs): the file is this engine's while it works on it.
        let _ = crate::team::may_write_now(std::path::Path::new(p));
        touched(p);
    }
}

/// While the window exists: files that changed are drawn again, and a file
/// shown by the browser reloads.
fn watch(app: AppHandle) {
    static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        while is_open(&app) {
            std::thread::sleep(Duration::from_millis(800));
            let files: Vec<(u32, String, bool)> = state().tabs.iter().filter(|tb| tb.kind == "file").map(|tb| (tb.id, tb.target.clone(), tb.browser)).collect();
            for (id, path, browser) in files {
                let Some(m) = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok()) else { continue };
                let changed = {
                    let mut s = state();
                    let old = s.seen.insert(path.clone(), m);
                    old.is_some_and(|o| o != m)
                };
                if !changed {
                    continue;
                }
                if browser {
                    if let Some(w) = app.get_webview(&web_label(id)) {
                        let _ = w.reload();
                    }
                }
                let _ = app.emit_to(UI, "preview-file", path);
            }
        }
        RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
    });
}

/// Local development servers now listening (node, python, deno…), for «+».
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub url: String,
    pub port: u16,
    pub process: String,
}

pub fn servers() -> Vec<Server> {
    let mut out: Vec<Server> = Vec::new();
    for l in crate::devservers::listeners() {
        if !l.addr.is_loopback() && !l.addr.is_unspecified() {
            continue;
        }
        if out.iter().any(|s| s.port == l.port) {
            continue;
        }
        let Some(name) = crate::devservers::process_name(l.pid) else { continue };
        if !crate::devservers::is_dev_program(&name) {
            continue;
        }
        out.push(Server { url: format!("http://localhost:{}/", l.port), port: l.port, process: name });
    }
    out.sort_by_key(|s| s.port);
    out
}

// ── The chat's tools ─────────────────────────────────────────────────────────

fn tab_for(arg: &str) -> Result<Tab, String> {
    let owner = owner_now();
    let s = state();
    let used = s.used.get(&owner).copied().filter(|id| s.tabs.iter().any(|tb| tb.id == *id));
    let id: u32 = arg.trim().parse().unwrap_or_else(|_| used.unwrap_or_else(|| active_for(&s, &owner)));
    s.tabs.iter().find(|tb| tb.id == id).cloned().ok_or_else(|| t("Nessuna scheda aperta nell'anteprima: aprine una con preview_open.").to_string())
}

/// Sign-ins let through with no card because they cannot be (permits.rs): the
/// tool gives back why and touches nothing, even if a password was saved meanwhile.
static LOGIN_REFUSED: Mutex<Vec<(String, String, std::time::Instant)>> = Mutex::new(Vec::new());

fn login_key(args: &Value) -> String {
    ["tab", "entry", "user"].iter().map(|k| args.get(*k).and_then(Value::as_str).unwrap_or_default().trim()).collect::<Vec<_>>().join("\u{1}")
}

/// A preview_login with nothing to sign in with (no saved password for the
/// page, no such entry in Devolutions): no card for it. On the laptop, 22 Dec
/// 2026, four clicks on Consenti out of five were for one of these. Only with
/// the tab named: without, the page may be another conversation's.
pub(crate) fn login_refused(args: &Value) -> bool {
    let s = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim();
    if s("tab").parse::<u32>().is_err() {
        return false;
    }
    let Ok(tb) = tab_for(s("tab")) else { return false };
    let why = if s("entry").is_empty() { crate::logins::saved_for(&tb.target, s("user")).map(|_| ()) } else { crate::dvc::web_entry_ok(s("entry")) };
    let Err(why) = why else { return false };
    let mut held = LOGIN_REFUSED.lock().unwrap_or_else(|e| e.into_inner());
    held.retain(|(_, _, at)| at.elapsed() < Duration::from_secs(60));
    held.push((login_key(args), why, std::time::Instant::now()));
    true
}

fn take_login_refusal(args: &Value) -> Option<String> {
    let key = login_key(args);
    let mut held = LOGIN_REFUSED.lock().unwrap_or_else(|e| e.into_inner());
    let i = held.iter().position(|(k, _, at)| *k == key && at.elapsed() < Duration::from_secs(60))?;
    Some(held.remove(i).1)
}

/// The host of the web page in a tab ("" or a number; empty = the active one),
/// lower case: what «Sempre» on a click allows (permits.rs).
pub(crate) fn site_of(tab_arg: &str) -> Option<String> {
    let tb = tab_for(tab_arg).ok()?;
    host_of(&tb.target)
}

pub(crate) fn host_of(url: &str) -> Option<String> {
    let u = tauri::Url::parse(url).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    u.host_str().map(|h| h.to_ascii_lowercase())
}

fn tab_line(tb: &Tab, active: u32) -> String {
    let mark = if tb.id == active { "*" } else { " " };
    let errors = if tb.errors > 0 { format!(" · {} {}", tb.errors, t("errori")) } else { String::new() };
    let kind = if tb.chrome.is_some() { "chrome" } else { tb.kind };
    format!("{mark}{} [{kind}] {} — {}{errors}", tb.id, tb.title, tb.target)
}

/// A preview tool of the chat. What the pages asked or said since the last
/// time (alert, confirm: preview_page.rs) comes before the answer; a tool
/// stopped by a question of the page says it instead of an error.
pub async fn tool(app: &AppHandle, name: &str, args: &Value) -> Result<String, String> {
    let out = run_tool(app, name, args).await;
    let out = match out {
        Err(e) if e.starts_with(ASKING) => Ok(asking_text(&e)),
        other => other,
    };
    let news = crate::preview_page::news();
    if news.is_empty() {
        return out;
    }
    let news = news.join("\n");
    match out {
        Ok(text) => Ok(format!("{news}\n\n{text}")),
        Err(e) => Err(format!("{news}\n\n{e}")),
    }
}

/// The ASKING error of a tab in words.
fn asking_text(e: &str) -> String {
    let id: u32 = e.trim_start_matches(ASKING).parse().unwrap_or(0);
    crate::preview_page::waiting(id).map(|d| crate::preview_page::describe(&d)).unwrap_or_else(|| t("La pagina ha chiesto qualcosa all'utente: guardala di nuovo.").to_string())
}

async fn run_tool(app: &AppHandle, name: &str, args: &Value) -> Result<String, String> {
    let s = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    // What the page asks for from here on is this action's doing (`settle`).
    let began = std::time::Instant::now();
    match name {
        "preview_open" => {
            let target = s("target");
            match target.trim() {
                "back" | "forward" | "reload" => {
                    let tb = tab_for(&s("tab"))?;
                    nav(app, tb.id, target.trim())?;
                    return Ok(t("Fatto.").into());
                }
                "show" | "close" => {
                    if s("tab").trim().is_empty() {
                        return Err(t("Manca tab: il numero della scheda (target vuoto le elenca).").into());
                    }
                    let tb = tab_for(&s("tab"))?;
                    if target.trim() == "close" {
                        close_tab(app, tb.id);
                    } else {
                        select(app, tb.id);
                    }
                    return Ok(t("Fatto.").into());
                }
                "" => {
                    adopt_given();
                    let owner = owner_now();
                    let (tabs, used) = {
                        let s = state();
                        let used = s.used.get(&owner).copied().unwrap_or_else(|| active_for(&s, &owner));
                        (s.tabs.iter().filter(|tb| tb.owner == owner).cloned().collect::<Vec<_>>(), used)
                    };
                    if tabs.is_empty() {
                        return Ok(t("L'anteprima non ha schede aperte.").into());
                    }
                    return Ok(tabs.iter().map(|tb| tab_line(tb, used)).collect::<Vec<_>>().join("\n"));
                }
                _ => {}
            }
            // The user's own Chrome, with their sign-ins (chrome.rs), when they turned it on.
            if s("browser").trim().eq_ignore_ascii_case("chrome") {
                if !app.try_state::<crate::Shared>().is_some_and(|sh| sh.settings.lock().unwrap_or_else(|e| e.into_inner()).chrome_link) {
                    return Err(t("Il Chrome dell'utente non è acceso per la chat: si accende in Impostazioni → Chat → Strumenti e lavoro → Chrome del PC. Intanto usa l'Anteprima.").into());
                }
                adopt_given();
                let id = open_chrome(&target).await?;
                settle(app, id, began).await;
                refresh_chrome(id).await;
                let tb = tab_for(&id.to_string())?;
                return Ok(tf("Aperto nel Chrome dell'utente, dietro la scheda che sta guardando, scheda {id}: {what}. Gli altri strumenti preview_* ci lavorano con tab {id}; ha gli accessi dell'utente: mai acquisti, e niente che non ti abbia chiesto.", &[("id", &id.to_string()), ("what", &tb.target)]));
            }
            let background = args.get("background").and_then(Value::as_bool).unwrap_or(false);
            let place = if background || args.get("new_tab").and_then(Value::as_bool).unwrap_or(false) { Place::NewTab } else { Place::Active };
            let before = { let o = owner_now(); active_for(&state(), &o) };
            let id = open(app, &target, place, false, false)?;
            // Behind the tab the user is looking at: it loads, the chat reads it.
            if background && before != 0 && before != id {
                select(app, before);
            }
            let tb = tab_for(&id.to_string())?;
            if !is_open(app) {
                return Ok(tf("Aperto dietro, senza finestra (l'Anteprima resta chiusa), scheda {id}: {what}. Gli altri strumenti preview_* ci lavorano lo stesso.", &[("id", &id.to_string()), ("what", &tb.target)]));
            }
            Ok(tf("Aperto nell'anteprima, scheda {id}: {what}", &[("id", &id.to_string()), ("what", &tb.target)]))
        }
        "preview_read" => {
            let tb = tab_for(&s("tab"))?;
            if tb.kind == "file" && !tb.browser {
                let f = read_file(&tb.target);
                return match f.kind {
                    "text" => Ok(cut(&f.text)),
                    "image" => Err(t("È un'immagine: usa preview_screenshot.").into()),
                    _ => Err(tf("Il file non si può leggere come testo ({k}).", &[("k", &f.kind)])),
                };
            }
            let script = format!("{FRAMES}{READ}");
            const READ: &str = r#"(() => {
  const docs = window.__eiDocs();
  const t = docs.map((x) => (x.frame ? "\n[frame " + x.frame + "]\n" : "") + (x.doc.body ? x.doc.body.innerText : "")).join("\n");
  const links = docs.flatMap((x) => Array.from(x.doc.querySelectorAll("a[href]"))).slice(0, 60).map(a => (a.innerText || "").trim().slice(0, 60) + " → " + a.href).filter(l => !l.startsWith(" →"));
  const fields = docs.flatMap((x) => Array.from(x.doc.querySelectorAll("input, textarea, select, button"))).slice(0, 60).map(e => {
    const label = e.getAttribute("aria-label") || e.getAttribute("placeholder") || e.getAttribute("name") || e.id || (e.innerText || "").trim().slice(0, 40);
    return e.tagName.toLowerCase() + (e.type ? "[" + e.type + "]" : "") + " " + label;
  });
  return { title: document.title, url: location.href, text: t, links, fields };
})()"#;
            let raw = eval(app, tb.id, &script).await?;
            let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
            let mut out = format!(
                "{}\n{}\n\n{}",
                v.get("title").and_then(Value::as_str).unwrap_or_default(),
                v.get("url").and_then(Value::as_str).unwrap_or_default(),
                v.get("text").and_then(Value::as_str).unwrap_or_default()
            );
            // Frames of other sites: their text after the page's.
            for (n, raw) in crate::preview_page::eval_frames(app, tb.id, None, |n| frame_script(n, "({ href: location.href, text: document.body ? document.body.innerText : '' })")).await {
                let fv: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
                let text = fv.get("text").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                if !text.is_empty() {
                    let site = fv.get("href").and_then(Value::as_str).and_then(host_of).unwrap_or_default();
                    out.push_str(&format!("\n\n[frame x{n} ({site})]\n{text}"));
                }
            }
            for (key, head) in [("links", t("Link")), ("fields", t("Campi e pulsanti"))] {
                if let Some(list) = v.get(key).and_then(Value::as_array).filter(|l| !l.is_empty()) {
                    out.push_str(&format!("\n\n{head}:\n{}", list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")));
                }
            }
            Ok(cut(&out))
        }
        "preview_screenshot" => {
            let tb = tab_for(&s("tab"))?;
            let asked = args.get("scale").and_then(Value::as_f64).map(|v| v.clamp(0.1, 1.0));
            let mut scale = asked.unwrap_or(1.0);
            let png = if tb.browser {
                // In CSS pixels (× scale): what preview_act's x, y mean. A zone: one element.
                let zone = match target_of(args, "") {
                    Some(target) => {
                        let script = format!("{FRAMES}({FIND})({target}, (el) => {{ el.scrollIntoView({{block: 'center'}}); const r = el.getBoundingClientRect(); const o = window.__eiOff(el); return [r.left + o[0] + scrollX, r.top + o[1] + scrollY, r.width, r.height]; }}, false, false)");
                        let v: Value = serde_json::from_str(&eval(app, tb.id, &script).await?).unwrap_or(Value::Null);
                        if let Some(e) = v.get("error").and_then(Value::as_str) {
                            return Err(e.to_string());
                        }
                        v.get("out").cloned()
                    }
                    None => serde_json::from_str::<Value>(&eval(app, tb.id, "[scrollX, scrollY, innerWidth, innerHeight]").await?).ok(),
                };
                let n = |i: usize| zone.as_ref().and_then(|z| z.get(i)).and_then(Value::as_f64).unwrap_or(0.0);
                let (w, h) = (n(2).max(1.0).min(4000.0), n(3).max(1.0).min(4000.0));
                // Sent to the engine as an image: no wider than SHOT_WIDTH unless a scale was asked.
                if asked.is_none() && w > SHOT_WIDTH {
                    scale = (SHOT_WIDTH / w).clamp(0.1, 1.0);
                }
                let shown = paint_for_capture(app, tb.id).await;
                let v = cdp_on(app, tb.id, "Page.captureScreenshot", json!({ "format": "png", "clip": { "x": n(0), "y": n(1), "width": w, "height": h, "scale": scale } })).await;
                if shown {
                    after_capture(app, tb.id);
                }
                let v = v?;
                let data = v.get("data").and_then(Value::as_str).ok_or_else(|| t("Schermata non riuscita.").to_string())?;
                crate::backup::base64_decode(data).ok_or_else(|| t("Schermata non riuscita.").to_string())?
            } else {
                screenshot_of(app, tb.id).await?
            };
            let path = std::env::temp_dir().join(format!("easyisland-anteprima-{}.png", crate::memory::stamp().replace([':', ' '], "-")));
            // The image goes back with the answer (easyisland-hook mcp: one step, not
            // a file to read after); the file stays for the engines that cannot take it.
            keep_shot(&path.display().to_string(), crate::claude::base64_for(&png));
            std::fs::write(&path, png).map_err(|e| e.to_string())?;
            let scale = (scale * 100.0).round() / 100.0;
            let note = if tb.browser && (scale - 1.0).abs() > f64::EPSILON { tf(" Rimpicciolita a {s}: per preview_act dividi x e y dell'immagine per {s}.", &[("s", &format!("{scale}"))]) } else { String::new() };
            Ok(tf("Schermata della scheda {id}: {p} (PNG). Se non è già qui come immagine, leggila da quel file.", &[("id", &tb.id.to_string()), ("p", &path.display().to_string())]) + &note)
        }
        "preview_console" => {
            let tb = tab_for(&s("tab"))?;
            let only_errors = args.get("errors_only").and_then(Value::as_bool).unwrap_or(false);
            let lines: Vec<String> = console(tb.id)
                .into_iter()
                .filter(|l| !only_errors || l.level == "error" || l.level == "warn")
                .map(|l| format!("{} {} {}", l.at, l.level, l.text))
                .collect();
            if lines.is_empty() {
                return Ok(t("La console è vuota.").into());
            }
            Ok(cut(&lines.join("\n")))
        }
        "preview_resize" => {
            let preset = s("preset");
            let width = args.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
            let height = args.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
            let preset = if width > 0 && height > 0 && preset.is_empty() { "custom".to_string() } else { preset };
            // Without color_scheme the current one stays; "auto" = the page's own.
            let scheme = match s("color_scheme").as_str() {
                "light" => "light".to_string(),
                "dark" => "dark".to_string(),
                "" => state().view.scheme.clone(),
                _ => String::new(),
            };
            let preset = if preset.is_empty() { state().view.preset.clone() } else { preset };
            let (width, height) = if preset == "custom" && (width == 0 || height == 0) { (state().view.width, state().view.height) } else { (width, height) };
            set_view(app, &preset, width, height, &scheme, &s("zoom"));
            let v = state().view.clone();
            Ok(tf("Vista: {p} {w}×{h}, colori {s}.", &[
                ("p", &v.preset),
                ("w", &v.width.to_string()),
                ("h", &v.height.to_string()),
                ("s", &if v.scheme.is_empty() { t("della pagina").to_string() } else { v.scheme.clone() }),
            ]))
        }
        "preview_steps" => {
            let steps = args.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
            if steps.is_empty() {
                return Err(t("Manca steps: un elenco di passi { tool, … }.").into());
            }
            if steps.len() > MAX_STEPS {
                return Err(tf("Al massimo {n} passi per volta.", &[("n", &MAX_STEPS.to_string())]));
            }
            let mut out = Vec::new();
            let last = steps.len() - 1;
            for (i, step) in steps.iter().enumerate() {
                let tool_name = step.get("tool").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                if !STEP_TOOLS.contains(&tool_name.as_str()) {
                    return Err(tf("Passo {n}: strumento non ammesso qui: «{t}». Si possono usare: {list}.", &[("n", &(i + 1).to_string()), ("t", &tool_name), ("list", &STEP_TOOLS.join(", "))]));
                }
                let mut a = step.clone();
                if let Some(obj) = a.as_object_mut() {
                    obj.remove("tool");
                    // The batch's tab, unless a step names its own.
                    if !obj.contains_key("tab") && !s("tab").is_empty() {
                        obj.insert("tab".into(), json!(s("tab")));
                    }
                    // Only the last step shows the page; the others say what they did.
                    if i < last && !obj.contains_key("quiet") {
                        obj.insert("quiet".into(), json!(true));
                    }
                }
                if let (Some(obj), "preview_wait") = (a.as_object_mut(), tool_name.as_str()) {
                    obj.insert("until_still".into(), json!(true));
                }
                let sent = std::time::Instant::now();
                let done = Box::pin(run_tool(app, &tool_name, &a)).await;
                // The next step finds the page that was opened, not the one before.
                if done.is_ok() && i < last && tool_name == "preview_open" && !matches!(a.get("target").and_then(Value::as_str).unwrap_or_default().trim(), "" | "show" | "close") {
                    if let Ok(tb) = tab_for(a.get("tab").and_then(Value::as_str).unwrap_or_default()) {
                        settle(app, tb.id, sent).await;
                    }
                }
                match done {
                    Ok(text) if i == last || READS.contains(&tool_name.as_str()) => out.push(format!("{}. {tool_name}:\n{text}", i + 1)),
                    Ok(text) => out.push(format!("{}. {tool_name}: {}", i + 1, text.lines().next().unwrap_or_default())),
                    // The page asks the user: no step more until they answer.
                    Err(e) if e.starts_with(ASKING) => {
                        out.push(format!("{}. {tool_name}: {}", i + 1, asking_text(&e)));
                        out.push(tf("Fermo al passo {n} di {tot}.", &[("n", &(i + 1).to_string()), ("tot", &steps.len().to_string())]));
                        break;
                    }
                    Err(e) => {
                        out.push(format!("{}. {tool_name}: {} {e}", i + 1, t("ERRORE:")));
                        out.push(tf("Fermo al passo {n} di {tot}.", &[("n", &(i + 1).to_string()), ("tot", &steps.len().to_string())]));
                        break;
                    }
                }
            }
            Ok(cut(&out.join("\n")))
        }
        "preview_extract" => {
            let tb = tab_for(&s("tab"))?;
            if tb.kind == "file" && !tb.browser {
                return Err(t("È un file, non una pagina web: usa preview_read.").into());
            }
            extract(app, tb.id, args).await
        }
        "preview_login" => {
            let given = crate::chat_login::given(args).map(str::to_string);
            if let Some(why) = take_login_refusal(args).filter(|_| given.is_none()) {
                return Err(why);
            }
            let tb = tab_for(&s("tab"))?;
            let host = host_of(&tb.target).ok_or_else(|| t("La scheda non è una pagina web.").to_string())?;
            // Without an entry: the user's own saved logins for this page (logins.rs, 18 Dec 2026).
            let login = if let Some(password) = given.clone() {
                // Written by the user in this conversation, which is the permission to use it (chat_login.rs).
                let user = s("user").trim().to_string();
                crate::chat_login::ask(app, tb.id, &host, &user, &password).await?;
                crate::dvc::WebLogin { name: user.clone(), url: String::new(), user, password }
            } else if s("entry").trim().is_empty() {
                crate::logins::for_page(&tb.target, &s("user"))?
            } else {
                crate::dvc::web_login(&s("entry")).await?
            };
            // The entry's own site, or no address in it: never a login on another site.
            if let Some(entry_host) = as_url(login.url.trim()).and_then(|u| host_of(&u)) {
                if !same_site(&entry_host, &host) {
                    return Err(tf("La voce «{n}» è per {a}, la pagina è {b}: accesso non fatto.", &[("n", &login.name), ("a", &entry_host), ("b", &host)]));
                }
            }
            let submit = args.get("submit").and_then(Value::as_bool).unwrap_or(true);
            drive(tb.id);
            let mut filled = String::new();
            // Some sites ask the user first and the password on a second page.
            for _ in 0..2 {
                let script = format!("({LOGIN})({}, {}, {submit})", json!(login.user), json!(login.password));
                let sent = std::time::Instant::now();
                let raw = eval(app, tb.id, &script).await.unwrap_or_default();
                filled = serde_json::from_str::<Value>(&raw).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
                settle(app, tb.id, sent).await;
                if filled != "user" {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(800)).await;
            }
            let name = login.name.clone();
            drop(login);
            crate::log::line(format!("anteprima: accesso con la voce «{name}» su {host} ({filled})"));
            match filled.as_str() {
                "none" | "" => Err(t("Nella pagina non c'è un modulo di accesso: apri la pagina di login del portale.").into()),
                "user" => Ok(tf("Scritto l'utente di «{n}»: la pagina della password non è arrivata, guarda la scheda.", &[("n", &name)])),
                _ => {
                    let still = asks_login(app, tb.id).await;
                    if let Some(password) = given.as_deref() {
                        crate::chat_login::used(&host, password, still);
                    }
                    Ok(if still {
                        tf("Credenziali di «{n}» inserite su {h}, ma la pagina chiede ancora la password: forse sono sbagliate o serve un secondo fattore. Guarda la scheda.", &[("n", &name), ("h", &host)])
                    } else {
                        tf("Accesso fatto su {h} con «{n}».", &[("n", &name), ("h", &host)])
                        + &(if given.is_some() { String::new() } else { crate::logins::mark_used(&tb.target, &name) })
                    })
                }
            }
        }
        "preview_save_images" => {
            let urls: Vec<String> = args.get("urls").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            if urls.is_empty() {
                return Err(t("Manca urls: gli indirizzi delle foto (da preview_extract).").into());
            }
            if urls.len() > MAX_IMAGES {
                return Err(tf("Al massimo {n} foto per volta.", &[("n", &MAX_IMAGES.to_string())]));
            }
            let names: Vec<String> = args.get("names").and_then(Value::as_array).map(|a| a.iter().map(|v| v.as_str().unwrap_or_default().to_string()).collect()).unwrap_or_default();
            // The tab's page as referer and, for its own site, its session.
            let tab = tab_for(&s("tab")).ok().filter(|tb| tb.browser);
            let mut out = Vec::new();
            for (i, url) in urls.iter().enumerate() {
                let name = names.get(i).cloned().unwrap_or_default();
                match save_image(app, tab.as_ref(), url, &name).await {
                    Ok(file) => {
                        crate::moments::emit(app, json!({ "kind": "tray", "name": file.name, "path": file.path, "size": file.size }));
                        out.push(format!("- {} ({} KB): {}", file.name, file.size / 1024, file.path));
                    }
                    Err(e) => out.push(format!("- {url}: {} {e}", t("ERRORE:"))),
                }
            }
            Ok(format!("{}\n{}", t("Foto nel Vassoio:"), out.join("\n")))
        }
        "preview_upload" => {
            let tb = tab_for(&s("tab"))?;
            let files: Vec<String> = args.get("files").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            if files.is_empty() {
                return Err(t("Manca files: i percorsi dei file da caricare (dal Vassoio o indicati dall'utente).").into());
            }
            if files.len() > MAX_UPLOADS {
                return Err(tf("Al massimo {n} file per volta.", &[("n", &MAX_UPLOADS.to_string())]));
            }
            let mut paths = Vec::new();
            for f in &files {
                let p = resolve_path(app, f);
                let shown = p.display().to_string();
                if crate::opencode::secret_place(&shown) {
                    return Err(tf("«{p}» è fra i file delle chiavi e delle password: non si carica in una pagina.", &[("p", &shown)]));
                }
                let meta = std::fs::metadata(&p).map_err(|_| tf("Non trovo «{p}».", &[("p", &shown)]))?;
                if !meta.is_file() {
                    return Err(tf("«{p}» non è un file.", &[("p", &shown)]));
                }
                if meta.len() > MAX_UPLOAD_BYTES {
                    return Err(tf("«{p}» è troppo grande (più di 200 MB).", &[("p", &shown)]));
                }
                paths.push(shown);
            }
            let target = target_of(args, "").unwrap_or_else(|| json!({ "ref": "", "selector": "input[type=file]", "text": "" }));
            if target.get("ref").and_then(Value::as_str).and_then(crate::preview_page::frame_of_ref).is_some() {
                return Err(t("Il campo è in una parte della pagina di un altro sito: lì i file li carica l'utente.").into());
            }
            // The file field: the one named, its label's, one inside it or in its form.
            let pick = format!(
                "{FRAMES}(() => {{ const r = ({FIND})({target}, (el) => {{ const f = (e) => e && e.tagName === 'INPUT' && e.type === 'file' ? e : null; const form = el.closest && el.closest('form'); return f(el) || f(el.control) || (el.querySelector && f(el.querySelector('input[type=file]'))) || (form && f(form.querySelector('input[type=file]'))) || null; }}, false, false); if (r.error) return r.error; if (!r.out) return 'no-file'; if (r.out.disabled) return 'disabled'; if (!r.out.multiple && {n} > 1) return 'one'; return r.out; }})()",
                n = paths.len()
            );
            let v = cdp_on(app, tb.id, "Runtime.evaluate", json!({ "expression": pick, "returnByValue": false })).await?;
            let result = v.get("result").cloned().unwrap_or(Value::Null);
            if result.get("type").and_then(Value::as_str) == Some("string") {
                return Err(match result.get("value").and_then(Value::as_str).unwrap_or_default() {
                    "no-file" => t("Lì non c'è un campo per caricare file: indica il pulsante o il campo «Scegli file» (preview_find «carica» o «allega»).").to_string(),
                    "disabled" => t("Il campo per caricare file è disattivato.").to_string(),
                    "one" => t("Il campo accetta un file solo.").to_string(),
                    other => other.to_string(),
                });
            }
            let object = result.get("objectId").and_then(Value::as_str).ok_or_else(|| t("Campo per caricare file non trovato.").to_string())?.to_string();
            cdp_on(app, tb.id, "DOM.setFileInputFiles", json!({ "files": paths, "objectId": object })).await?;
            let names: Vec<String> = paths.iter().map(|p| file_title(Path::new(p))).collect();
            crate::log::line(format!("anteprima: {} file messi in un campo di {}", names.len(), host_of(&tb.target).unwrap_or_default()));
            let done = tf("File messi nel campo della pagina: {f}. La pagina non li ha ancora inviati: serve il suo pulsante (Invia, Carica…).", &[("f", &names.join(", "))]);
            after(app, tb.id, done, args, began).await
        }
        "preview_find" => {
            let tb = tab_for(&s("tab"))?;
            let q = s("query");
            if q.trim().is_empty() {
                return Err(t("Manca query: il testo da cercare nella pagina.").into());
            }
            let raw = eval(app, tb.id, &format!("{FRAMES}({FIND_ALL})({})", json!(q))).await?;
            let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
            let mut lines: Vec<String> = v.as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            // And in the frames of other sites (their refs start with x).
            if lines.len() < 25 {
                let call = format!("({FIND_ALL})({})", json!(q));
                for (_, raw) in crate::preview_page::eval_frames(app, tb.id, None, move |n| frame_script(n, &call)).await {
                    let fv: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
                    lines.extend(fv.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string));
                }
                lines.truncate(25);
            }
            if lines.is_empty() {
                return Ok(tf("Nella pagina non c'è «{q}».", &[("q", &q)]));
            }
            Ok(lines.join("\n"))
        }
        "preview_snapshot" => {
            let tb = tab_for(&s("tab"))?;
            if tb.kind == "file" && !tb.browser {
                return Err(t("È un file, non una pagina web: usa preview_read.").into());
            }
            let snap = page_snapshot(app, tb.id).await?;
            seen(tb.id, &snap);
            Ok(snap)
        }
        "preview_wait" => {
            let tb = tab_for(&s("tab"))?;
            let changed = args.get("changed").and_then(Value::as_bool).unwrap_or(false);
            let pause = s("text").is_empty() && s("text_gone").is_empty() && s("selector").is_empty() && !changed;
            let secs = wait_seconds(args);
            // A long wait (a firmware, a reboot, a download: 16 Nov 2026 the
            // engine waited for invented words 46 times in 25 minutes) is
            // checked here every few seconds, with no step of the model.
            let every = Duration::from_millis(if secs > 30 { 2500 } else { 300 });
            let stops = WAIT_STOPS.load(std::sync::atomic::Ordering::Relaxed);
            let stopped = || WAIT_STOPS.load(std::sync::atomic::Ordering::Relaxed) != stops;
            let until = std::time::Instant::now() + Duration::from_secs(secs);
            // A message of the user ends it: as an error, so the steps after it do not run.
            let talk = owner_now();
            let heard = spoken(&talk);
            let spoke = || spoken(&talk) != heard;
            // A long wait on a sign-in page is a wait for the user: told once.
            let mut to_tell = secs >= 30;
            if pause {
                // Among the steps a pause in seconds is «at most»: it ends when
                // the page is still and shows no work going on. `minutes` is kept whole.
                let early = args.get("until_still").and_then(Value::as_bool).unwrap_or(false) && args.get("minutes").is_none() && secs <= MAX_EARLY;
                let calm = Duration::from_millis(if secs <= 1 { 500 } else { 1000 });
                while std::time::Instant::now() < until {
                    if stopped() {
                        return Err(t("Attesa interrotta.").into());
                    }
                    if spoke() {
                        return Err(user_wrote());
                    }
                    if to_tell && began.elapsed() >= SIGN_IN_AFTER {
                        to_tell = !tell_sign_in(app, &tb).await;
                    }
                    if early && began.elapsed() >= calm && pending(tb.id, began.checked_sub(Duration::from_secs(5)).unwrap_or(began)).is_none() {
                        if still(app, tb.id).await.is_some_and(|p| p.quiet() && !p.busy && p.ms >= calm.as_millis() as f64) {
                            break;
                        }
                    }
                    tokio::time::sleep(every.min(until.saturating_duration_since(std::time::Instant::now()))).await;
                }
                let waited = if std::time::Instant::now() < until { t("La pagina è ferma: attesa finita prima.").to_string() } else { tf("Aspettato {t}.", &[("t", &span(secs))]) };
                if args.get("quiet").and_then(Value::as_bool).unwrap_or(false) {
                    return Ok(waited);
                }
                let page = page_view(app, tb.id).await?;
                return Ok(format!("{waited}\n\n{page}"));
            }
            // «changed»: the page's text (with its frames of the same site) as it is now.
            let before = if changed { eval(app, tb.id, &format!("{FRAMES}({WAIT})({})", json!({ "hash": true }))).await.ok().map(|h| h.trim().trim_matches('"').to_string()) } else { None };
            let q = json!({ "text": s("text"), "gone": s("text_gone"), "selector": s("selector"), "before": before });
            let script = format!("{FRAMES}({WAIT})({q})");
            loop {
                // During a navigation the page does not answer: tried again.
                match eval(app, tb.id, &script).await {
                    Ok(raw) if raw.trim() == "true" => break,
                    Err(e) if e.starts_with(ASKING) => return Err(e),
                    _ => {}
                }
                if stopped() {
                    return Err(t("Attesa interrotta.").into());
                }
                if spoke() {
                    return Err(user_wrote());
                }
                if to_tell && began.elapsed() >= SIGN_IN_AFTER {
                    to_tell = !tell_sign_in(app, &tb).await;
                }
                if std::time::Instant::now() >= until {
                    return Err(tf("Non è successo entro {t}.", &[("t", &span(secs))]));
                }
                tokio::time::sleep(every).await;
            }
            if args.get("quiet").and_then(Value::as_bool).unwrap_or(false) {
                return Ok(t("Pronto.").into());
            }
            page_view(app, tb.id).await
        }
        "preview_network" => {
            let tb = tab_for(&s("tab"))?;
            // One answer's content, by the id of its line.
            let body_of = s("body");
            if !body_of.is_empty() {
                return response_body(app, tb.id, body_of.trim_start_matches('#')).await.map(|b| cut(&b));
            }
            let only_failed = args.get("failed_only").and_then(Value::as_bool).unwrap_or(false);
            let only_data = args.get("data_only").and_then(Value::as_bool).unwrap_or(false);
            let filter = s("filter").to_lowercase();
            let lines: Vec<String> = state()
                .net
                .get(&tb.id)
                .map(|l| {
                    l.iter()
                        .filter(|r| !only_failed || r.bad())
                        .filter(|r| !only_data || is_data(r))
                        .filter(|r| filter.is_empty() || r.url.to_lowercase().contains(&filter))
                        .map(|r| {
                            let how = if !r.failed.is_empty() { r.failed.clone() } else if r.status == 0 { "…".into() } else { r.status.to_string() };
                            let mime = if r.mime.is_empty() { String::new() } else { format!(", {}", r.mime) };
                            format!("#{} {} {how} {} ({}{mime})", r.id, r.method, r.url, r.kind)
                        })
                        .collect()
                })
                .unwrap_or_default();
            if lines.is_empty() {
                return Ok(t("Nessuna richiesta.").into());
            }
            Ok(cut(&lines.join("\n")))
        }
        "preview_type" if args.get("fields").and_then(Value::as_array).is_some_and(|f| !f.is_empty()) => {
            let tb = tab_for(&s("tab"))?;
            let done = fill(app, tb.id, args).await?;
            after(app, tb.id, done, args, began).await
        }
        "preview_click" | "preview_type" => {
            let tb = tab_for(&s("tab"))?;
            let target = json!({ "ref": s("ref"), "selector": s("selector"), "text": s("text_match") });
            let (v, _) = if name == "preview_click" {
                find_eval(app, tb.id, &target, CLICK, false, true).await?
            } else {
                let value = json!(s("text"));
                let submit = args.get("submit").and_then(Value::as_bool).unwrap_or(false);
                let act = format!(
                    "(el) => {{ el.focus(); const W = el.ownerDocument.defaultView; const proto = el instanceof W.HTMLTextAreaElement ? W.HTMLTextAreaElement.prototype : W.HTMLInputElement.prototype; const set = Object.getOwnPropertyDescriptor(proto, 'value'); if (set && set.set && (el instanceof W.HTMLInputElement || el instanceof W.HTMLTextAreaElement)) set.set.call(el, {value}); else el.textContent = {value}; el.dispatchEvent(new Event('input', {{bubbles: true}})); el.dispatchEvent(new Event('change', {{bubbles: true}})); if ({submit}) {{ const f = el.form; setTimeout(() => {{ if (f && f.requestSubmit) f.requestSubmit(); else el.dispatchEvent(new KeyboardEvent('keydown', {{key: 'Enter', bubbles: true}})); }}, 0); }} return 'ok'; }}"
                );
                find_eval(app, tb.id, &target, &act, true, submit).await?
            };
            let what = v.get("what").and_then(Value::as_str).unwrap_or_default().to_string();
            if let Some(hit) = v.pointer("/out/hit") {
                return Err(not_clickable(&what, hit));
            }
            let done = tf("Fatto su «{what}».", &[("what", &what)]);
            after(app, tb.id, done, args, began).await
        }
        "preview_scroll" => {
            let tb = tab_for(&s("tab"))?;
            let action = s("action");
            let done = match action.as_str() {
                "to" | "hover" => {
                    let target = target_of(args, "").ok_or_else(|| t("Manca l'elemento: ref, selector o text_match.").to_string())?;
                    let (x, y, what) = point_of(app, tb.id, &target, false).await?;
                    if action == "hover" {
                        mouse(app, tb.id, "mouseMoved", x, y, "none", 0).await?;
                    }
                    tf("Fatto su «{what}».", &[("what", &what)])
                }
                "" | "down" | "up" => {
                    let amount = args.get("amount").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.1, 20.0);
                    let size: Value = serde_json::from_str(&eval(app, tb.id, "[innerWidth, innerHeight]").await?).unwrap_or(Value::Null);
                    let (w, h) = (size.get(0).and_then(Value::as_f64).unwrap_or(800.0), size.get(1).and_then(Value::as_f64).unwrap_or(600.0));
                    // On an element (a list that scrolls by itself) or in the middle of the page.
                    let (x, y) = match target_of(args, "") {
                        Some(target) => point_of(app, tb.id, &target, false).await.map(|(x, y, _)| (x, y))?,
                        None => (w / 2.0, h / 2.0),
                    };
                    let dy = h * 0.8 * amount * if action == "up" { -1.0 } else { 1.0 };
                    cdp_on(app, tb.id, "Input.dispatchMouseEvent", json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": 0, "deltaY": dy })).await?;
                    t("Pagina scorsa.").to_string()
                }
                other => return Err(tf("Azione sconosciuta: {a}", &[("a", &other)])),
            };
            after(app, tb.id, done, args, began).await
        }
        "preview_act" => {
            let tb = tab_for(&s("tab"))?;
            let action = act_alias(&s("action"));
            let tid = tb.id;
            let at = |prefix: &str| -> Option<Value> { target_of(args, prefix) };
            // The element (or x, y) the action is on, as a point; guarded unless it only looks.
            let point = |prefix: &'static str, guard: bool| {
                let target = at(prefix);
                let xy = xy_of(args, prefix);
                async move {
                    match (target, xy) {
                        (Some(target), _) => point_of(app, tid, &target, guard).await,
                        (None, Some((x, y))) => Ok((x, y, format!("{x:.0}, {y:.0}"))),
                        (None, None) => Err(t("Manca l'elemento: ref, selector, text_match oppure x e y.").to_string()),
                    }
                }
            };
            let done = match action.as_str() {
                "hover" => {
                    let (x, y, what) = point("", false).await?;
                    mouse(app, tb.id, "mouseMoved", x, y, "none", 0).await?;
                    tf("Mouse su «{what}».", &[("what", &what)])
                }
                "click" | "double_click" | "triple_click" | "right_click" => {
                    let (x, y, what) = point("", true).await?;
                    let button = if action == "right_click" { "right" } else { "left" };
                    mouse(app, tb.id, "mouseMoved", x, y, "none", 0).await?;
                    let times = match action.as_str() {
                        "double_click" => 2,
                        "triple_click" => 3,
                        _ => 1,
                    };
                    for n in 1..=times {
                        mouse(app, tb.id, "mousePressed", x, y, button, n).await?;
                        mouse(app, tb.id, "mouseReleased", x, y, button, n).await?;
                    }
                    tf("Fatto su «{what}».", &[("what", &what)])
                }
                "drag" => {
                    let (x, y, what) = point("", true).await?;
                    let (x2, y2, to) = point("to_", true).await?;
                    mouse(app, tb.id, "mouseMoved", x, y, "none", 0).await?;
                    mouse(app, tb.id, "mousePressed", x, y, "left", 1).await?;
                    for i in 1..=8 {
                        let f = i as f64 / 8.0;
                        cdp_on(app, tb.id, "Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x + (x2 - x) * f, "y": y + (y2 - y) * f, "button": "left", "buttons": 1 })).await?;
                    }
                    mouse(app, tb.id, "mouseReleased", x2, y2, "left", 1).await?;
                    tf("Trascinato «{a}» su «{b}».", &[("a", &what), ("b", &to)])
                }
                "key" => {
                    // The keys under the names the engines use too (key, text, value).
                    let keys = ["keys", "key", "text", "value"].iter().map(|k| s(k)).find(|v| !v.is_empty()).unwrap_or_default();
                    if keys.is_empty() {
                        return Err(t("Manca keys, per esempio «Enter» o «Control+a».").into());
                    }
                    // On an element: focused first (and guarded: Invio on «Acquista» is a click).
                    if let Some(target) = at("") {
                        find_eval(app, tb.id, &target, "(el) => { el.focus(); return 'ok'; }", false, true).await?;
                    }
                    for combo in keys.split_whitespace() {
                        press(app, tb.id, combo).await?;
                    }
                    tf("Premuto {k}.", &[("k", &keys)])
                }
                "type_keys" => {
                    // As typed on the keyboard: for search boxes that suggest while you write.
                    let target = at("").ok_or_else(|| t("Manca il campo: ref, selector o text_match.").to_string())?;
                    let (v, _) = find_eval(app, tb.id, &target, "(el) => { el.focus(); if (el.select) el.select(); return 'ok'; }", true, false).await?;
                    let text = if s("text").is_empty() { s("value") } else { s("text") };
                    cdp_on(app, tb.id, "Input.insertText", json!({ "text": text })).await?;
                    tf("Scritto in «{what}».", &[("what", &v.get("what").and_then(Value::as_str).unwrap_or_default())])
                }
                "select" | "check" | "uncheck" => {
                    let target = at("").ok_or_else(|| t("Manca l'elemento: ref, selector o text_match.").to_string())?;
                    let want = json!(s("value"));
                    let body = match action.as_str() {
                        "select" => format!("if (el.tagName !== 'SELECT') return 'not-select'; const w = String({want}).trim().toLowerCase(); const o = Array.from(el.options).find((o) => o.value.toLowerCase() === w || o.text.trim().toLowerCase() === w) || Array.from(el.options).find((o) => o.text.toLowerCase().includes(w)); if (!o) return 'no-option'; el.value = o.value; el.dispatchEvent(new Event('input', {{bubbles: true}})); el.dispatchEvent(new Event('change', {{bubbles: true}})); return o.text;"),
                        _ => format!("const on = el.checked !== undefined ? el.checked : el.getAttribute('aria-checked') === 'true'; if (on === {}) return 'ok'; el.scrollIntoView({{block: 'center'}}); const h = window.__eiHit(el); if (h.why) return {{ hit: h }}; el.click(); return 'ok';", action == "check"),
                    };
                    let (v, _) = find_eval(app, tb.id, &target, &format!("(el) => {{ {body} }}"), false, true).await?;
                    if let Some(hit) = v.pointer("/out/hit") {
                        return Err(not_clickable(v.get("what").and_then(Value::as_str).unwrap_or_default(), hit));
                    }
                    match v.get("out").and_then(Value::as_str).unwrap_or_default() {
                        "not-select" => return Err(t("Non è una tendina <select>: aprila con un clic e scegli la voce.").into()),
                        "no-option" => return Err(tf("Nella tendina non c'è «{v}».", &[("v", &s("value"))])),
                        _ => tf("Fatto su «{what}».", &[("what", &v.get("what").and_then(Value::as_str).unwrap_or_default())]),
                    }
                }
                other => return Err(tf("Azione sconosciuta: {a}. Azioni: {list}.", &[("a", &other), ("list", &ACT_ACTIONS.join(", "))])),
            };
            after(app, tb.id, done, args, began).await
        }
        _ => Err(format!("unknown tool {name}")),
    }
}

/// preview_type with `fields`: a form's fields one right after the other, with
/// no wait between them, then read back all together; sent (`submit`) only when
/// every one holds what was written. FIND's guard holds for each field:
/// passwords and payment data are not written.
async fn fill(app: &AppHandle, id: u32, args: &Value) -> Result<String, String> {
    let fields = args.get("fields").and_then(Value::as_array).cloned().unwrap_or_default();
    if fields.len() > MAX_FIELDS {
        return Err(tf("Al massimo {n} campi per volta.", &[("n", &MAX_FIELDS.to_string())]));
    }
    let submit = args.get("submit").and_then(Value::as_bool).unwrap_or(false);
    let mut names: Vec<(String, Option<u32>)> = Vec::new();
    for (i, f) in fields.iter().enumerate() {
        let n = (i + 1).to_string();
        let fail = |e: String| tf("Campo {n}: {e} I campi prima sono compilati, il modulo non è inviato.", &[("n", &n), ("e", &e)]);
        let target = target_of(f, "").ok_or_else(|| fail(t("Manca il campo: ref, selector o text_match.").to_string()))?;
        let want = match (f.get("checked").and_then(Value::as_bool), f.get("text").or_else(|| f.get("value"))) {
            (Some(on), _) => json!(on),
            (None, Some(Value::String(text))) => json!(text),
            (None, Some(Value::Number(num))) => json!(num.to_string()),
            _ => return Err(fail(t("Manca text (o checked per una casella).").to_string())),
        };
        let act = format!("(el) => ({FILL})(el, {want}, {i})");
        // A box is clicked: guarded like a click. So is every field of a form to send.
        let (v, frame) = find_eval(app, id, &target, &act, !want.is_boolean(), submit || want.is_boolean()).await.map_err(&fail)?;
        let what = v.get("what").and_then(Value::as_str).unwrap_or_default().to_string();
        if let Some(hit) = v.pointer("/out/hit") {
            return Err(fail(not_clickable(&what, hit)));
        }
        match v.get("out").and_then(Value::as_str).unwrap_or_default() {
            "no-option" => return Err(fail(tf("Nella tendina non c'è «{v}».", &[("v", &want.as_str().unwrap_or_default())]))),
            "not-field" => return Err(fail(tf("«{what}» non è un campo da compilare.", &[("what", &what)]))),
            "disabled" => return Err(fail(not_clickable(&what, &json!({ "why": "disabled" })))),
            _ => {}
        }
        names.push((what, frame));
    }
    // A field that rewrites itself (a date, a phone number) does it at once.
    tokio::time::sleep(Duration::from_millis(120)).await;
    let mut wrong = Vec::new();
    for (i, (what, frame)) in names.iter().enumerate() {
        let call = format!("({FILLED})({i}, false)");
        let raw = match frame {
            Some(n) => crate::preview_page::eval_frames(app, id, Some(*n), move |n| frame_script(n, &call)).await.into_iter().next().map(|(_, r)| r).unwrap_or_default(),
            None => eval(app, id, &call).await?,
        };
        let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
        if v.get("ok").and_then(Value::as_bool) != Some(true) {
            let now = v.get("now").and_then(Value::as_str).unwrap_or_default();
            wrong.push(tf("campo {n} «{what}»: adesso ha «{now}»", &[("n", &(i + 1).to_string()), ("what", what), ("now", &now)]));
        }
    }
    let n = names.len().to_string();
    if !wrong.is_empty() {
        return Err(tf("Compilati {n} campi, ma riletti non tornano: {list}. Modulo non inviato: guardalo e correggi solo quelli.", &[("n", &n), ("list", &wrong.join("; "))]));
    }
    if submit {
        let last = names.len().saturating_sub(1);
        let call = format!("({FILLED})({last}, true)");
        match names.last().and_then(|(_, f)| *f) {
            Some(f) => drop(crate::preview_page::eval_frames(app, id, Some(f), move |n| frame_script(n, &call)).await),
            None => drop(eval(app, id, &call).await?),
        }
        return Ok(tf("Compilati {n} campi, riletti e giusti; modulo inviato.", &[("n", &n)]));
    }
    Ok(tf("Compilati {n} campi, riletti e giusti.", &[("n", &n)]))
}

/// Fields of one `fill`, at most.
const MAX_FIELDS: usize = 40;

/// Writes `want` in a field (text, a <select>'s option, true/false for a box)
/// and keeps the field as number `i` for FILLED.
const FILL: &str = r#"(el, want, i) => {
  const W = el.ownerDocument.defaultView;
  if (!window.__eiFilled) Object.defineProperty(window, "__eiFilled", { value: [], enumerable: false });
  if (i === 0) window.__eiFilled.length = 0;
  const fire = (k) => el.dispatchEvent(new W.Event(k, { bubbles: true }));
  const type = (el.type || "").toLowerCase();
  if (el.disabled || el.readOnly) return "disabled";
  if (typeof want === "boolean") {
    if (el.checked === undefined && el.getAttribute("aria-checked") === null) return "not-field";
    const on = el.checked !== undefined ? el.checked : el.getAttribute("aria-checked") === "true";
    if (on !== want) { el.scrollIntoView({ block: "center" }); const h = window.__eiHit(el); if (h.why) return { hit: h }; el.click(); }
  } else if (el.tagName === "SELECT") {
    const w = want.trim().toLowerCase(); const all = Array.from(el.options);
    const o = all.find((o) => o.value.toLowerCase() === w || o.text.trim().toLowerCase() === w) || (w && all.find((o) => o.text.toLowerCase().includes(w)));
    if (!o) return "no-option";
    el.value = o.value; want = o.value; fire("input"); fire("change");
  } else if (el instanceof W.HTMLInputElement || el instanceof W.HTMLTextAreaElement) {
    if (["button", "submit", "reset", "image", "checkbox", "radio", "file", "hidden"].includes(type)) return "not-field";
    el.focus();
    const proto = el instanceof W.HTMLTextAreaElement ? W.HTMLTextAreaElement.prototype : W.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, "value").set.call(el, want);
    fire("input"); fire("change"); el.blur();
  } else if (el.isContentEditable) { el.focus(); el.textContent = want; fire("input"); el.blur(); }
  else return "not-field";
  window.__eiFilled[i] = { el, want };
  return "ok";
}"#;

/// Field `i` of FILL as it is now: right when it holds what was written, also
/// with other signs around it (a phone number with spaces). `send`: its form.
const FILLED: &str = r#"(i, send) => {
  const f = (window.__eiFilled || [])[i];
  if (!f || !f.el.isConnected) return { ok: false, now: "" };
  const el = f.el;
  if (send) {
    const form = el.form;
    setTimeout(() => { if (form && form.requestSubmit) form.requestSubmit(); else { el.focus(); el.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); } }, 0);
    return { ok: true };
  }
  if (typeof f.want === "boolean") { const on = el.checked !== undefined ? el.checked : el.getAttribute("aria-checked") === "true"; return { ok: on === f.want, now: on ? "✓" : "" }; }
  const now = String(el.value !== undefined ? el.value : el.textContent);
  const bare = (t) => t.replace(/[\s.,/()\-–]+/g, "").toLowerCase();
  return { ok: now === f.want || (bare(f.want) !== "" && bare(now) === bare(f.want)), now: now.slice(0, 60) };
}"#;

/// What `preview_act` does.
const ACT_ACTIONS: &[&str] = &["click", "double_click", "triple_click", "right_click", "hover", "drag", "key", "type_keys", "select", "check", "uncheck"];

/// The words the engines use for `preview_act`'s actions (24 Nov 2026, on the
/// laptop: «type», «press», «triple_click» were refused and the engine lost
/// several rounds on a supplier's portal) turned into ours.
fn act_alias(action: &str) -> String {
    let a = action.trim().to_lowercase().replace(['-', ' '], "_");
    match a.as_str() {
        "type" | "fill" | "write" | "input" | "type_text" | "insert_text" => "type_keys",
        "press" | "keypress" | "key_press" | "keys" | "hotkey" | "press_key" | "shortcut" => "key",
        "dblclick" | "doubleclick" => "double_click",
        "tripleclick" | "select_all_text" => "triple_click",
        "rightclick" | "context_click" | "contextmenu" => "right_click",
        "mouseover" | "move" | "mouse_move" => "hover",
        "tap" | "left_click" => "click",
        "drag_and_drop" | "drag_to" => "drag",
        "select_option" | "choose" => "select",
        _ => return a,
    }
    .to_string()
}

#[cfg(test)]
mod act_alias_tests {
    use super::*;

    #[test]
    fn the_engines_words_become_ours() {
        assert_eq!(act_alias("type"), "type_keys");
        assert_eq!(act_alias("press"), "key");
        assert_eq!(act_alias("Triple-Click"), "triple_click");
        assert_eq!(act_alias("click"), "click");
        assert_eq!(act_alias("boh"), "boh");
        for a in ACT_ACTIONS {
            assert_eq!(act_alias(a), *a);
        }
    }
}

/// Tabs opened for a key (a portal of portals.rs), reused while they live.
static KEYED_TABS: Mutex<Vec<(String, u32)>> = Mutex::new(Vec::new());

/// `url` loaded in a tab of its own for `key`, behind the tab the user is
/// looking at, and waited for (at most `secs`): the tab's id.
pub(crate) async fn load_behind(app: &AppHandle, key: &str, url: &str, secs: u64) -> Result<u32, String> {
    let known = KEYED_TABS.lock().unwrap().iter().find(|(k, _)| k == key).map(|(_, id)| *id);
    let known = known.filter(|id| state().tabs.iter().any(|tb| tb.id == *id && tb.browser));
    let id = match known {
        Some(id) => {
            navigate_web(app, id, url);
            id
        }
        None => {
            let before = { let o = owner_now(); active_for(&state(), &o) };
            let id = open(app, url, Place::NewTab, false, false)?;
            if before != 0 && before != id {
                select(app, before);
            }
            let mut tabs = KEYED_TABS.lock().unwrap();
            tabs.retain(|(k, _)| k != key);
            tabs.push((key.to_string(), id));
            id
        }
    };
    // The old page may still say «complete» for a moment.
    tokio::time::sleep(Duration::from_millis(800)).await;
    let until = std::time::Instant::now() + Duration::from_secs(secs);
    while std::time::Instant::now() < until {
        let loading = state().tabs.iter().find(|tb| tb.id == id).is_some_and(|tb| tb.loading);
        if !loading && eval(app, id, "document.readyState").await.is_ok_and(|r| r.contains("complete")) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
    Ok(id)
}

/// What the active tab shows, for the chat's tips (chat-tips.ts), without an
/// engine: a page with products, a login, another page, or a file.
pub async fn page_kind(app: &AppHandle) -> Value {
    let (tab, open) = {
        let s = state();
        // The conversation on screen only: another one's pages are not «la pagina» here.
        (s.tabs.iter().find(|tb| tb.id == s.active).cloned(), s.tabs.iter().any(|tb| tb.owner == s.scope && tb.chrome.is_none()))
    };
    let Some(tb) = tab else { return json!({ "kind": "none", "open": open }) };
    let ext = if tb.kind == "file" { ext_of(Path::new(&tb.target)) } else { String::new() };
    if tb.kind == "file" {
        return json!({ "kind": "file", "ext": ext, "path": tb.target, "title": tb.title });
    }
    let kind = match eval(app, tb.id, PAGE_KIND).await {
        Ok(raw) => serde_json::from_str::<String>(&raw).unwrap_or_else(|_| "page".into()),
        Err(_) => "page".into(),
    };
    json!({ "kind": kind, "url": tb.target, "host": host_of(&tb.target).unwrap_or_default(), "title": tb.title, "local": host_of(&tb.target).is_some_and(|h| h == "localhost" || h == "127.0.0.1") })
}

/// "products": schema.org Product, product meta, or several prices beside
/// cart buttons; "login": a password field in view; else "page".
const PAGE_KIND: &str = r#"(() => {
  const ld = Array.from(document.querySelectorAll('script[type="application/ld+json"]')).some((s) => /"@type"\s*:\s*(\[[^\]]*)?"Product"/.test(s.textContent || ""));
  const meta = !!document.querySelector('[itemtype*="schema.org/Product"], meta[property="product:price:amount"], meta[property="og:type"][content="product"]');
  const prices = (document.body ? document.body.innerText : "").match(/\d[\d.]*,\d{2}\s?€|€\s?\d[\d.,]*/g) || [];
  const carts = Array.from(document.querySelectorAll("button, a, input[type=submit]")).filter((b) => /carrello|add to cart|acquista|buy/i.test(b.innerText || b.value || "")).length;
  if (ld || meta || (prices.length >= 3 && carts >= 1)) return "products";
  if (Array.from(document.querySelectorAll("input[type=password]")).some((e) => e.offsetParent)) return "login";
  return "page";
})()"#;

/// The page asks for a password: a login form is in front of the data.
pub(crate) async fn asks_login(app: &AppHandle, id: u32) -> bool {
    eval(app, id, "!!Array.from(document.querySelectorAll('input[type=password]')).find((e) => e.offsetParent)").await.is_ok_and(|r| r.trim() == "true")
}

/// At most this many answers of the page's own requests are read, the last ones.
const EXTRACT_BODIES: usize = 6;
const EXTRACT_BODY_MAX: usize = 1_000_000;

/// preview_extract: the products of the page (or of `url` on the same site), as compact JSON.
pub(crate) async fn extract(app: &AppHandle, id: u32, args: &Value) -> Result<String, String> {
    extract_found(app, id, args).await.map(|(text, _)| text)
}

/// The same, with how many products were found.
pub(crate) async fn extract_found(app: &AppHandle, id: u32, args: &Value) -> Result<(String, u64), String> {
    let url = args.get("url").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    // The JSON the page itself received (a search's results), unless another page is read.
    let mut bodies = Vec::new();
    if url.is_empty() && args.get("network").and_then(Value::as_bool).unwrap_or(true) {
        let ids: Vec<String> = state().net.get(&id).map(|l| l.iter().rev().filter(|r| is_data(r) && r.status < 400 && r.mime.contains("json")).take(EXTRACT_BODIES).map(|r| r.id.clone()).collect()).unwrap_or_default();
        for rid in ids {
            if let Ok(b) = response_body(app, id, &rid).await {
                if b.len() <= EXTRACT_BODY_MAX {
                    bodies.push(b);
                }
            }
        }
    }
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20).clamp(1, 100);
    let mut opts = json!({ "limit": limit, "bodies": bodies, "json": args.get("json").and_then(Value::as_bool).unwrap_or(false) });
    if !url.is_empty() {
        opts["url"] = json!(url);
    }
    for key in ["fields", "selectors"] {
        if let Some(v) = args.get(key).filter(|v| v.is_object()) {
            opts[key] = v.clone();
        }
    }
    if let Some(v) = args.get("items").and_then(Value::as_str).filter(|v| !v.trim().is_empty()) {
        opts["items"] = json!(v);
    }
    let v = eval_async(app, id, &format!("{FRAMES}({EXTRACT})({opts})")).await?;
    match v.get("error").and_then(Value::as_str) {
        Some("cross") => return Err(t("url deve essere dello stesso sito della scheda (apri prima quel sito).").into()),
        Some("status") => return Err(tf("Il sito ha risposto {s}.", &[("s", &v.get("status").map(Value::to_string).unwrap_or_default())])),
        Some(e) => return Err(e.to_string()),
        None => {}
    }
    let count = v.get("count").and_then(Value::as_u64).unwrap_or(0);
    if count == 0 {
        return Ok((t("Nessun prodotto riconosciuto. Prova preview_network con data_only e body (la ricerca del sito può rispondere in JSON), url con json true, oppure preview_find e poi selectors.").into(), 0));
    }
    let sources = v.get("sources").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let items = v.get("items").cloned().unwrap_or(Value::Null);
    let head = tf("{n} prodotti da {url} (fonti: {src}); prezzi come li dà il sito, controlla se IVA inclusa.", &[
        ("n", &count.to_string()),
        ("url", &v.get("url").and_then(Value::as_str).unwrap_or_default()),
        ("src", &sources),
    ]);
    Ok((cut(&format!("{head}
{items}")), count))
}

/// A request that brought data, not the page's own furniture: JSON, XML,
/// text answers of fetch/XHR.
fn is_data(r: &Request) -> bool {
    let m = r.mime.to_ascii_lowercase();
    (r.kind == "XHR" || r.kind == "Fetch" || m.contains("json")) && !m.starts_with("image/") && !m.contains("javascript") && !m.contains("css")
}

/// The content of an answer the tab received (still in WebView2's buffer).
async fn response_body(app: &AppHandle, id: u32, request: &str) -> Result<String, String> {
    let known = state().net.get(&id).is_some_and(|l| l.iter().any(|r| r.id == request));
    if !known {
        return Err(t("Richiesta non trovata: usa l'id (#…) di una riga di preview_network.").into());
    }
    let v = cdp_on(app, id, "Network.getResponseBody", json!({ "requestId": request })).await
        .map_err(|_| t("Il contenuto di questa richiesta non c'è più: ricarica la pagina o rifai l'azione.").to_string())?;
    let body = v.get("body").and_then(Value::as_str).unwrap_or_default();
    if v.get("base64Encoded").and_then(Value::as_bool).unwrap_or(false) {
        return Err(t("La risposta è un file binario, non testo.").into());
    }
    // As it came: compact JSON costs the fewest tokens.
    Ok(body.to_string())
}

/// After an action: the page as it is now, so the chat sees what it did;
/// with `quiet` only the line (the next call reads what it needs).
async fn after(app: &AppHandle, id: u32, done: String, args: &Value, began: std::time::Instant) -> Result<String, String> {
    settle(app, id, began).await;
    refresh_chrome(id).await;
    if args.get("quiet").and_then(Value::as_bool).unwrap_or(false) {
        return Ok(done);
    }
    match page_view(app, id).await {
        Ok(snap) => Ok(format!("{done}\n\n{snap}")),
        Err(_) => Ok(done),
    }
}

/// A Chrome tab's address and title as they are now: «Sempre» goes by site.
async fn refresh_chrome(id: u32) {
    let Some(c) = chrome_of(id) else { return };
    if let Some((url, title)) = crate::chrome::tab_info(c).await {
        if let Some(tb) = state().tabs.iter_mut().find(|tb| tb.id == id) {
            if !url.is_empty() {
                tb.target = url;
            }
            if !title.is_empty() {
                tb.title = title;
            }
        }
    }
}

/// The last page each tab showed the chat (`page_view`).
static SEEN: Mutex<Vec<(u32, String)>> = Mutex::new(Vec::new());

/// Keeps `snap` as what the chat last saw of the tab; back: what it saw before.
fn seen(id: u32, snap: &str) -> Option<String> {
    let mut all = SEEN.lock().unwrap();
    let before = all.iter().position(|(i, _)| *i == id).map(|p| all.remove(p).1);
    all.push((id, snap.to_string()));
    if all.len() > 20 {
        all.remove(0);
    }
    before
}

/// After a click, typing or a wait (13 Nov 2026: on the laptop these answers
/// were 9–25k characters each, the whole page every time): the page whole when
/// it is another one, else only the lines that changed.
async fn page_view(app: &AppHandle, id: u32) -> Result<String, String> {
    let snap = page_snapshot(app, id).await?;
    Ok(match seen(id, &snap) {
        Some(before) => changes(&before, &snap).unwrap_or(snap),
        None => snap,
    })
}

/// The new lines of `now` against `before`, with its title and address; None
/// when it is another page (title or address changed) or most of it changed.
fn changes(before: &str, now: &str) -> Option<String> {
    let head = |s: &str| s.lines().take(2).map(str::to_string).collect::<Vec<_>>();
    if head(before) != head(now) {
        return None;
    }
    let mut old: HashMap<&str, usize> = HashMap::new();
    for l in before.lines().skip(2) {
        *old.entry(l.trim_end()).or_default() += 1;
    }
    let lines: Vec<&str> = now.lines().skip(2).filter(|l| !l.trim().is_empty()).collect();
    let mut fresh = Vec::new();
    for l in &lines {
        match old.get_mut(l.trim_end()) {
            Some(n) if *n > 0 => *n -= 1,
            _ => fresh.push(*l),
        }
    }
    if fresh.is_empty() {
        return Some(t("La pagina non è cambiata.").to_string());
    }
    if fresh.len() * 2 > lines.len() || fresh.len() > 80 {
        return None;
    }
    Some(format!(
        "{}\n{}",
        tf("Cambiato nella pagina ({n} righe nuove; il resto è come prima, preview_snapshot per vederla tutta):", &[("n", &fresh.len().to_string())]),
        fresh.join("\n")
    ))
}

/// The page as the chat reads it: roles, names and a ref for each control.
async fn page_snapshot(app: &AppHandle, id: u32) -> Result<String, String> {
    let raw = eval(app, id, &format!("{FRAMES}({SNAPSHOT})()")).await?;
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    let mut out = format!(
        "{}\n{}\n",
        v.get("title").and_then(Value::as_str).unwrap_or_default(),
        v.get("url").and_then(Value::as_str).unwrap_or_default()
    );
    if v.get("modal").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str(&t("(È aperta una finestra in primo piano: si vede solo quella.)"));
        out.push('\n');
    }
    out.push('\n');
    let tree = v.get("tree").and_then(Value::as_str).unwrap_or_default().to_string();
    let tree = if tree.contains('\u{1}') { with_other_sites(app, id, &tree).await } else { tree };
    out.push_str(&tree);
    Ok(cut(&out))
}

/// The tree with the frames of other sites read inside (preview_page.rs):
/// SNAPSHOT marks each such iframe with its address between \u{1}.
async fn with_other_sites(app: &AppHandle, id: u32, tree: &str) -> String {
    let raw = crate::preview_page::eval_frames(app, id, None, |n| frame_script(n, &format!("{{ href: location.href, tree: ({SNAPSHOT})().tree }}"))).await;
    let frames: Vec<(u32, String, String)> = raw
        .iter()
        .filter_map(|(n, j)| {
            let v: Value = serde_json::from_str(j).ok()?;
            Some((*n, v.get("href")?.as_str()?.to_string(), v.get("tree")?.as_str()?.to_string()))
        })
        .collect();
    let mut used = Vec::new();
    expand_frames(tree, &frames, &mut used, 0)
}

/// Each marked iframe line: the frame at that address (else one of the same
/// site) put under it, indented, its own marks expanded too (3 levels).
fn expand_frames(tree: &str, frames: &[(u32, String, String)], used: &mut Vec<u32>, depth: usize) -> String {
    let mut out = Vec::new();
    for line in tree.lines() {
        let Some((head, rest)) = line.split_once('\u{1}') else {
            out.push(line.to_string());
            continue;
        };
        let src = rest.split('\u{1}').next().unwrap_or_default();
        let host = host_of(src);
        let pick = frames
            .iter()
            .find(|(n, href, _)| !used.contains(n) && href == src)
            .or_else(|| frames.iter().find(|(n, href, _)| !used.contains(n) && host.is_some() && host_of(href) == host));
        match pick {
            Some((n, href, inner)) if depth < 3 => {
                used.push(*n);
                let site = host_of(href).unwrap_or_default();
                out.push(format!("{head}[frame=x{n}] ({site}):"));
                let pad: String = line.chars().take_while(|c| *c == ' ').collect::<String>() + "  ";
                let inner = expand_frames(inner, frames, used, depth + 1);
                out.extend(inner.lines().map(|l| format!("{pad}{l}")));
            }
            _ => out.push(format!("{head}{}", t("(altro sito: contenuto non letto)"))),
        }
    }
    out.join("\n")
}

/// After an action: a moment for the page to react, then until it is still
/// (nothing it asked the network for since `began` is pending, its content no
/// longer changes). Not «until it has loaded» (17 Dec 2026, measured on the
/// laptop: a console that never says it has loaded took the whole 3 seconds
/// at every click). At most 3 seconds, 6 for a page that is being replaced.
async fn settle(app: &AppHandle, id: u32, began: std::time::Instant) {
    tokio::time::sleep(Duration::from_millis(350)).await;
    let from = std::time::Instant::now();
    loop {
        let net = pending(id, began);
        let page = still(app, id).await;
        let quiet = page.as_ref().is_some_and(|p| p.quiet());
        if net.is_none() && quiet {
            return;
        }
        let spent = from.elapsed();
        let new_page = net == Some(true) || page.as_ref().is_none_or(|p| p.loading);
        // Only its content moves (a clock, a carousel): no use in waiting for it.
        let only_moves = net.is_none() && page.as_ref().is_some_and(|p| !p.loading);
        let most = if new_page { 6000 } else if only_moves { 1000 } else { 3000 };
        if spent >= Duration::from_millis(most) || crate::preview_page::waiting(id).is_some() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
}

/// What the page asked for since `began` and has not got yet: None nothing,
/// Some(true) a page, Some(false) data or scripts. What was already open
/// before (a long poll, a stream) does not count.
fn pending(id: u32, began: std::time::Instant) -> Option<bool> {
    let s = state();
    let open: Vec<&str> = s.net.get(&id)?.iter().filter(|r| waits_for(r, began)).map(|r| r.kind.as_str()).collect();
    (!open.is_empty()).then(|| open.contains(&"Document"))
}

fn waits_for(r: &Request, began: std::time::Instant) -> bool {
    !r.done && r.failed.is_empty() && r.at.is_some_and(|at| at >= began) && matches!(r.kind.as_str(), "Document" | "XHR" | "Fetch" | "Script")
}

/// How the page is (`STILL`).
struct Still {
    /// Milliseconds since its content last changed.
    ms: f64,
    /// The document itself is still arriving.
    loading: bool,
    complete: bool,
    /// It shows that it is working (a spinner, aria-busy).
    busy: bool,
}

impl Still {
    fn quiet(&self) -> bool {
        !self.loading && self.ms >= if self.complete { 150.0 } else { 400.0 }
    }
}

/// None while the page cannot answer (it is being replaced).
async fn still(app: &AppHandle, id: u32) -> Option<Still> {
    let raw = eval(app, id, &format!("{FRAMES}({STILL})()")).await.ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let yes = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Some(Still { ms: v.get("ms").and_then(Value::as_f64)?, loading: yes("loading"), complete: yes("complete"), busy: yes("busy") })
}

/// Since when the page (with its frames of the same site) has not changed: a
/// MutationObserver put at the first question, gone by itself 5 seconds after
/// the last one, so a page left alone has none.
const STILL: &str = r#"() => {
  let S = window.__eiStill;
  if (!S) { S = { last: performance.now(), seen: new Map(), timer: 0 }; Object.defineProperty(window, "__eiStill", { value: S, enumerable: false }); }
  for (const { doc } of window.__eiDocs()) {
    if (S.seen.has(doc)) continue;
    const o = new MutationObserver(() => { S.last = performance.now(); });
    o.observe(doc, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["class", "hidden", "disabled", "open", "src", "aria-hidden", "aria-expanded", "aria-busy", "aria-disabled"] });
    S.seen.set(doc, o); S.last = performance.now();
  }
  clearTimeout(S.timer);
  S.timer = setTimeout(() => { for (const o of S.seen.values()) o.disconnect(); S.seen.clear(); }, 5000);
  const seen = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (!el.checkVisibility || el.checkVisibility({ opacityProperty: true, visibilityProperty: true })); };
  const busy = window.__eiDocs().some(({ doc }) => Array.from(doc.querySelectorAll("[aria-busy=true], [role=progressbar], progress, [class*=spinner i], [class*=loading i], [class*=loader i]")).slice(0, 60).some(seen));
  return { ms: performance.now() - S.last, loading: document.readyState === "loading", complete: document.readyState === "complete", busy };
}"#;

/// Frames of the same site (17 Nov 2026: iLO and iDRAC have all their pages
/// in one): put once on the page's window, used by every script here.
/// `__eiDocs` the page and its readable frames (a frame of another site gives
/// no document: not read), `__eiFrameId` f1, f2… per frame (the prefix of its
/// refs, f1e5), `__eiOff` where a frame's element is on the page (clicks and
/// zones in the page's pixels). The guard on carts and payments looks at the
/// element, so it holds inside a frame too; a frame of the same site is the
/// same site for the permissions.
const FRAMES: &str = r#"(() => {
  if (window.__eiDocs) return;
  const def = (k, v) => Object.defineProperty(window, k, { value: v, enumerable: false });
  const ids = new WeakMap();
  let n = 0;
  def("__eiFrameId", (f) => { let id = ids.get(f); if (!id) { id = "f" + (++n); ids.set(f, id); } return id; });
  def("__eiDocOf", (f) => { try { const d = f.contentDocument; return d && d.body ? d : null; } catch (e) { return null; } });
  def("__eiDocs", () => {
    const out = [{ doc: document, frame: "" }];
    const seen = new Set([document]);
    for (let i = 0; i < out.length && out.length < 12; i++) {
      for (const f of out[i].doc.querySelectorAll("iframe, frame")) {
        const d = window.__eiDocOf(f);
        if (d && !seen.has(d)) { seen.add(d); out.push({ doc: d, frame: window.__eiFrameId(f) }); }
      }
    }
    return out;
  });
  def("__eiPrefix", (el) => { const v = el.ownerDocument && el.ownerDocument.defaultView; return (window.__eiX || "") + (v && v !== window && v.frameElement ? window.__eiFrameId(v.frameElement) : ""); });
  // Can a person click it? A point of it where it is the element on top (or
  // a part of it, or its label): { x, y } in its own frame; else why not.
  def("__eiHit", (el) => {
    const W = el.ownerDocument.defaultView;
    const say = (e) => { const t = (e.innerText || e.getAttribute("aria-label") || e.getAttribute("title") || e.id || "").replace(/\s+/g, " ").trim(); return (t.length > 60 ? t.slice(0, 60) + "…" : t) + " (" + e.tagName.toLowerCase() + ")"; };
    if (el.disabled || el.getAttribute("aria-disabled") === "true") return { why: "disabled" };
    let box = el;
    const r0 = el.getBoundingClientRect();
    const st = W.getComputedStyle(el);
    if (st.display === "none" || st.visibility === "hidden" || r0.width < 1 || r0.height < 1) {
      // A hidden checkbox or file field drawn by its label.
      const lab = el.labels && Array.from(el.labels).find((l) => l.getClientRects().length > 0);
      if (!lab) return { why: "hidden" };
      box = lab;
    }
    const r = box.getBoundingClientRect();
    const root = el.getRootNode && el.getRootNode().elementFromPoint ? el.getRootNode() : el.ownerDocument;
    const ours = (h) => h && (h === el || h === box || el.contains(h) || box.contains(h) || h.contains(el) || (h.closest && h.closest("label") && h.closest("label").control === el));
    let cover = null, inside = false;
    for (const [fx, fy] of [[0.5, 0.5], [0.25, 0.5], [0.75, 0.5], [0.5, 0.25], [0.5, 0.75], [0.15, 0.15], [0.85, 0.85]]) {
      const x = r.left + r.width * fx, y = r.top + r.height * fy;
      if (x < 0 || y < 0 || x >= W.innerWidth || y >= W.innerHeight) continue;
      inside = true;
      const h = root.elementFromPoint(x, y);
      if (ours(h)) return { x, y };
      if (h && !cover) cover = h;
    }
    if (!inside) return { why: "offscreen" };
    return { why: "covered", by: cover ? say(cover) : "" };
  });
  // Where a frame of another site, at `href`, is on this page (its content's corner).
  def("__eiXOff", (href) => {
    const all = window.__eiDocs().flatMap((x) => Array.from(x.doc.querySelectorAll("iframe, frame")));
    const origin = (u) => { try { return new URL(u, location.href).origin; } catch (e) { return ""; } };
    const f = all.find((f) => f.src === href) || all.find((f) => !window.__eiDocOf(f) && origin(f.src) === origin(href));
    if (!f) return null;
    const r = f.getBoundingClientRect(); const o = window.__eiOff(f);
    return [r.left + f.clientLeft + o[0], r.top + f.clientTop + o[1]];
  });
  def("__eiOff", (el) => {
    let x = 0, y = 0;
    let v = el.ownerDocument && el.ownerDocument.defaultView;
    while (v && v !== window && v.frameElement) {
      const f = v.frameElement; const r = f.getBoundingClientRect();
      x += r.left + f.clientLeft; y += r.top + f.clientTop;
      v = v.parent;
    }
    return [x, y];
  });
})();"#;

/// The page's tree, as screen readers see it: one line per landmark, heading,
/// control or text, indented. Controls get a ref (e1, e2…) that stays the same
/// for the same element while the page lives, so an old ref never points at
/// another element. With a modal open only the modal is read. A password
/// field never shows its value.
const SNAPSHOT: &str = r#"() => {
  if (!window.__eiRefs) Object.defineProperty(window, "__eiRefs", { value: { byEl: new WeakMap(), byRef: new Map(), n: 0 }, enumerable: false });
  const R = window.__eiRefs;
  const refOf = (el) => { let r = R.byEl.get(el); if (!r) { r = window.__eiPrefix(el) + "e" + (++R.n); R.byEl.set(el, r); R.byRef.set(r, new WeakRef(el)); } return r; };
  const shown = (el) => {
    if (el.getAttribute("aria-hidden") === "true" || el.hidden) return false;
    const s = el.ownerDocument.defaultView.getComputedStyle(el);
    if (s.display === "none" || s.visibility === "hidden" || s.opacity === "0") return false;
    return el.getClientRects().length > 0 || s.display === "contents";
  };
  const clip = (t, n) => { t = (t || "").replace(/\s+/g, " ").trim(); return t.length > n ? t.slice(0, n) + "…" : t; };
  const roleOf = (el) => {
    const r = el.getAttribute("role"); if (r) return r;
    const tag = el.tagName.toLowerCase();
    if (tag === "a") return el.hasAttribute("href") ? "link" : "";
    if (tag === "button" || tag === "summary") return "button";
    if (tag === "input") {
      const ty = (el.type || "text").toLowerCase();
      if (ty === "hidden") return "";
      if (["button", "submit", "reset", "image"].includes(ty)) return "button";
      if (ty === "checkbox" || ty === "radio") return ty;
      if (ty === "range") return "slider";
      if (ty === "search") return "searchbox";
      return "textbox";
    }
    if (tag === "textarea") return "textbox";
    if (tag === "select") return el.multiple ? "listbox" : "combobox";
    if (/^h[1-6]$/.test(tag)) return "heading";
    if (tag === "img") return el.getAttribute("alt") ? "img" : "";
    if (el.getAttribute("contenteditable") === "true" || el.getAttribute("contenteditable") === "") return "textbox";
    return { nav: "navigation", main: "main", header: "banner", footer: "contentinfo", form: "form", dialog: "dialog", aside: "complementary", table: "table", iframe: "iframe", frame: "iframe" }[tag] || "";
  };
  const CONTROL = new Set(["link", "button", "textbox", "searchbox", "checkbox", "radio", "slider", "combobox", "listbox", "tab", "menuitem", "switch", "option", "menuitemcheckbox", "menuitemradio", "spinbutton", "treeitem"]);
  const nameOf = (el) => {
    const by = el.getAttribute("aria-labelledby");
    if (by) { const t = by.split(/\s+/).map((i) => el.ownerDocument.getElementById(i)).filter(Boolean).map((e) => e.innerText).join(" "); if (t.trim()) return clip(t, 80); }
    const direct = el.getAttribute("aria-label") || (el.labels && el.labels[0] && el.labels[0].innerText) || el.getAttribute("alt") || "";
    if (direct.trim()) return clip(direct, 80);
    const tag = el.tagName;
    if (tag === "INPUT" && ["button", "submit", "reset"].includes(el.type)) return clip(el.value, 80);
    if (tag !== "INPUT" && tag !== "TEXTAREA" && tag !== "SELECT") { const t = clip(el.innerText, 80); if (t) return t; }
    return clip(el.getAttribute("placeholder") || el.getAttribute("title") || el.getAttribute("name") || "", 80);
  };
  const lines = [];
  const MAX = 800;
  const walk = (node, depth) => {
    for (const child of node.childNodes) {
      if (lines.length >= MAX) return;
      if (child.nodeType === 3) {
        const t = clip(child.textContent, 200);
        if (t) lines.push("  ".repeat(depth) + "- text: " + JSON.stringify(t));
        continue;
      }
      if (child.nodeType !== 1) continue;
      const el = child;
      const tag = el.tagName;
      if (tag === "SCRIPT" || tag === "STYLE" || tag === "NOSCRIPT" || tag === "TEMPLATE") continue;
      if (tag.toLowerCase() === "svg" && !el.getAttribute("aria-label")) continue;
      if (!shown(el)) continue;
      const role = roleOf(el);
      const pad = "  ".repeat(depth);
      if (CONTROL.has(role)) {
        let line = pad + "- " + role + " " + JSON.stringify(nameOf(el)) + " [ref=" + refOf(el) + "]";
        if (tag === "INPUT" && el.type === "password") line += " [password]";
        else if ((tag === "INPUT" || tag === "TEXTAREA") && !["checkbox", "radio", "button", "submit", "reset"].includes(el.type) && el.value) line += ": " + JSON.stringify(clip(el.value, 120));
        if (tag === "SELECT") line += ": " + JSON.stringify(clip(el.selectedOptions[0] ? el.selectedOptions[0].text : "", 80)) + " (" + Array.from(el.options).slice(0, 12).map((o) => clip(o.text, 30)).join(" | ") + ")";
        if (el.checked || el.getAttribute("aria-checked") === "true") line += " [checked]";
        if (el.disabled || el.getAttribute("aria-disabled") === "true") line += " [disabled]";
        const ex = el.getAttribute("aria-expanded"); if (ex) line += " [expanded=" + ex + "]";
        if (el.getAttribute("aria-selected") === "true") line += " [selected]";
        if (role === "link" && el.href) line += " -> " + clip(el.href, 120);
        lines.push(line);
        continue;
      }
      if (role === "heading") { lines.push(pad + "- heading " + JSON.stringify(clip(el.innerText, 120)) + " [level=" + (el.getAttribute("aria-level") || tag.slice(1)) + "]"); continue; }
      if (role === "img") { lines.push(pad + "- img " + JSON.stringify(nameOf(el))); continue; }
      if (role === "iframe") {
        const d = window.__eiDocOf(el);
        const name = JSON.stringify(clip(el.getAttribute("title") || el.getAttribute("name") || el.src, 80));
        // Another site's: read by WebView2 (preview_page.rs), put here by page_snapshot.
        if (!d) { lines.push(pad + "- iframe " + name + " \u0001" + el.src + "\u0001"); continue; }
        lines.push(pad + "- iframe " + name + " [frame=" + window.__eiFrameId(el) + "]:");
        walk(d.body, depth + 1);
        continue;
      }
      let inner = depth;
      if (role) { lines.push(pad + "- " + role + (el.getAttribute("aria-label") ? " " + JSON.stringify(clip(el.getAttribute("aria-label"), 60)) : "") + ":"); inner = depth + 1; }
      walk(el.shadowRoot || el, inner);
    }
  };
  const modals = Array.from(document.querySelectorAll("dialog[open], [aria-modal=true]")).filter(shown);
  const root = modals.length ? modals[modals.length - 1] : document.body;
  if (root) walk(root, 0);
  if (lines.length >= MAX) lines.push("… (pagina lunga: tagliata)");
  return { title: document.title, url: location.href, modal: modals.length > 0, tree: lines.join("\n") };
}"#;

/// preview_find: the elements whose name or text has the words, as lines like
/// preview_snapshot's (same refs), at most 25, each with the heading it is under.
const FIND_ALL: &str = r#"(q) => {
  if (!window.__eiRefs) Object.defineProperty(window, "__eiRefs", { value: { byEl: new WeakMap(), byRef: new Map(), n: 0 }, enumerable: false });
  const R = window.__eiRefs;
  const refOf = (el) => { let r = R.byEl.get(el); if (!r) { r = window.__eiPrefix(el) + "e" + (++R.n); R.byEl.set(el, r); R.byRef.set(r, new WeakRef(el)); } return r; };
  const clip = (t, n) => { t = (t || "").replace(/\s+/g, " ").trim(); return t.length > n ? t.slice(0, n) + "…" : t; };
  const want = q.toLowerCase().split(/\s+/).filter(Boolean);
  const shown = (el) => { const s = el.ownerDocument.defaultView.getComputedStyle(el); return s.display !== "none" && s.visibility !== "hidden" && el.getClientRects().length > 0; };
  const nameOf = (el) => clip(el.getAttribute("aria-label") || (el.labels && el.labels[0] && el.labels[0].innerText) || el.innerText || el.value || el.getAttribute("placeholder") || el.getAttribute("title") || el.getAttribute("alt") || "", 100);
  const has = (t) => { t = t.toLowerCase(); return want.every((w) => t.includes(w)); };
  const roleOf = (el) => el.getAttribute("role") || ({ A: "link", BUTTON: "button", INPUT: "textbox", TEXTAREA: "textbox", SELECT: "combobox", IMG: "img", H1: "heading", H2: "heading", H3: "heading", H4: "heading", H5: "heading", H6: "heading" }[el.tagName] || "text");
  const under = (el) => { let e = el; while (e && e !== e.ownerDocument.body) { let p = e.previousElementSibling; while (p) { if (/^H[1-6]$/.test(p.tagName)) return clip(p.innerText, 50); p = p.previousElementSibling; } e = e.parentElement; } return ""; };
  const docs = window.__eiDocs().map((x) => x.doc);
  const controls = docs.flatMap((d) => Array.from(d.querySelectorAll("a[href], button, input:not([type=hidden]), textarea, select, img[alt], h1, h2, h3, h4, h5, h6, [role], label, summary")));
  const out = [];
  const seen = new Set();
  for (const el of controls) {
    if (out.length >= 25) break;
    if (!shown(el)) continue;
    const name = nameOf(el);
    if (!name || !has(name + " " + (el.getAttribute("name") || ""))) continue;
    seen.add(el);
    const h = under(el);
    out.push("- " + roleOf(el) + " " + JSON.stringify(name) + " [ref=" + refOf(el) + "]" + (el.href ? " -> " + clip(el.href, 120) : "") + (h ? "  (sotto «" + h + "»)" : ""));
  }
  // Plain text too (a price, a code), as its smallest block.
  if (out.length < 25) {
    for (const d of docs) {
    const walker = d.createTreeWalker(d.body, NodeFilter.SHOW_TEXT);
    let n;
    while ((n = walker.nextNode()) && out.length < 25) {
      const el = n.parentElement;
      if (!el || seen.has(el) || ["SCRIPT", "STYLE", "NOSCRIPT"].includes(el.tagName) || !has(n.textContent) || !shown(el)) continue;
      const block = el.closest("li, tr, article, p, div, td, dd, span") || el;
      if (seen.has(block)) continue;
      seen.add(block);
      out.push("- text " + JSON.stringify(clip(block.innerText, 160)) + " [ref=" + refOf(block) + "]");
    }
    }
  }
  return out;
}"#;

/// preview_extract: products read from the page without knowing the site, in
/// order: schema.org Product (JSON-LD, microdata), meta product:/og:, the
/// page's dataLayer, the JSON answers it received (`bodies`), or the user's
/// selectors from a portal's recipe. With `url` (same site only, GET, with the
/// session) another page or the site's own search answer, as JSON with `json`.
/// The same product from two sources is merged.
const EXTRACT: &str = r#"async (o) => {
  const clip = (t, n) => { t = (t == null ? "" : String(t)).replace(/\s+/g, " ").trim(); return t.length > n ? t.slice(0, n) + "…" : t; };
  const num = (v) => {
    if (v == null || v === "") return null;
    if (typeof v === "number") return v;
    let s = String(v).replace(/[^\d.,-]/g, "");
    if (!s) return null;
    const c = s.lastIndexOf(","), d = s.lastIndexOf(".");
    if (c > d) s = s.replace(/\./g, "").replace(",", "."); else s = s.replace(/,/g, "");
    const n = parseFloat(s);
    return isNaN(n) ? null : n;
  };
  let base = location.href;
  const abs = (u) => { try { return u ? new URL(String(u), base).href : ""; } catch (e) { return ""; } };
  const items = [];
  const sources = [];
  // The same product from two sources (same name, or same code) becomes one,
  // the first source's values winning.
  const norm = (t) => String(t || "").toLowerCase().replace(/\s+/g, " ").trim();
  const add = (p, src) => {
    if (!p || !(p.name || p.sku)) return;
    for (const k of Object.keys(p)) if (p[k] == null || p[k] === "" || (Array.isArray(p[k]) && !p[k].length)) delete p[k];
    const same = items.find((i) => (p.name && norm(i.name) === norm(p.name)) || (p.sku && i.sku && norm(i.sku) === norm(p.sku)));
    if (same) { for (const k of Object.keys(p)) if (same[k] == null) same[k] = p[k]; }
    else items.push(p);
    if (!sources.includes(src)) sources.push(src);
  };
  const avail = (v) => clip(String(v || "").replace(/^https?:\/\/schema\.org\//, ""), 40);
  const first = (v) => [].concat(v == null ? [] : v)[0];
  // schema.org Product in JSON-LD (also inside @graph, ItemList, variants).
  const ldProduct = (x) => {
    let off = first(x.offers) || {};
    if (off.offers) off = first(off.offers) || off;
    const spec = first(off.priceSpecification) || {};
    return {
      name: clip(x.name, 200), sku: clip(x.sku || x.productID, 60), mpn: clip(x.mpn, 60),
      gtin: clip(x.gtin13 || x.gtin || x.gtin12 || x.gtin14 || x.gtin8, 20),
      brand: clip(x.brand && typeof x.brand === "object" ? x.brand.name : x.brand, 60),
      price: num(off.price != null ? off.price : off.lowPrice != null ? off.lowPrice : spec.price),
      currency: off.priceCurrency || spec.priceCurrency || "",
      vat_included: spec.valueAddedTaxIncluded,
      availability: avail(off.availability), url: abs(x.url || off.url),
      images: [].concat(x.image || []).map((i) => abs(typeof i === "object" ? i.url || i.contentUrl : i)).filter(Boolean).slice(0, 5),
      description: clip(x.description, 300),
    };
  };
  const fromLd = (doc) => {
    for (const s of doc.querySelectorAll('script[type="application/ld+json"]')) {
      let j; try { j = JSON.parse(s.textContent); } catch (e) { continue; }
      const walk = (x, d) => {
        if (!x || typeof x !== "object" || d > 6) return;
        if (Array.isArray(x)) { x.forEach((e) => walk(e, d + 1)); return; }
        const t = [].concat(x["@type"] || []);
        if (t.includes("Product") || t.includes("IndividualProduct")) add(ldProduct(x), "json-ld");
        for (const k of ["@graph", "itemListElement", "item", "mainEntity", "hasVariant"]) if (x[k]) walk(x[k], d + 1);
      };
      walk(j, 0);
    }
  };
  const fromMicro = (doc) => {
    for (const el of doc.querySelectorAll('[itemtype*="schema.org/Product"]')) {
      const prop = (n) => { const e = el.querySelector('[itemprop="' + n + '"]'); return e ? e.getAttribute("content") || e.getAttribute("src") || e.getAttribute("href") || e.textContent : ""; };
      add({ name: clip(prop("name"), 200), sku: clip(prop("sku"), 60), mpn: clip(prop("mpn"), 60), gtin: clip(prop("gtin13") || prop("gtin"), 20), brand: clip(prop("brand"), 60), price: num(prop("price")), currency: prop("priceCurrency"), availability: avail(prop("availability")), url: abs(prop("url")), images: [abs(prop("image"))].filter(Boolean), description: clip(prop("description"), 300) }, "microdata");
    }
  };
  const fromMeta = (doc) => {
    const m = (p) => { const e = doc.querySelector('meta[property="' + p + '"],meta[name="' + p + '"]'); return e ? e.getAttribute("content") || "" : ""; };
    const price = m("product:price:amount") || m("og:price:amount");
    if (price || m("og:type") === "product") add({ name: clip(m("og:title"), 200), price: num(price), currency: m("product:price:currency") || m("og:price:currency"), availability: avail(m("product:availability")), url: abs(m("og:url")), images: [abs(m("og:image"))].filter(Boolean), description: clip(m("og:description"), 300) }, "meta");
  };
  // Lists of things that look like products in any JSON (an API's answer, a dataLayer).
  const NAME = ["name", "title", "item_name", "product_name", "productName", "nome", "label", "description", "descrizione"];
  const PRICE = ["price_amount", "price", "prezzo", "unitPrice", "unit_price", "netPrice", "net_price", "priceNet", "finalPrice", "final_price", "salePrice", "sale_price", "priceValue", "prezzo_netto", "amount"];
  const SKU = ["sku", "reference", "code", "codice", "item_id", "productNumber", "ordernumber", "orderNumber", "partNumber", "part_number", "mpn", "id_product", "productId"];
  const IMG = ["image", "images", "img", "imageUrl", "image_url", "thumbnail", "thumb", "picture", "cover", "media"];
  const URLK = ["url", "link", "href", "product_url", "productUrl", "canonical_url", "permalink"];
  const scalar = (v) => v != null && v !== "" && typeof v !== "object";
  const pick = (x, keys) => {
    for (const k of keys) if (scalar(x[k])) return x[k];
    for (const k of keys) { const v = x[k]; if (v && typeof v === "object" && !Array.isArray(v)) for (const kk of ["amount", "value", "gross", "net", "price", "formatted"]) if (scalar(v[kk])) return v[kk]; }
    return null;
  };
  const deepImage = (v, d) => {
    if (d > 4 || v == null) return "";
    if (typeof v === "string") return /\.(jpe?g|png|webp|gif|avif)(\?|$)/i.test(v) || /^https?:\/\/.*\/(img|image|media)/i.test(v) ? v : "";
    if (Array.isArray(v)) { for (const e of v) { const r = deepImage(e, d + 1); if (r) return r; } return ""; }
    if (typeof v === "object") { for (const k of ["large", "url", "src", "href", "medium", "original", ...Object.keys(v)]) { const r = deepImage(v[k], d + 1); if (r) return r; } }
    return "";
  };
  const looksLike = (x) => x && typeof x === "object" && !Array.isArray(x) && pick(x, NAME) != null && (pick(x, PRICE) != null || pick(x, SKU) != null);
  const get = (x, path) => String(path || "").split(".").filter(Boolean).reduce((a, k) => (a == null ? a : a[k]), x);
  const mapJson = (x) => {
    if (o.fields) {
      const f = o.fields, p = {};
      for (const k of Object.keys(f)) {
        const v = get(x, f[k]);
        p[k] = k === "price" ? num(v) : k === "images" ? [].concat(v || []).map((i) => abs(deepImage(i, 0) || i)).filter(Boolean).slice(0, 5) : k === "url" ? abs(v) : clip(v && typeof v === "object" ? JSON.stringify(v) : v, 300);
      }
      return p;
    }
    const img = IMG.map((k) => deepImage(x[k], 0)).find(Boolean) || "";
    return {
      name: clip(pick(x, NAME), 200), sku: clip(pick(x, SKU), 60),
      brand: clip(x.brand && typeof x.brand === "object" ? x.brand.name : x.brand || x.item_brand || x.manufacturer, 60),
      price: num(pick(x, PRICE)), currency: clip(x.currency || x.priceCurrency || "", 5),
      availability: clip(scalar(x.availability) ? x.availability : x.availability_message || x.stock || x.disponibilita || (scalar(x.quantity) ? "qty " + x.quantity : ""), 40),
      url: abs(pick(x, URLK)), images: img ? [abs(img)] : [],
    };
  };
  const fromJson = (j, src) => {
    if (o.items) { [].concat(get(j, o.items) || []).forEach((x) => add(mapJson(x), src)); return; }
    let best = null;
    const walk = (x, d) => {
      if (d > 8 || !x || typeof x !== "object") return;
      if (Array.isArray(x)) {
        const hits = x.filter(looksLike);
        if (hits.length && (!best || hits.length > best.length)) best = hits;
        x.slice(0, 60).forEach((e) => walk(e, d + 1));
        return;
      }
      if (!best && looksLike(x)) best = [x];
      for (const k of Object.keys(x)) walk(x[k], d + 1);
    };
    walk(j, 0);
    (best || []).forEach((x) => add(mapJson(x), src));
  };
  const fromDataLayer = () => {
    const dl = Array.isArray(window.dataLayer) ? window.dataLayer : [];
    for (const e of dl.slice(-80)) {
      if (!e || typeof e !== "object") continue;
      const x = Array.isArray(e) ? e : e.length !== undefined ? Array.from(e) : e;
      const ec = Array.isArray(x) ? x[2] : x.ecommerce;
      if (ec && typeof ec === "object") fromJson(ec, "dataLayer");
    }
  };
  // The user's own selectors, from a portal's recipe: "a.title", "img@src".
  const fromSelectors = (doc) => {
    const s = o.selectors;
    const val = (root, sel) => {
      if (!sel) return "";
      const at = String(sel).lastIndexOf("@");
      const css = at >= 0 ? String(sel).slice(0, at) : String(sel);
      const attr = at >= 0 ? String(sel).slice(at + 1) : "";
      const e = css ? root.querySelector(css) : root;
      if (!e) return "";
      return attr ? e.getAttribute(attr) || "" : e.textContent;
    };
    for (const it of Array.from(doc.querySelectorAll(s.item || "body")).slice(0, 200)) {
      const p = {};
      for (const k of Object.keys(s)) {
        if (k === "item") continue;
        const v = val(it, s[k]);
        p[k] = k === "price" ? num(v) : k === "images" || k === "image" ? [abs(v)].filter(Boolean) : k === "url" ? abs(v) : clip(v, 300);
      }
      if (p.image) { p.images = p.image; delete p.image; }
      add(p, "selettori");
    }
  };
  const html = (doc) => { if (o.selectors) fromSelectors(doc); fromLd(doc); fromMicro(doc); fromMeta(doc); };
  if (o.url) {
    const u = new URL(o.url, location.href);
    if (u.origin !== location.origin) return { error: "cross" };
    const r = await fetch(u.href, { credentials: "include", headers: o.json ? { "Accept": "application/json, text/javascript, */*; q=0.01", "X-Requested-With": "XMLHttpRequest" } : {} });
    const text = await r.text();
    base = u.href;
    if (!r.ok) return { error: "status", status: r.status };
    let j = null;
    try { j = JSON.parse(text); } catch (e) {}
    if (j != null) fromJson(j, "json");
    else html(new DOMParser().parseFromString(text, "text/html"));
  } else {
    for (const x of window.__eiDocs()) html(x.doc);
    fromDataLayer();
    for (const b of o.bodies || []) { let j = null; try { j = JSON.parse(b); } catch (e) {} if (j != null) fromJson(j, "rete"); }
  }
  return { url: base, sources, count: items.length, items: items.slice(0, o.limit || 20) };
}"#;

/// preview_save_images: at most this many at once, this big each.
const MAX_IMAGES: usize = 20;
const MAX_IMAGE_BYTES: usize = 15 * 1024 * 1024;

/// A picture from the web into the Vassoio: downloaded (with the tab's page as
/// referer), or through the page itself when its site wants the session.
async fn save_image(app: &AppHandle, tab: Option<&Tab>, url: &str, name: &str) -> Result<crate::files::DroppedFile, String> {
    let parsed = tauri::Url::parse(url).map_err(|_| t("Indirizzo non valido.").to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(t("Solo indirizzi http e https.").into());
    }
    let referer = tab.map(|tb| tb.target.clone()).unwrap_or_default();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build().map_err(|e| e.to_string())?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) EasyIsland").header("Accept", "image/*");
    if !referer.is_empty() {
        req = req.header("Referer", &referer);
    }
    let direct = match req.send().await {
        Ok(r) if r.status().is_success() => {
            let kind = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default().to_ascii_lowercase();
            let bytes = r.bytes().await.map_err(|e| e.without_url().to_string())?;
            Some((kind, bytes.to_vec()))
        }
        _ => None,
    };
    // Refused (a login, a referer check): the page of the same site fetches it with its session.
    let (kind, bytes) = match direct {
        Some(x) => x,
        None => {
            let tb = tab.filter(|tb| host_of(&tb.target) == host_of(url)).ok_or_else(|| t("Il sito non dà la foto (serve l'accesso?): apri la sua pagina nell'Anteprima e riprova.").to_string())?;
            let script = format!("(async (u) => {{ const r = await fetch(u, {{ credentials: 'include' }}); if (!r.ok) return {{ error: r.status }}; const b = new Uint8Array(await r.arrayBuffer()); let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode.apply(null, b.subarray(i, i + 32768)); return {{ type: r.headers.get('content-type') || '', data: btoa(s) }}; }})({})", json!(url));
            let v = eval_async(app, tb.id, &script).await?;
            if v.get("error").is_some() {
                return Err(t("Il sito non dà la foto (serve l'accesso?): apri la sua pagina nell'Anteprima e riprova.").into());
            }
            let data = v.get("data").and_then(Value::as_str).unwrap_or_default();
            let bytes = crate::backup::base64_decode(data).ok_or_else(|| t("Foto non leggibile.").to_string())?;
            (v.get("type").and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase(), bytes)
        }
    };
    if !kind.starts_with("image/") {
        return Err(tf("Non è un'immagine ({k}).", &[("k", &kind)]));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(t("La foto supera 15 MB.").into());
    }
    let ext = match kind.split(';').next().unwrap_or_default().trim() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "image/avif" => "avif",
        "image/svg+xml" => "svg",
        _ => "img",
    };
    let file_name = image_name(name, url, ext);
    let dir = std::env::temp_dir().join("EasyIsland").join("foto");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&file_name);
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    let p = path.to_string_lossy().to_string();
    let file = tauri::async_runtime::spawn_blocking(move || crate::files::ingest(&p)).await.map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&path);
    file
}

/// "U7-Pro" (or the address's last part) as a file name, with its extension.
fn image_name(name: &str, url: &str, ext: &str) -> String {
    let from_url = url.split(['?', '#']).next().unwrap_or_default().rsplit('/').next().unwrap_or_default();
    let base = if name.trim().is_empty() { from_url.rsplit_once('.').map_or(from_url, |(b, _)| b) } else { name.trim() };
    let clean: String = base.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.') { c } else { '_' }).collect::<String>().trim_matches(['.', ' ']).chars().take(80).collect();
    format!("{}.{ext}", if clean.is_empty() { "foto" } else { &clean })
}

/// "www.shop.it" and "b2b.shop.it" are the same site; "shop.it.evil.com" is not.
fn same_site(a: &str, b: &str) -> bool {
    let base = |h: &str| {
        let parts: Vec<&str> = h.trim_start_matches("www.").split('.').collect();
        let n = parts.len();
        if n >= 2 { format!("{}.{}", parts[n - 2], parts[n - 1]) } else { h.to_string() }
    };
    a == b || base(a) == base(b)
}

/// preview_login: the user and password in the page's login form, as typed
/// ("input" and "change" events), then sent. "both", "user" (a page that asks
/// the password later), "pass" or "none".
const LOGIN: &str = r#"(user, pass, submit) => {
  const shown = (e) => e && e.offsetParent !== null && !e.disabled && !e.readOnly;
  const set = (el, v) => {
    el.focus();
    const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    const d = Object.getOwnPropertyDescriptor(proto, "value");
    if (d && d.set) d.set.call(el, v); else el.value = v;
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const pw = Array.from(document.querySelectorAll("input[type=password]")).find(shown);
  const scope = (pw && (pw.form || pw.closest("form,div"))) || document;
  const users = Array.from(scope.querySelectorAll("input")).filter((e) => shown(e) && /^(text|email|tel|)$/.test((e.getAttribute("type") || "").toLowerCase()));
  const byName = users.find((e) => /user|mail|login|account|utente|codice/i.test([e.name, e.id, e.autocomplete, e.placeholder, e.getAttribute("aria-label")].join(" ")));
  const u = byName || (pw ? users.filter((e) => e.compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING).pop() : users[0]);
  if (!pw && !u) return "none";
  if (u && user) set(u, user);
  if (pw) set(pw, pass);
  if (submit) {
    const f = (pw || u).form;
    const btn = f ? Array.from(f.querySelectorAll("button, input[type=submit]")).find((b) => shown(b) && (b.type === "submit" || /accedi|entra|login|log in|sign in|avanti|continua|next/i.test(b.innerText || b.value || ""))) : null;
    if (btn) btn.click(); else if (f && f.requestSubmit) f.requestSubmit(); else (pw || u).dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  }
  return pw ? (u ? "both" : "pass") : "user";
}"#;

/// preview_wait: true when the text is there, the gone text is not, the selector matches.
const WAIT: &str = r#"(q) => {
  const docs = window.__eiDocs().map((x) => x.doc);
  const body = docs.map((d) => (d.body ? d.body.innerText : "")).join("\n");
  if (q.hash || q.before != null) {
    let h = 0;
    for (let i = 0; i < body.length; i++) h = (h * 31 + body.charCodeAt(i)) | 0;
    const now = String(h) + ":" + body.length;
    if (q.hash) return now;
    if (now === q.before) return false;
  }
  // As a person reads it: a title drawn in capitals, a line broken in two.
  const flat = (t) => t.replace(/\s+/g, " ").trim().toLowerCase();
  const all = q.text || q.gone ? flat(body) : "";
  if (q.text && !all.includes(flat(q.text))) return false;
  if (q.gone && all.includes(flat(q.gone))) return false;
  try { if (q.selector && !docs.some((d) => d.querySelector(q.selector))) return false; } catch (e) { return false; }
  return document.readyState !== "loading";
}"#;

/// The widest screenshot sent as an image without a scale asked: as the
/// desktop view (DESKTOP_W), no more.
const SHOT_WIDTH: f64 = 1280.0;
/// Larger than this, the image is not sent: the file is there.
const SHOT_MAX_B64: usize = 4_000_000;

/// The last screenshots (path, PNG in base64), until agent::call takes them.
static SHOTS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub(crate) fn keep_shot(path: &str, b64: String) {
    let mut all = SHOTS.lock().unwrap();
    all.retain(|(p, _)| p != path);
    if b64.len() <= SHOT_MAX_B64 {
        all.push((path.to_string(), b64));
    }
    // Taken only by an MCP answer: the in-app engines read the file.
    while all.len() > 3 {
        all.remove(0);
    }
}

/// The screenshot named in a tool's answer (preview_screenshot, or the last step
/// of preview_steps), once: the PNG in base64.
pub fn take_shot(text: &str) -> Option<String> {
    let mut all = SHOTS.lock().unwrap();
    let i = all.iter().rposition(|(p, _)| text.contains(p.as_str()))?;
    Some(all.remove(i).1)
}

/// How long preview_wait waits: `minutes` (up to 10) or `timeout` in seconds
/// (up to 600); 10 seconds when neither is given.
fn wait_seconds(args: &Value) -> u64 {
    if let Some(m) = args.get("minutes").and_then(Value::as_f64).filter(|m| *m > 0.0) {
        return ((m * 60.0).round() as u64).clamp(1, MAX_WAIT);
    }
    args.get("timeout").and_then(Value::as_u64).unwrap_or(10).clamp(1, MAX_WAIT)
}

/// A pause among the steps longer than this is meant: kept whole.
const MAX_EARLY: u64 = 15;

/// The longest wait: an update or a reboot of a server takes minutes. Under
/// easyisland-hook's `CALL_BUDGET` (mcp.rs).
const MAX_WAIT: u64 = 600;

/// «Ferma» on a turn: the waits running stop (lib.rs chat_stop, stop_turn,
/// stop_task_turn). One count for all of them: a wait of another conversation
/// stops too, and the engine can wait again.
static WAIT_STOPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn stops() -> u64 {
    WAIT_STOPS.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn stop_waits() {
    WAIT_STOPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Messages written by the user into a turn going on, by conversation. Claude
/// Code reads them only between two steps: on the laptop, 22 Dec 2026, one sat
/// behind a ten-minute wait until the user stopped the turn.
static SPOKEN: std::sync::LazyLock<Mutex<HashMap<String, u64>>> = std::sync::LazyLock::new(Default::default);

/// A message went into the turn of this conversation (lib.rs chat_steer): its waits end.
pub fn user_spoke(sid: &str) {
    *SPOKEN.lock().unwrap_or_else(|e| e.into_inner()).entry(sid.to_string()).or_default() += 1;
}

pub(crate) fn spoken(sid: &str) -> u64 {
    SPOKEN.lock().unwrap_or_else(|e| e.into_inner()).get(sid).copied().unwrap_or(0)
}

/// What a wait ended by the user's message gives back to the engine.
pub(crate) fn user_wrote() -> String {
    t("Attesa finita prima: l'utente ti ha scritto. Leggi il suo messaggio e rispondigli; ciò che aspettavi non è ancora successo, se serve aspetta di nuovo.").to_string()
}

/// How long a wait goes on before a sign-in page counts as waiting for the user.
const SIGN_IN_AFTER: Duration = Duration::from_secs(5);

/// A password field in sight and still empty. Only that comes back, never a value.
const SIGN_IN: &str = r#"() => window.__eiDocs().some((x) => [...x.doc.querySelectorAll('input[type="password"]')].some((i) => !i.value && !i.disabled && i.getClientRects().length > 0))"#;

/// The page asks for a sign-in while the engine waits: the user is told, once.
/// On the laptop, 22 Dec 2026, a chat waited ten minutes for it without a word.
async fn tell_sign_in(app: &AppHandle, tb: &Tab) -> bool {
    if !eval(app, tb.id, &format!("{FRAMES}({SIGN_IN})()")).await.is_ok_and(|r| r.trim() == "true") {
        return false;
    }
    let site = host_of(&tb.target).unwrap_or_else(|| tb.title.clone());
    let text = if tb.chrome.is_some() {
        tf("{s} chiede l'accesso: entra tu nella scheda di Chrome, poi la chat va avanti da sola.", &[("s", &site)])
    } else {
        tf("{s} chiede l'accesso: entra tu nell'Anteprima, poi la chat va avanti da sola.", &[("s", &site)])
    };
    crate::automations::notice(app, &t("La chat aspetta che tu acceda"), &text, "warn");
    crate::log::line("anteprima: attesa su una pagina di accesso, avvisato l'utente".to_string());
    true
}

/// «45 secondi», «3 minuti», «2 min 30 s».
fn span(secs: u64) -> String {
    match (secs / 60, secs % 60) {
        (0, s) => tf("{n} secondi", &[("n", &s.to_string())]),
        (m, 0) => tf("{n} minuti", &[("n", &m.to_string())]),
        (m, s) => tf("{m} min {s} s", &[("m", &m.to_string()), ("s", &s.to_string())]),
    }
}

/// Finds the element of preview_click / preview_type: a ref of preview_snapshot,
/// a CSS selector, or the visible text (or label, placeholder, value) of a
/// button, link or field. Typing never goes in a password or payment field;
/// with `guard` (a click, a key on it) nothing that buys, orders or fills a
/// cart: those the user does.
const FIND: &str = r#"(q, act, typing, guard) => {
  let el = null;
  if (q.ref) {
    const w = window.__eiRefs && window.__eiRefs.byRef.get(q.ref);
    el = w && w.deref();
    if (!el || !el.isConnected) return { error: "Il riferimento " + q.ref + " non è più nella pagina: rifai preview_snapshot." };
  }
  const docs = window.__eiDocs().map((x) => x.doc);
  try { if (!el && q.selector) for (const d of docs) { el = d.querySelector(q.selector); if (el) break; } } catch (e) { return { error: "Selettore non valido: " + q.selector }; }
  if (!el && q.text) {
    const want = q.text.trim().toLowerCase();
    const all = docs.flatMap((d) => Array.from(d.querySelectorAll("a, button, input, textarea, select, label, summary, [role=button], [role=link], [role=tab], [role=menuitem], [onclick], [contenteditable=true]")));
    const name = (e) => [e.innerText, e.value, e.getAttribute("aria-label"), e.getAttribute("placeholder"), e.getAttribute("title"), e.getAttribute("name")].filter(Boolean).join(" ").trim().toLowerCase();
    // Typing: the fields first («Cerca» took the button «Ricerca» before «Cerca in Wikipedia», 1 Dec 2026).
    const field = (e) => { const c = e.tagName === "LABEL" && e.control ? e.control : e; return c.matches("textarea, select, [contenteditable=true], input:not([type=button]):not([type=submit]):not([type=reset]):not([type=checkbox]):not([type=radio]):not([type=hidden]):not([type=image])"); };
    // Of two with the same words, the one on screen (a closed menu has them too).
    const seen = (e) => e.getClientRects().length > 0;
    const pick = (list) => { const same = list.filter((e) => name(e) === want); if (same.length) return same.find(seen) || same[0]; const some = list.filter((e) => name(e).includes(want)); return some.find(seen) || some[0]; };
    el = (typing && pick(all.filter(field))) || pick(all);
    if (el && el.tagName === "LABEL" && el.control) el = el.control;
  }
  if (!el) return { missing: true, error: "Elemento non trovato nella pagina: se è cambiata (ricaricata, un'altra schermata), guardala di nuovo con preview_snapshot o preview_find." };
  if (typing && (el.type === "password" || /cc-|card|cvc|iban/i.test(el.getAttribute("autocomplete") || "") || /card|cvc|cvv|iban/i.test(el.name || ""))) return { error: "Password e dati di pagamento non si scrivono da qui. Per un accesso usa preview_login: con la password salvata, con Devolutions o con user e password scritti dall'utente in questa chat. I dati di pagamento li scrive l'utente." };
  const what = ((el.innerText || el.value || el.getAttribute("aria-label") || el.getAttribute("placeholder") || el.tagName) + "").trim().slice(0, 60);
  if (guard) {
    const words = [el.innerText, el.value, el.getAttribute("aria-label"), el.getAttribute("title"), el.getAttribute("name"), el.id, el.className && el.className.baseVal === undefined ? el.className : ""].filter(Boolean).join(" ");
    const buy = /aggiungi al carrello|al carrello|metti nel carrello|acquista|compra ora|compra subito|procedi all.ordine|procedi al pagamento|conferma (l.)?ordine|invia (l.)?ordine|completa (l.)?ordine|effettua (l.)?ordine|paga ora|pagamento|checkout|add to (cart|basket)|buy now|place (the )?order|pay now|add-?to-?cart|addtocart/i;
    const form = el.form || el.closest("form");
    const where = [el.getAttribute("href") || "", el.getAttribute("formaction") || "", form && (el.type === "submit" || el.tagName === "BUTTON") ? form.getAttribute("action") || "" : ""].join(" ");
    if (buy.test(words) || /checkout|\/cart\b|carrello|add-?to-?cart|addtocart|basket/i.test(where)) return { error: "Acquisti, ordini e carrello li fa l'utente: EasyIsland non li clicca." };
  }
  const out = act(el);
  return { what, out };
}"#;

fn cut(text: &str) -> String {
    if text.chars().count() <= MAX_READ {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX_READ).collect();
    out.push_str(&format!("\n… {}", t("(tagliato)")));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_site_frames_go_under_their_iframe() {
        let tree = "- main:\n  - iframe \"Mappa\" \u{1}https://maps.esempio.com/embed?q=1\u{1}\n  - iframe \"Pub\" \u{1}https://ads.esempio.net/x\u{1}";
        let frames = vec![
            (3, "https://maps.esempio.com/embed?q=1".to_string(), "- button \"Zoom\" [ref=x3e1]".to_string()),
            (4, "https://altro.it/".to_string(), "- text: \"x\"".to_string()),
        ];
        let out = expand_frames(tree, &frames, &mut Vec::new(), 0);
        assert!(out.contains("- iframe \"Mappa\" [frame=x3] (maps.esempio.com):\n    - button \"Zoom\" [ref=x3e1]"), "{out}");
        assert!(out.contains("- iframe \"Pub\" (altro sito: contenuto non letto)"), "{out}");
        assert!(!out.contains('\u{1}'));
        // Same site, another address (a redirect): still under it.
        let moved = vec![(5, "https://maps.esempio.com/other".to_string(), "- text: \"ok\"".to_string())];
        assert!(expand_frames(tree, &moved, &mut Vec::new(), 0).contains("[frame=x5]"));
    }

    #[test]
    fn clicks_not_made_say_why() {
        assert!(not_clickable("Invia", &json!({ "why": "covered", "by": "Accetta i cookie (div)" })).contains("Accetta i cookie"));
        assert!(not_clickable("Invia", &json!({ "why": "disabled" })).contains("disattivato"));
        assert!(not_clickable("", &json!({ "why": "hidden" })).contains("nascosto"));
    }

    #[test]
    fn popups_only_with_a_size_or_blank() {
        assert!(!is_popup("https://example.com/", false));
        assert!(is_popup("https://accounts.google.com/o/oauth2", true));
        assert!(is_popup("about:blank", false));
        assert!(is_popup("", false));
    }

    #[test]
    fn after_a_click_only_what_changed() {
        let a = "Titolo\nhttps://x\n\nriga 1\nriga 2\nriga 3\nriga 4";
        assert_eq!(changes(a, a).as_deref(), Some(t("La pagina non è cambiata.")));
        let b = format!("{a}\nriga nuova");
        assert!(changes(a, &b).unwrap().ends_with("riga nuova"));
        let other = a.replace("https://x", "https://y");
        assert!(changes(a, &other).is_none());
    }

    #[test]
    fn addresses_and_files() {
        assert_eq!(as_url("localhost:5173").as_deref(), Some("http://localhost:5173/"));
        assert_eq!(as_url("https://example.com/a").as_deref(), Some("https://example.com/a"));
        assert_eq!(as_url("example.com").as_deref(), Some("https://example.com/"));
        assert_eq!(as_url("0.0.0.0:3000").as_deref(), Some("http://localhost:3000/"));
        assert!(as_url("README.md").is_none());
        assert!(as_url("src/main.ts").is_none());
        assert!(as_url("C:\\a\\b.html").is_none());
        assert!(browser_file(Path::new("x/index.HTML")));
        assert!(!browser_file(Path::new("x/a.md")));
    }

    #[test]
    fn device_sizes_fit_the_area() {
        let r = Rect { x: 0.0, y: 40.0, w: 1000.0, h: 700.0 };
        assert_eq!(fit(r, &View::default()), (0.0, 40.0, 1000.0, 700.0));
        let phone = View { preset: "mobile".into(), width: 375, height: 812, scheme: String::new(), zoom: "fit".into() };
        let (x, y, w, h) = fit(r, &phone);
        assert!(h <= 700.0 - 24.0 + 0.01 && (w / h - 375.0 / 812.0).abs() < 0.01, "{w}×{h}");
        assert!(x > 0.0 && y >= 40.0);
    }

    #[test]
    fn zoom_makes_the_page_width() {
        let r = Rect { x: 0.0, y: 0.0, w: 640.0, h: 700.0 };
        // Adatta without a device: a desktop page, shrunk.
        let (_, _, w, _, z) = frame(r, &View::default(), 1.0);
        assert!((w / z - DESKTOP_W).abs() < 0.5);
        // 100%: the panel's width; Originale on a 150 % screen: smaller.
        assert_eq!(frame(r, &View { zoom: "100".into(), ..View::default() }, 1.5).4, 1.0);
        assert!((frame(r, &View { zoom: "orig".into(), ..View::default() }, 1.5).4 - 2.0 / 3.0).abs() < 1e-9);
        // A phone fitted: its own width inside the box.
        let phone = View { preset: "mobile".into(), width: 375, height: 812, scheme: String::new(), zoom: "fit".into() };
        let (_, _, w, _, z) = frame(r, &phone, 1.0);
        assert!((w / z - 375.0).abs() < 0.5);
    }

    #[test]
    fn keys_and_shortcuts() {
        let (m, k) = parse_combo("Enter").unwrap();
        assert_eq!((m, k.0.as_str(), k.2, k.3.as_str()), (0, "Enter", 13, "\r"));
        let (m, k) = parse_combo("Control+a").unwrap();
        assert_eq!((m, k.1.as_str(), k.2, k.3.as_str()), (2, "KeyA", 65, ""));
        let (m, k) = parse_combo("shift+Tab").unwrap();
        assert_eq!((m, k.0.as_str()), (8, "Tab"));
        assert_eq!(parse_combo("F5").unwrap().1 .2, 116);
        assert_eq!(parse_combo("x").unwrap().1 .3, "x");
        assert!(parse_combo("Hyper+a").is_none());
        assert!(parse_combo("Invioo").is_none());
        assert!(parse_combo("").is_none());
    }

    #[test]
    fn only_what_the_action_asked_for_is_waited() {
        let began = std::time::Instant::now();
        let before = began.checked_sub(Duration::from_secs(1));
        let req = |kind: &str, at, done| Request { kind: kind.into(), at, done, ..Default::default() };
        assert!(waits_for(&req("XHR", Some(began), false), began));
        assert!(!waits_for(&req("XHR", Some(began), true), began));
        // A long poll from before, a picture, a stream: not waited for.
        assert!(!waits_for(&req("XHR", before, false), began));
        assert!(!waits_for(&req("Image", Some(began), false), began));
        assert!(!waits_for(&req("EventSource", Some(began), false), began));
        let p = |ms, loading, complete| Still { ms, loading, complete, busy: false };
        assert!(p(200.0, false, true).quiet());
        // Never «loaded», but still: goes on.
        assert!(!p(200.0, false, false).quiet() && p(450.0, false, false).quiet());
        assert!(!p(900.0, true, false).quiet());
    }

    #[test]
    fn targets_from_the_arguments() {
        // A screenshot goes back once, by the path in the answer.
        keep_shot("C:\\t\\a.png", "QUJD".into());
        assert_eq!(take_shot("Schermata: C:\\t\\a.png (PNG)").as_deref(), Some("QUJD"));
        assert!(take_shot("Schermata: C:\\t\\a.png (PNG)").is_none());
        keep_shot("C:\\t\\big.png", "A".repeat(SHOT_MAX_B64 + 1));
        assert!(take_shot("C:\\t\\big.png").is_none());
        // preview_wait: minutes or seconds, never past 10 minutes.
        assert_eq!(wait_seconds(&json!({})), 10);
        assert_eq!(wait_seconds(&json!({ "minutes": 2.5 })), 150);
        assert_eq!(wait_seconds(&json!({ "minutes": 60 })), 600);
        assert_eq!(wait_seconds(&json!({ "timeout": 90 })), 90);
        assert_eq!(wait_seconds(&json!({ "timeout": 0 })), 1);
        assert_eq!((span(45).as_str(), span(180).as_str(), span(150).as_str()), ("45 secondi", "3 minuti", "2 min 30 s"));
        let a = json!({ "ref": "e3", "to_selector": "#b", "x": 10, "y": 20.5 });
        assert_eq!(target_of(&a, "").unwrap()["ref"], "e3");
        assert_eq!(target_of(&a, "to_").unwrap()["selector"], "#b");
        assert!(target_of(&json!({}), "").is_none());
        assert_eq!(xy_of(&a, ""), Some((10.0, 20.5)));
        assert_eq!(xy_of(&a, "to_"), None);
    }

    #[test]
    fn picture_names() {
        assert_eq!(image_name("U7-Pro", "https://x.it/a/18317-large.jpg", "jpg"), "U7-Pro.jpg");
        assert_eq!(image_name("", "https://x.it/a/18317-large.jpg?v=2", "jpg"), "18317-large.jpg");
        assert_eq!(image_name("a/b:c", "https://x.it/", "png"), "a_b_c.png");
        assert_eq!(image_name("", "https://x.it/", "png"), "foto.png");
    }

    #[test]
    fn logins_only_on_their_site() {
        assert!(same_site("www.shop.it", "shop.it"));
        assert!(same_site("b2b.shop.it", "www.shop.it"));
        assert!(!same_site("shop.it.evil.com", "shop.it"));
        assert!(!same_site("altro.it", "shop.it"));
    }

    #[test]
    fn console_lines() {
        let l = console_line("Runtime.consoleAPICalled", r#"{"type":"error","args":[{"type":"string","value":"boom"},{"type":"number","value":3}]}"#).unwrap();
        assert_eq!((l.level.as_str(), l.text.as_str()), ("error", "boom 3"));
        let l = console_line("Runtime.exceptionThrown", r#"{"exceptionDetails":{"text":"Uncaught","exception":{"description":"TypeError: x is undefined"}}}"#).unwrap();
        assert_eq!(l.text, "TypeError: x is undefined");
        let l = console_line("Log.entryAdded", r#"{"entry":{"level":"error","text":"Failed to load resource","url":"http://localhost/x.js"}}"#).unwrap();
        assert_eq!(l.text, "Failed to load resource (http://localhost/x.js)");
        assert!(console_line("Runtime.consoleAPICalled", "not json").is_none());
    }

    #[test]
    fn tabs_follow_the_conversation_on_screen() {
        let tab = |id: u32, owner: &str| Tab { id, kind: "web", target: format!("https://x/{id}"), title: String::new(), browser: true, loading: false, errors: 0, owner: owner.into(), chrome: None, ours: true };
        let mut s = State { next: 1, ..Default::default() };
        // Before the chat says: the tabs become the first conversation's.
        s.tabs = vec![Tab { owner: String::new(), ..tab(1, "") }];
        s.active = 1;
        assert!(switch_scope(&mut s, "a"));
        assert_eq!((s.tabs[0].owner.as_str(), s.active), ("a", 1));
        assert!(!switch_scope(&mut s, "a"));
        // Another conversation's tab, opened by its turn: "a" keeps its own.
        s.tabs.push(tab(2, "b"));
        s.tabs.push(tab(3, "b"));
        set_active_for(&mut s, "b", 2);
        assert_eq!((s.active, active_for(&s, "b")), (1, 2));
        // On screen: "b" with its active tab; back to "a" with its own.
        assert!(switch_scope(&mut s, "b"));
        assert_eq!((s.active, active_for(&s, "a")), (2, 1));
        assert!(switch_scope(&mut s, "a"));
        assert_eq!(s.active, 1);
        // A conversation without tabs: none active.
        assert!(switch_scope(&mut s, "c"));
        assert_eq!(s.active, 0);
    }

    #[test]
    fn a_message_ends_only_its_own_conversations_waits() {
        let (mine, other) = (spoken("prova-a"), spoken("prova-b"));
        user_spoke("prova-a");
        assert_ne!(spoken("prova-a"), mine);
        assert_eq!(spoken("prova-b"), other);
    }
}
