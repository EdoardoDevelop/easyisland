// EasyIsland for Windows — app wiring and the commands the island calls.

mod actions;
mod auto_effort;
mod barshadow;
mod shell_menu;
mod fgwin;
mod gitbranch;
mod appmenu;
mod steps;
mod collect;
mod memory_ai;
mod memory_links;
mod preview;
mod preview_page;
mod logins;
mod winapps;
mod pdf;
mod antigravity;
mod server_agent;
mod agent;
mod memory_learn;
mod memory_meaning;
mod meaning_local;
mod memory_answer;
mod memory_chat;
mod quick_answer;
mod search_window;
mod popplace;
mod dvc_live;
mod notices_window;
mod votes;
mod memory_tips;
mod local_model;
mod local_agent;
mod libera;
mod toolhint;
mod pccheck;
mod agent_settings;
mod artifacts;
mod automations;
mod flows;
mod apps;
mod appbar;
mod barsys;
mod calendar;
mod carry;
mod claude;
mod chat_log;
mod chat_login;
mod closing;
mod claude_cli;
mod desktop;
mod clipboard;
mod clipimage;
mod brain;
mod cc_memory;
mod memory;
mod webview_memory;
mod context;
mod daily;
mod devservers;
mod downloads;
mod drives;
mod drop;
mod files;
mod folder_drop;
mod hooks;
mod hotkeys;
mod integrations;
mod backup;
mod jumplist;
mod logo;
mod thumbs;
mod island;
mod keys;
mod legacy;
mod log;
mod mcp_setup;
mod media;
mod msgraph;
mod news;
mod moments;
mod netconfig;
mod notion;
mod notion_map;
mod notion_tools;
mod recipes;
mod router;
mod commands;
mod periods;
mod portals;
mod todo;
mod mail_draft;
mod second;
mod notion_page;
mod rdm;
mod dvc;
mod openai;
mod opencode;
mod opencode_agent;
// The relay's own diff, test-verdict and patch code (hook/), shared with
// opencode_agent.rs, which builds the same payloads from opencode's service.
#[allow(dead_code)]
#[path = "../../hook/src/diff.rs"]
mod hook_diff;
#[allow(dead_code)]
#[path = "../../hook/src/testrun.rs"]
mod hook_testrun;
#[allow(dead_code)]
#[path = "../../hook/src/agents.rs"]
mod hook_agents;
mod giornata;
mod outlook;
mod permits;
mod pipe;
mod powershell;
mod presence;
mod probes;
mod wifi;
mod startmenu;
mod screenshot;
mod session_reply;
mod secrets;
mod settings;
mod kept;
mod teams;
mod custom;
mod island_layout;
mod skillimport;
mod skills;
mod tasks;
mod team;
mod telegram;
mod consult;
mod custom_page_api;
mod custom_view;
mod winview;
mod realinput;
mod xlsx;
mod chrome;
mod easymemory;
mod easymemory_personale;
mod easymemory_condivisa;
mod easymemory_catalogo;
mod easymemory_schede;
mod easymemory_file;
mod easymemory_ponte;
mod i18n;
mod webview_profile;
mod recap;
mod record;
mod remote;
mod renew;
mod richtext;
mod start_apps;
mod pcfind;
mod taskbar_hide;
mod applist;
mod regwatch;
mod taskwin;
mod winthumbs;
mod barapps;
mod threecx;
mod speech;
mod brain_watch;
mod talk;
mod transcribe;
mod tray;
mod updates;
mod usage;
/// Tests that change process-wide environment variables (USERPROFILE…) run one at a time.
#[cfg(test)]
pub(crate) static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
mod engine_usage;
mod widgets;
mod workdir;
mod zip;
mod docx;
mod documents;
mod ooxzip;
mod pdfpages;
mod redact;
mod checkpoints;
mod terminal;
mod pdftext;
mod qr;
mod win_user;
mod window_drop;
mod wss;
mod zammad;
mod clients;
mod ticket_advice;
mod chatpaths;

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::{ManagerExt, MacosLauncher};

use claude::{Chat, ChatContext, ChatReply};
use files::DroppedFile;
use hooks::{HookPreview, HookStatus};
use island::{PollGate, ScreenInfo};
use pipe::Pending;
use settings::Settings;
use crate::i18n::{t, tf};

/// Label of the settings window (automations log updates go there).
pub const SETTINGS_LABEL: &str = "settings";

/// Keeps spawned helpers from flashing a console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Shared {
    pub settings: Mutex<Settings>,
    pub gate: Arc<PollGate>,
}

static OPEN_SEARCH_ON_BOOT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `--do <what>` of the very first start (a Start menu shortcut with EasyIsland
/// not running): handed to the island once it is up (BootInfo.launch).
static LAUNCH_DO: Mutex<Option<String>> = Mutex::new(None);
/// What Windows passes when it starts EasyIsland at sign-in (the Launcher then
/// stays in the notification area instead of opening).
const AUTOSTART_ARG: &str = "--autostart";

/// `--relaunch <pid>`: started by `restart`, this process is not EasyIsland
/// but a helper that waits for run `<pid>` to end and starts EasyIsland again.
const RELAUNCH_ARG: &str = "--relaunch";

/// EasyIsland started again (Island ⇄ Launcher): this run ends for good and a
/// helper starts it anew through Explorer, like a start from its icon. A new
/// run spawned straight from this one hung now and then at its first focus
/// change (it inherits the right to take the foreground; 27 Nov 2026).
fn restart(app: &AppHandle) {
    let Ok(exe) = std::env::current_exe() else { return };
    let pid = std::process::id().to_string();
    match std::process::Command::new(exe).args([RELAUNCH_ARG, pid.as_str()]).spawn() {
        Ok(_) => app.exit(0),
        Err(err) => log::line(format!("restart: {err}")),
    }
}

/// The helper of `restart`: waits (at most 15 s) for the run to end, then
/// starts EasyIsland through Explorer. True when this process was the helper.
fn relaunch_helper() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
    let args: Vec<String> = std::env::args().collect();
    let Some(i) = args.iter().position(|a| a == RELAUNCH_ARG) else { return false };
    if let Some(pid) = args.get(i + 1).and_then(|p| p.parse::<u32>().ok()) {
        // Its WebView2 browsers, read while it still runs: they outlive it for
        // a moment, and the new run must not find them closing on its profile.
        let browsers = webview_profile::browsers_of(pid);
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let _ = WaitForSingleObject(h, 15_000);
                let _ = CloseHandle(h);
            }
        }
        webview_profile::wait_ended(&browsers, std::time::Duration::from_secs(8));
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new("explorer.exe").arg(exe).spawn();
    }
    true
}

/// The Launcher's window the first time (logical px), and its smallest size.
const LAUNCHER_W: f64 = 1000.0;
const LAUNCHER_H: f64 = 720.0;
const LAUNCHER_MIN_W: f64 = 520.0;
const LAUNCHER_MIN_H: f64 = 420.0;
/// popplace.rs key of the Launcher's window.
const LAUNCHER_KEY: &str = "launcher";
/// The Launcher's window got its remembered place (done once, when first shown).
static LAUNCHER_PLACED: AtomicBool = AtomicBool::new(false);
/// `launcher_open_at_start` as this run started (a later change waits for the next start).
static LAUNCHER_OPEN_AT_START: AtomicBool = AtomicBool::new(false);

/// The Launcher (island.rs `launcher`) open: its window shown where it was,
/// taking the keyboard only when the page asked for it (`focus_window(true)`,
/// opened by the user); a notice or a permission shows it without.
fn launcher_show(app: &AppHandle) {
    let Some(win) = island::window(app) else { return };
    if !LAUNCHER_PLACED.swap(true, Ordering::Relaxed) {
        let _ = popplace::restore(app, island::WINDOW_LABEL, LAUNCHER_KEY, None);
    }
    let activate = island::wants_focus();
    let shown = win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false);
    log::line(format!("launcher: mostra (tastiera {activate}, era visibile {shown})"));
    if shown {
        if activate {
            island::activate_window(app, &win);
        } else {
            // Above the windows covering it, the keyboard left where it is.
            island::to_top_quietly(&win);
        }
        return;
    }
    popplace::show(&win, activate);
    if activate {
        island::activate_window(app, &win);
    }
}

/// The Launcher closed: its place kept, the window hidden (its page then rests).
fn launcher_hide(app: &AppHandle) {
    let Some(win) = island::window(app) else { return };
    if win.is_visible().unwrap_or(false) {
        popplace::remember(app, island::WINDOW_LABEL);
    }
    log::line("launcher: nascosto");
    popplace::hide(&win);
}

fn is_search_arg(argv: &[String]) -> bool {
    argv.iter().any(|a| {
        let s = a.trim();
        s.eq_ignore_ascii_case("/search")
            || s.eq_ignore_ascii_case("--search")
            || s.eq_ignore_ascii_case("/cerca")
            || s.eq_ignore_ascii_case("--cerca")
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootInfo {
    settings: Settings,
    screen: ScreenInfo,
    version: String,
    hook_path: String,
    open_search: bool,
    launch: Option<String>,
    /// Started by Windows at sign-in (`--autostart`), not by the user.
    autostarted: bool,
    /// The Launcher as this run built the island's window (island.rs
    /// `launcher`): the page follows it, not `settings.launcher`.
    launcher: bool,
    /// The Launcher opens as this run starts (`launcher_open_at_start`).
    open_launcher: bool,
}

#[tauri::command]
fn boot(app: AppHandle, shared: State<Shared>) -> BootInfo {
    // The real state of ~/.claude/settings.json wins over whatever we stored
    // (it decides whether Claude Code is in the Agenti tab).
    let settings = {
        let mut current = shared.settings.lock().unwrap();
        current.hooks_installed = hooks::status().installed;
        current.clone()
    };
    let screen = island::screen_info(&app, &settings.screen);
    BootInfo {
        settings,
        screen,
        version: env!("CARGO_PKG_VERSION").to_string(),
        hook_path: settings::hook_exe_path().to_string_lossy().to_string(),
        open_search: OPEN_SEARCH_ON_BOOT.swap(false, Ordering::Relaxed),
        launch: LAUNCH_DO.lock().unwrap().take(),
        autostarted: std::env::args().any(|a| a == AUTOSTART_ARG),
        launcher: island::launcher(),
        open_launcher: island::launcher() && LAUNCHER_OPEN_AT_START.load(Ordering::Relaxed),
    }
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) {
    apply_settings(&app, settings);
}

/// A save from the settings window, or a change by an agent (agent_settings.rs):
/// on disk, to both windows, and whatever follows from it (language, start
/// with Windows, the island's place, shortcuts).
pub(crate) fn apply_settings(app: &AppHandle, settings: Settings) {
    let Some(shared) = app.try_state::<Shared>() else { return };
    let mut settings = settings.migrated();
    i18n::set(&settings.language);
    cc_memory::set_on(settings.memory_claude_code);
    let (screen_changed, autostart_changed, bar_changed, shadow_changed, launcher_on, mode_changed) = {
        let mut current = shared.settings.lock().unwrap();
        let launcher_on = settings.launcher && !current.launcher;
        let mode_changed = settings.launcher != current.launcher;
        let screen_changed = current.screen != settings.screen
            || current.anchor_h != settings.anchor_h
            || current.anchor_v != settings.anchor_v
            || current.offset_x != settings.offset_x
            || current.offset_y != settings.offset_y
            || current.over_taskbar != settings.over_taskbar
            || current.fixed_bar_slot != settings.fixed_bar_slot;
        let bar_changed = current.fixed_bar != settings.fixed_bar
            || current.launcher != settings.launcher
            || current.screen != settings.screen
            || current.bar_thickness() != settings.bar_thickness()
            || current.bar_auto_hide() != settings.bar_auto_hide()
            || current.bar_blur() != settings.bar_blur();
        // The shadow's look: only the shadow is laid again (sync_character).
        let shadow_changed = (current.bar_shadow(), current.bar_margin()) != (settings.bar_shadow(), settings.bar_margin());
        let autostart_changed = current.autostart != settings.autostart;
        if current.hide_windows_taskbar != settings.hide_windows_taskbar {
            taskbar_hide::apply(app, settings.hide_windows_taskbar);
        }
        // Only boot and hooks_apply know whether the hooks are there; a window
        // opened before an install would send the old value.
        settings.hooks_installed = current.hooks_installed;
        *current = settings.clone();
        (screen_changed, autostart_changed, bar_changed, shadow_changed, launcher_on, mode_changed)
    };
    // The Launcher just chosen: its icon on the desktop (startmenu.rs).
    if launcher_on {
        startmenu::desktop_icon();
    }
    if let Err(err) = settings::save(&settings) {
        eprintln!("[easyisland] could not save settings: {err}");
    }
    // Island ⇄ Launcher: the island's window is built for one or the other
    // (island.rs `launcher`), so EasyIsland starts again in the new one.
    // A moment later, so the settings window gets its answer first.
    if mode_changed {
        log::line(format!("launcher: {} → restart", settings.launcher));
        let h = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(400));
            restart(&h);
        });
    }
    opencode_agent::apply(&settings);
    preview::settings_changed(app, &settings);
    if autostart_changed {
        let manager = app.autolaunch();
        let result = if settings.autostart { manager.enable() } else { manager.disable() };
        if let Err(err) = result {
            eprintln!("[easyisland] autostart: {err}");
        }
    }
    if screen_changed {
        let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
        island::apply_geometry(&app, &shared.gate, &settings, collapsed);
    }
    if bar_changed {
        appbar::apply(app);
        // The closed island: hidden while the bar stands for it, back when it goes.
        if let Some(win) = island::window(app) {
            if !island::launcher() && shared.gate.collapsed.load(Ordering::Relaxed) {
                let _ = if settings.bar_edge().is_some() { win.hide() } else { win.show() };
            }
        }
        sync_character(app);
    } else if shadow_changed {
        sync_character(app);
    }
    island::apply_taskbar(&app);
    jumplist::update(&settings);
    // Keep the other window in step (island ⇄ settings window).
    crate::threecx::settings_saved(&settings);
    let _ = app.emit("settings-changed", settings);
    tray::refresh(&app);
    hotkeys::reload();
}

/// «Non disturbare» from the tray menu: only permission requests open the
/// island and sound (what the «Concentrazione» profile was for), back to the
/// level before when turned off. Saved like a change in Impostazioni.
pub(crate) fn set_quiet(app: &AppHandle, on: bool) {
    if let Err(e) = agent::update_settings(app, |s| s.set_quiet(on)) {
        log::line(format!("non disturbare: {e}"));
    }
    tray::refresh(app);
}

/// Writes the settings (no secrets) to Documents and shows the file in Explorer.
#[tauri::command]
fn settings_export(shared: State<Shared>) -> Result<String, String> {
    // The settings and the user's data (backup.rs).
    let text = backup::export(&shared.settings.lock().unwrap());
    let home = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from);
    let dir = home
        .as_ref()
        .map(|h| h.join("Documents"))
        .filter(|d| d.is_dir())
        .or(home)
        .ok_or_else(|| t("Cartella Documenti non trovata.").to_string())?;
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let path = dir.join(format!(
        "EasyIsland-backup-{:04}{:02}{:02}-{:02}{:02}.json",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute
    ));
    std::fs::write(&path, text).map_err(|e| tf("Esportazione non riuscita: {e}", &[("e", &e)]))?;
    let _ = reveal_in_explorer(&path);
    Ok(path.display().to_string())
}

/// Opens Explorer on the folder of `path` with the file selected.
/// Explorer wants `/select,"C: b\c.txt"`: given as one ordinary argument,
/// a path with spaces gets quoted whole (`"/select,C: b\c.txt"`), which
/// Explorer does not understand, and it opens Documents instead.
pub(crate) fn reveal_in_explorer(path: &std::path::Path) -> std::io::Result<std::process::Child> {
    Command::new("explorer").raw_arg(format!("/select,\"{}\"", path.display())).spawn()
}

/// Replaces the settings with an exported file (keys must be entered again).
#[tauri::command]
fn settings_import(app: AppHandle, shared: State<Shared>, text: String) -> Result<serde_json::Value, String> {
    // A full backup (backup.rs) or a settings file of an older version.
    let (text, files) = backup::split(&text).unwrap_or((text, Vec::new()));
    let next = shared.settings.lock().unwrap().import_json(&text)?;
    let restored = backup::restore(&files)?;
    *shared.settings.lock().unwrap() = next.clone();
    settings::save(&next).map_err(|e| tf("Salvataggio non riuscito: {e}", &[("e", &e)]))?;
    log::line("settings imported".to_string());
    let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
    island::apply_geometry(&app, &shared.gate, &next, collapsed);
    crate::threecx::settings_saved(&next);
    let _ = app.emit("settings-changed", next.clone());
    tray::refresh(&app);
    hotkeys::reload();
    if restored > 0 {
        // Chats and memory are held in memory: a restart reads the restored files.
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(4));
            app.restart();
        });
    }
    Ok(serde_json::json!({ "settings": next, "note": backup::summary(restored) }))
}

// ── Quick actions ─────────────────────────────────────────────────────────────

#[tauri::command]
async fn action_open_app(target: String, args: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || actions::open_app(&target, &args))
        .await
        .map_err(|e| e.to_string())?
}

/// Impostazioni → Lingua: the island and the menus are built in one language.
#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart();
}

/// Impostazioni → «Mostra il riepilogo»: the island opens it, as from the tray.
#[tauri::command]
fn recap_show(app: AppHandle) {
    let _ = app.emit_to(island::WINDOW_LABEL, "tray", "recap");
}

/// Impostazioni → Riepilogo del giorno → «Mostra ora».
#[tauri::command]
fn daily_show(app: AppHandle) {
    let _ = app.emit_to(island::WINDOW_LABEL, "tray", "daily");
}

/// The engine's summary for the recap card, when there is one for today.
#[tauri::command]
fn daily_ai_text(which: String) -> Option<giornata::DayText> {
    giornata::text_for(&which)
}

/// «Chiedi il riassunto» on the recap card.
#[tauri::command]
async fn daily_ai_write(app: AppHandle, which: String) -> Result<(), String> {
    giornata::write_now(&app, &which).await
}

/// The island's search bar: the programs of the Start menu.
#[tauri::command]
async fn start_apps() -> Vec<start_apps::StartApp> {
    tauri::async_runtime::spawn_blocking(start_apps::list).await.unwrap_or_default()
}

/// The search field: files whose name has the words (pcfind.rs).
#[tauri::command]
async fn pc_files(q: String) -> Vec<pcfind::FoundFile> {
    tauri::async_runtime::spawn_blocking(move || pcfind::files(&q)).await.unwrap_or_default()
}

/// A file found by the search: opened, or selected in its folder.
#[tauri::command]
async fn pc_file_open(path: String, reveal: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || pcfind::open(&path, reveal)).await.map_err(|e| e.to_string())?
}

/// The search field: the open windows of the other programs.
#[tauri::command]
async fn pc_windows() -> Vec<pcfind::OpenWindow> {
    tauri::async_runtime::spawn_blocking(pcfind::windows).await.unwrap_or_default()
}

#[tauri::command]
fn pc_window_focus(id: i64) -> bool {
    pcfind::focus(id)
}

/// «Rimetti adesso» (Impostazioni → Barra fissa): the Windows taskbar back now
/// (the page turns the setting off too). True when it is visible again.
#[tauri::command]
fn windows_taskbar_restore(app: AppHandle) -> bool {
    taskbar_hide::apply(&app, false);
    taskbar_hide::give_back();
    !taskbar_hide::taken()
}

/// One of Windows' own pages (pcfind::PAGES), by its id.
#[tauri::command]
fn pc_page(id: String) -> bool {
    pcfind::page(&id)
}

/// Runs a script the user just confirmed in the island.
#[tauri::command]
async fn action_run_script(
    run_id: String,
    shell: String,
    script: String,
    data: Option<serde_json::Value>,
) -> Result<actions::ScriptResult, String> {
    log::line(format!("action script ({shell}) run {run_id}"));
    match data {
        Some(data) => {
            // A script of an integration's own description gets its keys.
            let id = data.get("integrazione").and_then(serde_json::Value::as_str).unwrap_or_default();
            let secrets = custom::script_secrets(id, &script);
            actions::run_script_with(&run_id, &shell, &script, &data, &secrets).await
        }
        None => actions::run_script(&run_id, &shell, &script).await,
    }
}

#[tauri::command]
fn action_kill(run_id: String) {
    actions::kill(&run_id);
}

#[tauri::command]
async fn clipboard_text() -> Option<String> {
    tauri::async_runtime::spawn_blocking(actions::clipboard_text).await.ok().flatten()
}

/// Settings → "Prova": run one widget definition right now.
#[tauri::command]
async fn widget_test(app: AppHandle, widget: serde_json::Value) -> Result<widgets::WidgetResult, String> {
    widgets::run_once(&app, widget).await
}

/// The checks' last results, for an island that started listening after them.
#[tauri::command]
fn widget_results() -> Vec<widgets::WidgetResult> {
    widgets::last_results()
}

/// Island → "Aggiorna" on a widget card.
#[tauri::command]
async fn widget_refresh(app: AppHandle, shared: State<'_, Shared>, id: String) -> Result<(), String> {
    // A widget, or one of the integrations that run as checks (integration_system…).
    let widget = widgets::all_widgets(&shared.settings.lock().unwrap())
        .into_iter()
        .find(|w| w.id == id)
        .ok_or_else(|| t("Widget non trovato").to_string())?;
    if id == "integration_claude_usage" {
        usage::ask_now();
    }
    widgets::run_now(&app, &widget).await;
    Ok(())
}

/// "Apri Zammad" on the Zammad card.
#[tauri::command]
fn open_zammad() {
    if let Some(url) = secrets::get("zammad-url") {
        open_url(url);
    }
}

/// Shortcuts Windows refused because another app already uses them.
#[tauri::command]
fn hotkey_failures() -> Vec<String> {
    hotkeys::failures()
}

/// A shortcut field in the settings is listening for keys: no shortcut fires meanwhile.
#[tauri::command]
fn hotkeys_suspend(on: bool) {
    hotkeys::suspend(on);
}

/// Hidden island → shrink the window to the rest icon (or the invisible wake
/// strip) and park the cursor poll; anything else → full panel and 60 Hz polling.
/// `width`/`height` are the collapsed box, which depends on the icon settings.
#[tauri::command]
fn set_collapsed(
    app: AppHandle,
    shared: State<Shared>,
    collapsed: bool,
    width: Option<f64>,
    height: Option<f64>,
) {
    // The Launcher: open is its window shown, closed is hidden; no shape, no size.
    if island::launcher() {
        shared.gate.collapsed.store(collapsed, Ordering::Relaxed);
        shared.gate.set_active(!collapsed);
        if collapsed {
            island::set_want_focus(false);
            launcher_hide(&app);
        } else {
            launcher_show(&app);
        }
        return;
    }
    if let (Some(w), Some(h)) = (width, height) {
        *shared.gate.collapsed_size.lock().unwrap() = (w.max(1.0), h.max(1.0));
    }
    if collapsed {
        island::set_app_mode(&app, false);
    }
    // Closing or opening again: always back on top.
    island::come_forward(&app);
    let settings = shared.settings.lock().unwrap().clone();
    shared.gate.collapsed.store(collapsed, Ordering::Relaxed);
    island::apply_geometry(&app, &shared.gate, &settings, collapsed);
    // Hidden behind a full-screen app while resting; always back for anything else.
    if let Some(win) = island::window(&app) {
        if collapsed {
            island::set_want_focus(false);
            island::set_activating(&win, false);
        }
        // With the fixed bar the closed island is not there at all: the bar is (appbar.rs).
        let quiet = collapsed
            && (shared.gate.fullscreen.load(Ordering::Relaxed) || settings.bar_edge().is_some())
            && !island::CAPTURING.load(Ordering::Relaxed);
        let _ = if quiet { win.hide() } else { win.show() };
        island::keep_out_of_alt_tab(&win);
    }
    if !collapsed && island::wants_app_mode() {
        island::apply_app_mode(&app, true);
    }
    island::apply_taskbar(&app);
    // The wake strip must always take the mouse, and a resize invalidates the flag.
    island::set_ignore_cursor(&app, false);
    shared.gate.forget_ignore_state();
    shared.gate.set_active(!collapsed);
    sync_character(&app);
    if !collapsed && island::wants_focus() {
        if let Some(win) = island::window(&app) {
            if win.is_visible().unwrap_or(false) {
                island::activate_window(&app, &win);
            }
        }
    }
}

/// The front end pushes the island shape; Rust decides click-through from it.
#[tauri::command]
fn set_island_rect(shared: State<Shared>, x: f64, y: f64, width: f64, height: f64) {
    shared.gate.set_rect(island::IslandRect { x, y, w: width, h: height });
}

#[tauri::command]
fn focus_window(app: AppHandle, focused: bool) {
    island::set_want_focus(focused);
    let Some(win) = island::window(&app) else { return };
    island::set_activating(&win, focused);
    if focused {
        let collapsed = app.state::<Shared>().gate.collapsed.load(Ordering::Relaxed);
        if !collapsed && win.is_visible().unwrap_or(false) {
            island::activate_window(&app, &win);
        }
    }
}

/// The preview of a picture in the Vassoio or the work folder (thumbs.rs).
#[tauri::command]
async fn file_thumb(path: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || thumbs::thumb(&path)).await.ok().flatten()
}

/// A photo of a question in the chat, as a data URL (thumbs.rs).
#[tauri::command]
async fn chat_picture(path: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || thumbs::picture(&path)).await.ok().flatten()
}

/// A quick action's automatic icon: the program's (thumbs.rs).
#[tauri::command]
async fn program_icon(target: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || thumbs::program_icon(&target)).await.ok().flatten()
}

/// A quick action's automatic icon: the site's favicon, fetched from that site only (thumbs.rs).
#[tauri::command]
async fn site_icon(url: String) -> Option<String> {
    thumbs::favicon(&url).await
}

/// The user's PNG in place of the character (logo.rs).
#[tauri::command]
fn logo_save(data: String) -> Result<(), String> {
    logo::save(&data)
}

#[tauri::command]
fn logo_load() -> Option<String> {
    logo::load()
}

#[tauri::command]
fn logo_clear() {
    logo::clear()
}

/// — in the header of the island as an app.
#[tauri::command]
fn minimize_island(app: AppHandle) {
    if let Some(win) = island::window(&app) {
        let _ = win.minimize();
    }
}

/// 📌 "Tieni aperta" on or off: the open island as an ordinary app window or not.
#[tauri::command]
fn set_app_mode(app: AppHandle, on: bool) {
    island::set_app_mode(&app, on);
}

/// A click on the character: the open island behind another window comes
/// forward (true); already in front, false and the island closes it.
#[tauri::command]
fn island_to_front(app: AppHandle) -> bool {
    island::to_front(&app)
}

/// A permission or a question while the pinned island is behind other windows.
#[tauri::command]
fn flash_if_behind(app: AppHandle) {
    island::flash_if_behind(&app);
}

/// A folder dropped on the island goes to the chat, not into the drop sequence.
/// Async, like the other commands that touch the disk: a network path that does
/// not answer must not hold the main thread.
#[tauri::command]
async fn is_folder(path: String) -> bool {
    tauri::async_runtime::spawn_blocking(move || std::path::Path::new(&path).is_dir()).await.unwrap_or(false)
}

/// Right click on the resting character: the notification-area menu at the cursor.
/// Sync on purpose: it runs on the main thread, where the menu loop blocks until it closes.
#[tauri::command]
fn show_island_menu(app: AppHandle) {
    tray::popup(&app);
}

/// The screens, for Impostazioni → Posizione (with the fixed bar the character
/// cannot be dragged to one): [setting value, label], the main one first.
#[tauri::command]
fn monitor_list(app: AppHandle) -> Vec<(String, String)> {
    let primary = app.primary_monitor().ok().flatten().map(|m| *m.position());
    let mut out: Vec<(bool, String, String)> = app
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| {
            let name = m.name()?.clone();
            let size = m.size();
            let main = Some(*m.position()) == primary;
            // "\\.\DISPLAY2" → "DISPLAY2".
            let short = name.rsplit('\\').next().unwrap_or(&name).to_string();
            let label = format!("{short} · {}×{}{}", size.width, size.height, if main { " ★" } else { "" });
            Some((main, format!("monitor:{name}"), label))
        })
        .collect();
    out.sort_by_key(|(main, _, _)| !*main);
    out.into_iter().map(|(_, v, l)| (v, l)).collect()
}

/// «…» of the fixed bar: the elements that do not fit, as [key, label] pairs.
#[tauri::command]
fn bar_overflow_menu(app: AppHandle, entries: Vec<(String, String)>) {
    tray::popup_bar_menu(&app, &entries);
}

/// Right click on the fixed bar outside its elements: the notification-area menu
/// with the bar's settings first. Sync for the same reason as `show_island_menu`.
#[tauri::command]
fn bar_context_menu(app: AppHandle) {
    tray::popup_bar_context(&app);
}

/// The window title's card in the fixed bar: the program in front's own menu
/// (appmenu.rs), read off the main thread.
#[tauri::command]
async fn app_menu_read() -> serde_json::Value {
    tauri::async_runtime::spawn_blocking(appmenu::read_json).await.unwrap_or(serde_json::Value::Null)
}

/// A line of that menu, picked in the card: to the program.
#[tauri::command]
fn app_menu_run(line: usize) {
    appmenu::run(line);
}

/// "Copia info PC": everything a ticket asks for, put on the clipboard.
#[tauri::command]
async fn copy_pc_info() -> Result<String, String> {
    let text = probes::pc_info_text().await.map_err(|e| tf("Informazioni non leggibili: {e}", &[("e", &e)]))?;
    let t = text.clone();
    tauri::async_runtime::spawn_blocking(move || actions::set_clipboard_text(&t))
        .await
        .map_err(|e| e.to_string())??;
    Ok(text)
}

/// "Prova" in Impostazioni → Notifiche: the same message `easyisland-hook notify` sends.
#[tauri::command]
fn notify_test(app: AppHandle) {
    let _ = app.emit_to(
        island::WINDOW_LABEL,
        "hook",
        serde_json::json!({
            "hook_event_name": "EasyIslandNotify",
            "title": i18n::t("Prova"),
            "text": i18n::t("Così compare un messaggio mandato da uno script."),

            "level": "ok",
            "url": "",
            "test": true,
        }),
    );
}

/// "Davanti al cliente" right now (the island asks once at startup).
#[tauri::command]
fn presence_state() -> Option<String> {
    presence::current()
}

/// Moves the island window while the character is dragged. The first call
/// remembers where the cursor holds the window (the drag's first `dx`, `dy`,
/// logical px, included); from then on the window is placed under the cursor
/// in physical px. Adding up the page's deltas drifted away from the cursor
/// as soon as the drag crossed displays with a different scale.
#[tauri::command]
fn drag_island(app: AppHandle, shared: State<Shared>, dx: f64, dy: f64) {
    // The Launcher moves by its title bar.
    if island::launcher() {
        return;
    }
    shared.gate.dragging.store(true, Ordering::Relaxed);
    let Some(win) = island::window(&app) else { return };
    let Ok(pos) = win.outer_position() else { return };
    let Some((cx, cy)) = island::cursor_physical() else { return };
    let mut grab = shared.gate.drag_grab.lock().unwrap();
    let (gx, gy) = *grab.get_or_insert_with(|| {
        let scale = win.scale_factor().unwrap_or(1.0);
        (cx - pos.x as f64 - dx * scale, cy - pos.y as f64 - dy * scale)
    });
    let _ = win.set_position(tauri::PhysicalPosition::new((cx - gx).round() as i32, (cy - gy).round() as i32));
}

/// How a drag ended, for the front end.
#[derive(Serialize, Default)]
struct DragEnd {
    /// The open island: its offset from home (logical px, 0 = at that edge).
    offset: Option<(f64, f64)>,
    /// The character was dropped on this file or folder (folder_drop.rs).
    path: Option<String>,
}

/// The drag is over: remember where the character was left.
/// Dropped on a folder, it goes back home instead and the folder goes to the chat.
#[tauri::command]
fn end_drag(app: AppHandle, shared: State<Shared>) -> DragEnd {
    shared.gate.dragging.store(false, Ordering::Relaxed);
    *shared.gate.drag_grab.lock().unwrap() = None;
    let Some(win) = island::window(&app) else { return DragEnd::default() };
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.outer_size()) else { return DragEnd::default() };
    let open = shared.gate.expanded.load(Ordering::Relaxed) && !shared.gate.collapsed.load(Ordering::Relaxed);
    if open {
        // The open island moved: it stays there while it is open, nothing is
        // saved, and closing it takes the character back to its place. The
        // front end gets the offset back to round the corners off the edges.
        // Dropped on another display (where the cursor let go): the island goes
        // there for good, open where it was left; on the same display it was
        // kept inside it, so it could never leave the screen it was on
        // (Edoardo, 20 October 2026).
        let moved = island::cursor_physical().and_then(|(x, y)| {
            let mut s = shared.settings.lock().unwrap();
            let screen = island::screen_for_drop(&app, &s, x, y);
            (screen != s.screen).then(|| {
                log::line(format!("open island moved to screen {screen}"));
                s.screen = screen;
                s.clone()
            })
        });
        if let Some(saved) = &moved {
            if let Err(err) = settings::save(saved) {
                eprintln!("[easyisland] could not save settings: {err}");
            }
            let _ = app.emit("settings-changed", saved.clone());
        }
        let s = shared.settings.lock().unwrap().clone();
        let offset = island::panel_offset_from_drop(&app, &shared.gate, &s, (pos.x, pos.y), (size.width, size.height));
        if let Some(offset) = offset {
            *shared.gate.panel_offset.lock().unwrap() = offset;
            // Snapped to an edge or pulled back on screen.
            island::apply_geometry(&app, &shared.gate, &s, false);
        }
        return DragEnd { offset, path: None };
    }
    if let Some(path) = island::hwnd_of(&win)
        .zip(island::cursor_physical())
        .and_then(|(hwnd, (x, y))| folder_drop::path_at(hwnd, x as i32, y as i32))
    {
        log::line(format!("island dropped on {}", path.display()));
        let s = shared.settings.lock().unwrap().clone();
        island::apply_geometry(&app, &shared.gate, &s, shared.gate.collapsed.load(Ordering::Relaxed));
        return DragEnd { offset: None, path: Some(path.to_string_lossy().into_owned()) };
    }
    let settings = {
        let mut s = shared.settings.lock().unwrap();
        // Dropped on another display: the island moves there for good. Where
        // the cursor let go, not the window's centre: the window is much wider
        // than the character, and on a narrow display (Edoardo's, 1080 px
        // upright) its centre fell past the edge, on no display at all, and the
        // island went back to the primary one (20 October 2026).
        let centre = island::cursor_physical()
            .unwrap_or((pos.x as f64 + size.width as f64 / 2.0, pos.y as f64 + size.height as f64 / 2.0));
        let screen = island::screen_for_drop(&app, &s, centre.0, centre.1);
        if screen != s.screen {
            log::line(format!("island moved to screen {screen}"));
            s.screen = screen;
        }
        let Some((work, scale)) = island::work_area(&app, &s) else { return DragEnd::default() };
        let (bw, bh) = *shared.gate.collapsed_size.lock().unwrap();
        let box_size = ((bw * scale).round() as u32, (bh * scale).round() as u32);
        let origin = island::box_in_window(
            (pos.x, pos.y),
            (size.width, size.height),
            box_size,
            &s.anchor_h,
            &s.anchor_v,
        );
        let (h, v, ox, oy) = island::placement_from_drop(work, origin, box_size, scale);
        log::line(format!("island moved: {h} {v} {ox} {oy}"));
        s.anchor_h = h;
        s.anchor_v = v;
        s.offset_x = ox;
        s.offset_y = oy;
        s.clone()
    };
    if let Err(err) = settings::save(&settings) {
        eprintln!("[easyisland] could not save settings: {err}");
    }
    let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
    island::apply_geometry(&app, &shared.gate, &settings, collapsed);
    crate::threecx::settings_saved(&settings);
    let _ = app.emit("settings-changed", settings);
    DragEnd::default()
}

/// The island opened or closed. Closing takes the window back to the character's
/// place (an open island dragged elsewhere comes home), and every opening starts there.
/// `place` puts this opening somewhere else than `island_place` (the launch greeting,
/// "pop:<x>" for an island come out of the fixed bar under an element). Answers
/// how far the window could not follow that element (island::POP_SHIFT).
#[tauri::command]
fn set_expanded(app: AppHandle, shared: State<Shared>, expanded: bool, place: Option<String>) -> f64 {
    let place = if expanded { place } else { None };
    let moved = std::mem::replace(&mut *shared.gate.open_place.lock().unwrap(), place.clone()) != place;
    if shared.gate.expanded.swap(expanded, Ordering::Relaxed) == expanded {
        // Already open, now somewhere else (another element of the bar, or back to the island).
        if expanded && moved && !shared.gate.collapsed.load(Ordering::Relaxed) {
            let settings = shared.settings.lock().unwrap().clone();
            island::apply_geometry(&app, &shared.gate, &settings, false);
        }
        // Still closed (its place asked before it opens, island.ts openFromBarAt): the shift it will have.
        if shared.gate.collapsed.load(Ordering::Relaxed) {
            let settings = shared.settings.lock().unwrap().clone();
            return island::pop_shift(&app, &shared.gate, &settings);
        }
        return *island::POP_SHIFT.lock().unwrap();
    }
    // A drag of the open island lasts for that opening only. Opened beside the
    // character it is away from the edge too: either way it glides back as it shrinks.
    let dragged = std::mem::take(&mut *shared.gate.panel_offset.lock().unwrap()) != (0.0, 0.0)
        || *island::OPEN_CLEARANCE.lock().unwrap() != (0.0, 0.0);
    if shared.gate.collapsed.load(Ordering::Relaxed) {
        // Placed when it comes out (set_collapsed): the shift it will have.
        let settings = shared.settings.lock().unwrap().clone();
        return island::pop_shift(&app, &shared.gate, &settings);
    }
    let settings = shared.settings.lock().unwrap().clone();
    island::come_forward(&app);
    if expanded {
        island::stop_glide();
        island::apply_geometry(&app, &shared.gate, &settings, false);
    } else if dragged {
        // Back home while the island shrinks, not in one jump.
        island::glide_home(&app, shared.gate.clone(), &settings);
    } else {
        island::apply_geometry(&app, &shared.gate, &settings, false);
    }
    *island::POP_SHIFT.lock().unwrap()
}

/// The open island grew past the usual window (or came back within it): the
/// window takes `width`×`height`, logical px, within the work area.
#[tauri::command]
fn set_panel_size(app: AppHandle, shared: State<Shared>, width: f64, height: f64) {
    let size = (width.max(island::PANEL_W).round(), height.max(island::PANEL_H).round());
    if std::mem::replace(&mut *shared.gate.panel_size.lock().unwrap(), size) == size {
        return;
    }
    if shared.gate.collapsed.load(Ordering::Relaxed) {
        return;
    }
    let settings = shared.settings.lock().unwrap().clone();
    island::apply_geometry(&app, &shared.gate, &settings, false);
}

/// How big the window (and so the island) may get on its screen, logical px.
#[tauri::command]
fn panel_limits(app: AppHandle, shared: State<Shared>) -> (f64, f64) {
    let settings = shared.settings.lock().unwrap().clone();
    island::panel_limits(&app, &settings)
}

#[tauri::command]
fn reposition(app: AppHandle, shared: State<Shared>) {
    let settings = shared.settings.lock().unwrap().clone();
    let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
    island::apply_geometry(&app, &shared.gate, &settings, collapsed);
}

#[tauri::command]
fn open_url(url: String) {
    open_url_now(&url);
}

/// Opens an http(s) link in the default browser; anything else is ignored.
/// A notion.so link opens in the Notion app when it is installed (notion.rs).
pub(crate) fn open_url_now(url: &str) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let target = notion::link_for(url);
    let _ = Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", target.as_deref().unwrap_or(url)])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

/// Impostazioni → Notion → «Mappa per la chat»: how many and when (notion_map.rs).
#[tauri::command]
fn notion_map_status() -> serde_json::Value {
    notion_map::status()
}

/// Impostazioni → Chat → «Ricette»: how many the chat has learnt (recipes.rs).
#[tauri::command]
fn recipes_count() -> usize {
    recipes::count()
}

#[tauri::command]
fn recipes_forget() {
    recipes::forget();
}

/// Impostazioni → Chat → «Modello sul PC» (local_model.rs): this PC, the catalog, the server.
#[tauri::command]
fn local_model_status() -> local_model::Status {
    local_model::status()
}

/// "Scarica": the engine when missing, then the model; progress as `local-model-progress`.
#[tauri::command]
async fn local_model_download(app: AppHandle, id: String) -> Result<(), String> {
    local_model::download(&app, &id).await
}

#[tauri::command]
fn local_model_cancel() {
    local_model::cancel();
}

#[tauri::command]
fn local_model_delete(id: String) -> Result<(), String> {
    local_model::delete(&id)
}

/// "Usa un file GGUF…": the path, None when cancelled.
#[tauri::command]
async fn local_model_pick() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(local_model::pick_file).await.map_err(|e| e.to_string())?
}

/// "Spegni ora": the server stops and gives its memory back.
#[tauri::command]
fn local_model_stop() {
    local_model::stop();
}

/// «Prova»: how fast the model writes on this PC, and where.
#[tauri::command]
async fn local_model_bench(model: String) -> Result<local_model::Bench, String> {
    local_model::bench(&model).await
}

/// 👍 / 👎 under an answer of the chat (votes.rs); `vote` 0 takes it back.
/// Returns what EasyIsland learnt, said under the answer.
#[tauri::command]
async fn chat_vote(question: String, answer: String, engine: String, direct: bool, lines: Vec<String>, vote: i32) -> String {
    votes::vote(&question, &answer, &engine, direct, lines, match vote { 1 => Some(true), -1 => Some(false), _ => None }).await
}

/// «Puoi chiedere:» from the memory (memory_tips.rs): questions about the
/// pages the text in front of the user names, that the memory answers by itself.
#[tauri::command]
async fn chat_memory_tips(app: AppHandle, text: String, asked: Vec<String>) -> Vec<memory_tips::Tip> {
    memory_tips::tips(&app, &text, &asked).await
}

#[tauri::command]
fn votes_stats() -> serde_json::Value {
    votes::stats()
}

#[tauri::command]
async fn votes_check(app: AppHandle) -> serde_json::Value {
    votes::check(&app).await
}

#[tauri::command]
fn votes_forget() {
    votes::forget();
}

/// Impostazioni → Chat → «Smistatore»: the turn log's numbers (router.rs).
#[tauri::command]
fn router_stats() -> serde_json::Value {
    router::stats()
}

#[tauri::command]
fn router_forget() {
    router::forget();
}

/// «Ricerca per significato» on this PC (meaning_local.rs): the model's state.
#[tauri::command]
fn meaning_local_status() -> meaning_local::Status {
    meaning_local::status()
}

/// Downloads the model, after the click in Impostazioni; then the memory's
/// lines get their vectors at once, not at the next question.
#[tauri::command]
async fn meaning_local_download(app: AppHandle) -> Result<(), String> {
    meaning_local::download().await?;
    tauri::async_runtime::spawn(async move { memory_meaning::prepare(&app).await });
    Ok(())
}

#[tauri::command]
fn meaning_local_remove() -> Result<(), String> {
    meaning_local::remove()
}

/// «Esegui» under a command the chat offered (commands.rs): the user's click
/// is the consent; only the tools in `commands::RUNS`.
#[tauri::command]
async fn chat_command_run(app: AppHandle, tool: String, args: serde_json::Value) -> Result<String, String> {
    if !commands::RUNS.contains(&tool.as_str()) {
        return Err(t("Questo comando non si può eseguire da qui.").into());
    }
    let out = agent::call(&app, &tool, &args).await;
    let text = out.get("text").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    if out.get("ok").and_then(serde_json::Value::as_bool) == Some(true) { Ok(text) } else { Err(text) }
}

/// Impostazioni → Chat → «Portali»: the suppliers' portals the user taught (portals.rs).
#[tauri::command]
fn portals_list() -> Vec<portals::Portal> {
    portals::list()
}

#[tauri::command]
fn portals_delete(id: String) -> Result<(), String> {
    portals::delete(&id)
}

#[tauri::command]
fn portals_export() -> String {
    portals::export()
}

#[tauri::command]
fn portals_import(text: String) -> Result<usize, String> {
    portals::import(&text)
}

/// «Sincronizza»: the structure of Notion read again, for the chat.
#[tauri::command]
async fn notion_map_sync() -> Result<serde_json::Value, String> {
    notion_map::sync().await?;
    Ok(notion_map::status())
}

/// Notion pages and databases matching `query` (card and search bar).
#[tauri::command]
async fn notion_search(query: String, limit: Option<usize>, kind: Option<String>) -> Result<Vec<serde_json::Value>, String> {
    notion::search(&query, limit.unwrap_or(8), kind.as_deref()).await
}

/// "Fatto" on a task of the Notion card, then the card reads the tasks again.
#[tauri::command]
async fn notion_task_done(app: AppHandle, shared: State<'_, Shared>, id: String) -> Result<(), String> {
    let db = shared.settings.lock().unwrap().integration_config.notion_tasks.as_ref().map(|r| r.id.clone());
    let db = db.ok_or_else(|| t("Scegli il database delle attività nelle Impostazioni").to_string())?;
    notion::set_done(&db, &id).await?;
    notion::poll(app).await;
    Ok(())
}

/// "Nuova nota" from the Notion card: to the page or database chosen in the settings.
#[tauri::command]
async fn notion_add_note(shared: State<'_, Shared>, text: String, stamp: String) -> Result<String, String> {
    let target = shared.settings.lock().unwrap().integration_config.notion_inbox.clone();
    let target = target.ok_or_else(|| t("Scegli nelle Impostazioni dove salvare le note").to_string())?;
    notion::add_note(&target.id, target.database, &text, &stamp).await?;
    Ok(target.title)
}

/// The settings chose another database: its properties are read again.
#[tauri::command]
fn notion_forget_schemas() {
    notion::forget_schemas();
}

/// "+ Attività" in the Notion card: a task in the chosen database, with the
/// values of the view in use; then the card reads the tasks again.
#[tauri::command]
async fn notion_add_task(app: AppHandle, shared: State<'_, Shared>, title: String, due: Option<String>) -> Result<(), String> {
    let (db, view) = {
        let s = shared.settings.lock().unwrap();
        let c = &s.integration_config;
        let view = c.notion_views.iter().find(|v| v.name == c.notion_view).or_else(|| c.notion_views.first()).cloned();
        (c.notion_tasks.as_ref().map(|r| r.id.clone()), view)
    };
    let db = db.ok_or_else(|| t("Scegli il database delle attività nelle Impostazioni").to_string())?;
    notion::add_task(&db, &title, due.as_deref(), view.as_ref()).await?;
    notion::poll(app).await;
    Ok(())
}

/// "Rimanda" on a task of the Notion card: its due date moved.
#[tauri::command]
async fn notion_postpone(app: AppHandle, shared: State<'_, Shared>, id: String, date: String) -> Result<(), String> {
    let db = shared.settings.lock().unwrap().integration_config.notion_tasks.as_ref().map(|r| r.id.clone());
    let db = db.ok_or_else(|| t("Scegli il database delle attività nelle Impostazioni").to_string())?;
    notion::postpone(&db, &id, &date).await?;
    notion::poll(app).await;
    Ok(())
}

// ── Remote Desktop Manager (rdm.rs) ───────────────────────────────────────────

/// The connections matching the words, best first (card, search bar, calls).
#[tauri::command]
fn rdm_search(query: String, limit: Option<usize>) -> Vec<rdm::Entry> {
    rdm::search(&query, limit.unwrap_or(8))
}

/// The connections whose host is this IP or name (the text selected).
#[tauri::command]
fn rdm_by_host(host: String) -> Vec<rdm::Entry> {
    rdm::by_host(&host)
}

/// "Apri" on a connection: RDM opens it; it goes first in the recent ones.
#[tauri::command]
fn rdm_open(app: AppHandle, shared: State<'_, Shared>, entry: settings::RdmRef) -> Result<(), String> {
    rdm::open(&entry.id)?;
    rdm_recent_add(app, shared, entry);
    Ok(())
}

/// An entry used from the card without opening it (a credential of
/// Devolutions Cloud whose user or password was copied): first in the recent ones.
#[tauri::command]
fn rdm_recent_add(app: AppHandle, shared: State<'_, Shared>, entry: settings::RdmRef) {
    let snapshot = {
        let mut s = shared.settings.lock().unwrap();
        let recent = &mut s.integration_config.rdm_recent;
        recent.retain(|r| r.id != entry.id);
        recent.insert(0, entry);
        recent.truncate(8);
        s.clone()
    };
    let _ = settings::save(&snapshot);
    let _ = app.emit("settings-changed", &snapshot);
}

/// The Devolutions Cloud card opened: the ready connection signs in now (dvc_live.rs).
#[tauri::command]
async fn dvc_warm() {
    dvc_live::warm().await;
}

/// "Modifica in RDM": its properties open in RDM.
#[tauri::command]
fn rdm_edit(id: String) -> Result<(), String> {
    rdm::edit(&id)
}

/// RDM with its search filled in (no list here, or "Cerca in RDM").
#[tauri::command]
fn rdm_filter(text: String) -> Result<(), String> {
    rdm::filter(&text)
}

/// A connection on the fly to a host (RDP, SSH, VNC), not saved in RDM.
#[tauri::command]
fn rdm_quick(kind: String, host: String) -> Result<(), String> {
    rdm::quick(&kind, &host)
}

/// Impostazioni → Remote Desktop Manager: what is installed, what is missing.
#[tauri::command]
async fn rdm_status() -> rdm::Status {
    rdm::status().await
}

/// Impostazioni → Remote Desktop Manager: the workspaces to choose from.
#[tauri::command]
async fn rdm_data_sources() -> Result<Vec<serde_json::Value>, String> {
    rdm::data_sources().await
}

/// Devolutions Cloud (dvc.rs): on, entries, vaults, last sync, error.
#[tauri::command]
fn dvc_status() -> serde_json::Value {
    dvc::summary()
}

/// Impostazioni → «Prova»: connects with the identity and lists the vaults.
#[tauri::command]
async fn dvc_test() -> Result<Vec<dvc::Vault>, String> {
    dvc::test().await
}

/// The search field: credentials and password lists of Devolutions Cloud.
#[tauri::command]
fn dvc_search(query: String, limit: Option<usize>) -> Vec<dvc::Item> {
    dvc::search(&query, limit.unwrap_or(5))
}

/// The RDM card's cloud: a folder of a vault (from the saved list).
#[tauri::command]
fn dvc_browse(vault: String, path: String) -> dvc::Browse {
    dvc::browse(&vault, &path)
}

/// An entry's details, passwords only as their length.
#[tauri::command]
async fn dvc_details(vault: String, id: String) -> Result<serde_json::Value, String> {
    dvc::details(&vault, &id).await
}

/// «Copia password»: on the clipboard, private, emptied after a while; never to the front end.
#[tauri::command]
async fn dvc_copy_password(vault: String, id: String, row: Option<usize>, field: Option<String>) -> Result<u64, String> {
    dvc::copy_password(&vault, &id, row, field.as_deref()).await.map(|_| dvc::CLIP_SECONDS)
}

/// An OTP entry's code for the card: {code, left}. Never to a chat engine.
#[tauri::command]
async fn dvc_otp(vault: String, id: String) -> Result<serde_json::Value, String> {
    dvc::otp(&vault, &id).await
}

/// The OTP code on the clipboard, private, emptied when it expires: the seconds.
#[tauri::command]
async fn dvc_copy_otp(vault: String, id: String) -> Result<u64, String> {
    dvc::copy_otp(&vault, &id).await
}

/// The eye on a password in the RDM card: the password, shown there only.
#[tauri::command]
async fn dvc_reveal(vault: String, id: String, row: Option<usize>, field: Option<String>) -> Result<String, String> {
    dvc::reveal(&vault, &id, row, field.as_deref()).await
}

/// A new credential: `confirm` false = the preview; true = written, read back and checked.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn dvc_new_credential(app: AppHandle, vault: String, folder: String, name: String, user: String, domain: String, password: String, description: String, confirm: bool) -> Result<dvc::Outcome, String> {
    let out = dvc::new_credential(dvc::NewCredential { vault, folder, name, user, domain, password, description }, confirm).await?;
    if confirm {
        rdm::changed(&app);
    }
    Ok(out)
}

/// Any other type (dvc::KINDS): preview, or written, read back and checked.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn dvc_new_entry(app: AppHandle, vault: String, folder: String, kind: String, name: String, fields: std::collections::HashMap<String, String>, secret: String, description: String, confirm: bool) -> Result<dvc::Outcome, String> {
    let out = dvc::new_entry(dvc::NewEntry { vault, folder, kind, name, fields, secret, description }, confirm).await?;
    if confirm {
        rdm::changed(&app);
    }
    Ok(out)
}

/// An entry's values for the «Modifica» form: never a secret.
#[tauri::command]
async fn dvc_edit_values(vault: String, id: String) -> Result<dvc::EditValues, String> {
    dvc::edit_values(&vault, &id).await
}

/// A change to an entry: preview against the vault as it is, or written, read back and checked.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn dvc_edit_entry(app: AppHandle, vault: String, id: String, kind: String, name: String, fields: std::collections::HashMap<String, String>, secret: String, description: String, confirm: bool) -> Result<dvc::Outcome, String> {
    let out = dvc::edit_entry(dvc::EditEntry { vault, id, kind, name, fields, secret, description }, confirm).await?;
    if confirm {
        rdm::changed(&app);
    }
    Ok(out)
}

/// «Elimina» in an entry's details: what goes (preview), or deleted and looked for again.
#[tauri::command]
async fn dvc_delete_entry(app: AppHandle, vault: String, id: String, name: String, confirm: bool) -> Result<dvc::Outcome, String> {
    let out = dvc::delete_entry(&vault, &id, &name, confirm).await;
    if confirm {
        rdm::changed(&app);
    }
    out
}

/// «Leggi il QR» of a new OTP: the QR codes on every screen, EasyIsland's own windows
/// left out of the picture (so a code behind the island is read too), else the
/// picture on the clipboard (Win+Maiusc+S). Pictures stay in memory only.
#[tauri::command]
async fn dvc_scan_qr(app: AppHandle) -> Result<dvc::QrScan, String> {
    let hwnds: Vec<isize> = app.webview_windows().values().filter_map(|w| w.hwnd().ok()).map(|h| h.0 as isize).collect();
    let hide = |exclude: bool| {
        let list = hwnds.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let sent = app.run_on_main_thread(move || {
            use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE};
            for h in list {
                let hwnd = windows::Win32::Foundation::HWND(h as *mut _);
                let _ = unsafe { SetWindowDisplayAffinity(hwnd, if exclude { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) };
            }
            let _ = tx.send(());
        });
        if sent.is_ok() {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
        }
    };
    hide(true);
    let screens = tauri::async_runtime::spawn_blocking(|| {
        // The compositor needs a frame to take the windows out.
        std::thread::sleep(std::time::Duration::from_millis(150));
        screenshot::all_screens()
    })
    .await;
    hide(false);
    let screens = screens.map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let on_screen: Vec<String> = screens.iter().flat_map(|s| qr::decode_rgba(s.width, s.height, &s.pixels)).collect();
        drop(screens);
        if let Some(found) = dvc::otp_from_qr(&on_screen, "screen") {
            return found;
        }
        let copied = clipimage::read().map(|img| qr::decode_rgba(img.width, img.height, &img.pixels)).unwrap_or_default();
        dvc::otp_from_qr(&copied, "clipboard").unwrap_or_else(|| {
            Err(t("Nessun codice QR trovato. Tieni il QR visibile sullo schermo (anche dietro EasyIsland) o copialo con Win+Maiusc+S, poi premi di nuovo.").into())
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A «Lista Password» from a folder's credentials: preview, or written and checked row by row.
#[tauri::command]
async fn dvc_new_password_list(app: AppHandle, vault: String, folder: String, name: String, source: String, recurse: bool, confirm: bool) -> Result<dvc::Outcome, String> {
    let out = dvc::new_password_list(&vault, &folder, &name, dvc::Sources::Folder { path: source, recurse }, confirm).await?;
    if confirm {
        rdm::changed(&app);
    }
    Ok(out)
}

/// Impostazioni → Notion, first time: the databases that look like tasks or notes.
#[tauri::command]
async fn notion_suggest() -> Result<Vec<serde_json::Value>, String> {
    notion::suggest().await
}

/// Impostazioni → Notion → Viste: what the tasks can be filtered by.
#[tauri::command]
async fn notion_properties(id: String) -> Result<Vec<notion::Property>, String> {
    notion::properties(&id).await
}

/// "Chiedi alla chat" on a Notion page: its title and text.
#[tauri::command]
async fn notion_page_text(id: String) -> Result<(String, String), String> {
    notion::page_text(&id).await
}

/// "Apri Visual Studio Code" on the VS Code pill: the working folder in VS Code
/// (found on PATH or where its installers put it), Explorer otherwise.
#[tauri::command]
fn open_in_vscode(path: Option<String>) -> bool {
    // No `cmd /C` anywhere near this. The path is a project folder chosen by
    // whoever is using Claude Code, and cmd would happily read `&`, `^` and `%`
    // in a folder name as syntax. Finding the launcher ourselves and handing the
    // path over as a separate argument keeps it a path.
    if apps::open_vscode(path.as_deref()) {
        return true;
    }
    if let Some(p) = path.as_deref().filter(|p| !p.is_empty()) {
        let _ = Command::new("explorer").arg(p).spawn();
    }
    false
}

/// Is VS Code on this PC? The Claude Code card offers it only then.
#[tauri::command]
fn vscode_installed() -> bool {
    apps::find_vscode().is_some()
}

/// The diff view's ↗: the edited file in VS Code, at the changed line.
#[tauri::command]
fn open_file_in_vscode(file: String, line: u32) -> bool {
    apps::open_vscode_at(&file, line)
}

/// "Apri" on a finished or failed session: back to the app it runs in.
#[tauri::command]
fn open_session(host: Option<String>, path: Option<String>) -> String {
    apps::open_session(host.as_deref().unwrap_or("terminal"), path.as_deref()).to_string()
}

/// Our own `where`: walks %PATH% against %PATHEXT%, no shell involved.
/// Rust quotes arguments correctly for `.cmd`/`.bat` targets since 1.77, so
/// spawning `code.cmd` directly is safe.
pub(crate) fn find_on_path(stem: &str) -> Option<std::path::PathBuf> {
    let exts = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    let dirs = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&dirs) {
        for ext in exts.split(';').filter(|e| !e.is_empty()) {
            let candidate = dir.join(format!("{stem}{}", ext.to_lowercase()));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// Impostazioni → Aggiornamenti → "Controlla ora".
#[tauri::command]
async fn update_check(app: AppHandle) -> Result<Option<updates::UpdateInfo>, String> {
    updates::check(&app).await
}

/// "Installa": only ever after a click in the island or the settings.
#[tauri::command]
async fn update_install(app: AppHandle) -> Result<(), String> {
    updates::install(&app).await
}

/// Tray → Pause. Paused means paused: the pollers stop talking to the network,
/// not just the island stopping showing things.
#[tauri::command]
fn set_paused(paused: bool) {
    integrations::set_paused(paused);
    threecx::refresh();
}

// ── Claude Code hooks ─────────────────────────────────────────────────────────

/// `agent`: "codex", "cursor", "copilot", "antigravity"… for their hooks; none (or anything else) = Claude Code.
#[tauri::command]
fn hooks_status(agent: Option<String>) -> HookStatus {
    hooks::status_for(hooks::Target::parse(agent.as_deref()))
}

/// Returns the diff the user has to look at before anything is written.
#[tauri::command]
fn hooks_preview(install: bool, agent: Option<String>) -> Result<HookPreview, String> {
    hooks::preview_for(install, hooks::Target::parse(agent.as_deref()))
}

/// Only ever called from an explicit click in the settings window.
#[tauri::command]
fn hooks_apply(
    app: AppHandle,
    shared: State<Shared>,
    install: bool,
    fingerprint: String,
    agent: Option<String>,
) -> Result<String, String> {
    // The fingerprint comes from the preview the user actually looked at, so a
    // settings.json that changed in between is refused rather than overwritten.
    let target = hooks::Target::parse(agent.as_deref());
    let backup = hooks::write_for(install, &fingerprint, target)?;
    if target != hooks::Target::Claude {
        return Ok(backup);
    }
    let updated = {
        let mut current = shared.settings.lock().unwrap();
        current.hooks_installed = install;
        let _ = settings::save(&current);
        current.clone()
    };
    crate::threecx::settings_saved(&updated);
    let _ = app.emit("settings-changed", updated);
    Ok(backup)
}

#[tauri::command]
fn approval_decision(app: AppHandle, request_id: String, decision: String) {
    pipe::answer(&app, &request_id, &decision);
}

/// The island's answers to an AskUserQuestion (question → chosen label).
#[tauri::command]
fn approval_answers(app: AppHandle, request_id: String, answers: serde_json::Map<String, serde_json::Value>) {
    pipe::answer_questions(&app, &request_id, &answers);
}

/// The island has the card on screen, so the long wait for a human may begin.
/// Until this arrives the relay only waits a few hundred milliseconds, which is
/// what stops a paused or unresponsive island from freezing Claude Code.
#[tauri::command]
fn approval_ack(app: AppHandle, request_id: String) {
    pipe::acknowledge(&app, &request_id);
}

/// Nobody can act on this request — the island is paused, or another card is
/// already up. Claude Code falls back to asking in the terminal immediately.
#[tauri::command]
fn approval_decline(app: AppHandle, request_id: String) {
    pipe::decline(&app, &request_id);
}

// ── Chat, files and secrets ───────────────────────────────────────────────────

/// What `Chat::use_engine` gets: engine, model and "Modalità terminale" —
/// any of them changed, the conversation starts over.
fn chat_key(engine: &str, model: &str, terminal: bool) -> String {
    if terminal { format!("{engine}:{model}:terminal") } else { format!("{engine}:{model}") }
}

/// A folder picked for the conversation is another conversation too (Claude
/// Code's sessions belong to the folder they started in).
fn in_folder(key: String, folder: Option<&std::path::Path>) -> String {
    match folder {
        Some(f) => format!("{key}:{}", f.to_string_lossy()),
        None => key,
    }
}

/// The folder picked for `chat`, while it exists.
fn own_folder(chat: &Chat) -> Option<std::path::PathBuf> {
    chat.folder().map(std::path::PathBuf::from).filter(|p| p.is_dir())
}

/// The key `chat_turn` will use for `engine` with its default model (Telegram's /riprendi).
pub(crate) fn chat_key_for(app: &AppHandle, engine: &str) -> String {
    let shared = app.state::<Shared>();
    let s = shared.settings.lock().unwrap();
    chat_key(engine, &s.engine_models.get(engine).cloned().unwrap_or_default(), s.chat_terminal)
}

/// «/oggi» and «/domani» in the island's chat: the same question as on Telegram.
#[tauri::command]
fn chat_day_prompt(tomorrow: bool) -> String {
    telegram::day_prompt(tomorrow)
}

/// "Modalità terminale": the folder the chat works in — the user's, if it
/// exists, else their home.
fn chat_folder(chosen: &str) -> std::path::PathBuf {
    let chosen = std::path::PathBuf::from(chosen.trim());
    if !chosen.as_os_str().is_empty() && chosen.is_dir() {
        return chosen;
    }
    std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from("C:\\"))
}

/// One chat turn. The API key and any file bytes stay on the Rust side.
#[tauri::command]
async fn chat_send(
    app: AppHandle,
    chats: State<'_, Chats>,
    sid: String,
    query: String,
    context: Option<ChatContext>,
    engine: Option<String>,
    auto: Option<bool>,
    folder: Option<String>,
    relay: Option<bool>,
    effort: Option<String>,
    mode: Option<String>,
    model: Option<String>,
    fast: Option<bool>,
    agents: Option<bool>,
) -> Result<IslandReply, String> {
    let chat = chats.get(&sid)?;
    chat.set_folder(folder);
    chat.set_fast(fast == Some(true));
    chat.set_agents(agents == Some(true));
    // «Automatico» picked in this chat's menu: the effort and the sub-agents by
    // what the turn asks (auto_effort.rs); sub-agents turned on by hand stay on.
    let effort = match effort {
        Some(e) if e == auto_effort::AUTO => {
            let files = match context.as_ref() {
                Some(ChatContext::Files { files }) => files.len(),
                Some(_) => 1,
                None => 0,
            };
            let pick = auto_effort::for_chat(&sid, &query, files);
            if pick.agents {
                chat.set_agents(true);
            }
            log::line(format!("chat: impegno automatico {}{}", pick.effort, if pick.agents { ", con sotto-agenti" } else { "" }));
            let _ = app.emit_to(island::WINDOW_LABEL, "chat-auto", serde_json::json!({ "sid": sid, "effort": pick.effort, "agents": chat.agents() }));
            Some(pick.effort.to_string())
        }
        e => e,
    };
    // «Libera» comes as the mode "free" with «Automatica» on (libera.rs).
    chat.set_free(auto == Some(true) && mode.as_deref() == Some("free"));
    // Piano, Accetta modifiche: Claude Code's permission mode for this conversation.
    chat.set_mode(mode);
    // The effort picked in the chat, else the last one picked (Impostazioni keeps it).
    let fallback = app.state::<Shared>().settings.lock().unwrap().cli_effort.clone();
    // Antigravity has its own effort ("" = the model's own): never Claude Code's.
    let agy = engine.as_deref() == Some("antigravity")
        || (engine.is_none() && app.state::<Shared>().settings.lock().unwrap().chat_engine == "antigravity");
    if agy {
        chat.set_agy_effort(Some(effort.unwrap_or_default()));
    } else {
        chat.set_effort(effort.filter(|e| !e.is_empty()).or(Some(fallback)));
    }
    // Work Claude Code leaves in the background (claude_cli::follow): its list
    // under the conversation, its answers in it when they come, with a notice.
    {
        let (app2, sid2, weak) = (app.clone(), sid.clone(), std::sync::Arc::downgrade(&chat));
        chat.set_later(std::sync::Arc::new(move |text: String| {
            if let Some(c) = weak.upgrade() {
                chat_log::later(&c, &text);
            }
            let _ = app2.emit_to(island::WINDOW_LABEL, "chat-later", serde_json::json!({ "sid": sid2, "text": text }));
            // The island says so even when closed.
            let first: String = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('>')).unwrap_or_default().chars().take(300).collect();
            let _ = app2.emit_to(island::WINDOW_LABEL, "hook", serde_json::json!({
                "hook_event_name": "EasyIslandNotify",
                "title": t("La chat ha un aggiornamento"),
                "text": first,
                "level": "ok",
                "url": "",
            }));
        }));
        let (app3, sid3) = (app.clone(), sid.clone());
        chat.set_on_tasks(std::sync::Arc::new(move |tasks: &[claude::BgTask]| {
            let _ = app3.emit_to(island::WINDOW_LABEL, "chat-background", serde_json::json!({ "sid": sid3, "tasks": tasks }));
        }));
        let (app4, sid4) = (app.clone(), sid.clone());
        chat.set_on_working(std::sync::Arc::new(move |w: Option<&str>| {
            let _ = app4.emit_to(island::WINDOW_LABEL, "chat-working", serde_json::json!({ "sid": sid4, "text": w }));
        }));
    }
    let on_text = |text: &str| {
        let _ = app.emit_to(island::WINDOW_LABEL, "chat-stream", serde_json::json!({ "sid": sid, "text": text }));
    };
    let auto = auto.unwrap_or(false);
    // What the meaning finds in this turn, for the mark under the answer.
    memory_meaning::turn_start();
    // «Per tutto il lavoro» belongs to one request: a new one starts with the cards back.
    if let Some(s) = chat.cli_session() {
        permits::end_job(&s);
    }
    // Più motori (team.rs): `relay` = asked by another engine of the conversation, not by the user.
    let asked = query.clone();
    team::started(&sid, relay != Some(true));
    // The Anteprima's tabs this turn opens and uses are this conversation's (preview::CONV).
    let reply = preview::CONV
        .scope(sid.clone(), async {
            // The model picked in the chat for Claude Code (as Claude Desktop's picker): the same session goes on with it.
            chat_turn(&app, &chat, query, context, engine, model.filter(|m| !m.trim().is_empty()), auto, Channel::Island, &on_text).await
        })
        .await;
    if let Some(s) = chat.cli_session() {
        permits::end_job(&s);
    }
    team::ended(&app, &sid, &asked, reply.as_ref().map(|r| r.text.as_str()).map_err(String::as_str));
    let reply = reply?;
    // The plan approved on its card: Claude Code works now, as in Claude Desktop the mode leaves «Piano».
    if chat.mode().as_deref() == Some("plan") && chat.cli_session().is_some_and(|s| permits::plan_approved(&s)) {
        chat.set_mode(None);
    }
    let note = if chat.fast() { claude_cli::fast_refused(std::sync::Arc::as_ptr(&chat) as usize) } else { None };
    Ok(IslandReply { text: reply.text, log: chat.log_id(), context: chat.take_context(), mode: chat.mode().unwrap_or_default(), note, plan: antigravity::take_plan(&chat), usage: chat.take_usage(), direct: router::was_direct(&chat), command: router::take_command(&chat), meaning: memory_meaning::take_found(), memory: router::take_memory(&chat) })
}

/// `easyisland-hook chiedi` (pipe.rs, 15 Nov 2026): a question to the island's
/// chat from a script, a scheduled task or a WinRM session of this user. It is
/// a turn as if typed in the island (smistatore, memory, recipes, engine), saved
/// in the history with «Relay · » in front, so nothing happens out of sight;
/// a permission still waits for the click on the island. `engine` empty = the
/// default one; `conversation` = a relay conversation to go on with.
pub(crate) async fn relay_ask(app: &AppHandle, question: &str, engine: Option<String>, conversation: Option<String>) -> serde_json::Value {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let question = question.trim();
    if question.is_empty() {
        return serde_json::json!({ "ok": false, "error": t("Manca la domanda.") });
    }
    let engine = engine.map(|e| e.trim().to_lowercase()).filter(|e| !e.is_empty());
    if let Some(e) = &engine {
        if !relay_engines().contains(&e.as_str()) {
            return serde_json::json!({ "ok": false, "error": tf("Motore sconosciuto: {e}. Motori: {list}.", &[("e", e), ("list", &relay_engines().join(", "))]) });
        }
    }
    let sid = conversation
        .filter(|c| c.starts_with("relay-"))
        .unwrap_or_else(|| format!("relay-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let chats = app.state::<Chats>();
    let chat = match chats.get(&sid) {
        Ok(c) => c,
        Err(e) => return serde_json::json!({ "ok": false, "error": e }),
    };
    if chat.effort().is_none() {
        let fallback = app.state::<Shared>().settings.lock().unwrap().cli_effort.clone();
        chat.set_effort(Some(fallback));
    }
    let started = std::time::Instant::now();
    log::line(format!("relay: chiedi ({})", engine.as_deref().unwrap_or("motore predefinito")));
    memory_meaning::turn_start();
    let used = engine.clone().unwrap_or_else(|| app.state::<Shared>().settings.lock().unwrap().chat_engine.clone());
    let reply = chat_turn(app, &chat, question.to_string(), None, engine, None, false, Channel::Island, &|_| {}).await;
    let direct = router::was_direct(&chat);
    let _ = router::take_command(&chat);
    let lines = router::take_memory(&chat);
    let usage = chat.take_usage();
    let meaning: Vec<serde_json::Value> = memory_meaning::take_found().into_iter().map(|(l, s)| serde_json::json!({ "line": l, "score": s })).collect();
    // The history shows where it came from.
    chat_log::retitle_prefix(&chat, "Relay · ");
    match reply {
        Ok(r) => serde_json::json!({
            "ok": true,
            "text": r.text,
            "direct": direct,
            "engine": if direct { "easyisland".to_string() } else { used },
            "conversation": sid,
            "meaning": meaning,
            "memory": lines,
            "usage": usage,
            "ms": started.elapsed().as_millis() as u64,
        }),
        Err(e) => serde_json::json!({ "ok": false, "error": e, "conversation": sid }),
    }
}

/// The engines `chiedi --motore` takes (the chat's ids).
fn relay_engines() -> &'static [&'static str] {
    &["subscription", "api", "opencode", "antigravity", "server", "openrouter", "openai", "gemini", "ollama", "lmstudio", "local", ONLY_EASY]
}

/// «Solo EasyIsland» (15 Nov 2026): the chat's «engine» that is none, picked in
/// the chat's menu for a conversation. EasyIsland answers alone (commands,
/// recipes, memory) or says it does not know, with «Chiedi al motore».
pub(crate) const ONLY_EASY: &str = "easyisland";

/// A turn of the island's chat, with the conversation's id in the history
/// (chat_log.rs): the sidebar knows which entry is this open conversation.
#[derive(serde::Serialize)]
struct IslandReply {
    text: String,
    log: Option<String>,
    /// Tokens in the context and its size (0 = unknown), when the engine says.
    context: Option<(u64, u64)>,
    /// Claude Code's mode after the turn ("" = ask): «Piano» ends when its plan is approved.
    mode: String,
    /// Something the chat says once under the answer (fast mode refused).
    note: Option<String>,
    /// Antigravity's plan from a turn in «Piano», for the card with «Procedi».
    plan: Option<String>,
    /// What the turn cost (Claude Code), shown small under the answer.
    usage: Option<claude::TurnUsage>,
    /// Answered by EasyIsland with no engine (router.rs): «Chiedi al motore» under it.
    direct: bool,
    /// A command offered with the answer (commands.rs): its «Esegui» button.
    command: Option<commands::Command>,
    /// Memory lines found by meaning in this turn, with their score (memory_meaning.rs).
    meaning: Vec<(String, f32)>,
    /// The memory lines of an answer from the memory (router.rs), sent back with its 👍 / 👎.
    memory: Vec<String>,
}

/// The island's conversations, open side by side (the chat's sidebar): each
/// its own `Chat` (engine process, «Ferma», history entry), by the id the
/// island gave it. Switching to another one closes nothing; `chat_close` does.
#[derive(Default)]
pub(crate) struct Chats(Mutex<std::collections::HashMap<String, std::sync::Arc<Chat>>>);

impl Chats {
    /// The conversation `sid`, made empty the first time.
    fn get(&self, sid: &str) -> Result<std::sync::Arc<Chat>, String> {
        if sid.is_empty() || sid.len() > 64 || !sid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(t("Conversazione sconosciuta.").into());
        }
        Ok(self.0.lock().unwrap().entry(sid.to_string()).or_default().clone())
    }

    fn find(&self, sid: &str) -> Option<std::sync::Arc<Chat>> {
        self.0.lock().unwrap().get(sid).cloned()
    }

    /// The open conversation whose engine session is `session` (a permission it asks for).
    fn of_session(&self, session: &str) -> Option<String> {
        if session.is_empty() {
            return None;
        }
        self.0.lock().unwrap().iter().find(|(_, c)| c.cli_session().as_deref() == Some(session)).map(|(k, _)| k.clone())
    }
}

/// "Ferma": the turn in progress in the island's chat ([0]) or on Telegram
/// ([1]). The turn's future is dropped, and with it the engine's process
/// (kill_on_drop) and any permission it was waiting for.
static STOP: [std::sync::LazyLock<tokio::sync::Notify>; 3] = [
    std::sync::LazyLock::new(tokio::sync::Notify::new),
    std::sync::LazyLock::new(tokio::sync::Notify::new),
    std::sync::LazyLock::new(tokio::sync::Notify::new),
];

/// Where a chat turn comes from: the island's chat, Telegram (permissions
/// asked there) or a task (tasks.rs: permissions on the island, its own Ferma).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Channel {
    Island,
    Telegram,
    Task,
    /// Another engine a task hands one piece of work to (tasks.rs task_delegate):
    /// like a task, but not in the history.
    Helper,
}

impl Channel {
    fn slot(self) -> usize {
        match self {
            Channel::Island => 0,
            Channel::Telegram => 1,
            Channel::Task | Channel::Helper => 2,
        }
    }
}

/// Stops the turn of the running task (tasks.rs).
pub(crate) fn stop_task_turn() {
    STOP[Channel::Task.slot()].notify_waiters();
    preview::stop_waits();
}

/// What a stopped turn answers (telegram.rs and the chat recognise it).
pub(crate) fn stopped_text() -> String {
    t("Interrotta.").to_string()
}

pub(crate) fn stop_turn(telegram: bool) {
    log::line(if telegram { "chat: turno di Telegram fermato" } else { "chat: turno fermato" });
    STOP[usize::from(telegram)].notify_waiters();
    preview::stop_waits();
}

/// Whichever comes first: the turn or "Ferma" (then the turn is dropped).
pub(crate) async fn until_stopped<T>(telegram: bool, turn: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    until_stopped_at(if telegram { Channel::Telegram } else { Channel::Island }, turn).await
}

async fn until_stopped_at<T>(channel: Channel, turn: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    until_notified(&STOP[channel.slot()], turn).await
}

/// A turn of one of the island's conversations: its own «Ferma» (`Chat::stop`), the others go on.
pub(crate) async fn until_stopped_in<T>(chat: &Chat, channel: Channel, turn: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    if channel == Channel::Island { until_notified(&chat.stop, turn).await } else { until_stopped_at(channel, turn).await }
}

pub(crate) async fn until_notified<T>(notify: &tokio::sync::Notify, turn: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    let mut turn = std::pin::pin!(turn);
    let mut stop = std::pin::pin!(notify.notified());
    std::future::poll_fn(|cx| {
        if let std::task::Poll::Ready(r) = std::future::Future::poll(turn.as_mut(), cx) {
            return std::task::Poll::Ready(r);
        }
        std::future::Future::poll(stop.as_mut(), cx).map(|()| Err(stopped_text()))
    })
    .await
}

/// «⇄ Seconda opinione» in the island's chat: another engine reviews the last
/// answer (second.rs); what it says rides in front of the next question.
#[tauri::command]
async fn chat_second(app: AppHandle, chats: State<'_, Chats>, sid: String, engine: String, first: String, question: String, answer: String) -> Result<String, String> {
    let chat = chats.get(&sid)?;
    let on_text = |text: &str| {
        let _ = app.emit_to(island::WINDOW_LABEL, "chat-stream", serde_json::json!({ "sid": sid, "text": text }));
    };
    second::run(&app, &chat, &engine, &first, &question, &answer, false, &on_text).await
}

/// The island's "Ferma", on one conversation.
#[tauri::command]
fn chat_stop(chats: State<'_, Chats>, sid: String) {
    log::line("chat: turno fermato");
    if let Some(c) = chats.find(&sid) {
        c.stop.notify_waiters();
        preview::stop_waits();
        team::stop_parallel();
        team::stopped(&sid);
        // Also what it left in the background (claude_cli::follow).
        claude_cli::stop_background(std::sync::Arc::as_ptr(&c) as usize);
    }
}

/// A conversation closed in the sidebar: its engine's process ends, the history keeps it.
#[tauri::command]
fn chat_close(app: AppHandle, chats: State<'_, Chats>, sid: String) {
    // Its Anteprima tabs go with it, as in Claude Desktop.
    preview::forget_owner(&app, &sid);
    team::closed(&sid);
    chat_login::forget(&sid);
    let Some(chat) = chats.0.lock().unwrap().remove(&sid) else { return };
    chat.stop.notify_waiters();
    checkpoints::forget(std::sync::Arc::as_ptr(&chat) as usize);
    local_agent::forget(std::sync::Arc::as_ptr(&chat) as usize);
    claude_cli::drop_live(&chat);
    opencode::forget(chat.cli_session());
}

/// The engines of a conversation, the first one first (team.rs).
#[tauri::command]
fn chat_mates(app: AppHandle, members: Vec<team::Member>) {
    team::set_members(&app, members);
}

/// The panes saved with a conversation of the history: (id, engine, role).
#[tauri::command]
fn chat_history_mates(id: String) -> Vec<(String, String, String)> {
    chat_log::mates(&id)
}

/// Which open conversation a permission comes from (its engine session), if any.
#[tauri::command]
fn chat_session_of(chats: State<'_, Chats>, session: String) -> Option<String> {
    chats.of_session(&session)
}

/// How often the answer so far goes to the history while a turn goes on.
const PARTIAL_EVERY: std::time::Duration = std::time::Duration::from_secs(8);

/// A chat turn on `chat`: the island's conversation (`chat_send`) or
/// Telegram's (telegram.rs, `telegram` true: permissions asked there, and
/// its own mark in the history). `on_text` gets the text so far; `model`
/// replaces the engine's model for this conversation only (Telegram's /modello).
#[allow(clippy::too_many_arguments)]
/// Past this many tokens left in Claude Code's context, the next turn starts light.
const LIGHT_TOKENS: u64 = 60_000;
/// Left alone this long with at least `LIGHT_IDLE_TOKENS`, too: its cache is
/// gone and the next step would read it all again at full price.
const LIGHT_IDLE: std::time::Duration = std::time::Duration::from_secs(45 * 60);
const LIGHT_IDLE_TOKENS: u64 = 30_000;

/// «Ripresa leggera» (13 Nov 2026, measured on the laptop: 84k tokens read at
/// every step on average, up to 244k in conversations of 30 questions, where
/// most of it is the steps' own outputs). A Claude Code conversation past
/// `LIGHT_TOKENS`, or left alone long, goes on in a new session with its
/// questions and answers as text (chat_log::light_preamble), so each step
/// reads a few thousand tokens of it instead of everything. Not while work
/// runs in the background or a turn goes back to an earlier answer.
fn light_restart(chat: &Chat) {
    let Some((used, idle)) = chat.last_turn() else { return };
    let due = used >= LIGHT_TOKENS || (idle >= LIGHT_IDLE && used >= LIGHT_IDLE_TOKENS);
    if !due || chat.cli_session().is_none() || chat.has_resume_at() || chat.has_preamble() || claude_cli::has_background(chat) {
        return;
    }
    let Some(text) = chat_log::light_preamble(chat) else { return };
    log::line(format!("chat: ripresa leggera da {} token{}", used, if used < LIGHT_TOKENS { " (ferma da tempo)" } else { "" }));
    claude_cli::drop_live(chat);
    chat.set_cli_session(None);
    chat.set_resume_fallback(None);
    chat.put_back_preamble(text);
    chat.set_light_from(Some(used));
}

/// A short order of the island's chat (commands.rs), with the user's quick actions.
fn island_command(shared: &Shared, query: &str) -> Option<commands::Command> {
    let s = shared.settings.lock().unwrap();
    commands::parse(query, &s.actions)
}

pub(crate) async fn chat_turn(
    app: &AppHandle,
    chat: &Chat,
    query: String,
    context: Option<ChatContext>,
    engine: Option<String>,
    model: Option<String>,
    auto: bool,
    channel: Channel,
    on_text: &(dyn Fn(&str) + Sync),
) -> Result<ChatReply, String> {
    // Permissions go to Telegram only for its turns; a task asks on the island.
    let telegram = channel == Channel::Telegram;
    let shared = app.state::<Shared>();
    // Telegram, tasks, helpers: the effort last picked in the chat (chat_send sets its own).
    if chat.effort().is_none() {
        chat.set_effort(Some(shared.settings.lock().unwrap().cli_effort.clone()));
    }
    if chat.agy_effort().is_none() {
        chat.set_agy_effort(Some(shared.settings.lock().unwrap().agy_effort.clone()));
    }
    let reads = false;
    let picked = model.filter(|m| !m.trim().is_empty());
    let own = if matches!(channel, Channel::Island | Channel::Helper) { own_folder(chat) } else { None };
    // «/compatta» (or Claude Code's own «/compact»): the conversation goes on from a summary.
    let compact = is_compact(&query);
    // Prompts of ours, not the user's questions: nothing to learn from them.
    let learns = channel != Channel::Helper && !compact;
    let read_only = chat.read_only();
    // A text-only helper (Chat::plain): no tools, no terminal, nothing in front.
    let plain = chat.is_plain();
    let (engine, model, cli_model, mcp, agent, other_model, url, terminal) = {
        let s = shared.settings.lock().unwrap();
        // The engine picked in the chat for this conversation, else the default.
        let e = engine.filter(|e| !e.is_empty()).unwrap_or_else(|| s.chat_engine.clone());
        let mut other = s.engine_models.get(&e).cloned().unwrap_or_default();
        let (mut model, mut cli_model) = (s.model.clone(), s.cli_model.clone());
        match (&picked, e.as_str()) {
            (Some(m), "api") => model = m.clone(),
            (Some(m), "subscription") => cli_model = m.clone(),
            (Some(m), _) => other = m.clone(),
            (None, _) => {}
        }
        let url = s.engine_urls.get(&e).cloned();
        let terminal = (s.chat_terminal && !plain).then(|| own.clone().unwrap_or_else(|| chat_folder(&s.chat_folder)));
        let mcp = if plain { Default::default() } else { s.mcp_servers.clone() };
        (e, model, cli_model, mcp, s.agent_tools && !plain, other, url, terminal)
    };
    // «Solo EasyIsland»: no engine, not even to start one (votes.rs, router.rs).
    if engine == ONLY_EASY && matches!(channel, Channel::Island | Channel::Telegram) {
        let started = std::time::Instant::now();
        let command = if channel == Channel::Island { island_command(&shared, &query) } else { None };
        let text = match router::direct(app, chat, &query, command, true, agent).await {
            router::Direct::Answer(text, _) => text,
            _ => router::only_none(app, chat, &query).await,
        };
        if shared.settings.lock().unwrap().chat_history {
            chat_log::record(chat, &engine, &query, &text, if telegram { "Telegram · " } else { "" });
        }
        router::record(router::Turn {
            question: query.clone(),
            engine: engine.clone(),
            channel: channel_name(channel).into(),
            how: "diretta".into(),
            tools: vec![ONLY_EASY.into()],
            ms: started.elapsed().as_millis() as u64,
            ..Default::default()
        });
        return Ok(ChatReply { text });
    }
    // The work folder, when one is chosen (workdir.rs): the engines may read it.
    let work = if plain { None } else { workdir::root(app) };
    // A different model is a different conversation too: start over (an
    // opencode conversation left behind is deleted from opencode's history).
    // So is turning "Modalità terminale" on or off.
    let before = chat.cli_session();
    // Claude Code keeps its session when the model changes (as in Claude Desktop): not a new conversation.
    // So does Antigravity (`--conversation` with another `--model`, tried with agy 1.5.8).
    let key_model = if engine == "subscription" || engine == "antigravity" { other_model.as_str() } else { picked.as_deref().unwrap_or(&other_model) };
    chat.use_engine(&in_folder(chat_key(&engine, key_model, terminal.is_some()), own.as_deref().filter(|_| terminal.is_some())));
    if before.is_some() && chat.cli_session().is_none() {
        opencode::forget(before);
    }
    // «Ripresa leggera»: before `fresh`, so the new session gets the
    // instructions, the memory and the skills in front like any other.
    if !plain && !is_compact(&query) && matches!(channel, Channel::Island | Channel::Telegram) && engine == "subscription" && shared.settings.lock().unwrap().chat_light {
        light_restart(chat);
    }
    // A new conversation with an engine that has tools: the map of Notion
    // (notion_map.rs) in front, so it does not search for the structure.
    let has_tools = !plain && (terminal.is_some() || !(engine == "api" || openai::ENGINES.contains(&engine.as_str())));
    let fresh = chat.is_empty() && chat.cli_session().is_none();
    if compact && fresh && !chat.has_preamble() {
        return Ok(ChatReply { text: t("Niente da compattare: la conversazione è appena cominciata.").into() });
    }
    // Claude Code compacts its own session; the other engines write a summary
    // and the conversation starts over from it (`compacted`).
    let claude_code = !matches!(engine.as_str(), "api" | "opencode" | "antigravity") && !openai::ENGINES.contains(&engine.as_str());
    let own_compact = compact && claude_code && chat.cli_session().is_some();
    // Smistatore (router.rs): a question a recipe answers for sure gets its
    // read from EasyIsland, no engine, no tokens; asked again, the engine.
    // Never with other engines in the conversation: what they ask one another is work.
    let mate = if channel == Channel::Island { preview::conv_now() } else { None };
    let direct_ok = learns && agent && !read_only && context.is_none() && !mate.as_deref().is_some_and(team::in_group) && matches!(channel, Channel::Island | Channel::Telegram) && !compact
        && shared.settings.lock().unwrap().chat_direct;
    let mut refused = false;
    if direct_ok {
        let started = std::time::Instant::now();
        // A short order (commands.rs) gets its «Esegui» button: only in the
        // island, where the button is.
        let command = if channel == Channel::Island { island_command(&shared, &query) } else { None };
        match router::direct(app, chat, &query, command, false, true).await {
            router::Direct::Answer(text, tool) => {
                if shared.settings.lock().unwrap().chat_history {
                    chat_log::record(chat, &engine, &query, &text, if telegram { "Telegram · " } else { "" });
                }
                router::record(router::Turn {
                    question: query.clone(),
                    engine: engine.clone(),
                    channel: channel_name(channel).into(),
                    how: "diretta".into(),
                    tools: vec![tool],
                    ms: started.elapsed().as_millis() as u64,
                    ..Default::default()
                });
                return Ok(ChatReply { text });
            }
            router::Direct::Refused => refused = true,
            router::Direct::None => {}
        }
    }
    let notion =if has_tools && fresh { notion_map::index(agent) } else { None };
    // The memory (memory.rs): its notes in front of a new conversation, with
    // how to look further (memory_search) when the engine has the tools.
    let (remember, instructions) = {
        let s = shared.settings.lock().unwrap();
        // The user's instructions, then the assistant picked for this conversation.
        let mut text = s.chat_instructions.trim().to_string();
        if let Some(p) = chat.persona().filter(|_| channel == Channel::Island) {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(p.trim());
        }
        (s.chat_history && !plain, if plain { String::new() } else { text })
    };
    let memory_tools = agent && (has_tools || engine == "api");
    let memory = if remember && fresh { memory::preface(memory_tools, memory_learn::active(app)) } else { None };
    // What Claude Code learnt about the user (cc_memory.rs), read only.
    let memory = match (memory, if remember && fresh && memory_tools { cc_memory::preface() } else { None }) {
        (Some(m), Some(c)) => Some(format!("{m}{c}")),
        (m, c) => m.or(c),
    };
    // The user's skills (skills.rs): their names in front, read with skill_read when they fit.
    let skills = if fresh && memory_tools { skills::index(&query) } else { None };
    // A reopened conversation the engine cannot resume: it rides in front of the question.
    let preamble = chat.take_preamble();
    let asked = query.clone();
    // /oggi, /domani, «Fammi il punto della giornata»: the data gathered here, not by the engine.
    let query = telegram::day_ready(app, &query).await.unwrap_or(query);
    // Recipes (recipes.rs): how a similar question was answered, right before it.
    let recipe_hint = if learns && agent && (has_tools || engine == "api") { recipes::hint(&asked) } else { None };
    let query = match &recipe_hint {
        Some(h) => format!("{h}{query}"),
        None => query,
    };
    // Smistatore, preparazione (router.rs): the reads those recipes needed, done now.
    let prepared = if learns && agent && (has_tools || engine == "api") { router::prepare(app, &asked).await } else { None };
    let query = match &prepared {
        Some((p, _)) => format!("{p}{query}"),
        None => query,
    };
    // Strumenti in anticipo (toolhint.rs): Claude Code keeps EasyIsland's tools
    // behind ToolSearch; the ones this question needs, loaded in one search.
    let tools_hint = if learns && agent && has_tools && engine == "subscription" { toolhint::hint(&asked) } else { None };
    let query = match &tools_hint {
        Some(h) => format!("{h}{query}"),
        None => query,
    };
    // What the memory knows about this question, looked up here with no model
    // (memory::related): often one memory_search step less, at every question.
    // «Ricerca per significato» (memory_meaning.rs), when a service is chosen: the closest lines join them.
    let (scored, meaning_engine) = if remember && memory_tools && learns { memory_meaning::related_scored(app, &asked).await } else { (Vec::new(), String::new()) };
    let strong_at = memory_meaning::strong(&meaning_engine);
    let strong = scored.first().is_some_and(|(s, _)| *s >= strong_at);
    // Engines with tools of their own other than Claude Code (Antigravity,
    // opencode, the terminal of the others): only the lines very close in
    // meaning; they search the rest with memory_search. On the laptop four
    // lines at 0.42–0.50 went with «puoi vedere le skill di claude?» (17 Nov
    // 2026). Claude Code keeps them all, as it uses them well.
    let few = has_tools && engine != "subscription";
    let before = scored.len();
    let meaning: Vec<String> = scored.into_iter().filter(|(s, _)| !few || *s >= strong_at).map(|(_, l)| l).collect();
    if meaning.len() < before {
        log::line(format!("significato: {} righe vicine non passate a {engine} (sotto {strong_at:.2})", before - meaning.len()));
    }
    let related = if remember && memory_tools && learns { memory::related(&asked, fresh, &meaning) } else { None };
    // Lines very close in meaning: the engine answers with them, a search only for what is missing
    // (on the laptop Claude read the page and searched again for a line it had, 14 Nov 2026).
    let related = match related {
        Some(r) if strong => Some(format!("{r}{}", t("[Le righe qui sopra sono molto vicine alla domanda: se rispondono, rispondi con quelle senza cercare oltre nella memoria; memory_search o memory_page solo per ciò che manca.]

"))),
        r => r,
    };
    let query = match &related {
        Some(r) => format!("{r}{query}"),
        None => query,
    };
    // Più motori (team.rs): who works with this one, and what they did meanwhile.
    let mates = if compact || plain { None } else { mate.as_deref().and_then(|sid| team::front(app, sid, &engine, fresh, agent && has_tools && terminal.is_some())) };
    let query = match &mates {
        Some(m) => format!("{m}{query}"),
        None => query,
    };
    let query = match &preamble {
        Some(p) => format!("{p}{query}"),
        None => query,
    };
    let query = match notion {
        Some(n) => format!("{n}{query}"),
        None => query,
    };
    let query = match &memory {
        Some(m) => format!("{m}{query}"),
        None => query,
    };
    let query = match &skills {
        Some(s) => format!("{s}{query}"),
        None => query,
    };
    // Impostazioni → Chat → Istruzioni, first of all.
    let query = if fresh && !instructions.is_empty() {
        format!("{}\n\n{query}", tf("[Istruzioni dell'utente per questa chat:\n{text}]", &[("text", &instructions)]))
    } else {
        query
    };
    // Accesso remoto: the chat linked to a connection is told which PC (remote.rs).
    let query = match remote::hint().filter(|_| channel == Channel::Island && agent) {
        Some(r) => format!("{r}{query}"),
        None => query,
    };
    // Anteprima: what is open in it, when that changed (preview.rs).
    let query = match preview::hint().filter(|_| channel == Channel::Island && agent && (has_tools || engine == "api")) {
        Some(p) => format!("{p}{query}"),
        None => query,
    };
    // A compaction is the command alone (Claude Code reads it only at the very
    // start), or the request for a summary after the conversation so far.
    let query = if own_compact {
        // A text to resume with stays for the next question.
        if let Some(p) = &preamble {
            chat.put_back_preamble(p.clone());
        }
        "/compact".to_string()
    } else if compact {
        format!("{}{}", preamble.clone().unwrap_or_default(), t("Riassumi questa conversazione per continuarla con meno contesto: richieste e obiettivi dell'utente, decisioni prese, fatti, nomi, numeri, date, percorsi di file, cosa è stato fatto e cosa resta da fare. Scrivi solo il riassunto, a elenchi brevi, senza usare strumenti e senza commenti."))
    } else {
        query
    };
    // "Automatica" (the chat's switch): only with Modalità terminale, or for
    // the «Server» engine, whose modes act on the server (server_agent.rs).
    let auto = auto && (terminal.is_some() || engine == "server");
    if auto {
        log::line(format!("chat: turno in automatica ({engine})"));
    }
    // Measured (20 October 2026, "lentezza disumana"): when the first words
    // came and how long the whole turn took, in the log.
    let started = std::time::Instant::now();
    let first_text: std::sync::Mutex<Option<u128>> = std::sync::Mutex::new(None);
    // The history has the question at once, and the answer so far every few
    // seconds: nothing is lost if the turn never ends (chat_log::begin).
    let keep = channel != Channel::Helper && shared.settings.lock().unwrap().chat_history;
    let prefix = match channel { Channel::Telegram => "Telegram · ", Channel::Task => "Compito · ", _ => "" };
    let lines_before = chat_log::line_count(chat);
    if keep {
        chat_log::begin(chat, &engine, &asked, prefix);
        // The files attached to the question: its photos are seen again when it is reopened.
        let files: Vec<String> = match context.as_ref() {
            Some(ChatContext::Files { files }) => files.iter().map(|f| f.path.clone()).collect(),
            Some(ChatContext::File { path, .. }) => vec![path.clone()],
            _ => Vec::new(),
        };
        chat_log::set_files(chat, files);
    }
    // «⟲ File»: in Modalità terminale each turn is a checkpoint of the files it changes.
    if terminal.is_some() && matches!(channel, Channel::Island | Channel::Telegram) {
        let ptr = chat as *const Chat as usize;
        checkpoints::begin(ptr, &checkpoints::key(ptr, chat.log_id()), lines_before);
    }
    // «Libera»: only for the island's turns in Modalità terminale, with its folder.
    {
        let ptr = chat as *const Chat as usize;
        let free = auto && chat.free() && channel == Channel::Island && !read_only;
        libera::set(ptr, terminal.clone().filter(|_| free));
    }
    let shown = std::sync::Mutex::new((String::new(), std::time::Instant::now()));
    let timed = |text: &str| {
        first_text.lock().unwrap().get_or_insert_with(|| started.elapsed().as_millis());
        if keep {
            let mut s = shown.lock().unwrap();
            s.0 = text.to_string();
            if s.1.elapsed() >= PARTIAL_EVERY {
                s.1 = std::time::Instant::now();
                chat_log::partial(chat, text);
            }
        }
        on_text(text);
    };
    let on_text: &(dyn Fn(&str) + Sync) = &timed;
    let recipe_mark = recipes::begin();
    // For the turn log (router.rs): the model, Claude Code's measure, the other engines' tokens.
    let used_model = match engine.as_str() { "subscription" => cli_model.clone(), "api" => model.clone(), _ => other_model.clone() };
    chat.set_usage(None);
    let tokens_before = (engine_usage::TOTAL_IN.load(std::sync::atomic::Ordering::Relaxed), engine_usage::TOTAL_OUT.load(std::sync::atomic::Ordering::Relaxed));
    let work_turn = async { match (&terminal, engine.as_str()) {
        (Some(folder), "opencode") => {
            let o = opencode::Options { folder: Some(folder.clone()), auto, telegram, agent, work: work.clone(), reads, read_only, ..Default::default() };
            opencode::send(app, chat, &other_model, query, context, &o, on_text).await
        }
        // The model on this PC, OpenRouter, Ollama, LM Studio: EasyIsland's own terminal (local_agent.rs).
        (Some(folder), e) if local_agent::ENGINES.contains(&e) => local_agent::send(app, chat, e, url.as_deref(), &other_model, folder, query, context, auto, telegram, on_text).await,
        // "Modalità terminale" for an engine without tools: through opencode.
        (Some(folder), e) if e == "api" || openai::ENGINES.contains(&e) => {
            let api_model = if e == "api" { model.clone() } else { other_model.clone() };
            match opencode::via(e, &api_model, url.as_deref()) {
                Ok((m, mut o)) if opencode::find_exe().is_some() => {
                    o.folder = Some(folder.clone());
                    o.auto = auto;
                    o.telegram = telegram;
                    o.agent = agent;
                    o.work = work.clone();
                    o.reads = reads;
                    o.read_only = read_only;
                    opencode::send(app, chat, &m, query, context, &o, on_text).await
                }
                Ok(_) => Err(t("La modalità terminale con questo motore passa da opencode, che non è installato su questo PC (npm i -g @opencode/cli, oppure opencode.ai). Oppure spegnila in Impostazioni → Chat.").into()),
                Err(e) => Err(e),
            }
        }
        // Antigravity always works with its own tools: in the terminal mode's folder, else the work folder.
        (_, "antigravity") => {
            let dir = terminal.clone().or_else(|| work.clone());
            antigravity::send(chat, &other_model, query, context, dir.as_deref(), on_text, telegram, auto).await
        }
        // «Server»: the agent on the group's easymemory (server_agent.rs), with its own tools there.
        (_, "server") => server_agent::send(chat, query, context, auto, picked.as_deref(), on_text).await,
        (Some(folder), _) => claude_cli::send_kept(chat, &cli_model, &mcp, agent, query, context, Some(folder), auto, on_text, telegram, None).await,
        (None, "api") => {
            let tools = agent.then_some(claude::Tools { app, telegram });
            claude::send_with(chat, &model, query, context, tools).await
        }
        (None, "opencode") => {
            let o = opencode::Options { telegram, agent, work: work.clone(), reads, read_only, ..Default::default() };
            opencode::send(app, chat, &other_model, query, context, &o, on_text).await
        }
        (None, e) if openai::ENGINES.contains(&e) => openai::send(chat, &engine, &other_model, url.as_deref(), query, context, on_text).await,
        (None, _) => claude_cli::send_kept(chat, &cli_model, &mcp, agent, query, context, None, false, on_text, telegram, work.as_deref()).await,
    } };
    let reply = until_stopped_in(chat, channel, work_turn).await;
    let first = first_text.lock().unwrap().map_or_else(|| "-".to_string(), |ms| format!("{:.1} s", ms as f64 / 1000.0));
    log::line(format!(
        "chat: turno {engine}{} in {:.1} s (primo testo {first}){}{}",
        match channel { Channel::Telegram => " da Telegram", Channel::Task => " di un compito", Channel::Helper => " di un aiutante", Channel::Island => "" },
        started.elapsed().as_secs_f64(),
        if reply.is_err() { ", non riuscito" } else { "" },
        recipe_hint.as_ref().map_or("", |_| ", con ricetta"),
    ));
    let prepared_steps: &[String] = prepared.as_ref().map_or(&[], |(_, s)| s.as_slice());
    let tools = recipes::end(recipe_mark, &asked, learns && reply.is_ok(), prepared_steps);
    if learns {
        let usage = chat.peek_usage().unwrap_or_default();
        let read = engine_usage::TOTAL_IN.load(std::sync::atomic::Ordering::Relaxed).saturating_sub(tokens_before.0);
        let out = engine_usage::TOTAL_OUT.load(std::sync::atomic::Ordering::Relaxed).saturating_sub(tokens_before.1);
        router::record(router::Turn {
            question: asked.clone(),
            engine: engine.clone(),
            model: used_model,
            channel: channel_name(channel).into(),
            how: if reply.is_err() { "errore" } else if refused { "al motore" } else { "motore" }.into(),
            tools: if usage.tools.is_empty() { tools } else { usage.tools.iter().map(|(n, _)| n.clone()).collect() },
            prepared: prepared.map(|(_, steps)| steps.iter().map(|s| s.split(' ').next().unwrap_or_default().to_string()).collect()).unwrap_or_default(),
            ms: started.elapsed().as_millis() as u64,
            steps: usage.steps,
            read: if usage.read > 0 { usage.read } else { read },
            out: if usage.out > 0 { usage.out } else { out },
            ..Default::default()
        });
    }
    let reply = match reply {
        Ok(r) if compact && !own_compact => Ok(compacted(chat, &r.text)),
        other => other,
    };
    match &reply {
        Ok(r) if keep => {
            chat_log::record(chat, &engine, &asked, &r.text, prefix);
            if !compact {
                memory::diary(&engine, &asked, &r.text, telegram);
                if remember && memory_tools && learns {
                    memory_learn::after(app, &asked, &r.text);
                }
            }
        }
        Ok(_) => {}
        Err(e) => {
            if keep {
                let so_far = shown.lock().unwrap().0.clone();
                chat_log::failed(chat, &so_far, e);
            }
            if let Some(p) = preamble {
                chat.put_back_preamble(p);
            }
        }
    }
    reply
}

/// The channel as the turn log names it (router.rs).
fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Island => "isola",
        Channel::Telegram => "telegram",
        Channel::Task => "compito",
        Channel::Helper => "aiutante",
    }
}

/// «/compatta», or Claude Code's own «/compact», alone in the message.
fn is_compact(query: &str) -> bool {
    matches!(query.trim().to_lowercase().as_str(), "/compatta" | "/compact")
}

/// The engine wrote the summary: the conversation starts over from it, the
/// history on screen stays as it was (opencode's old conversation is deleted).
fn compacted(chat: &Chat, summary: &str) -> ChatReply {
    let before = chat.cli_session();
    let preamble = tf("Questa conversazione continua da un riassunto di quanto detto finora:\n\n{text}\n\n---\n\nNuova domanda: ", &[("text", &summary.trim())]);
    chat.restore(&chat.engine_key(), Vec::new(), chat.log_id(), Some(preamble));
    opencode::forget(before);
    log::line("chat: conversazione compattata con un riassunto");
    ChatReply { text: format!("📦 {}\n\n{}", t("Conversazione compattata: il motore continua da questo riassunto."), summary.trim()) }
}

/// Impostazioni → Integrazioni → Telegram: the bot, the linked chat, errors.
#[tauri::command]
fn telegram_info(app: AppHandle) -> telegram::Info {
    telegram::info(&app)
}

/// A code for `/start <code>` in the bot's chat (10 minutes).
#[tauri::command]
fn telegram_link_code() -> String {
    telegram::link_code()
}

#[tauri::command]
fn telegram_unlink(app: AppHandle) -> Result<(), String> {
    telegram::unlink(&app)
}

/// The token was saved: the polling starts over with it.
#[tauri::command]
fn telegram_restart() {
    telegram::restart();
}

/// Impostazioni → Condivisione: the link to easymemory (easymemory.rs).
#[tauri::command]
fn easymemory_info(app: AppHandle) -> easymemory::Info {
    easymemory::info(&app)
}

#[tauri::command]
async fn easymemory_create(app: AppHandle, url: String, code: String, group: String, person: String, pc: String) -> Result<(), String> {
    easymemory::create_group(&app, &url, &code, &group, &person, &pc).await
}

#[tauri::command]
async fn easymemory_join(app: AppHandle, url: String, code: String, name: String, pc: String) -> Result<(), String> {
    easymemory::join(&app, &url, &code, &name, &pc).await
}

#[tauri::command]
async fn easymemory_invite(app: AppHandle, kind: String, name: String) -> Result<serde_json::Value, String> {
    easymemory::invite(&app, &kind, &name).await
}

#[tauri::command]
async fn easymemory_invites(app: AppHandle) -> Result<serde_json::Value, String> {
    easymemory::invites(&app).await
}

#[tauri::command]
async fn easymemory_invite_cancel(app: AppHandle, id: String) -> Result<(), String> {
    easymemory::invite_cancel(&app, &id).await
}

/// An empty id = this PC.
#[tauri::command]
async fn easymemory_unlink(app: AppHandle, id: String) -> Result<(), String> {
    easymemory::unlink(&app, &id).await
}

#[tauri::command]
async fn easymemory_remove_person(app: AppHandle, id: String) -> Result<(), String> {
    easymemory::remove_person(&app, &id).await
}

#[tauri::command]
async fn easymemory_panel(app: AppHandle) -> Result<(), String> {
    easymemory::panel(&app).await
}

/// The panel of easymemory on a conversation of its Agente.
#[tauri::command]
async fn easymemory_panel_at(app: AppHandle, conv: String) -> Result<(), String> {
    easymemory::panel_at(&app, &conv).await
}

/// «Continua sul server» (server_agent.rs `import`): what the chat opens next.
#[derive(serde::Serialize)]
struct ToServer {
    /// The copy on the «Server» engine in the history.
    id: String,
    /// The conversation on easymemory.
    conv: String,
}

/// The chat's conversation goes on on the agent of easymemory.
#[tauri::command]
async fn chat_to_server(chats: State<'_, Chats>, sid: String) -> Result<ToServer, String> {
    let chat = chats.get(&sid)?;
    let id = chat.log_id().ok_or_else(|| t("La conversazione è ancora vuota.").to_string())?;
    let (id, conv) = server_agent::import(&id).await?;
    Ok(ToServer { id, conv })
}

/// The memory window's «Condividi»: what would go up (easymemory_condivisa.rs).
#[tauri::command]
fn easymemory_share_preview(kind: String, key: String) -> Result<easymemory_condivisa::Preview, String> {
    easymemory_condivisa::preview(&kind, &key)
}

#[tauri::command]
async fn easymemory_share(kind: String, key: String) -> Result<easymemory_condivisa::Preview, String> {
    easymemory_condivisa::share(&kind, &key).await
}

/// The share window (condivisione.html): the summary, the linked pages, the texts.
#[tauri::command]
fn easymemory_share_plan(kind: String, key: String) -> Result<easymemory_condivisa::Plan, String> {
    easymemory_condivisa::plan(&kind, &key)
}

#[tauri::command]
async fn easymemory_share_edited(kind: String, key: String, testo: Option<String>) -> Result<easymemory_condivisa::Preview, String> {
    easymemory_condivisa::share_edited(&kind, &key, testo).await
}

/// What the share window opens on: (kind, key) of each entry, set by
/// `open_share_window`, read by the page when it starts (the event may come
/// before it listens).
static SHARE_PENDING: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());
pub const SHARE_LABEL: &str = "condividi";

#[tauri::command]
fn share_window_pending() -> Vec<(String, String)> {
    SHARE_PENDING.lock().map(|p| p.clone()).unwrap_or_default()
}

/// The memory window's «Condivisione» view: every entry with its state and the
/// suggestions (files read off the main thread: a big memory takes a moment).
#[tauri::command]
async fn easymemory_share_overview() -> Result<easymemory_condivisa::Overview, String> {
    tauri::async_runtime::spawn_blocking(easymemory_condivisa::overview).await.map_err(|e| e.to_string())
}

/// The same page from more people (easymemory_condivisa::clashes).
#[tauri::command]
async fn easymemory_clashes() -> Result<Vec<easymemory_condivisa::Clash>, String> {
    tauri::async_runtime::spawn_blocking(easymemory_condivisa::clashes).await.map_err(|e| e.to_string())
}

/// «Invia ora» in the sharing view: the round of easymemory now, not in a minute.
/// The last sync round: (when it went well, error after it).
#[tauri::command]
fn easymemory_last_round() -> (String, String) {
    easymemory_personale::last_round()
}

#[tauri::command]
fn easymemory_sync_now() {
    easymemory_personale::nudge();
}

#[tauri::command]
fn easymemory_clash_save(chiave: String, testo: String) -> Result<(), String> {
    easymemory_condivisa::clash_save(&chiave, &testo)
}

#[tauri::command]
fn easymemory_clash_apart(impronta: String) -> Result<(), String> {
    easymemory_condivisa::clash_keep_apart(&impronta)
}

#[tauri::command]
fn easymemory_entry_text(id: String, tipo: String, chiave: String) -> Result<easymemory_condivisa::EntryText, String> {
    easymemory_condivisa::entry_text(&id, &tipo, &chiave)
}

#[tauri::command]
fn easymemory_entry_save(tipo: String, chiave: String, testo: String) -> Result<String, String> {
    easymemory_condivisa::entry_save(&tipo, &chiave, &testo)
}

/// «Condividi…» anywhere (memory window, chat): the share window, made the
/// first time (async, like the bar editor), on top of the one that asked.
#[tauri::command]
async fn open_share_window(app: AppHandle, items: Vec<(String, String)>) -> Result<(), String> {
    use tauri::Emitter;
    if items.is_empty() {
        return Ok(());
    }
    if let Ok(mut p) = SHARE_PENDING.lock() {
        *p = items.clone();
    }
    if let Some(win) = app.get_webview_window(SHARE_LABEL) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("share-open", serde_json::json!({ "items": items }));
        return Ok(());
    }
    let mut builder = WebviewWindowBuilder::new(&app, SHARE_LABEL, page_url(&app, "condivisione.html"));
    if let Some(Some(dir)) = WEBVIEW_DIR.get() {
        builder = builder.data_directory(dir.clone());
    }
    let win = builder
        .additional_browser_args(BROWSER_ARGS)
        .title(i18n::t("Condividi con il gruppo — EasyIsland"))
        .theme(Some(tauri::Theme::Dark))
        .inner_size(760.0, 720.0)
        .min_inner_size(520.0, 460.0)
        .resizable(true)
        .always_on_top(true)
        .visible(false)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    taskwin::own_window(&win);
    let hidden = win.clone();
    win.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hidden.hide();
        }
    });
    let _ = win.show();
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
fn close_share_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window(SHARE_LABEL) {
        let _ = win.hide();
    }
}

#[tauri::command]
async fn easymemory_unshare(id: String, force: bool) -> Result<(), String> {
    easymemory_condivisa::unshare(&id, force).await
}

#[tauri::command]
fn easymemory_shared() -> easymemory_condivisa::Listing {
    easymemory_condivisa::listing()
}

#[tauri::command]
async fn easymemory_notes() -> Result<serde_json::Value, String> {
    easymemory_condivisa::notes().await
}

#[tauri::command]
async fn easymemory_note_send(id: String, text: String) -> Result<(), String> {
    easymemory_condivisa::note_send(&id, &text).await
}

#[tauri::command]
async fn easymemory_note_done(note_id: String, entry: String, text: String, merge: bool) -> Result<(), String> {
    easymemory_condivisa::note_done(&note_id, &entry, &text, merge).await
}

/// Impostazioni → Condivisione → Catalogo (easymemory_catalogo.rs).
#[tauri::command]
fn easymemory_catalog_own() -> Vec<easymemory_catalogo::Own> {
    easymemory_catalogo::own()
}

#[tauri::command]
fn easymemory_catalog_publish_preview(kind: String, key: String, mcp: Option<easymemory_catalogo::McpDesc>) -> Result<easymemory_catalogo::PublishPreview, String> {
    easymemory_catalogo::publish_preview(&kind, &key, mcp)
}

#[tauri::command]
async fn easymemory_catalog_publish(kind: String, key: String, mcp: Option<easymemory_catalogo::McpDesc>, note: String) -> Result<easymemory_catalogo::Local, String> {
    easymemory_catalogo::publish(&kind, &key, mcp, &note).await
}

#[tauri::command]
async fn easymemory_catalog_withdraw(id: String, force: bool) -> Result<(), String> {
    easymemory_catalogo::withdraw(&id, force).await
}

#[tauri::command]
async fn easymemory_catalog_list() -> Result<Vec<easymemory_catalogo::Item>, String> {
    easymemory_catalogo::list().await
}

#[tauri::command]
async fn easymemory_catalog_preview(id: String) -> Result<easymemory_catalogo::InstallPreview, String> {
    easymemory_catalogo::install_preview(&id).await
}

#[tauri::command]
async fn easymemory_catalog_install(app: AppHandle, id: String, version: i64, keys: serde_json::Map<String, serde_json::Value>) -> Result<String, String> {
    easymemory_catalogo::install(&app, &id, version, keys).await
}

#[tauri::command]
async fn easymemory_catalog_uninstall(app: AppHandle, id: String) -> Result<(), String> {
    easymemory_catalogo::uninstall(&app, &id).await
}

#[tauri::command]
fn easymemory_restart() {
    easymemory::restart();
}

/// "Sostituisci": the text selected in an app, rewritten as `prompt` asks, in
/// one answer of its own. It goes through the chat's engine but never into the
/// chat: a conversation of its own, no connectors, nothing in the history.
#[tauri::command]
async fn rewrite_text(app: AppHandle, shared: State<'_, Shared>, prompt: String, text: String) -> Result<Rewritten, String> {
    let (engine, model, cli_model, other_model, url) = {
        let s = shared.settings.lock().unwrap();
        let other = s.engine_models.get(&s.chat_engine).cloned().unwrap_or_default();
        let url = s.engine_urls.get(&s.chat_engine).cloned();
        (s.chat_engine.clone(), s.model.clone(), s.cli_model.clone(), other, url)
    };
    let chat = Chat::default();
    // With the app's HTML, the model gets the text with marks where the
    // formatting is, and the reply is put back together with it (richtext.rs).
    let html = context::captured_html(&text);
    let marked = html.as_ref().and_then(|c| richtext::mark(&c.fragment));
    let marks_note = match &marked {
        Some(_) => format!("\n\n{}", t("Nel testo ci sono segni come ⟦1⟧ al posto della formattazione (grassetto, link, paragrafi): lasciali tutti, ognuno una volta sola e nello stesso ordine, accanto alle parole a cui si riferiscono.")),
        None => String::new(),
    };
    let query = format!(
        "{}\n\n{}{}",
        prompt.trim(),
        t("Rispondi solo con il testo nuovo che prenderà il posto di quello selezionato: niente introduzioni, commenti, virgolette o markdown. Mantieni la lingua del testo, salvo che ti sia chiesto di tradurlo."),
        marks_note,
    );
    let sent = marked.as_ref().map_or(text, |m| m.text.clone());
    let context = Some(ChatContext::Text { label: t("Testo selezionato").into(), text: sent });
    let reply = if engine == "api" {
        claude::send(&chat, &model, query, context).await
    } else if engine == "antigravity" {
        antigravity::send(&chat, &other_model, query, context, None, &|_| {}, false, false).await
    } else if engine == "opencode" {
        let r = opencode::send(&app, &chat, &other_model, query, context, &opencode::Options::default(), &|_| {}).await;
        opencode::forget(chat.cli_session());
        r
    } else if openai::ENGINES.contains(&engine.as_str()) {
        openai::send(&chat, &engine, &other_model, url.as_deref(), query, context, &|_| {}).await
    } else {
        claude_cli::send(&chat, &cli_model, &[], false, query, context, None, false, &|_| {}, false, None).await
    };
    let reply = context::clean_reply(&reply?.text);
    let (Some(clip), Some(marked)) = (html, marked) else {
        context::keep_rewrite(&reply, None);
        return Ok(Rewritten { text: reply, formatted: false, lost: false });
    };
    let plain = marked.plain(&reply);
    match marked.rebuild(&reply) {
        Some(fragment) => {
            context::keep_rewrite(&plain, Some(clip.with_fragment(&fragment)));
            Ok(Rewritten { text: plain, formatted: true, lost: false })
        }
        None => {
            log::line(format!("sostituisci: formattazione persa ({} segni attesi)", marked.marks()));
            context::keep_rewrite(&plain, None);
            Ok(Rewritten { text: plain, formatted: false, lost: true })
        }
    }
}

/// A rewrite for the card: `formatted` when "Sostituisci" can paste it with the
/// selection's formatting, `lost` when the selection had some and it could not be kept.
#[derive(serde::Serialize)]
struct Rewritten {
    text: String,
    formatted: bool,
    lost: bool,
}

/// "Copia" in the rewrite card: with the formatting, or as plain text.
#[tauri::command]
fn copy_rewrite(text: String, formatted: bool) -> Result<(), String> {
    context::copy_rewrite(&text, formatted)
}

/// "Sostituisci" in the card: `text` in place of the selection, if it is still
/// `original`. The error is a reason code (see `context::replace`).
#[tauri::command]
async fn replace_selection(original: String, text: String, formatted: bool) -> Result<(), String> {
    match tauri::async_runtime::spawn_blocking(move || context::replace(&original, &text, formatted)).await {
        Ok(r) => r.map_err(String::from),
        Err(_) => Err("no-window".into()),
    }
}

/// The menu by the mouse on the selected text (the island builds the entries).
#[tauri::command]
fn selection_menu(app: AppHandle, entries: Vec<tray::MenuEntry>) {
    tray::popup_entries(&app, &entries);
}

#[tauri::command]
fn chat_reset(chats: State<'_, Chats>, sid: String) {
    let Ok(chat) = chats.get(&sid) else { return };
    let before = chat.cli_session();
    local_agent::forget(std::sync::Arc::as_ptr(&chat) as usize);
    chat.reset();
    chat.set_persona(None);
    opencode::forget(before);
}

/// The answers cut when EasyIsland stopped, for «Riprendi»: given once.
#[tauri::command]
fn chat_interrupted() -> Vec<chat_log::Interrupted> {
    chat_log::take_interrupted()
}

/// The chat's history list, most recent first.
#[tauri::command]
fn chat_history_list() -> Vec<chat_log::Summary> {
    chat_log::list()
}

/// Reopens a conversation from the history in place of the current one.
#[tauri::command]
fn chat_history_open(shared: State<'_, Shared>, chats: State<'_, Chats>, sid: String, id: String) -> Result<chat_log::Opened, String> {
    let chat = chats.get(&sid)?;
    let before = chat.cli_session();
    let engine = chat_log::engine_of(&id).ok_or_else(|| t("Questa conversazione non c'è più.").to_string())?;
    // The key chat_send will compute for this engine, so it does not start over.
    let (model, terminal) = {
        let s = shared.settings.lock().unwrap();
        (s.engine_models.get(&engine).cloned().unwrap_or_default(), s.chat_terminal)
    };
    chat.set_folder(chat_log::folder_of(&id));
    let own = own_folder(&chat);
    let opened = chat_log::open(&chat, &id, &in_folder(chat_key(&engine, &model, terminal), own.as_deref().filter(|_| terminal)))?;
    local_agent::forget(std::sync::Arc::as_ptr(&chat) as usize);
    opencode::forget(before);
    Ok(opened)
}

/// Impostazioni → Chat → Memoria: how many notes and days.
#[tauri::command]
fn memory_info() -> memory::Info {
    memory::info()
}

/// «/ricorda …» in the chat: a note for MEMORIA.md, without asking a model.
#[tauri::command]
fn memory_note(text: String) -> Result<String, String> {
    memory::note(&text)
}

/// «/memoria», Impostazioni → «Apri»: MEMORIA.md in its editor (or the folder).
#[tauri::command]
fn memory_open(folder: bool) -> Result<(), String> {
    let path = if folder { std::fs::create_dir_all(memory::dir()).map(|()| memory::dir()).map_err(|e| e.to_string())? } else { memory::ensure_main()? };
    Command::new("explorer").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// A window the island opens with `window.open("", …)` for a view it pops out
/// (popout.ts): blank, a normal window of its own, drawn and driven by the
/// island's page. Anything else (a link with target=_blank) is refused, as
/// before there was a handler.
fn popout_window(app: &AppHandle, url: &str, features: tauri::webview::NewWindowFeatures) -> tauri::webview::NewWindowResponse<tauri::Wry> {
    use std::sync::atomic::AtomicU32;
    static NEXT: AtomicU32 = AtomicU32::new(1);
    if url != "about:blank" {
        return tauri::webview::NewWindowResponse::Deny;
    }
    // A window of its own kind (popout_kind just before window.open): the
    // search's (search_window.rs) or the notices' (notices_window.rs).
    let kind = NEXT_KIND.lock().unwrap_or_else(|e| e.into_inner()).take();
    if kind.as_deref() == Some("ricerca") {
        return own_window(search_window::build(app, features));
    }
    if kind.as_deref() == Some("avvisi") {
        return own_window(notices_window::build(app, features));
    }
    let label = format!("staccata-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::External("about:blank".parse().expect("about:blank")))
        .window_features(features)
        .title("EasyIsland")
        .decorations(true)
        .resizable(true)
        .skip_taskbar(false)
        .always_on_top(false)
        .min_inner_size(360.0, 300.0)
        // Shown by popout_place once it is where it was last time (popplace.rs),
        // not first where window.open put it; shown anyway if that never comes.
        .visible(false)
        // A page loaded (WebView2 may swap the blank one): the island lays the view in it now (popout.ts).
        .on_page_load({
            let app = app.clone();
            let label = label.clone();
            move |_, payload| {
                if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                    let _ = app.emit_to(island::WINDOW_LABEL, "popout-page", label.clone());
                }
            }
        })
        // The blank page's own title ("about:blank") never shows: the island sets the real one.
        .on_document_title_changed(|w, title| {
            let title = title.trim();
            if !title.is_empty() && title != "about:blank" {
                let _ = w.set_title(title);
            }
        })
        .build();
    match built {
        Ok(window) => {
            // On the bar's «App», under EasyIsland's icon.
            taskwin::own_window(&window);
            *LAST_POPOUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(label.clone());
            let shown = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                if !shown.is_visible().unwrap_or(true) {
                    let _ = shown.show();
                }
            });
            // Closed with its ✕ while the Anteprima is docked in it: the preview goes back to the island first.
            // Gone: the island is told (popout-closed, with the window's name), so its
            // view comes home even when the page cannot see that its window closed.
            let closing = app.clone();
            let name = label.clone();
            let seen = window.clone();
            let title = Arc::new(Mutex::new(String::new()));
            window.on_window_event(move |event| match event {
                // Its ✕: not closed here. The island takes its view home first
                // (popout-closing), while the page is still there, and asks to
                // close it (popout_close); a page that goes takes the click
                // handlers of what is in it. Closed anyway 2 s later.
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    popplace::remember(&closing, &name);
                    *title.lock().unwrap_or_else(|e| e.into_inner()) = seen.title().unwrap_or_default();
                    preview::window_closing(&closing, &name);
                    let _ = closing.emit_to(island::WINDOW_LABEL, "popout-closing", name.clone());
                    let late = seen.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(2));
                        let _ = late.destroy();
                    });
                }
                tauri::WindowEvent::Destroyed => {
                    preview::window_closing(&closing, &name);
                    let mut t = title.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    if t.is_empty() {
                        t = seen.title().unwrap_or_default();
                    }
                    log::line(format!("finestra staccata chiusa: {name} ({t})"));
                    let _ = closing.emit_to(island::WINDOW_LABEL, "popout-closed", name.clone());
                }
                _ => {}
            });
            tauri::webview::NewWindowResponse::Create { window }
        }
        Err(e) => {
            log::line(format!("finestra staccata: {e}"));
            tauri::webview::NewWindowResponse::Deny
        }
    }
}

/// A window of its own kind made (or not) for window.open: its name for popout_take.
fn own_window(made: tauri::Result<tauri::WebviewWindow>) -> tauri::webview::NewWindowResponse<tauri::Wry> {
    match made {
        Ok(window) => {
            *LAST_POPOUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(window.label().to_string());
            tauri::webview::NewWindowResponse::Create { window }
        }
        Err(e) => {
            log::line(format!("finestra: {e}"));
            tauri::webview::NewWindowResponse::Deny
        }
    }
}

/// The last window popout_window made: the island asks for its name right
/// after window.open (popout_take) and uses that name from then on.
static LAST_POPOUT: Mutex<Option<String>> = Mutex::new(None);

/// A popped-out window by its name (`staccata-N`). As a plain window: with
/// the Anteprima docked in it, it holds two webviews and is no "webview
/// window" any more (get_webview_window / webview_windows leave it out: the
/// chat seemed gone and the Anteprima went back and forth every second).
fn popout_find(app: &AppHandle, name: &str) -> Option<tauri::Window> {
    if !name.starts_with("staccata-") {
        return None;
    }
    app.get_window(name)
}

/// What the next `window.open("", …)` of the island is for: "ricerca" (the
/// search on its own, search_window.rs), "avvisi" (notices_window.rs); none =
/// a view popped out (popout_window). Taken by the next window made.
static NEXT_KIND: Mutex<Option<String>> = Mutex::new(None);

#[tauri::command]
fn popout_kind(kind: String) {
    *NEXT_KIND.lock().unwrap_or_else(|e| e.into_inner()) = Some(kind);
}

/// The name of the window window.open has just made (popout.ts).
#[tauri::command]
fn popout_take() -> Option<String> {
    LAST_POPOUT.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// The title the island gives a popped-out window.
#[tauri::command]
fn popout_title(app: AppHandle, window: String, title: String) {
    if let Some(w) = popout_find(&app, &window) {
        if !w.title().is_ok_and(|t| t == title) {
            let _ = w.set_title(&title);
        }
    }
}

/// The chat went into the window `window` (popout.ts) or came back to the
/// island (None): the docked Anteprima follows it. A window not found changes
/// nothing (only None brings the Anteprima back).
#[tauri::command]
fn popout_chat(app: AppHandle, window: Option<String>) {
    match window {
        None => preview::chat_dock(&app, None),
        Some(name) => {
            if popout_find(&app, &name).is_some() {
                preview::chat_dock(&app, Some(name));
            }
        }
    }
}

/// The chat's window grows to `width` (logical px) for the Anteprima beside
/// it, as the island does; never past the screen it is on.
#[tauri::command]
fn popout_widen(app: AppHandle, window: String, width: f64) {
    let Some(w) = popout_find(&app, &window) else { return };
    let scale = w.scale_factor().unwrap_or(1.0);
    let Ok(size) = w.inner_size() else { return };
    let size = size.to_logical::<f64>(scale);
    let room = w
        .current_monitor()
        .ok()
        .flatten()
        .zip(w.outer_position().ok())
        .map(|(m, pos)| (m.position().x as f64 + m.size().width as f64 - pos.x as f64) / scale - 16.0)
        .unwrap_or(width);
    let wide = width.min(room).max(size.width);
    if wide > size.width + 1.0 {
        let _ = w.set_size(tauri::LogicalSize::new(wide, size.height));
    }
}

/// The chat's window opens maximized (asked by Edoardo on 9 Nov 2026); the
/// window keeps its usual size for when it is restored.
#[tauri::command]
fn popout_maximize(app: AppHandle, window: String) {
    if let Some(w) = popout_find(&app, &window) {
        let _ = w.maximize();
    }
}

/// A popped-out window closed by EasyIsland («Rimetti nell'isola», or its ✕
/// once its view is home): a page cannot close a window it did not open.
#[tauri::command]
fn popout_close(app: AppHandle, window: String) {
    let Some(w) = popout_find(&app, &window) else { return };
    popplace::remember(&app, &window);
    preview::window_closing(&app, &window);
    if let Err(e) = w.destroy() {
        log::line(format!("finestra staccata non chiusa: {e}"));
    }
}

/// A popped-out window to the front.
#[tauri::command]
fn popout_focus(app: AppHandle, window: String) {
    if let Some(w) = popout_find(&app, &window) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        // Asked from the Start menu or the tray, another app has the keyboard:
        // Windows lets the window only blink in the bar without this.
        if let Ok(h) = w.hwnd() {
            search_window::bring_hwnd_forward(h.0);
        }
    }
}

/// The window `window` just made for `key` (popout.ts): where it was last
/// time, or at `at` (logical screen px), then shown in front (popplace.rs);
/// true when it went back where it was.
#[tauri::command]
fn popout_place(app: AppHandle, window: String, key: String, at: Option<(f64, f64)>, activate: Option<bool>) -> bool {
    popout_find(&app, &window).is_some() && popplace::place(&app, &window, &key, at, activate.unwrap_or(true))
}

/// The memory window (brain.rs): pages, notes, sources, days and their links, the timeline.
#[tauri::command]
async fn memory_graph(source: Option<String>) -> Result<brain::Graph, String> {
    let source = source.unwrap_or_default();
    // A failure says so: the window must not show "la memoria è vuota" instead.
    tauri::async_runtime::spawn_blocking(move || brain::graph_of(&source)).await.map_err(|e| tf("Errore nel leggere la memoria: {e}", &[("e", &e)]))
}

/// The memory window: which version of a file to keep after a sync that
/// could not merge (easymemory_personale::resolve).
#[tauri::command]
fn memory_conflict_resolve(app: AppHandle, file: String, keep: String) -> Result<(), String> {
    easymemory_personale::resolve(&file, &keep)?;
    let _ = app.emit_to(MEMORY_LABEL, "memory-refresh", ());
    Ok(())
}

/// The memory window: the group's entry behind a node (for «Lascia una nota»).
#[tauri::command]
fn memory_group_entry(id: String) -> Option<(String, bool)> {
    brain::group_entry(&id)
}

/// «Collega con l'IA»: on this PC the engine ties the memory together
/// (memory_ai.rs), then judges the map's links (memory_links.rs); on the copy
/// of another PC's memory only the links. What was done.
#[tauri::command]
async fn memory_link(app: AppHandle, source: Option<String>) -> Result<String, String> {
    let source = source.unwrap_or_default();
    if !source.is_empty() {
        return memory_links::judge(&app, &source).await;
    }
    let first = memory_ai::run(&app).await;
    let links = memory_links::judge(&app, "").await;
    match (first, links) {
        (Ok(a), Ok(b)) => Ok(format!("{a} {b}")),
        (Ok(a), Err(e)) => Ok(format!("{a} {e}")),
        (Err(e), Ok(b)) => Ok(format!("{e} {b}")),
        (Err(e), Err(_)) => Err(e),
    }
}

/// The memory window's «Leggi adesso» and «Controlla»: a task (tasks.rs).
#[tauri::command]
fn memory_job(app: AppHandle, kind: String) -> Result<(), String> {
    tasks::memory_job(&app, &kind)
}

/// The memory window's «Va bene così» on a finding of the check; none: all back.
#[tauri::command]
fn memory_check_fine(app: AppHandle, lines: Vec<String>) -> Result<String, String> {
    brain::changed(&app, brain::check_set_fine(&lines))
}

/// The file behind a node of the memory window, in its editor; "inbox": the da-leggere folder.
#[tauri::command]
fn memory_node_open(id: String) -> Result<(), String> {
    let path = if id == "inbox" {
        brain::ensure_inbox()?
    } else {
        brain::node_file(&id).ok_or(i18n::t("Questo elemento non ha un file."))?
    };
    Command::new("explorer").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// What «Ricorda questo» did: the source's name and whether a task learns it now.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Remembered {
    file: String,
    learning: bool,
}

/// «Ricorda questo»: the capture into da-leggere, learnt at once by a task
/// (a reading already running takes it at its next turn) or in the evening.
pub(crate) fn remember(app: &AppHandle, r: &brain::Remember) -> Result<(String, bool), String> {
    let file = brain::remember(r)?;
    let now = app.try_state::<Shared>().is_some_and(|s| s.settings.lock().unwrap().remember_now);
    let learning = now && match tasks::memory_job(app, "inbox") {
        Ok(()) => true,
        Err(_) => tasks::memory_job_running(),
    };
    let _ = app.emit_to(MEMORY_LABEL, "memory-refresh", ());
    Ok((file, learning))
}

#[tauri::command]
fn memory_remember(app: AppHandle, capture: brain::Remember) -> Result<Remembered, String> {
    let (file, learning) = remember(&app, &capture)?;
    Ok(Remembered { file, learning })
}

/// Files dropped on the memory window: into da-leggere.
#[tauri::command]
fn memory_inbox_add(name: String, data: Vec<u8>) -> Result<String, String> {
    brain::inbox_add(&name, &data)
}

/// «Ricorda…» in the memory window: a note, like «/ricorda».
#[tauri::command]
fn memory_note_add(app: AppHandle, text: String) -> Result<String, String> {
    brain::changed(&app, memory::note(&text))
}

/// Impostazioni → Chat → Memoria → «Mappa»: the memory window.
#[tauri::command]
fn memory_window_open(app: AppHandle) {
    show_memory_window(&app);
}

/// The search of the island: the answer from the memory to a question, if
/// it has a sure one (quick_answer.rs; Impostazioni → Chat).
#[tauri::command]
async fn quick_answer(app: AppHandle, question: String) -> Option<quick_answer::QuickAnswer> {
    quick_answer::answer(&app, &question).await
}

/// «Chiedi alla memoria» in the Panoramica: an answer only from the memory (memory_chat.rs).
#[tauri::command]
async fn memory_chat(app: AppHandle, question: String, history: Vec<memory_chat::Turn>, facts: Option<String>) -> memory_chat::Reply {
    memory_chat::ask(&app, &question, &history, facts.as_deref().unwrap_or_default()).await
}

/// «Apri in chat» under an answer of «Chiedi alla memoria».
#[tauri::command]
fn memory_chat_open(app: AppHandle, question: String, answer: String) {
    memory_chat::open_in_chat(&app, &question, &answer);
}

/// The field at the top of the island: memory pages with these words.
#[tauri::command]
async fn memory_find(query: String) -> Vec<brain::PageHit> {
    tauri::async_runtime::spawn_blocking(move || brain::find_nodes(&query, 8)).await.unwrap_or_default()
}

/// A new chat from a node of the memory: its name and card.
#[tauri::command]
async fn memory_node_brief(id: String) -> Option<(String, String)> {
    tauri::async_runtime::spawn_blocking(move || brain::node_brief(&id)).await.ok().flatten()
}

/// A page found from the field at the top: the memory window, with it selected.
#[tauri::command]
fn memory_window_select(app: AppHandle, id: String) {
    if let Some(win) = app.get_webview_window(MEMORY_LABEL) {
        let _ = win.emit("memory-select", id);
    }
    show_memory_window(&app);
}

/// The field at the top of the island: Zammad's tickets with these words.
#[tauri::command]
async fn zammad_search(query: String) -> Result<Vec<zammad::TicketHit>, String> {
    zammad::search(&query, 5).await
}

/// «Prepara» on a ticket of mine: the context and the question for the chat.
#[tauri::command]
async fn zammad_prepare(id: i64) -> Result<zammad::TicketPrep, String> {
    zammad::prepare(id).await
}

/// «Consiglio IA»: the ticket's advice (checked for news, rewritten in the background if any).
#[tauri::command]
async fn ticket_advice_get(app: AppHandle, id: i64) -> Option<ticket_advice::Entry> {
    ticket_advice::check(&app, id).await
}

/// «Consiglio IA» in the chat: the question for it, then its first reply kept.
#[tauri::command]
fn ticket_advice_question() -> String {
    ticket_advice::question()
}

#[tauri::command]
async fn ticket_advice_save(app: AppHandle, id: i64, text: String) -> Result<ticket_advice::Entry, String> {
    ticket_advice::save_from_chat(&app, id, &text).await
}

/// «Aggiorna» on the advice: rewritten now, in the background.
#[tauri::command]
fn ticket_advice_refresh(app: AppHandle, id: i64) -> bool {
    ticket_advice::start(&app, id, "manual")
}

/// The Zammad card: the overviews and the tickets of one.
#[tauri::command]
async fn zammad_tickets(view: Option<String>) -> Result<zammad::TicketList, String> {
    zammad::tickets(view).await
}

/// The Zammad card: a ticket with its messages and the choices of its selects.
#[tauri::command]
async fn zammad_ticket(id: i64) -> Result<zammad::TicketDetail, String> {
    zammad::ticket(id).await
}

/// The Zammad card: the search (number, title, customer).
#[tauri::command]
async fn zammad_find(query: String) -> Result<Vec<zammad::TicketRow>, String> {
    zammad::find(&query).await
}

/// The Zammad card: a tag added or removed; the tags after.
#[tauri::command]
async fn zammad_tag(id: i64, tag: String, remove: bool) -> Result<Vec<String>, String> {
    zammad::tag(id, &tag, remove).await
}

/// The Zammad card: «Unisci…» after the confirmation in the card.
#[tauri::command]
async fn zammad_merge(id: i64, into: String) -> Result<Option<i64>, String> {
    zammad::merge(id, &into).await
}

/// The Zammad card: «Cronologia».
#[tauri::command]
async fn zammad_history(id: i64) -> Result<Vec<zammad::HistoryLine>, String> {
    zammad::history(id).await
}

/// The Zammad card: «Risposte pronte».
#[tauri::command]
async fn zammad_text_modules() -> Result<Vec<zammad::TextModule>, String> {
    zammad::text_modules().await
}

/// The Zammad card: groups and priorities for «Nuovo ticket».
#[tauri::command]
async fn zammad_form() -> Result<zammad::NewTicketForm, String> {
    zammad::form().await
}

/// The Zammad card: «Crea il ticket».
#[tauri::command]
async fn zammad_create(ticket: zammad::NewTicket) -> Result<zammad::Created, String> {
    zammad::create(ticket).await
}

/// The Zammad card: customers to open a ticket for.
#[tauri::command]
async fn zammad_contacts(query: String) -> Result<Vec<zammad::Contact>, String> {
    zammad::contacts(&query).await
}

/// The Zammad card: «+ nuovo cliente».
#[tauri::command]
async fn zammad_customer_create(customer: zammad::NewCustomer) -> Result<zammad::Contact, String> {
    zammad::create_customer(customer).await
}

/// The customer's page of the memory as a card (clients.rs), by a name from
/// Zammad, 3CX or the search; None when the memory has no page for it.
#[tauri::command]
fn client_card(name: String) -> Option<clients::ClientCard> {
    clients::card(&name)
}

/// «Crea la pagina cliente» / «Rendila pagina cliente»: the sections added, nothing removed.
#[tauri::command]
fn client_page_make(app: AppHandle, name: String, aliases: Vec<String>, contacts: Vec<String>, access: Vec<String>) -> Result<clients::ClientCard, String> {
    let title = brain::changed(&app, clients::make(&name, &aliases, &contacts, &access))?;
    clients::card(&title).ok_or_else(|| t("Pagina non trovata").to_string())
}

/// The customers' pages, by title.
#[tauri::command]
fn client_list() -> Vec<String> {
    clients::list()
}

/// The Zammad card: «Salva» (title, state with its date, priority, group, owner) in one go.
#[tauri::command]
async fn zammad_save(id: i64, patch: zammad::TicketPatch) -> Result<zammad::TicketDetail, String> {
    zammad::save(id, patch).await
}

/// The Zammad card: an image inside a message (a data: address, raster images only).
#[tauri::command]
async fn zammad_image(ticket: i64, article: i64, id: i64) -> Result<String, String> {
    zammad::image(ticket, article, id).await
}

/// The Zammad card: «Scarica» on a file of a message (Downloads, shown in Explorer).
#[tauri::command]
async fn zammad_attachment_save(ticket: i64, article: i64, id: i64, name: String) -> Result<String, String> {
    zammad::save_attachment(ticket, article, id, &name).await
}

/// The Zammad card: the signatures an email can end with.
#[tauri::command]
async fn zammad_signatures(ticket: i64, group: i64) -> Result<zammad::Signatures, String> {
    zammad::signatures(ticket, group).await
}

/// The settings: the user's own email signature, as written (fields not filled in).
#[tauri::command]
fn zammad_own_signature() -> String {
    zammad::own_signature()
}

#[tauri::command]
fn zammad_own_signature_save(app: AppHandle, html: String) -> Result<(), String> {
    zammad::save_own_signature(&html)?;
    let _ = app.emit("zammad-signature", ());
    Ok(())
}

/// The Zammad card: an internal note, a phone call, or an email after the confirmation.
#[tauri::command]
async fn zammad_article(id: i64, article: zammad::NewArticle) -> Result<zammad::TicketDetail, String> {
    zammad::article(id, article).await
}

/// «Parla»: starts listening, or ends the question (talk.rs). Ok(true) = listening.
#[tauri::command]
fn talk_toggle(app: AppHandle) -> Result<bool, String> {
    talk::toggle(app)
}

/// «Annulla» while listening: the sound is thrown away.
#[tauri::command]
fn talk_cancel() {
    talk::cancel();
}

/// A chat reply read aloud, for the island to play (talk.rs `speak`).
#[tauri::command]
async fn talk_speak(app: AppHandle, text: String) -> Result<talk::Spoken, String> {
    talk::speak(&app, &text).await
}

/// The history list filtered by words (title and text).
#[tauri::command]
fn chat_history_search(query: String) -> Vec<chat_log::Summary> {
    chat_log::search(&query)
}

#[tauri::command]
fn chat_history_pin(id: String, pinned: bool) {
    chat_log::set_pinned(&id, pinned);
}

/// ✎ in the history list: the conversation's title.
#[tauri::command]
fn chat_history_rename(id: String, title: String) {
    chat_log::rename(&id, &title);
}

/// «Modifica» / «Rigenera»: the conversation goes back to its first lines.
#[tauri::command]
fn chat_rewind(chats: State<'_, Chats>, sid: String, keep: Vec<chat_log::Line>) {
    let Ok(chat) = chats.get(&sid) else { return };
    let before = chat.cli_session();
    // «Chiedi al motore» under a command offered: the same question then goes to the engine.
    router::rewound(&chat);
    chat_log::rewind(&chat, keep);
    opencode::forget(before);
}

/// «Continua in Claude Desktop»: the chat's Claude Code session opens in the desktop app (desktop.rs).
#[tauri::command]
async fn chat_to_desktop(chats: State<'_, Chats>, sid: String) -> Result<(), String> {
    let chat = chats.get(&sid)?;
    desktop::hand_off(&chat).await
}

/// What was said in Claude Desktop since then; `done` when the island goes on with the session.
#[tauri::command]
fn chat_desktop_pull(chats: State<'_, Chats>, sid: String, done: bool) -> Vec<chat_log::Line> {
    chats.find(&sid).map(|c| desktop::pull(&c, "subscription", done)).unwrap_or_default()
}

/// The versions of the questions changed with «Modifica» (chat_log::Alt), saved with the conversation.
#[tauri::command]
fn chat_alts(chats: State<'_, Chats>, sid: String, alts: Vec<chat_log::Alt>) {
    let Ok(chat) = chats.get(&sid) else { return };
    chat_log::set_alts(&chat, alts);
}

/// ‹ › on a question changed with «Modifica»: the conversation becomes that version.
#[tauri::command]
fn chat_switch(chats: State<'_, Chats>, sid: String, lines: Vec<chat_log::Line>, alts: Vec<chat_log::Alt>) {
    let Ok(chat) = chats.get(&sid) else { return };
    let before = chat.cli_session();
    chat_log::switch(&chat, lines, alts);
    opencode::forget(before);
}

/// «⑂ Dirama da qui»: a new conversation from the first lines of this one.
#[tauri::command]
fn chat_fork(chats: State<'_, Chats>, sid: String, keep: Vec<chat_log::Line>) {
    let Ok(chat) = chats.get(&sid) else { return };
    let before = chat.cli_session();
    chat_log::fork(&chat, keep);
    opencode::forget(before);
}

/// An assistant (Impostazioni → Chat → Assistenti) for the conversation that
/// starts: its instructions go in front of the first question. None = none.
#[tauri::command]
fn chat_persona(chats: State<'_, Chats>, sid: String, instructions: Option<String>) {
    if let Ok(chat) = chats.get(&sid) {
        chat.set_persona(instructions);
    }
}

/// 🎤 in the chat: what was said, through the service of Telegram's «Vocali»
/// (transcribe.rs). The audio is not kept.
#[tauri::command]
async fn chat_transcribe(shared: State<'_, Shared>, audio: Vec<u8>, mime: String) -> Result<String, String> {
    let (service, model) = {
        let s = shared.settings.lock().unwrap();
        (s.integration_config.telegram_voice.clone(), s.integration_config.telegram_voice_model.clone())
    };
    if service.is_empty() {
        return Err(t("Scegli chi trascrive in Impostazioni → Telegram → Vocali, oppure usa la dettatura di Windows.").into());
    }
    transcribe::transcribe(&service, &model, &audio, &mime).await
}

/// 🎤 records (true) or stopped: the microphone in use is ours, not a meeting (presence.rs).
#[tauri::command]
fn chat_dictation(on: bool) {
    presence::set_dictation(on);
}

/// 🎤 without a transcription service: Windows' own dictation (Win+H) in the
/// chat's field, which has the keyboard focus.
#[tauri::command]
async fn chat_dictate_windows() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        let steps = keys::parse("Win+H")?;
        keys::play(&steps);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// «Riassunto del motore» on the card of a conversation reopened after hours
/// (views/chat-recap.ts): three lines, done / open / last step, written by the
/// conversation's engine in a helper turn of its own (the conversation is not touched).
#[tauri::command]
async fn chat_recap(app: AppHandle, engine: String, lines: Vec<chat_log::Line>) -> Result<String, String> {
    if engine.is_empty() || engine == "easyisland" {
        return Err(t("Questa conversazione non ha un motore per il riassunto.").into());
    }
    // The end of the conversation counts most: the last lines, each clipped.
    let mut parts: Vec<String> = Vec::new();
    let mut size = 0;
    for l in lines.iter().rev() {
        let who = if l.role == "user" { "USER" } else { "ASSISTANT" };
        let body: String = l.content.trim().chars().take(1500).collect();
        size += body.len();
        parts.push(format!("{who}: {body}"));
        if size > 14_000 {
            break;
        }
    }
    parts.reverse();
    let lang = if i18n::english() { "English" } else { "Italian" };
    let prompt = format!(
        "The user is coming back to the conversation below after some hours. Without tools and without titles, \
         write exactly three short lines in {lang}: \"**{done}:** …\" what has been done, \
         \"**{open}:** …\" what is still open or waits for the user (or \"{none}\"), \
         \"**{last}:** …\" the last step and what comes next.\n\n{text}",
        done = t("Fatto"),
        open = t("Ancora aperto"),
        none = t("niente"),
        last = t("Ultimo passo"),
        text = parts.join("\n\n"),
    );
    let chat = Chat::default();
    let reply = chat_turn(&app, &chat, prompt, None, Some(engine.clone()), None, false, Channel::Helper, &|_| {}).await;
    if engine == "opencode" {
        opencode::forget(chat.cli_session());
    }
    let text = reply?.text.trim().to_string();
    if text.is_empty() {
        return Err(t("Il motore non ha risposto.").into());
    }
    Ok(text)
}

/// «Esporta»: the conversation as a Markdown file in the Vassoio.
#[tauri::command]
fn chat_export(title: String, lines: Vec<chat_log::Line>) -> Result<DroppedFile, String> {
    let mut text = format!("# {}\n\n", title.trim());
    for l in &lines {
        let who = if l.role == "user" { t("Tu") } else { t("Assistente") };
        text.push_str(&format!("**{who}:**\n\n{}\n\n---\n\n", l.content.trim()));
    }
    let safe: String = title.chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c)).take(60).collect();
    let name = format!("{} - {}.md", t("Chat"), safe.trim());
    files::save_new(&name, text.as_bytes())
}

#[tauri::command]
fn chat_history_delete(id: String) {
    chat_log::delete(&id);
    checkpoints::delete(Some(&id));
}

#[tauri::command]
fn chat_history_clear() {
    chat_log::clear();
    checkpoints::delete(None);
}

/// Impostazioni → Chat → "Carica modelli" for an OpenAI-compatible engine.
#[tauri::command]
async fn chat_models(engine: String, url: Option<String>) -> Result<Vec<openai::ModelOption>, String> {
    if engine == "opencode" {
        return opencode::models().await;
    }
    if engine == "antigravity" {
        return antigravity::models().await;
    }
    // «Server»: `url` carries the server's engine (claude, codex, antigravity); its models from easymemory.
    if engine == "server" {
        return server_agent::models(url.as_deref().unwrap_or("claude")).await;
    }
    openai::models(&engine, url.as_deref()).await
}

/// Impostazioni → Chat → Antigravity: is its CLI (`agy`) on this PC?
#[tauri::command]
fn antigravity_status() -> antigravity::AgyStatus {
    antigravity::status()
}

/// Impostazioni -> Telegram -> «Vocali»: the models of a service that take audio, cheapest first.
#[tauri::command]
async fn voice_models(service: String) -> Result<Vec<openai::ModelOption>, String> {
    transcribe::models(&service).await
}

/// Settings window: MCP servers configured for the user in Claude Code (names only).
#[tauri::command]
async fn mcp_servers_configured() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(claude_cli::configured_mcp_servers)
        .await
        .unwrap_or_default()
}

/// Settings window: is Claude Code installed and signed in?
#[tauri::command]
async fn claude_cli_status() -> claude_cli::CliStatus {
    claude_cli::status().await
}

/// Copies a dropped file into the inbox and reports its name back. Off the
/// main thread: a sync command runs there, and copying a file of a few GB
/// froze the whole island ("not responding") until it was done.
/// Ctrl+V in the chat's field: the files copied in Explorer (the first one
/// that is a file), else the picture on the clipboard as a PNG in the inbox.
/// None when the clipboard has neither (then the text is pasted as usual).
#[tauri::command]
async fn chat_paste() -> Result<Vec<files::ChatAttachment>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        // Files and folders copied in Explorer: all of them.
        let copied = clipimage::files();
        if !copied.is_empty() {
            return files::attach(&copied);
        }
        if !clipimage::has_image() {
            return Ok(Vec::new());
        }
        let Some(img) = clipimage::read() else { return Ok(Vec::new()) };
        let png = clipimage::encode_png(&img)?;
        let name = format!("{}.png", t("Immagine incollata"));
        let f = files::save_new(&name, &png)?;
        Ok(vec![files::ChatAttachment { name: f.name, path: f.path, folder: false }])
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A picture marked in the chat (views/chat-mark.ts) as a new PNG in the inbox:
/// raw bytes, its name percent-encoded in `x-name`. Only a PNG.
#[tauri::command]
async fn chat_image_save(request: tauri::ipc::Request<'_>) -> Result<files::ChatAttachment, String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err(t("Immagine non ricevuta").into());
    };
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(t("Immagine non ricevuta").into());
    }
    let raw = request.headers().get("x-name").and_then(|v| v.to_str().ok()).unwrap_or("");
    let decoded = news::url_decode(raw);
    let mut name: String = decoded.chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c) && !c.is_control()).take(120).collect();
    if !name.to_lowercase().ends_with(".png") {
        name = format!("{}.png", t("Immagine segnata"));
    }
    let data = data.clone();
    let f = tauri::async_runtime::spawn_blocking(move || files::save_new(&name, &data)).await.map_err(|e| e.to_string())??;
    Ok(files::ChatAttachment { name: f.name, path: f.path, folder: false })
}

/// The «EasyIsland» folder of the Start menu (startmenu.rs): the integrations
/// that are on, with the icons the island drew. Off in the settings: only what
/// was made here goes. Returns how many integrations are there.
#[tauri::command]
async fn start_menu_sync(shared: State<'_, Shared>, items: Vec<startmenu::Item>) -> Result<usize, String> {
    let on = shared.settings.lock().unwrap().start_menu;
    let asked = items.len();
    let done = tauri::async_runtime::spawn_blocking(move || {
        // The taskbar's menu has them too, with the same icons (jumplist.rs).
        let list = items
            .iter()
            .filter(|it| it.id != "chat")
            .map(|it| (it.id.clone(), it.name.clone(), startmenu::icon_file(it)))
            .collect();
        jumplist::set_integrations(list);
        startmenu::sync(&items, on)
    })
    .await
    .map_err(|e| e.to_string())?;
    log::line(match &done {
        Ok(n) => format!("menu Start: {n} integrazioni (chieste {asked}, acceso {on})"),
        Err(e) => format!("menu Start non aggiornato: {e}"),
    });
    done
}

/// Files and folders dropped on the chat: files into the Vassoio, folders as they are.
#[tauri::command]
async fn chat_attach(paths: Vec<String>) -> Result<Vec<files::ChatAttachment>, String> {
    tauri::async_runtime::spawn_blocking(move || files::attach(&paths)).await.map_err(|e| e.to_string())?
}

/// 📎 in the chat: Windows' dialog for files or folders, several at once.
#[tauri::command]
async fn chat_pick(folders: bool, accept: Option<String>) -> Result<Vec<files::ChatAttachment>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // A `file` field with `accept` (custom.rs): only those files, one.
        let exts = custom::accept_extensions(accept.as_deref().unwrap_or(""));
        let picked = if exts.is_empty() {
            workdir::pick_paths(folders)?
        } else {
            let label = accept.as_deref().unwrap_or("").replace(',', ", ");
            workdir::pick_file_of(i18n::t("Scegli un file"), &label, &exts)?
        };
        files::attach(&picked)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// «Salva come file» under a block of code in the chat: the path saved, None when cancelled.
#[tauri::command]
async fn save_code_as(name: String, text: String) -> Result<Option<String>, String> {
    // A name only (the dialog picks the folder), never a path from the page.
    let name: String = name.chars().filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')).take(80).collect();
    let name = if name.trim().is_empty() { "codice.txt".to_string() } else { name };
    tauri::async_runtime::spawn_blocking(move || workdir::save_text(&name, &text)).await.map_err(|e| e.to_string())?
}

/// A `file` field's `accept` as extensions, to show only those files of the Vassoio.
#[tauri::command]
fn custom_accept_extensions(accept: String) -> Vec<String> {
    custom::accept_extensions(&accept)
}

#[tauri::command]
async fn ingest_file(path: String) -> Result<DroppedFile, String> {
    tauri::async_runtime::spawn_blocking(move || files::ingest(&path)).await.map_err(|e| e.to_string())?
}

/// "Riquadra e chiedi" (screenshot.rs): freezes the screen under the mouse.
#[tauri::command]
async fn capture_begin() -> Result<screenshot::Screen, String> {
    tauri::async_runtime::spawn_blocking(screenshot::freeze).await.map_err(|e| e.to_string())?
}

/// The frozen screen's RGBA pixels, raw: a 4K screen is 33 MB, far too much for JSON.
#[tauri::command]
fn capture_frame() -> tauri::ipc::Response {
    tauri::ipc::Response::new(screenshot::frame().unwrap_or_default())
}

/// The island's window covers the frozen screen and takes the mouse and the keys.
#[tauri::command]
fn capture_show(app: AppHandle) -> Result<(), String> {
    let s = screenshot::frozen_screen().ok_or(i18n::t("La cattura è già chiusa"))?;
    let win = island::window(&app).ok_or("no island window")?;
    // The Launcher's window covers the screen as the island's does: frameless and
    // on top for the capture, its own window again after (capture_end).
    if island::launcher() {
        let shown = win.is_visible().unwrap_or(false);
        LAUNCHER_BEFORE_CAPTURE.store(shown, Ordering::Relaxed);
        if shown {
            popplace::remember(&app, island::WINDOW_LABEL);
        }
        let _ = win.unmaximize();
        let _ = win.set_decorations(false);
        let _ = win.set_always_on_top(true);
        let _ = win.set_skip_taskbar(true);
    }
    island::CAPTURING.store(true, Ordering::Relaxed);
    let _ = win.show();
    let _ = win.set_position(tauri::PhysicalPosition::new(s.x, s.y));
    let _ = win.set_size(tauri::PhysicalSize::new(s.width, s.height));
    // Moving to another display can rescale the window: re-assert the physical size.
    let _ = win.set_position(tauri::PhysicalPosition::new(s.x, s.y));
    let _ = win.set_size(tauri::PhysicalSize::new(s.width, s.height));
    island::ignore_cursor(&win, false);
    island::raise_over_taskbar(&app);
    island::set_activating(&win, true);
    let _ = win.set_focus();
    Ok(())
}

/// The Launcher's window was shown when a capture began (capture_show).
static LAUNCHER_BEFORE_CAPTURE: AtomicBool = AtomicBool::new(false);

/// The overlay is gone: the window goes back to the island, the frozen screen is dropped.
#[tauri::command]
fn capture_end(app: AppHandle, shared: State<Shared>) {
    screenshot::clear();
    if !island::CAPTURING.swap(false, Ordering::Relaxed) {
        return;
    }
    let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
    let settings = shared.settings.lock().unwrap().clone();
    if island::launcher() {
        if let Some(win) = island::window(&app) {
            let _ = win.set_always_on_top(false);
            let _ = win.set_skip_taskbar(false);
            let _ = win.set_decorations(true);
            // Back where it was; hidden again if it was closed (or closed meanwhile).
            let _ = popplace::restore(&app, island::WINDOW_LABEL, LAUNCHER_KEY, None);
            if collapsed || !LAUNCHER_BEFORE_CAPTURE.load(Ordering::Relaxed) {
                popplace::hide(&win);
            }
        }
        shared.gate.forget_ignore_state();
        return;
    }
    island::apply_geometry(&app, &shared.gate, &settings, collapsed);
    if let Some(win) = island::window(&app) {
        island::set_activating(&win, false);
        if collapsed && shared.gate.fullscreen.load(Ordering::Relaxed) {
            let _ = win.hide();
        }
    }
    shared.gate.forget_ignore_state();
}

/// The zone (physical px of the frozen screen) as a PNG in the inbox: for the
/// chat, a quick action or the tray.
#[tauri::command]
async fn capture_save(x: f64, y: f64, width: f64, height: f64) -> Result<DroppedFile, String> {
    tauri::async_runtime::spawn_blocking(move || screenshot::save_zone(x, y, width, height))
        .await
        .map_err(|e| e.to_string())?
}

/// The zone on the clipboard as a picture.
#[tauri::command]
async fn capture_copy(x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || screenshot::copy_zone(x, y, width, height))
        .await
        .map_err(|e| e.to_string())?
}

/// The zone's text (Windows' OCR), also copied.
#[tauri::command]
async fn capture_text(x: f64, y: f64, width: f64, height: f64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || screenshot::zone_text(x, y, width, height))
        .await
        .map_err(|e| e.to_string())?
}

/// The character of the chat tab is carried over the other windows
/// (window_drop.rs): meanwhile the island's window keeps the mouse, as in a drag.
#[tauri::command]
fn window_pick(shared: State<Shared>, active: bool) {
    shared.gate.dragging.store(active, Ordering::Relaxed);
    if !active {
        carry::hide();
    }
}

/// The carried character's face, drawn under the pointer by carry.rs (RGBA, physical px).
#[tauri::command]
fn carry_frame(shared: State<Shared>, width: u32, height: u32, rgba: Vec<u8>) {
    // A frame still on its way after the drop must not bring the window back.
    if shared.gate.dragging.load(Ordering::Relaxed) {
        carry::frame(width, height, rgba);
    }
}

/// The window the carried character is over: its program and title.
#[tauri::command]
fn window_under_cursor() -> Option<window_drop::WindowInfo> {
    let (x, y) = island::cursor_physical()?;
    window_drop::info_at(x as i32, y as i32).map(|(_, info)| info)
}

/// The character let go on a window: its picture in the inbox, for the chat.
#[tauri::command]
async fn window_drop(shared: State<'_, Shared>) -> Result<Option<window_drop::WindowShot>, String> {
    shared.gate.dragging.store(false, Ordering::Relaxed);
    carry::hide();
    let Some((x, y)) = island::cursor_physical() else { return Ok(None) };
    let shot = tauri::async_runtime::spawn_blocking(move || window_drop::capture_at(x as i32, y as i32))
        .await
        .map_err(|e| e.to_string())??;
    if let Some(s) = &shot {
        log::line(format!("window dropped: {}", s.app_name));
    }
    Ok(shot)
}

/// The island may only ask whether a key exists — never read it.
#[tauri::command]
fn secret_present(key: String) -> bool {
    secrets::present(&key)
}

#[tauri::command]
fn secret_set(key: String, value: String) -> Result<(), String> {
    // The extension's «copy» gives «PLAYWRIGHT_MCP_EXTENSION_TOKEN=…»: only the code is kept.
    let value = if key == chrome::TOKEN_KEY { chrome::clean_token(&value) } else { value };
    secrets::set(&key, &value)?;
    if key.starts_with("3cx-") {
        threecx::refresh();
    }
    Ok(())
}

#[tauri::command]
fn secret_clear(key: String) -> Result<(), String> {
    secrets::clear(&key)
}

/// Opens the configured n8n instance — the URL lives in the Credential Manager.
#[tauri::command]
fn open_n8n() {
    if let Some(url) = secrets::get("n8n-url") {
        open_url(url);
    }
}

/// "Apri" on the cards of the integrations that are a Windows tool or a
/// server: the matching program, settings page or web client. Fixed targets
/// only, never a path or a command from the front end.
#[tauri::command]
fn open_integration(app: AppHandle, id: String) -> bool {
    let shell = |target: &str| {
        Command::new("explorer.exe").arg(target).creation_flags(CREATE_NO_WINDOW).spawn().is_ok()
    };
    // Through ShellExecute: it reads App Paths (outlook.exe) and asks for
    // elevation when a program wants it (Task Manager), CreateProcess does neither.
    let start = |exe: &str| {
        Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &format!("Start-Process {exe}")])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .is_ok()
    };
    match id.as_str() {
        "integration_system" => start("taskmgr.exe"),
        "integration_security" => shell("windowsdefender:"),
        "integration_network" => shell("ms-settings:network-status"),
        "integration_clipboard" => shell("ms-settings:clipboard"),
        "integration_weather" => shell("msnweather:"),
        "integration_outlook" => start("outlook.exe"),
        "integration_rdm" => rdm::open_app(),
        "integration_teams" => teams::open(),
        "integration_recorder" => record::open_folder(&app),
        "integration_3cx" => match secrets::get("3cx-url").as_deref().and_then(threecx::base_url) {
            Some(url) => {
                open_url_now(&format!("{url}/webclient"));
                true
            }
            None => false,
        },
        _ => false,
    }
}

/// Refresh buttons in the integration cards.
#[tauri::command]
async fn refresh_integration(app: AppHandle, id: String) {
    match id.as_str() {
        clipboard::ID => clipboard::publish(&app),
        threecx::ID => threecx::publish_now(&app),
        media::ID => media::refresh(),
        teams::ID => teams::refresh(&app),
        record::ID => record::publish(&app),
        remote::ID => remote::publish(&app),
        _ => integrations::poll_once(app, &id).await,
    }
}

// ── Accesso remoto (remote.rs) ───────────────────────────────────────────────

#[tauri::command]
async fn remote_connect(app: AppHandle, request: remote::Request) -> Result<(), String> {
    remote::connect(&app, request).await
}

#[tauri::command]
async fn remote_disconnect(app: AppHandle) -> Result<(), String> {
    remote::disconnect(&app).await
}

/// The chat's 🔌: the chat works on the open connection, or stops.
#[tauri::command]
fn remote_link(app: AppHandle, on: bool) -> Result<(), String> {
    remote::link(&app, on)
}

/// Appunti: put an entry back on the clipboard (transformed), and paste it.
#[tauri::command]
async fn clipboard_use(app: AppHandle, id: u64, transform: String, paste: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || clipboard::use_entry(&app, id, &transform, paste))
        .await
        .map_err(|e| e.to_string())?
}

/// Appunti → "Chiedi alla chat" on a picture.
#[tauri::command]
fn clipboard_ask(id: u64) -> Result<DroppedFile, String> {
    clipboard::picture_to_inbox(id)
}

/// Ctrl+Alt+K with a picture on the clipboard instead of a text.
#[tauri::command]
async fn clipboard_picture() -> Result<Option<DroppedFile>, String> {
    tauri::async_runtime::spawn_blocking(screenshot::clipboard_picture).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn clipboard_pin(app: AppHandle, id: u64, pinned: bool) {
    clipboard::pin(&app, id, pinned);
}

#[tauri::command]
fn clipboard_remove(app: AppHandle, id: u64) {
    clipboard::remove(&app, id);
}

#[tauri::command]
fn clipboard_clear(app: AppHandle) {
    clipboard::clear(&app);
}

/// La Raccolta (collect.rs): the collection as saved, "" for none.
#[tauri::command]
fn collect_load() -> String {
    collect::load()
}

#[tauri::command]
fn collect_save(json: String) -> Result<(), String> {
    collect::save(&json)
}

/// Where the selection just read came from: app, title and, from a browser, the page.
#[tauri::command]
fn collect_source(text: String) -> collect::Source {
    collect::source(&text)
}

/// The app in front, for the suggested actions in the ⚡ tab.
#[tauri::command]
fn foreground_app() -> Option<context::Foreground> {
    context::foreground()
}

/// Is process `pid` still running `exe` ("claude.exe")? A session's agent, so the
/// island can let go of a session whose terminal was closed without SessionEnd.
#[tauri::command]
fn process_alive(pid: u32, exe: String) -> bool {
    apps::pids_of(&[exe.to_lowercase().as_str()]).contains(&pid)
}

/// The text selected in the app in front (copied, then the clipboard restored);
/// the error is a reason code (see `context::selection`).
#[tauri::command]
async fn capture_selection() -> Result<String, String> {
    match tauri::async_runtime::spawn_blocking(context::selection).await {
        Ok(r) => r.map_err(String::from),
        Err(_) => Err("empty".into()),
    }
}

/// Microsoft account: configured, signed in, the account's name.
#[tauri::command]
async fn ms_status() -> msgraph::Status {
    let mut st = msgraph::status();
    if st.signed_in && st.account.is_none() {
        st.account = msgraph::account().await;
        st.error = msgraph::status().error;
    }
    st
}

/// "Accedi con Microsoft": the browser, then back here (msgraph.rs).
#[tauri::command]
async fn ms_login(app: AppHandle) -> Result<String, String> {
    msgraph::login(app).await
}

#[tauri::command]
fn ms_logout() -> Result<(), String> {
    msgraph::logout()
}

/// The Teams card asks right away instead of waiting for the next minute.
#[tauri::command]
async fn ms_teams_snapshot() -> serde_json::Value {
    msgraph::teams_snapshot().await
}

/// "Registra": starts a recording (record.rs); Err = why not.
#[tauri::command]
fn record_start(app: AppHandle, request: record::Request) -> Result<(), String> {
    record::start(app, request)
}

/// File e schermo: the windows one can record or photograph.
#[tauri::command]
fn record_windows() -> Vec<window_drop::PickedWindow> {
    window_drop::list()
}

/// File e schermo: the character let go on a window chooses it (no picture taken).
#[tauri::command]
fn window_pick_drop(shared: State<'_, Shared>) -> Option<window_drop::PickedWindow> {
    shared.gate.dragging.store(false, Ordering::Relaxed);
    carry::hide();
    let (x, y) = island::cursor_physical()?;
    window_drop::picked_at(x as i32, y as i32)
}

/// "Foto nel Vassoio": the chosen window as a PNG in the inbox.
#[tauri::command]
async fn window_shot(id: i64) -> Result<DroppedFile, String> {
    tauri::async_runtime::spawn_blocking(move || window_drop::shot(id)).await.map_err(|e| e.to_string())?
}

/// "Registra": Stop. The file is closed on the recording's thread, then offered.
#[tauri::command]
fn record_stop() {
    record::stop();
}

/// The Teams card and strip: a meeting command ("mute", "video", "hand", "share", "leave", "open").
#[tauri::command]
async fn teams_action(kind: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || teams::action(&kind)).await.map_err(|e| e.to_string())?
}

/// "Partecipa" on a meeting of the Teams card.
#[tauri::command]
fn teams_join(url: String) -> Result<(), String> {
    teams::join(&url)
}

/// "Partecipa dal link copiato".
#[tauri::command]
fn teams_join_clipboard() -> Result<(), String> {
    teams::join_from_clipboard()
}

/// A "Tasti" quick action: the key sequence to the app in front (keys.rs).
#[tauri::command]
async fn action_send_keys(keys: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || context::send_keys(&keys)).await.map_err(|e| e.to_string())?
}

/// All the text of the window in front (Ctrl+A, Ctrl+C); errors as `capture_selection`.
#[tauri::command]
async fn capture_window_text() -> Result<String, String> {
    match tauri::async_runtime::spawn_blocking(context::window_text).await {
        Ok(r) => r.map_err(String::from),
        Err(_) => Err("empty".into()),
    }
}

/// Impostazioni → Flussi: the last runs, newest first.
#[tauri::command]
fn automations_log() -> Vec<automations::LogEntry> {
    automations::log()
}

/// Impostazioni → Flussi → Esecuzioni (flows.rs).
#[tauri::command]
fn flows_runs() -> Vec<flows::RunInfo> {
    flows::runs()
}

#[tauri::command]
fn flow_run(id: String) -> Result<flows::Run, String> {
    flows::run_detail(&id)
}

/// The flow editor's "Prova da qui": a run from that step.
#[tauri::command]
fn flow_try_from(app: AppHandle, id: String, node: String) -> Result<(), String> {
    let (autos, actions) = automations::list(&app);
    let flow = autos.into_iter().find(|a| a.id == id).ok_or_else(|| i18n::t("Automazione non trovata (salvata?)").to_string())?;
    flows::try_from(&app, flow, &node, actions)
}

/// "Riprendi da qui".
#[tauri::command]
fn flow_rerun(app: AppHandle, id: String, node: String) -> Result<(), String> {
    flows::rerun(&app, &id, &node, automations::list(&app).1)
}

/// The «Proposte dalle abitudini» went on 29 Nov 2026 (Edoardo: «inutili»):
/// what they had recorded on this PC goes with them.
fn forget_habits() {
    let _ = std::fs::remove_file(settings::local_dir().join("habits.jsonl"));
}

/// Impostazioni → Flussi → "Prova ora".
#[tauri::command]
fn automation_run_now(app: AppHandle, id: String) -> Result<(), String> {
    automations::run_now(&app, &id)
}

/// «File e schermo» → Cartella di lavoro (workdir.rs): a folder of it.
#[tauri::command]
fn work_list(app: AppHandle, rel: String) -> Result<workdir::Listing, String> {
    workdir::list(&app, &rel)
}

/// Double click: a file opens with its app; "Mostra" selects it in Explorer.
#[tauri::command]
fn work_open(app: AppHandle, rel: String, reveal: bool) -> Result<(), String> {
    let path = workdir::path_of(&app, &rel)?;
    let spawned = if reveal { reveal_in_explorer(&path) } else { Command::new("explorer").arg(&path).spawn() };
    spawned.map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn work_rename(app: AppHandle, rel: String, name: String) -> Result<String, String> {
    workdir::rename(&app, &rel, &name)
}

#[tauri::command]
fn work_mkdir(app: AppHandle, parent: String, name: String) -> Result<String, String> {
    workdir::mkdir(&app, &parent, &name)
}

#[tauri::command]
fn work_move(app: AppHandle, rel: String, dest: String) -> Result<String, String> {
    workdir::move_entry(&app, &rel, &dest)
}

/// To the Recycle Bin (never deleted for good).
#[tauri::command]
async fn work_trash(app: AppHandle, rel: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || workdir::trash(&app, &rel)).await.map_err(|e| e.to_string())?
}

/// A file of the work folder into the Vassoio (a copy).
#[tauri::command]
async fn work_to_inbox(app: AppHandle, rel: String) -> Result<files::DroppedFile, String> {
    tauri::async_runtime::spawn_blocking(move || workdir::to_inbox(&app, &rel)).await.map_err(|e| e.to_string())?
}

/// «Sposta nella cartella di lavoro» on a file of the Vassoio.
#[tauri::command]
async fn inbox_to_work(app: AppHandle, name: String, dest: String, copy: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || workdir::from_inbox(&app, &name, &dest, copy)).await.map_err(|e| e.to_string())?
}

/// Drags a file of the work folder out into another app (as inbox_drag).
#[tauri::command]
async fn work_drag(app: AppHandle, rel: String) -> Result<(), String> {
    let path = workdir::path_of(&app, &rel)?;
    let win = island::window(&app).ok_or(t("Isola non trovata"))?;
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let hwnd = windows::Win32::Foundation::HWND(hwnd as *mut _);
        let _ = tx.send(files::drag_out(hwnd, &path));
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or(Ok(())))
        .await
        .map_err(|e| e.to_string())?
}

/// "Scegli…": Windows' folder dialog; the folder becomes the work folder.
#[tauri::command]
async fn work_pick(app: AppHandle) -> Result<Option<String>, String> {
    let start = workdir::root(&app).map(|p| p.to_string_lossy().to_string());
    let picked = tauri::async_runtime::spawn_blocking(move || workdir::pick_folder(start)).await.map_err(|e| e.to_string())??;
    if let Some(folder) = &picked {
        let folder = folder.clone();
        agent::update_settings(&app, move |s| s.chat_folder = folder)?;
    }
    Ok(picked)
}

/// «Progetto…» in the chat: Windows' folder dialog, for this conversation only.
#[tauri::command]
async fn chat_pick_folder(start: Option<String>) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || workdir::pick_folder(start)).await.map_err(|e| e.to_string())?
}

/// «Terminale» in the chat: the user's own PowerShell in the project's folder (terminal.rs).
#[tauri::command]
fn terminal_open(app: AppHandle, folder: Option<String>, shell: Option<String>, cols: u16, rows: u16) -> Result<u32, String> {
    terminal::open(&app, folder.as_deref(), shell.as_deref().unwrap_or("powershell"), cols, rows)
}

/// The shells the chat's terminal can open (terminal.rs shells): `[id, name]`.
#[tauri::command]
fn terminal_shells() -> Vec<(String, String)> {
    terminal::shells().into_iter().map(|(id, name)| (id.to_string(), name)).collect()
}

/// Keys and pasted text, raw (xterm.js in chat.ts).
#[tauri::command]
fn terminal_write(id: u32, data: String) -> Result<(), String> {
    terminal::write(id, &data)
}

/// The panel's size in characters.
#[tauri::command]
fn terminal_resize(id: u32, cols: u16, rows: u16) {
    terminal::resize(id, cols, rows);
}

#[tauri::command]
fn terminal_close(id: u32) {
    terminal::close(Some(id));
}

/// The pull request of the chat's project and its checks (gh), for the chip next to «Progetto…».
#[tauri::command]
async fn chat_pull_request(folder: String) -> Option<gitbranch::PullRequest> {
    let run = tauri::async_runtime::spawn_blocking(move || gitbranch::pull_request(std::path::Path::new(&folder)));
    tokio::time::timeout(std::time::Duration::from_secs(20), run).await.ok()?.ok()?
}

/// «Manda alla chat» (comments on the lines of «Modifiche», preview window):
/// the island's chat sends them as a message (or adds them to the turn in progress).
#[tauri::command]
fn preview_to_chat(app: AppHandle, text: String) {
    let _ = app.emit_to(island::WINDOW_LABEL, "preview-chat", serde_json::json!({ "text": text }));
}

/// Written while Claude Code answers: the message joins the turn in progress
/// (claude_cli::steer). False: no turn to join, the chat queues it.
#[tauri::command]
async fn chat_steer(chats: State<'_, Chats>, sid: String, text: String) -> Result<bool, String> {
    let Some(chat) = chats.find(&sid) else { return Ok(false) };
    let ok = claude_cli::steer(std::sync::Arc::as_ptr(&chat) as usize, &text).await;
    if ok {
        preview::user_spoke(&sid);
        chat_log::steered(&chat, &text);
    }
    Ok(ok)
}

/// What fills the conversation's context, for the panel on the chat's ring:
/// Claude Code's own parts (claude_cli::context_usage), an estimate of the
/// last request for the engines EasyIsland talks to directly, else None.
#[tauri::command]
async fn chat_context_usage(chats: State<'_, Chats>, sid: String, engine: String) -> Result<Option<serde_json::Value>, String> {
    let Some(chat) = chats.find(&sid) else { return Ok(None) };
    let id = std::sync::Arc::as_ptr(&chat) as usize;
    Ok(match engine.as_str() {
        "subscription" => claude_cli::context_usage(id).await,
        e if local_agent::ENGINES.contains(&e) || openai::ENGINES.contains(&e) => engine_usage::parts(id),
        _ => None,
    })
}

/// A message the user typed in the conversation, told before it is sent (chat_login.rs).
#[tauri::command]
fn chat_words(sid: String, text: String) {
    chat_login::user_wrote(&sid, &text);
}

/// Messages written into the turn and not read yet (claude_cli::steer_waiting).
#[tauri::command]
fn chat_steer_waiting(chats: State<'_, Chats>, sid: String) -> usize {
    chats.find(&sid).map(|c| claude_cli::steer_waiting(std::sync::Arc::as_ptr(&c) as usize)).unwrap_or(0)
}

/// «⟲ File»: what going back to the question after `at` lines would restore
/// (path, deleted because created there), for the confirmation.
#[tauri::command]
fn chat_files_since(chats: State<'_, Chats>, sid: String, at: usize) -> Vec<(String, bool)> {
    chats.find(&sid).map(|c| checkpoints::changed_since(&checkpoints::key(std::sync::Arc::as_ptr(&c) as usize, c.log_id()), at)).unwrap_or_default()
}

/// «⟲ File», confirmed: the files as they were before that question.
#[tauri::command]
fn chat_files_restore(chats: State<'_, Chats>, sid: String, at: usize) -> Result<usize, String> {
    let c = chats.find(&sid).ok_or_else(|| t("Conversazione sconosciuta.").to_string())?;
    checkpoints::restore(&checkpoints::key(std::sync::Arc::as_ptr(&c) as usize, c.log_id()), at)
}

/// «Copia separata (worktree)» in «Progetto…»: the folder of a new git worktree of that project.
#[tauri::command]
async fn chat_worktree(folder: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || gitbranch::new_worktree(std::path::Path::new(&folder)).map(|p| p.display().to_string()))
        .await
        .map_err(|e| e.to_string())?
}

/// Claude Code's slash commands for the chat's «/» menu (claude_cli::commands).
#[tauri::command]
fn chat_claude_commands() -> Vec<String> {
    claude_cli::commands()
}

/// Claude Code sessions started outside EasyIsland, for the history (desktop::outside).
#[tauri::command]
async fn chat_claude_sessions() -> Vec<desktop::Outside> {
    tauri::async_runtime::spawn_blocking(|| desktop::outside(&chat_log::sessions())).await.unwrap_or_default()
}

/// One of them into the history; back: the conversation to reopen.
#[tauri::command]
fn chat_claude_session_import(id: String) -> Result<String, String> {
    chat_log::import(&id)
}

/// The git branch of a chat's project, for the «Progetto…» button (off the main thread: it may be a network folder).
#[tauri::command]
async fn chat_branch(folder: String) -> Option<String> {
    gitbranch::of(std::path::Path::new(&folder))
}

/// The folders of the latest conversations, for the menu of «Progetto…».
#[tauri::command]
fn chat_folders() -> Vec<String> {
    chat_log::folders()
}

/// Drags a file of the tray out of the island into another app. Returns when
/// the drag is over, so the island can ignore its own file meanwhile.
#[tauri::command]
async fn inbox_drag(app: AppHandle, name: String) -> Result<(), String> {
    let path = files::inbox_path(&name)?;
    let win = island::window(&app).ok_or(t("Isola non trovata"))?;
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    let (tx, rx) = std::sync::mpsc::channel();
    // Windows' drag loop belongs on the window's thread.
    app.run_on_main_thread(move || {
        let hwnd = windows::Win32::Foundation::HWND(hwnd as *mut _);
        let _ = tx.send(files::drag_out(hwnd, &path));
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or(Ok(())))
        .await
        .map_err(|e| e.to_string())?
}

/// Is the left mouse button held? After a file left the island, the island
/// asks until the drag is over (button released) to close its drop view.
#[tauri::command]
fn mouse_button_down() -> bool {
    island::left_button_down()
}

/// The tray ("Vassoio"): the copies in the inbox, newest first.
#[tauri::command]
fn inbox_list() -> Vec<files::InboxFile> {
    files::list_inbox()
}

#[tauri::command]
fn inbox_delete(name: String) -> Result<(), String> {
    files::delete_from_inbox(&name)
}

#[tauri::command]
fn inbox_clear() -> usize {
    files::clear_inbox()
}

#[tauri::command]
fn inbox_keep(name: String, keep: bool) -> Result<(), String> {
    files::set_kept(&name, keep)
}

/// "Copia" on a picture of the tray: on the clipboard as an image.
#[tauri::command]
async fn inbox_copy(name: String) -> Result<(), String> {
    let path = files::inbox_path(&name)?;
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        clipimage::write(&clipimage::decode_png(&bytes)?)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// "Apri" opens the copy with its app; "Mostra" selects it in Explorer.
#[tauri::command]
fn inbox_open(name: String, reveal: bool) -> Result<(), String> {
    let path = files::inbox_path(&name)?;
    let spawned = if reveal { reveal_in_explorer(&path) } else { Command::new("explorer").arg(&path).spawn() };
    spawned.map(|_| ()).map_err(|e| e.to_string())
}

/// A finished download (moments.rs): "Apri" through Explorer, like a double
/// click there (Windows' own warnings for downloaded programs included);
/// "Mostra nella cartella" selects it.
#[tauri::command]
async fn file_open(path: String, reveal: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = std::path::PathBuf::from(&path);
        if !path.is_file() {
            return Err(t("Il file non c'è più.").to_string());
        }
        let spawned = if reveal { reveal_in_explorer(&path) } else { Command::new("explorer").arg(&path).spawn() };
        spawned.map(|_| ()).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The chat's reply names these paths: which exist, and where (chatpaths.rs).
/// Off the main thread: the paths come from the chat's text and may be on a
/// server that does not answer (the island hung on 9 Nov 2026).
#[tauri::command]
async fn paths_info(app: AppHandle, paths: Vec<String>, base: Option<String>) -> Result<Vec<chatpaths::PathInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || chatpaths::infos(&app, &paths, base.as_deref())).await.map_err(|e| e.to_string())
}

/// A path of a reply: "open", "reveal" or "download" (a copy in Downloads).
#[tauri::command]
async fn path_action(app: AppHandle, path: String, action: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || chatpaths::act(&app, &path, &action)).await.map_err(|e| e.to_string())?
}

/// "Estrai…" on a dropped ZIP: what is inside.
#[tauri::command]
async fn zip_list(path: String) -> Result<zip::ZipInfo, String> {
    zip::list(&path).await
}

/// "Estrai…": into a new folder, then opened in Explorer. Returns the folder.
#[tauri::command]
async fn zip_extract(path: String, name: String, place: String, source: Option<String>) -> Result<String, String> {
    zip::extract(&path, &name, &place, source.as_deref()).await
}

/// 3CX: call a number, from the chosen device (or the automatic one).
#[tauri::command]
async fn threecx_call(number: String, device: Option<String>) -> Result<(), String> {
    threecx::call(&number, device.as_deref()).await
}

/// 3CX: "answer" | "hangup" | "decline" on a call of the island.
#[tauri::command]
async fn threecx_action(id: String, action: String) -> Result<(), String> {
    threecx::call_action(&id, &action).await
}

#[tauri::command]
async fn threecx_contacts(query: String) -> Result<Vec<threecx::Contact>, String> {
    threecx::contacts(&query).await
}

#[tauri::command]
async fn threecx_history(missed: bool) -> Result<Vec<threecx::HistoryItem>, String> {
    threecx::history(missed).await
}

#[tauri::command]
async fn threecx_status(profile: String) -> Result<(), String> {
    threecx::set_status(&profile).await
}

#[tauri::command]
async fn threecx_reset_missed() -> Result<(), String> {
    threecx::reset_missed().await
}

/// 3CX: our connected call handed to a colleague or a number.
#[tauri::command]
async fn threecx_transfer(id: String, number: String) -> Result<(), String> {
    threecx::transfer(&id, &number).await
}

/// 3CX: a call ringing for us sent to a number, or to our voicemail ("").
#[tauri::command]
async fn threecx_divert(id: String, number: String) -> Result<(), String> {
    threecx::divert(&id, &number).await
}

/// 3CX, "Questo PC": one step of a WebRTC call (offer, answer, confirm, end);
/// the PBX's id of the call. The audio is in the island page (softphone.ts).
#[tauri::command]
async fn threecx_webrtc(
    id: i64,
    sdp_type: i64,
    transaction: Option<i64>,
    sdp: String,
    destination: String,
    replace: Option<i64>,
) -> Result<i64, String> {
    threecx::webrtc(id, sdp_type, transaction, &sdp, &destination, replace).await
}

/// 3CX, "Questo PC": the user's ringtone as a data URL; None = the built-in one.
#[tauri::command]
fn threecx_ringtone() -> Option<String> {
    threecx::ringtone()
}

/// 3CX: a ringtone picked in Impostazioni, sent as raw bytes with its file name
/// (percent-encoded) in the `x-name` header. An empty body goes back to the built-in one.
#[tauri::command]
fn threecx_set_ringtone(request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err(i18n::t("Suoneria non ricevuta").into());
    };
    if data.is_empty() {
        threecx::clear_ringtone();
        return Ok(());
    }
    let name = request.headers().get("x-name").and_then(|v| v.to_str().ok()).unwrap_or("");
    threecx::set_ringtone(name, data)
}

/// 3CX: a colleague's ringing call answered here.
#[tauri::command]
async fn threecx_pickup(id: String, device: Option<String>) -> Result<(), String> {
    threecx::pickup(&id, device.as_deref()).await
}

#[tauri::command]
async fn threecx_queue(logged_in: bool) -> Result<(), String> {
    threecx::set_queue(logged_in).await
}

#[tauri::command]
async fn threecx_chats() -> Result<Vec<threecx::ChatSummary>, String> {
    threecx::chats().await
}

#[tauri::command]
async fn threecx_messages(conversation: i64, before: Option<i64>) -> Result<Vec<threecx::ChatMessage>, String> {
    threecx::messages(conversation, before).await
}

#[tauri::command]
async fn threecx_chat_with(numbers: Vec<String>) -> Result<threecx::ChatSummary, String> {
    threecx::chat_with(&numbers).await
}

/// 3CX: a chat message, sent only from the island's Invio / send button.
#[tauri::command]
async fn threecx_send(conversation: i64, text: String) -> Result<(), String> {
    threecx::send(conversation, &text).await
}

#[tauri::command]
async fn threecx_read(conversation: i64, ids: Vec<i64>) -> Result<(), String> {
    threecx::read(conversation, &ids).await
}

#[tauri::command]
async fn threecx_typing(conversation: i64) -> Result<(), String> {
    threecx::typing(conversation).await
}

#[tauri::command]
async fn threecx_voicemails() -> Result<Vec<threecx::Voicemail>, String> {
    threecx::voicemails().await
}

/// 3CX: the PBX calls our phone and plays the voicemail.
#[tauri::command]
async fn threecx_play_voicemail(id: i64) -> Result<(), String> {
    threecx::play_voicemail(id).await
}

#[tauri::command]
async fn threecx_voicemail_heard(id: i64) -> Result<(), String> {
    threecx::voicemail_heard(id).await
}

/// Musica: "toggle", "prev" or "next".
#[tauri::command]
fn media_command(command: String) {
    media::command(&command);
}

/// Lets the island write to the same log as the Rust side.
#[tauri::command]
fn log_line(message: String) {
    log::line(format!("ui  {message}"));
}

// ── Settings window ───────────────────────────────────────────────────────────

/// WebView2 allows exactly one browser environment per app, and its options are
/// fixed by whichever webview is created first. Every window must therefore ask
/// for the *same* arguments as the island (see `additionalBrowserArgs` in
/// tauri.conf.json) — a mismatch makes the second window come up blank, with no
/// error anywhere.
///
/// `CalculateNativeWinOcclusion` off and `--disable-backgrounding-occluded-windows`:
/// WebView2 took the Memoria window for covered (the island's transparent
/// window over it) and stopped presenting frames, so the map's animations moved
/// only with the mouse (Edoardo, 4 Nov 2026). The island draws nothing at rest anyway.
///
/// Timer throttling off (`--disable-background-timer-throttling`,
/// `IntensiveWakeUpThrottling`, `--disable-renderer-backgrounding`): the closed
/// Launcher is a hidden window, and its page's timers (closing a note, waits,
/// the integrations, the detached windows that run on that page) must keep
/// time; animation frames still stop there, so the CPU stays ~0 (27 Nov 2026).
pub(crate) const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion,IntensiveWakeUpThrottling --disable-backgrounding-occluded-windows --disable-background-timer-throttling --disable-renderer-backgrounding --autoplay-policy=no-user-gesture-required";

/// In a dev build the pages are served by Vite, so the second window needs the
/// absolute dev URL; a bundled build resolves it inside the app bundle.
pub(crate) fn page_url(app: &AppHandle, page: &str) -> WebviewUrl {
    #[cfg(dev)]
    if let Some(mut base) = app.config().build.dev_url.clone() {
        base.set_path(&format!("/{page}"));
        return WebviewUrl::External(base);
    }
    let _ = app;
    WebviewUrl::App(page.into())
}

/// The settings window is created hidden at launch and only ever shown and
/// hidden afterwards. A WebView2 window created later — on the main thread or
/// not — silently comes up blank in this app, so the window that works is the
/// one that exists before the island's webview does.
fn create_settings_window(app: &AppHandle, data_dir: Option<&std::path::Path>) {
    let url = page_url(app, "settings.html");
    let mut builder = WebviewWindowBuilder::new(app, "settings", url);
    if let Some(dir) = data_dir {
        builder = builder.data_directory(dir.to_path_buf());
    }
    match builder
        .additional_browser_args(BROWSER_ARGS)
        .title(i18n::t("Impostazioni — EasyIsland"))
        // A dark title bar, like the page under it.
        .theme(Some(tauri::Theme::Dark))
        .inner_size(980.0, 720.0)
        .min_inner_size(760.0, 520.0)
        .resizable(true)
        .visible(false)
        .center()
        .build()
    {
        Ok(win) => {
            taskwin::own_window(&win);
            // Closing it must only hide it, or it could never be reopened.
            let hidden = win.clone();
            let handle = app.clone();
            win.on_window_event(move |event| match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    island::keep_settings_above(&handle, false);
                    // Hidden, its page sleeps (webview_memory.rs).
                    hide_after_fx(&handle, &hidden);
                }
                // Above the island while in use (island::keep_settings_above).
                tauri::WindowEvent::Focused(active) => island::keep_settings_above(&handle, *active),
                _ => {}
            });
        }
        Err(err) => log::line(format!("settings window failed: {err}")),
    }
    // Once its page has loaded, the hidden settings window sleeps until it is opened.
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(10));
        if let Some(win) = handle.get_webview_window("settings") {
            if !win.is_visible().unwrap_or(true) {
                webview_memory::set_asleep(&win, true);
            }
        }
    });
}

/// The character's own window (docs/due-webview.md). Small, always on top,
/// never activated. Its page gets what it shows from the island's page over a
/// BroadcastChannel. For now (step 2) it draws the resting character over the
/// island's collapsed window, and the compact one over the badge, letting
/// every click through: hover, click, drag and menu stay the island's.
pub const CHARACTER_LABEL: &str = "personaggio";

/// The island's page wants the resting character shown (character_rest).
static CHARACTER_REST: AtomicBool = AtomicBool::new(false);
/// The compact character's place in the island's window, logical px, and
/// whether it is beside the open island (character_spot).
static CHARACTER_SPOT: Mutex<Option<([f64; 4], bool)>> = Mutex::new(None);
/// The window lets the mouse through (over the island) or takes it (beside the open island).
static CHARACTER_CLICKS_THROUGH: AtomicBool = AtomicBool::new(true);
/// What the fixed bar has behind it («Aspetto della barra»): 0 nothing, 1
/// Windows' acrylic (blurred), 2 Mica (the wallpaper's colours, as Windows 11's own windows).
static CHARACTER_BLUR: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The material behind the bar; set only when it changes.
fn character_blur(ch: &tauri::WebviewWindow, mode: u8) {
    if CHARACTER_BLUR.swap(mode, Ordering::Relaxed) == mode {
        return;
    }
    let effect = match mode {
        1 => Some(tauri::window::Effect::Acrylic),
        2 => Some(tauri::window::Effect::Mica),
        _ => None,
    };
    let effects = effect.map(|e| tauri::window::EffectsBuilder::new().effect(e).build());
    if let Err(e) = ch.set_effects(effects) {
        log::line(format!("barra fissa, sfocatura: {e}"));
    }
}

/// Created at launch with the other windows (see create_settings_window),
/// hidden until the island rests.
fn create_character_window(app: &AppHandle, data_dir: Option<&std::path::Path>) {
    let mut builder = WebviewWindowBuilder::new(app, CHARACTER_LABEL, page_url(app, "personaggio.html"));
    if let Some(dir) = data_dir {
        builder = builder.data_directory(dir.to_path_buf());
    }
    match builder
        .additional_browser_args(BROWSER_ARGS)
        .title("EasyIsland")
        .inner_size(40.0, 40.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .maximizable(false)
        .minimizable(false)
        .closable(false)
        .drag_and_drop(false)
        // Programs dragged onto the fixed bar reach the page as an HTML5 drop (bar_pin):
        // with Tauri's own drop handler on the webview Windows showed the «no entry» sign.
        .disable_drag_drop_handler()
        .visible(false)
        .build()
    {
        Ok(win) => {
            island::make_non_activating(&win.as_ref().window());
            // Programs and files dragged onto the fixed bar (bar_pin): their paths come back here.
            drop::install_on(app, win.as_ref(), CHARACTER_LABEL);
            // Always "compact": the low memory target of WebView2 (webview_memory.rs).
            webview_memory::set_low(win.as_ref(), true);
            let _ = win.set_ignore_cursor_events(true);
            // Once its page has loaded, the low target again: set before, it may not hold.
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(10));
                webview_memory::set_low(win.as_ref(), true);
            });
        }
        Err(err) => log::line(format!("character window failed: {err}")),
    }
}

/// The fixed bar that hides by itself: the mouse came to it (true) or left it.
#[tauri::command]
fn bar_reveal(app: AppHandle, on: bool) {
    if appbar::REVEALED.swap(on, Ordering::Relaxed) != on {
        sync_character(&app);
    }
}

/// The mouse came on the character in the bar (or left it): the window reaches
/// `px` (logical) past the band, where the band swells around the bigger
/// character (src/character-window/main.ts). `shape` (logical px in the
/// window) cuts the window: the band's outline with the blur on (or the blur
/// would fill the whole rectangle); at the bottom edge the band alone at rest,
/// the window staying tall so the hover never resizes it. None: the whole window.
#[tauri::command]
fn bar_grow(app: AppHandle, px: f64, shape: Option<Vec<[f64; 2]>>) {
    let Some(ch) = app.get_webview_window(CHARACTER_LABEL) else { return };
    let scale = ch.scale_factor().unwrap_or(1.0);
    let grow = if px.is_finite() { (px.clamp(0.0, 200.0) * scale).round() as i32 } else { 0 };
    let Ok(raw) = ch.hwnd() else { return };
    let hwnd = windows::Win32::Foundation::HWND(raw.0);
    if appbar::GROW.swap(grow, Ordering::Relaxed) != grow {
        // Size and place in one move: at the bottom edge the window grows upwards,
        // and two moves would show the band a frame out of place.
        if let Some((x, y, w, h)) = appbar::window_rect() {
            use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};
            unsafe {
                let _ = SetWindowPos(hwnd, None, x, y, w as i32, h as i32, SWP_NOACTIVATE | SWP_NOZORDER);
            }
        }
    }
    character_shape(hwnd, shape, scale);
}

/// Cuts the bar's window to `shape` (logical px), or gives it back its rectangle.
fn character_shape(hwnd: windows::Win32::Foundation::HWND, shape: Option<Vec<[f64; 2]>>, scale: f64) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{CreatePolygonRgn, SetWindowRgn, HRGN, WINDING};
    let points: Vec<POINT> = shape
        .unwrap_or_default()
        .iter()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .take(2000)
        .map(|p| POINT { x: (p[0] * scale).round() as i32, y: (p[1] * scale).round() as i32 })
        .collect();
    unsafe {
        if points.len() < 3 {
            SetWindowRgn(hwnd, None, true);
            return;
        }
        let rgn: HRGN = CreatePolygonRgn(&points, WINDING);
        if rgn.is_invalid() {
            return;
        }
        // The window owns the region from here on.
        SetWindowRgn(hwnd, Some(rgn), true);
    }
}

/// The resting character wanted (true) or not by the island's page: shown
/// when the island is also collapsed and on screen.
#[tauri::command]
fn character_rest(app: AppHandle, on: bool) {
    CHARACTER_REST.store(on, Ordering::Relaxed);
    sync_character(&app);
}

/// The compact character's place, [x, y, w, h] in the island's window
/// (logical px), or None when the island draws it itself. `open`: beside the
/// open island, at the compact place of the window at home.
#[tauri::command]
fn character_spot(app: AppHandle, spot: Option<[f64; 4]>, open: bool) {
    let spot = spot.filter(|s| s.iter().all(|v| v.is_finite()) && s[2] >= 1.0 && s[3] >= 1.0);
    *CHARACTER_SPOT.lock().unwrap() = spot.map(|s| (s, open));
    sync_character(&app);
}

/// How far the open island moves away from its edge so it opens beside the
/// character (logical px); applied at once to an island already open.
#[tauri::command]
fn character_clearance(app: AppHandle, shared: State<Shared>, dx: f64, dy: f64) {
    let clear = if dx.is_finite() && dy.is_finite() { (dx, dy) } else { (0.0, 0.0) };
    if std::mem::replace(&mut *island::OPEN_CLEARANCE.lock().unwrap(), clear) == clear {
        return;
    }
    if shared.gate.expanded.load(Ordering::Relaxed) && !shared.gate.collapsed.load(Ordering::Relaxed) {
        let settings = shared.settings.lock().unwrap().clone();
        island::apply_geometry(&app, &shared.gate, &settings, false);
    }
}

/// The bar's shadow (barshadow.rs) under the band in the window at `rect`, less
/// the swelling around the character: below the island when it is open, not
/// when the bar hides by itself or with the islands style.
fn bar_shadow(app: &AppHandle, ch: &tauri::WebviewWindow, rect: (i32, i32, u32, u32)) {
    let Some(shared) = app.try_state::<Shared>() else { return };
    let settings = shared.settings.lock().unwrap().clone();
    let on = settings.bar_shadow() && !settings.bar_auto_hide();
    let open = !shared.gate.collapsed.load(Ordering::Relaxed);
    let island = island::window(app).filter(|_| open).and_then(|w| w.hwnd().ok()).map(|h| h.0 as isize);
    let (Some(edge), Ok(raw), true) = (settings.bar_edge(), ch.hwnd(), on) else {
        barshadow::sync(app, None);
        return;
    };
    let scale = ch.scale_factor().unwrap_or(1.0);
    let (x, y, w, h) = (rect.0, rect.1, rect.2 as i32, rect.3 as i32);
    let grow = appbar::GROW.load(Ordering::Relaxed).clamp(0, h);
    let top = edge != "bottom";
    let band = if top { (x, y, w, h - grow) } else { (x, y + grow, w, h - grow) };
    barshadow::sync(app, Some(barshadow::Shadow {
        band,
        top,
        margin: (settings.bar_margin() * scale).round() as i32,
        depth: (10.0 * scale).round() as i32,
        below: island.unwrap_or(raw.0 as isize),
    }));
}

/// Lays the character's window exactly over the island's collapsed window (the
/// rest icon's box) while the island rests, or over the compact badge's
/// character; hides it otherwise. With the fixed bar it is the band (appbar.rs).
pub(crate) fn sync_character(app: &AppHandle) {
    let Some(ch) = app.get_webview_window(CHARACTER_LABEL) else { return };
    if let Some((x, y, w, h)) = appbar::window_rect() {
        // The bar: the whole band, always taking the mouse, away over a full-screen app.
        if appbar::FULLSCREEN.load(Ordering::Relaxed) {
            let _ = ch.hide();
            barshadow::sync(app, None);
            return;
        }
        let blur = app.try_state::<Shared>().map_or(0, |s| {
            let s = s.settings.lock().unwrap();
            if !s.bar_blur() { 0 } else if s.bar_mica() { 2 } else { 1 }
        });
        character_blur(&ch, blur);
        let _ = ch.set_size(tauri::PhysicalSize::new(w, h));
        let _ = ch.set_position(tauri::PhysicalPosition::new(x, y));
        bar_shadow(app, &ch, (x, y, w, h));
        if CHARACTER_CLICKS_THROUGH.swap(false, Ordering::Relaxed) {
            let _ = ch.set_ignore_cursor_events(false);
        }
        if !ch.is_visible().unwrap_or(false) {
            let _ = ch.show();
        }
        island::force_toolwindow(&ch.as_ref().window());
        island::raise_character(app);
        return;
    }
    character_blur(&ch, 0);
    barshadow::sync(app, None);
    let shared = app.state::<Shared>();
    let collapsed = shared.gate.collapsed.load(Ordering::Relaxed);
    // The Launcher: no character on the screen (it is drawn in the window's menu).
    let island = island::window(app).filter(|w| !island::launcher() && w.is_visible().unwrap_or(false));
    let spot = *CHARACTER_SPOT.lock().unwrap();
    let open = !collapsed && spot.is_some_and(|(_, open)| open);
    let place = island.and_then(|win| {
        if collapsed {
            if !CHARACTER_REST.load(Ordering::Relaxed) {
                return None;
            }
            return Some((win.inner_position().ok()?, win.inner_size().ok()?));
        }
        let ([x, y, w, h], _) = spot?;
        // Compact or beside the open island: from the window at home, whatever
        // the island does, wherever it is dragged or while it glides back.
        let settings = shared.settings.lock().unwrap().clone();
        let (pos, scale) = island::home_panel_origin(app, &shared.gate, &settings)?;
        Some((
            tauri::PhysicalPosition::new(pos.x + (x * scale).round() as i32, pos.y + (y * scale).round() as i32),
            tauri::PhysicalSize::new((w * scale).round() as u32, (h * scale).round() as u32),
        ))
    });
    let Some((pos, size)) = place else {
        if ch.is_visible().unwrap_or(false) {
            let _ = ch.hide();
        }
        island::force_toolwindow(&ch.as_ref().window());
        return;
    };
    let _ = ch.set_size(size);
    let _ = ch.set_position(pos);
    // Beside the open island it takes the mouse (a click closes it); over the island it lets it through.
    if CHARACTER_CLICKS_THROUGH.swap(!open, Ordering::Relaxed) != !open {
        let _ = ch.set_ignore_cursor_events(!open);
    }
    if !ch.is_visible().unwrap_or(false) {
        let _ = ch.show();
    }
    island::force_toolwindow(&ch.as_ref().window());
    island::raise_character(app);
}

pub const MEMORY_LABEL: &str = "memoria";
pub const FLOWS_LABEL: &str = "flussi";

/// The WebView2 profile folder the windows share (webview_profile.rs), for the
/// windows made later, on demand.
static WEBVIEW_DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();

/// That folder, for the webviews made later (preview.rs).
pub(crate) fn webview_dir() -> Option<std::path::PathBuf> {
    WEBVIEW_DIR.get().cloned().flatten()
}

// «Anteprima» (preview.rs, src/preview/): the page's commands. Async on purpose:
// a sync command runs on the main thread, and making the window or a webview
// there waits for that same thread (the whole app froze, 26 Oct 2026).

#[tauri::command]
async fn preview_open(app: AppHandle, target: String, new_tab: Option<bool>) -> Result<u32, String> {
    let place = if new_tab.unwrap_or(false) { preview::Place::NewTab } else { preview::Place::Reuse };
    preview::closed_by_user(false);
    preview::open(&app, &target, place, true, true)
}

#[tauri::command]
async fn preview_show(app: AppHandle) -> Result<(), String> {
    preview::closed_by_user(false);
    preview::show(&app, true)
}

#[tauri::command]
fn preview_state(app: AppHandle) -> preview::Snapshot {
    preview::snapshot(&app)
}

/// The chat's tips: what the active tab of the Anteprima shows (chat-tips.ts).
#[tauri::command]
async fn preview_page_kind(app: AppHandle) -> serde_json::Value {
    preview::page_kind(&app).await
}

/// Where the island draws the Anteprima's panel (island.ts); 0 wide = hidden.
#[tauri::command]
async fn preview_pane(app: AppHandle, x: f64, y: f64, w: f64, h: f64) {
    preview::pane(&app, x, y, w, h);
}

#[tauri::command]
async fn preview_hide(app: AppHandle) {
    preview::closed_by_user(true);
    preview::close_window(&app);
}

/// The preview's own button: in the island or in a window, saved and made again there.
#[tauri::command]
async fn preview_dock(app: AppHandle, docked: bool) -> Result<(), String> {
    agent::update_settings(&app, |s| {
        s.preview_docked = docked;
        s.chat_preview = true;
    })?;
    let settings = app.state::<Shared>().settings.lock().unwrap().clone();
    preview::settings_changed(&app, &settings);
    Ok(())
}

/// Impostazioni → Chrome (chrome.rs): Chrome installed, connected now, code saved.
#[tauri::command]
fn chrome_status() -> serde_json::Value {
    serde_json::json!({ "installed": chrome::chrome_exe().is_some(), "connected": chrome::connected(), "token": secrets::get(chrome::TOKEN_KEY).is_some() })
}

/// «Installa l'estensione»: its page on the Chrome Web Store, in Chrome.
#[tauri::command]
fn chrome_store() -> Result<(), String> {
    chrome::open_store()
}

/// «Prova il collegamento»: connects (Chrome shows its approval page without
/// the code); the number of tabs the user gave.
#[tauri::command]
async fn chrome_connect() -> Result<usize, String> {
    chrome::connect().await?;
    Ok(chrome::given_tabs().len())
}

/// «Dov'è il codice»: the extension's own page with the code to copy.
#[tauri::command]
fn chrome_manage() -> Result<(), String> {
    chrome::open_manage()
}

/// The island shows this conversation: the Anteprima shows its tabs.
#[tauri::command]
async fn preview_scope(app: AppHandle, sid: String) {
    preview::set_scope(&app, &sid);
}

#[tauri::command]
async fn preview_select(app: AppHandle, id: u32) {
    preview::select(&app, id);
}

#[tauri::command]
async fn preview_close(app: AppHandle, id: u32) {
    preview::close_tab(&app, id);
}

#[tauri::command]
async fn preview_layout(app: AppHandle, x: f64, y: f64, w: f64, h: f64, covered: bool) {
    preview::layout(&app, x, y, w, h, covered);
}

#[tauri::command]
async fn preview_nav(app: AppHandle, id: u32, action: String) -> Result<(), String> {
    preview::nav(&app, id, &action)
}

#[tauri::command]
async fn preview_view(app: AppHandle, preset: String, width: Option<u32>, height: Option<u32>, scheme: String, zoom: Option<String>) {
    preview::set_view(&app, &preset, width.unwrap_or(0), height.unwrap_or(0), &scheme, zoom.as_deref().unwrap_or(""));
}

#[tauri::command]
async fn preview_file(path: String) -> preview::FileView {
    tauri::async_runtime::spawn_blocking(move || preview::read_file(&path)).await.unwrap_or_default()
}

#[tauri::command]
fn preview_console(id: u32) -> Vec<preview::ConsoleLine> {
    preview::console(id)
}

#[tauri::command]
async fn preview_console_clear(app: AppHandle, id: u32) {
    preview::clear_console(&app, id);
}

#[tauri::command]
async fn preview_devtools(app: AppHandle, id: u32) -> Result<(), String> {
    preview::devtools(&app, id)
}

#[tauri::command]
async fn preview_servers() -> Vec<preview::Server> {
    tauri::async_runtime::spawn_blocking(preview::servers).await.unwrap_or_default()
}

// The passwords saved for the Anteprima's pages (logins.rs): the page gets the
// list without passwords; one leaves only towards the private clipboard.
#[tauri::command]
async fn logins_list() -> Result<serde_json::Value, String> {
    let b = logins::list()?;
    Ok(serde_json::json!({ "logins": b.logins, "never": b.never }))
}

#[tauri::command]
async fn logins_save(id: String, site: String, user: String, name: String, password: String) -> Result<(), String> {
    logins::save(&id, &site, &user, &name, &password)
}

#[tauri::command]
async fn logins_delete(id: String) -> Result<(), String> {
    logins::delete(&id)
}

#[tauri::command]
async fn logins_forgive(site: String) -> Result<(), String> {
    logins::forgive(&site)
}

#[tauri::command]
async fn logins_copy(id: String) -> Result<(), String> {
    logins::copy(&id).await
}

#[tauri::command]
async fn preview_offer_answer(app: AppHandle, id: u32, choice: String) -> Result<(), String> {
    logins::answer(&app, id, &choice)
}

/// «Apri fuori»: an address in the default browser, a file in its program.
#[tauri::command]
async fn preview_external(path_or_url: String, reveal: bool) -> Result<(), String> {
    if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") {
        open_url_now(&path_or_url);
        return Ok(());
    }
    // Off the main thread: a path on a server that does not answer waits there.
    tauri::async_runtime::spawn_blocking(move || {
        let p = std::path::PathBuf::from(&path_or_url);
        if reveal {
            reveal_in_explorer(&p).map(|_| ()).map_err(|e| e.to_string())
        } else {
            actions::shell_open(&path_or_url).map_err(|_| i18n::tf("Non riesco ad aprire «{p}».", &[("p", &path_or_url)]))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The flows window (src/flows/, docs/flussi.md): made the first time it is
/// opened, then hidden on close like the others. `id` = the flow to show.
#[tauri::command]
async fn open_flows_window(app: AppHandle, id: Option<String>) -> Result<(), String> {
    let id = id.unwrap_or_default();
    if let Some(win) = app.get_webview_window(FLOWS_LABEL) {
        shown_count(FLOWS_LABEL, true);
        webview_memory::set_asleep(&win, false);
        // In front of Impostazioni, which is topmost while focused.
        island::keep_settings_above(&app, false);
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("flows-open", id);
        return Ok(());
    }
    // The page asks for it once loaded (flow_pending): a query in the URL does
    // not survive the app:// scheme of the release build.
    *PENDING_FLOW.lock().unwrap() = id;
    let url = page_url(&app, "flussi.html");
    island::keep_settings_above(&app, false);
    let mut builder = WebviewWindowBuilder::new(&app, FLOWS_LABEL, url);
    if let Some(Some(dir)) = WEBVIEW_DIR.get() {
        builder = builder.data_directory(dir.clone());
    }
    let win = builder
        .additional_browser_args(BROWSER_ARGS)
        .title(i18n::t("Flussi — EasyIsland"))
        // Blocks are dragged inside the page: Tauri must not take the drag.
        .disable_drag_drop_handler()
        .theme(Some(tauri::Theme::Dark))
        .inner_size(1240.0, 800.0)
        .min_inner_size(900.0, 560.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    taskwin::own_window(&win);
    let hidden = win.clone();
    let handle = app.clone();
    win.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            hide_after_fx(&handle, &hidden);
        }
    });
    Ok(())
}

/// How many times each window was shown: a closing still waiting in
/// [`hide_after_fx`] does not hide a window shown again meanwhile.
static SHOWN: std::sync::Mutex<Vec<(String, u64)>> = std::sync::Mutex::new(Vec::new());

fn shown_count(label: &str, bump: bool) -> u64 {
    let mut list = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|(l, _)| l == label) {
        list.push((label.to_string(), 0));
    }
    let entry = list.iter_mut().find(|(l, _)| l == label).map(|(_, n)| n);
    match entry {
        Some(n) => {
            *n += u64::from(bump);
            *n
        }
        None => 0,
    }
}

/// Closing Impostazioni, Memoria or Flussi: the page plays its closing
/// (motion.ts `watchWindow`, «Animazioni» in Aspetto → Tema) for 300 ms, then
/// the window hides and its page sleeps. With «Spente», at once.
fn hide_after_fx(app: &AppHandle, win: &tauri::WebviewWindow) {
    let quick = app.try_state::<Shared>().is_none_or(|s| s.settings.lock().map(|s| s.animations == "spente").unwrap_or(true));
    if quick {
        let _ = win.hide();
        webview_memory::set_asleep(win, true);
        return;
    }
    let label = win.label().to_string();
    let shown = shown_count(&label, false);
    // The label too: every page hears it, only this one plays its closing.
    let _ = win.emit_to(label.as_str(), "window-closing", label.clone());
    let win = win.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        if shown_count(&label, false) == shown {
            let _ = win.hide();
            webview_memory::set_asleep(&win, true);
        }
    });
}

static PENDING_FLOW: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The flow the window was opened for, once.
#[tauri::command]
fn flow_pending() -> String {
    std::mem::take(&mut *PENDING_FLOW.lock().unwrap())
}

/// The flows window saves one flow at a time (never the whole settings, so it
/// cannot undo what another window changed). Returns what is still missing for
/// it to run, "" when it is complete.
#[tauri::command]
fn flow_save(app: AppHandle, flow: serde_json::Value) -> Result<String, String> {
    let auto: automations::Automation = serde_json::from_value(flow).map_err(|e| e.to_string())?;
    if auto.id.trim().is_empty() || auto.id.len() > 40 {
        return Err(i18n::t("Flusso senza id.").into());
    }
    let value = serde_json::to_value(&auto).map_err(|e| e.to_string())?;
    let missing = {
        let shared = app.state::<Shared>();
        let s = shared.settings.lock().unwrap();
        automations::validate(&value, &s).err().unwrap_or_default()
    };
    agent::update_settings(&app, |s| {
        match s.automations.iter_mut().find(|a| a.get("id").and_then(serde_json::Value::as_str) == Some(auto.id.as_str())) {
            Some(slot) => *slot = value.clone(),
            None => s.automations.push(value.clone()),
        }
    })?;
    Ok(missing)
}

#[tauri::command]
fn flow_delete(app: AppHandle, id: String) -> Result<(), String> {
    agent::update_settings(&app, |s| s.automations.retain(|a| a.get("id").and_then(serde_json::Value::as_str) != Some(id.as_str())))
}

/// "Descrivilo a parole": the request goes to the island's chat, which builds
/// the flow with create_automation (preview, Consenti / Nega).
#[tauri::command]
fn flow_ask_chat(app: AppHandle, text: String) {
    let text: String = text.trim().chars().take(2000).collect();
    if text.is_empty() {
        return;
    }
    let prompt = i18n::tf("Crea un flusso di EasyIsland (create_automation) per questo: {text}", &[("text", &text)]);
    let _ = app.emit_to(island::WINDOW_LABEL, "automation-ask", prompt);
}

/// The memory window (src/memory/), made hidden at launch for the same reason
/// as the settings one, asleep until it is opened; closing it hides it.
fn create_memory_window(app: &AppHandle, data_dir: Option<&std::path::Path>) {
    let mut builder = WebviewWindowBuilder::new(app, MEMORY_LABEL, page_url(app, "memoria.html"));
    if let Some(dir) = data_dir {
        builder = builder.data_directory(dir.to_path_buf());
    }
    match builder
        .additional_browser_args(BROWSER_ARGS)
        .title(i18n::t("Memoria — EasyIsland"))
        // Dropped files reach the page (src/memory/main.ts), not Tauri.
        .disable_drag_drop_handler()
        .theme(Some(tauri::Theme::Dark))
        .inner_size(1180.0, 760.0)
        .min_inner_size(720.0, 480.0)
        .resizable(true)
        .visible(false)
        .center()
        .build()
    {
        Ok(win) => {
            taskwin::own_window(&win);
            let hidden = win.clone();
            let handle = app.clone();
            win.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    hide_after_fx(&handle, &hidden);
                }
            });
        }
        Err(err) => log::line(format!("memory window failed: {err}")),
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(10));
        if let Some(win) = handle.get_webview_window(MEMORY_LABEL) {
            if !win.is_visible().unwrap_or(true) {
                webview_memory::set_asleep(&win, true);
            }
        }
    });
}

pub fn show_memory_window(app: &AppHandle) {
    let Some(win) = app.get_webview_window(MEMORY_LABEL) else {
        log::line("memory window missing");
        return;
    };
    shown_count(MEMORY_LABEL, true);
    webview_memory::set_asleep(&win, false);
    // Opened from Impostazioni: that window is topmost while it has the focus
    // (island::keep_settings_above) and would stay in front of this one.
    island::keep_settings_above(app, false);
    let _ = win.unminimize();
    // Every opening is maximized (the map wants the whole screen); while it is
    // already open, a size the user chose stays.
    if !win.is_visible().unwrap_or(false) {
        let _ = win.maximize();
    }
    let _ = win.show();
    let _ = win.set_focus();
    let _ = win.emit("memory-refresh", ());
}

pub fn show_settings_window(app: &AppHandle) {
    let Some(win) = app.get_webview_window("settings") else {
        log::line("settings window missing");
        return;
    };
    shown_count("settings", true);
    webview_memory::set_asleep(&win, false);
    let _ = win.unminimize();
    let _ = win.show();
    let _ = win.set_focus();
}

/// Windows' accent colour for the "windows" style: the shade Windows itself uses
/// on dark backgrounds (AccentPalette's light 2), else the DWM accent; `None`
/// when neither can be read (the page keeps its own blue).
#[tauri::command]
fn system_accent() -> Option<String> {
    use probes::reg::{Key, HKEY_CURRENT_USER};
    let hex = |r: u8, g: u8, b: u8| format!("#{r:02x}{g:02x}{b:02x}");
    if let Some(p) = Key::open(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent")
        .and_then(|k| k.binary("AccentPalette"))
    {
        // Eight RGBA entries: light 3, light 2, light 1, base, dark 1…
        if let Some(&[r, g, b]) = p.get(4..7) {
            return Some(hex(r, g, b));
        }
    }
    let v = Key::open(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\DWM")?.qword("AccentColor")? as u32;
    // 0xAABBGGRR.
    Some(hex(v as u8, (v >> 8) as u8, (v >> 16) as u8))
}

/// Windows' app mode for «Modalità: automatica» (Impostazioni → Aspetto): true when
/// apps are set to light. Read from the registry because the settings window is
/// created dark, so its prefers-color-scheme always says dark.
#[tauri::command]
fn system_light() -> bool {
    use probes::reg::{Key, HKEY_CURRENT_USER};
    Key::open(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.qword("AppsUseLightTheme"))
        .is_some_and(|v| v != 0)
}

/// Impostazioni → Aspetto → Font: the font families installed in Windows (GDI's
/// list, vertical «@» faces left out), sorted.
#[tauri::command]
fn system_fonts() -> Vec<String> {
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::Graphics::Gdi::{EnumFontFamiliesExW, GetDC, ReleaseDC, DEFAULT_CHARSET, LOGFONTW, TEXTMETRICW};
    unsafe extern "system" fn each(lf: *const LOGFONTW, _tm: *const TEXTMETRICW, _kind: u32, data: LPARAM) -> i32 {
        // SAFETY: GDI hands a valid LOGFONTW; `data` is the set below, alive for the call.
        let (lf, set) = unsafe { (&*lf, &mut *(data.0 as *mut std::collections::BTreeSet<String>)) };
        let end = lf.lfFaceName.iter().position(|c| *c == 0).unwrap_or(lf.lfFaceName.len());
        let name = String::from_utf16_lossy(lf.lfFaceName.get(..end).unwrap_or(&[]));
        if !name.is_empty() && !name.starts_with('@') {
            set.insert(name);
        }
        1
    }
    let mut set = std::collections::BTreeSet::<String>::new();
    let lf = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
    unsafe {
        let dc = GetDC(None);
        EnumFontFamiliesExW(dc, &lf, Some(each), LPARAM(&mut set as *mut _ as isize), 0);
        ReleaseDC(None, dc);
    }
    set.into_iter().collect()
}

/// The calling window's title bar, light or dark, with the page's scheme.
#[tauri::command]
fn set_window_light(window: tauri::WebviewWindow, light: bool) {
    let _ = window.set_theme(Some(if light { tauri::Theme::Light } else { tauri::Theme::Dark }));
}

/// Impostazioni → Flussi and the island: every task (tasks.rs).
#[tauri::command]
fn tasks_list() -> Vec<tasks::Task> {
    tasks::list()
}

/// A new task from the settings or the chat's «/compito».
#[tauri::command]
fn task_new(app: AppHandle, title: String, goal: String, when: Option<String>, engine: Option<String>, model: Option<String>, helpers: Option<Vec<String>>) -> Result<tasks::Task, String> {
    let task = tasks::create(&app, &title, &goal, when.as_deref().unwrap_or_default(), engine.as_deref().unwrap_or_default())?;
    if model.is_some() || helpers.is_some() {
        tasks::set_engines(&app, &task.id, &task.engine, model.as_deref().unwrap_or_default(), &helpers.unwrap_or_default())?;
    }
    Ok(tasks::get(&task.id).unwrap_or(task))
}

/// Avvia, Pausa, Riprendi, Ferma, Elimina.
#[tauri::command]
fn task_control(app: AppHandle, id: String, action: String) -> Result<(), String> {
    tasks::control(&app, &id, &action)
}

/// The answer to a task's question, given later than its card.
#[tauri::command]
fn task_answer(app: AppHandle, id: String, text: String) -> Result<(), String> {
    tasks::answer(&app, &id, &text)
}

/// Integrazioni personali (custom.rs): every description.
#[tauri::command]
fn customs_list() -> Vec<custom::Custom> {
    custom::list()
}

/// Impostazioni: a description changed by hand (its JSON) or switched on/off.
#[tauri::command]
fn custom_save(app: AppHandle, definition: custom::Custom) -> Result<custom::Custom, String> {
    custom::save(&app, definition, false)
}

#[tauri::command]
fn custom_delete(app: AppHandle, id: String) -> Result<(), String> {
    custom::delete(&app, &id)
}

#[tauri::command]
fn custom_records(id: String) -> Vec<custom::Record> {
    custom::records(&id)
}

#[tauri::command]
fn custom_record_save(app: AppHandle, id: String, record: String, values: serde_json::Map<String, serde_json::Value>) -> Result<custom::Record, String> {
    custom::save_record(&app, &id, &record, values)
}

#[tauri::command]
fn custom_record_delete(app: AppHandle, id: String, record: String) -> Result<(), String> {
    custom::delete_record(&app, &id, &record)
}

/// «Schede condivise con il gruppo» in Impostazioni.
#[tauri::command]
fn custom_set_shared(app: AppHandle, id: String, on: bool) -> Result<custom::Custom, String> {
    custom::set_shared(&app, &id, on)
}

/// The author opens or closes a shared page to the group's changes.
#[tauri::command]
async fn easymemory_set_open(id: String, open: bool) -> Result<(), String> {
    easymemory_condivisa::set_open(&id, open).await
}

/// A collaborator's open page changed in the memory window.
#[tauri::command]
async fn easymemory_group_save(row: String, testo: String) -> Result<(), String> {
    easymemory_condivisa::group_save(&row, &testo).await
}

/// The records of every integration about something (the memory window's page panel).
#[tauri::command]
async fn custom_about(query: String) -> (Vec<custom::Found>, usize) {
    tauri::async_runtime::spawn_blocking(move || custom::about(&query, 30)).await.unwrap_or_default()
}

/// An integration in its own window, from another window (the memory's page panel).
#[tauri::command]
fn custom_open_window(app: AppHandle, id: String) {
    if custom::valid_id(&id) {
        let _ = app.emit_to("main", "hotkey", format!("integrazione:custom:{id}"));
    }
}

/// A shared integration's state: last round, waiting, «da sistemare».
#[tauri::command]
fn custom_shared_status(id: String) -> easymemory_schede::Status {
    easymemory_schede::status(&id)
}

#[tauri::command]
async fn custom_shared_versions(id: String, record: String) -> Result<Vec<serde_json::Value>, String> {
    easymemory_schede::versions(&id, &record).await
}

#[tauri::command]
async fn custom_shared_removed(id: String) -> Result<Vec<serde_json::Value>, String> {
    easymemory_schede::removed(&id).await
}

#[tauri::command]
async fn custom_shared_check(id: String) -> Result<serde_json::Value, String> {
    easymemory_schede::check(&id).await
}

/// A deleted record or an older version put back, for everyone (a click).
#[tauri::command]
fn custom_shared_restore(app: AppHandle, id: String, record: String, values: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    easymemory_schede::restore(&app, &id, &record, values)
}

/// A record «da sistemare»: the values picked per field.
#[tauri::command]
fn custom_resolve_clash(app: AppHandle, id: String, record: String, picked: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    custom::resolve_clash(&app, &id, &record, picked)
}

/// A record's document (filled by the island) into the Vassoio.
#[tauri::command]
async fn custom_document(name: String, ext: String, text: String, file: String, folder: String) -> Result<files::DroppedFile, String> {
    tauri::async_runtime::spawn_blocking(move || custom::document(&name, &ext, &text, &file, &folder)).await.map_err(|e| e.to_string())?
}

/// Async: the hidden window that prints is created from here, never on the main thread.
#[tauri::command]
async fn custom_pdf(app: AppHandle, name: String, html: String, file: String, folder: String) -> Result<files::DroppedFile, String> {
    custom::pdf(&app, &name, &html, &file, &folder).await
}

#[tauri::command]
fn custom_asset(id: String, name: String) -> Result<String, String> {
    custom::asset(&id, &name)
}

/// «Anteprima» in the card: the numbers the next record would get, not taken.
#[tauri::command]
fn custom_counters(id: String) -> serde_json::Map<String, serde_json::Value> {
    custom::next_counters(&id)
}

/// «Anteprima» in the card: the page in a temp file, for the Anteprima window.
#[tauri::command]
fn custom_preview_file(id: String, html: String) -> Result<String, String> {
    custom::preview_file(&id, &html).map(|p| p.display().to_string())
}

/// The island's answer to a request of a page shown in the Anteprima (custom_view.rs).
#[tauri::command]
fn custom_page_relay_done(req: String, ok: bool, value: serde_json::Value, error: String) {
    custom_view::relay_done(&req, ok, value, error);
}

/// The page the island made for the chat's `custom_preview`.
#[tauri::command]
fn custom_preview_done(req: String, html: String, text: String) {
    custom::preview_done(&req, html, text);
}

/// An integration's "http" action: its call, {{campi}} filled by the island, keys put in here.
#[tauri::command]
async fn custom_http(id: String, method: String, url: String, headers: serde_json::Map<String, serde_json::Value>, body: String) -> Result<custom::Reply, String> {
    custom::http(&id, &method, &url, &headers, &body).await
}

/// The page of an integration (custom_page_api.rs): a question to the chat's engine, answer back.
#[tauri::command]
async fn custom_page_ask(app: AppHandle, id: String, question: String, context: serde_json::Value) -> Result<String, String> {
    custom_page_api::ask(&app, &id, &question, &context).await
}

/// A tool of the chat from a page: the read-only at once, the rest after Consenti / Nega.
#[tauri::command]
async fn custom_page_tool(app: AppHandle, id: String, name: String, args: serde_json::Value) -> Result<String, String> {
    custom_page_api::tool(&app, &id, &name, &args).await
}

#[tauri::command]
async fn custom_page_query(id: String, opts: serde_json::Value) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || custom_page_api::query(&id, &opts)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn custom_page_integrations() -> serde_json::Value {
    custom_page_api::integrations()
}

/// Files to collaborators through easymemory (easymemory_file.rs).
#[tauri::command]
async fn easymemory_files() -> Result<serde_json::Value, String> {
    easymemory_file::list().await
}

/// Sends files; each goes on in the background, `easymemory-file` tells how it goes.
#[tauri::command]
async fn easymemory_file_send(app: AppHandle, paths: Vec<String>, to: Vec<String>, note: String) -> Result<(), String> {
    if paths.is_empty() || to.is_empty() {
        return Err(i18n::t("Scegli il file e a chi inviarlo.").into());
    }
    if easymemory::connected().is_none() {
        return Err(i18n::t("Questo PC non è collegato a easymemory: collegalo in Impostazioni → Condivisione.").into());
    }
    for p in paths {
        let (app, to, note) = (app.clone(), to.clone(), note.clone());
        tauri::async_runtime::spawn(async move {
            let name = std::path::Path::new(&p).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            match easymemory_file::send(&app, &p, &to, &note).await {
                Ok(_) => automations::notice(&app, &i18n::t("File inviato"), &i18n::tf("«{name}» è arrivato a easymemory: lo ricevono appena accendono EasyIsland.", &[("name", &name)]), "ok"),
                Err(e) => automations::notice(&app, &i18n::tf("«{name}» non inviato", &[("name", &name)]), &e, "error"),
            }
        });
    }
    Ok(())
}

/// Impostazioni → Generale: «EasyIsland» in Explorer's right-click menu (shell_menu.rs).
#[tauri::command]
async fn shell_menu_status() -> shell_menu::Status {
    shell_menu::status().await
}

#[tauri::command]
async fn shell_menu_set(on: bool) -> Result<shell_menu::Status, String> {
    shell_menu::set(on).await
}

/// What the menu asked for: ("chiedi" | "invia", paths), once.
#[tauri::command]
fn shell_menu_take() -> Option<(String, Vec<String>)> {
    shell_menu::take()
}

#[tauri::command]
async fn easymemory_file_take(app: AppHandle, id: String) -> Result<String, String> {
    easymemory_file::take_id(&app, &id).await
}

#[tauri::command]
async fn easymemory_file_remove(id: String) -> Result<(), String> {
    easymemory_file::remove(&id).await
}

/// «Invia un file…»: any file of the PC.
#[tauri::command]
async fn easymemory_file_pick() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| crate::workdir::pick_paths_titled(false, &i18n::t("Scegli i file da inviare"))).await.map_err(|e| e.to_string())?
}

/// Impostazioni → Integrazioni → «Importa un artefatto» (artifacts.rs).
#[tauri::command]
async fn artifact_scan(app: AppHandle) -> Vec<artifacts::Found> {
    tauri::async_runtime::spawn_blocking(move || artifacts::scan(&app)).await.unwrap_or_default()
}

#[tauri::command]
fn artifact_read(path: String) -> Result<serde_json::Value, String> {
    let (source, kind, title) = artifacts::read(&path)?;
    let analysis = artifacts::analyse(&kind, &source, &title);
    Ok(serde_json::json!({ "source": source, "kind": kind, "title": title, "analysis": analysis }))
}

#[tauri::command]
fn artifact_analyse(source: String, kind: String, name: String) -> artifacts::Analysis {
    let kind = if kind == "html" || kind == "jsx" { kind } else { artifacts::kind_of("", &source) };
    let title = if name.trim().is_empty() { artifacts::title_of(&kind, &source, "") } else { name };
    artifacts::analyse(&kind, &source, &title)
}

#[tauri::command]
fn artifact_preview(source: String, kind: String, title: String) -> Result<String, String> {
    artifacts::set_preview(&kind, &source, &title)
}

#[tauri::command]
fn artifact_import(app: AppHandle, source: String, kind: String, name: String, icon: String, from: String) -> Result<custom::Custom, String> {
    artifacts::import(&app, &kind, &source, &name, &icon, &from)
}

/// A page made from an artifact keeps a value (window.storage, localStorage).
#[tauri::command]
fn artifact_keep(app: AppHandle, id: String, key: String, value: Option<String>) -> Result<(), String> {
    artifacts::keep(&app, &id, &key, value.as_deref())
}

/// «Scegli un file…»: an .html, .jsx or .tsx.
#[tauri::command]
async fn artifact_pick() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let exts: Vec<String> = ["html", "htm", "jsx", "tsx"].iter().map(|s| s.to_string()).collect();
        crate::workdir::pick_file_of(&i18n::t("Scegli un artefatto"), &i18n::t("Artefatti"), &exts).map(|v| v.into_iter().next())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn custom_page_pick(accept: Vec<String>) -> Result<Option<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(move || custom_page_api::pick_file(&accept)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn custom_page_save(name: String, text: Option<String>, bytes: Option<Vec<u8>>) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || custom_page_api::save_file(&name, text.as_deref(), bytes)).await.map_err(|e| e.to_string())?
}

/// «Versioni…» of an integration: those kept before each change, and one back.
#[tauri::command]
fn custom_versions(id: String) -> Vec<serde_json::Value> {
    custom_page_api::versions(&id)
}

#[tauri::command]
fn custom_restore(app: AppHandle, id: String, stamp: String) -> Result<(), String> {
    custom_page_api::restore(&app, &id, &stamp)
}

/// A source read now ("Aggiorna" in the card).
#[tauri::command]
async fn custom_fetch(id: String, source: String) -> Result<custom::Reply, String> {
    custom::fetch(&id, &source).await
}

/// A file answered by a service kept (folder and/or Vassoio): the path of the copy.
#[tauri::command]
async fn custom_keep(path: String, filename: String, folder: String, tray: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || custom::keep(&path, &filename, &folder, tray)).await.map_err(|e| e.to_string())?
}

/// The viewer of a file in a card: its bytes (pictures, audio, video, PDF).
#[tauri::command]
async fn file_bytes(path: String) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || files::viewer_bytes(&path)).await.map_err(|e| e.to_string())?.map(tauri::ipc::Response::new)
}

/// The viewer of a file in a card: its text (text files, Word).
#[tauri::command]
async fn file_text(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || files::viewer_text(&path)).await.map_err(|e| e.to_string())?
}

/// «Compila con l'IA»: the fields read from a pasted text.
#[tauri::command]
async fn custom_fill(app: AppHandle, id: String, text: String) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    custom::fill(&app, &id, &text).await
}

/// "Copia" of a record: its document as text on the clipboard.
#[tauri::command]
async fn custom_copy(text: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || actions::set_clipboard_text(&text)).await.map_err(|e| e.to_string())?.map(|_| ())
}

/// "Aggiungi a Notion": the record as a row, its fields' labels as the properties.
#[tauri::command]
async fn custom_to_notion(database: String, properties: serde_json::Value) -> Result<String, String> {
    notion_tools::add_row(&database, &properties).await
}

/// Abilità (skills.rs): the list, for Impostazioni and the chat's «/commands».
#[tauri::command]
fn skills_list() -> Vec<skills::Skill> {
    skills::list()
}

/// Saves a skill from Impostazioni; `old` = the id it had.
#[tauri::command]
fn skill_save(name: String, description: String, engine: String, tools: Vec<String>, body: String, old: String) -> Result<skills::Skill, String> {
    skills::save(&skills::Skill { id: String::new(), name, description, engine, tools, body }, &old)
}

#[tauri::command]
fn skill_delete(id: String) -> Result<(), String> {
    skills::delete(&id)
}

/// The skills' folder in Explorer.
#[tauri::command]
fn skills_open() -> Result<(), String> {
    std::fs::create_dir_all(skills::dir()).map_err(|e| e.to_string())?;
    Command::new("explorer").arg(skills::dir()).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Abilità → «Importa…» (skillimport.rs): "files", "folder" or "claude" (Claude Code's
/// agents and skills) → what they would become; None when the dialog is cancelled.
#[tauri::command]
async fn skills_import_scan(from: String) -> Result<Option<skillimport::Scan>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let paths = match from.as_str() {
            "claude" => {
                let dirs = skillimport::claude_code_dirs();
                if dirs.is_empty() {
                    return Err(t("Nessun agente né skill di Claude Code in %USERPROFILE%\\.claude.").into());
                }
                dirs
            }
            "folder" => workdir::pick_paths_titled(true, t("Cartelle da cui importare le abilità"))?,
            _ => workdir::pick_paths_titled(false, t("File da importare come abilità"))?,
        };
        Ok((!paths.is_empty()).then(|| skillimport::scan(&paths)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// «Importa N abilità»: only what the user ticked, after the list.
#[tauri::command]
fn skills_import(picks: Vec<skillimport::Pick>) -> skillimport::Report {
    skillimport::import(&picks)
}

/// «Adatta con …»: one skill rewritten by an engine, shown before it is saved.
#[tauri::command]
async fn skill_adapt(app: AppHandle, name: String, description: String, body: String, engine: String) -> Result<skillimport::Pick, String> {
    let chat = claude::Chat::plain();
    let engine = Some(engine).filter(|e| !e.trim().is_empty());
    let opencode = engine.as_deref() == Some("opencode");
    let reply = chat_turn(&app, &chat, skillimport::adapt_prompt(&name, &description, &body), None, engine, None, false, Channel::Helper, &|_| {}).await;
    if opencode {
        opencode::forget(chat.cli_session());
    }
    skillimport::adapted(&reply?.text, &name, &description)
}

/// What a skill's «/command» sends to the chat.
#[tauri::command]
fn skill_prompt(id: String, arg: String) -> Result<String, String> {
    skills::find(&id).map(|s| skills::as_prompt(&s, &arg)).ok_or_else(|| t("Abilità non trovata.").into())
}

/// The engines and whether each can answer now (Impostazioni → Flussi).
#[tauri::command]
fn engines_ready(app: AppHandle) -> Vec<(String, String, bool)> {
    telegram::engines(&app).into_iter().map(|(id, name, ok)| (id.to_string(), name, ok)).collect()
}

/// Engine, model and helpers of a task that is not running.
#[tauri::command]
fn task_set_engines(app: AppHandle, id: String, engine: String, model: String, helpers: Vec<String>) -> Result<(), String> {
    tasks::set_engines(&app, &id, &engine, &model, &helpers)
}

/// What a task may do without asking (permits.rs).
#[tauri::command]
fn task_set_may(app: AppHandle, id: String, may: Vec<String>) -> Result<(), String> {
    tasks::set_may(&app, &id, &may)
}

/// «Consenti sempre» on a card, or taken away in Impostazioni → Chat.
#[tauri::command]
fn tools_allow(app: AppHandle, tool: String, on: bool) -> Result<(), String> {
    permits::allow(&app, &tool, on)
}

/// The reversible tools (hook/src/tool_list.rs), for the settings and the cards.
#[tauri::command]
fn tools_reversible() -> Vec<&'static str> {
    claude::tool_list::REVERSIBLE.to_vec()
}

/// «Cosa ho fatto», the newest first.
#[tauri::command]
fn did_list() -> Vec<permits::Done> {
    permits::list()
}

#[tauri::command]
async fn did_undo(app: AppHandle, id: String) -> Result<(), String> {
    permits::undo(&app, &id).await
}

/// Impostazioni → Flussi → Battito: every `minutes` (0 = off).
#[tauri::command]
fn heartbeat_set(app: AppHandle, minutes: u32) -> Result<(), String> {
    tasks::set_heartbeat(&app, minutes).map(|_| ())
}

/// Impostazioni → Flussi → Battito: the weekly recap of the memory (tasks.rs).
#[tauri::command]
fn week_set(app: AppHandle, on: bool) -> Result<(), String> {
    tasks::set_week(&app, on)
}

/// Impostazioni → Chat → Memoria: the evening digest (tasks.rs).
#[tauri::command]
fn digest_set(app: AppHandle, on: bool) -> Result<(), String> {
    tasks::set_digest(&app, on)
}

/// BATTITO.md in its editor (made the first time).
#[tauri::command]
fn heartbeat_open() -> Result<(), String> {
    let path = tasks::ensure_heartbeat_file()?;
    Command::new("explorer").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// The task's log (its .md).
#[tauri::command]
fn task_log(id: String) -> String {
    tasks::log_text(&id)
}

/// The island compact (low) or open (normal): WebView2's memory target (webview_memory.rs).
#[tauri::command]
fn webview_memory_low(app: AppHandle, low: bool) {
    if let Some(page) = island::page(&app) {
        webview_memory::set_low(&page, low);
    }
}

#[tauri::command]
fn open_settings_window(app: AppHandle) {
    show_settings_window(&app);
}

/// «Personalizza la barra» (Edoardo, 21 Nov 2026): its window and the fixed
/// bar talk through here. `to` = "bar": the mode on or off and its words;
/// `to` = "editor": what the bar asks (move, remove, an element's options,
/// done), applied and saved by the window's page. Only these two windows.
#[tauri::command]
fn bar_edit_relay(app: AppHandle, to: String, payload: serde_json::Value) {
    use tauri::Emitter;
    let _ = match to.as_str() {
        "bar" => app.emit_to(CHARACTER_LABEL, "bar-edit", payload),
        "editor" => app.emit_to(BAR_EDITOR_LABEL, "bar-edit-reply", payload),
        _ => Ok(()),
    };
}

pub const BAR_EDITOR_LABEL: &str = "barra";

/// Programs, shortcuts, files or folders dragged onto the fixed bar: each a
/// quick action «apri» with its own icon (thumbs::program_icon), put in the
/// bar where it was let go (before `before`, in `area`) or inside the folder
/// `folder`. One already there is not added twice. Saved like any change.
#[tauri::command]
async fn bar_pin(app: AppHandle, paths: Vec<String>, area: String, before: Option<String>, folder: Option<String>) -> usize {
    let paths: Vec<String> = paths.into_iter().filter(|p| std::path::Path::new(p).exists()).take(20).collect();
    if paths.is_empty() {
        return 0;
    }
    let icons: Vec<Option<String>> = {
        let list = paths.clone();
        tauri::async_runtime::spawn_blocking(move || list.iter().map(|p| thumbs::program_icon(p)).collect()).await.unwrap_or_default()
    };
    // With «App» in the bar, programs and their shortcuts go among its apps.
    let paths = barapps::pin_dropped(&app, paths);
    if paths.is_empty() {
        return 1;
    }
    let Some(shared) = app.try_state::<Shared>() else { return 0 };
    let mut s = shared.settings.lock().unwrap().clone();
    let key_of = |v: &serde_json::Value| {
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or_default();
        let uid = v.get("uid").and_then(|x| x.as_str()).unwrap_or_default();
        if (id.starts_with("sys:") || id == "folder") && !uid.is_empty() { format!("{id}#{uid}") } else { id.to_string() }
    };
    let area = if area == "start" || area == "end" { area } else { "center".to_string() };
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let mut added = 0;
    for (i, path) in paths.iter().enumerate() {
        // The same program already pinned: its action again, not a copy.
        let existing = s.actions.iter().find(|a| {
            a.get("kind").and_then(|x| x.as_str()) == Some("app") && a.get("target").and_then(|x| x.as_str()).is_some_and(|t| t.eq_ignore_ascii_case(path))
        }).and_then(|a| a.get("id").and_then(|x| x.as_str()).map(str::to_string));
        let id = match existing {
            Some(id) => id,
            None => {
                let id = format!("pin{stamp}{i}");
                let name = std::path::Path::new(path).file_stem().and_then(|n| n.to_str()).unwrap_or("App").to_string();
                s.actions.push(serde_json::json!({
                    "id": id, "name": name, "icon": icons.get(i).cloned().flatten().unwrap_or_else(|| "i:bolt".into()),
                    "color": "", "kind": "app", "target": path, "args": "", "script": "", "shell": "powershell",
                    "prompt": "", "input": "none", "confirm": false, "hotkey": "",
                }));
                id
            }
        };
        let item_id = format!("action:{id}");
        let in_bar = s.fixed_bar_items.iter().any(|x| key_of(x) == item_id)
            || s.fixed_bar_items.iter().any(|x| x.get("children").and_then(|c| c.as_array()).is_some_and(|c| c.iter().any(|y| key_of(y) == item_id)));
        if in_bar {
            continue;
        }
        let item = serde_json::json!({ "id": item_id, "area": area, "show": "icon" });
        let folder_at = folder.as_deref().filter(|f| !f.is_empty()).and_then(|f| s.fixed_bar_items.iter().position(|x| key_of(x) == f));
        if let Some(fi) = folder_at {
            if let Some(obj) = s.fixed_bar_items.get_mut(fi).and_then(|x| x.as_object_mut()) {
                let children = obj.entry("children").or_insert_with(|| serde_json::json!([]));
                if let Some(list) = children.as_array_mut() {
                    list.push(item);
                }
            }
        } else {
            let at = before.as_deref().and_then(|b| s.fixed_bar_items.iter().position(|x| key_of(x) == b));
            let at = at.unwrap_or_else(|| {
                s.fixed_bar_items.iter().rposition(|x| x.get("area").and_then(|a| a.as_str()) == Some(area.as_str())).map(|p| p + 1).unwrap_or(s.fixed_bar_items.len())
            });
            s.fixed_bar_items.insert(at.min(s.fixed_bar_items.len()), item);
        }
        added += 1;
    }
    if added > 0 {
        log::line(format!("barra fissa: {added} programmi aggiunti trascinandoli"));
        apply_settings(&app, s);
    }
    added
}

/// The bar back to normal (its window hidden or closed).
fn bar_edit_off(app: &AppHandle) {
    use tauri::Emitter;
    let _ = app.emit_to(CHARACTER_LABEL, "bar-edit", serde_json::json!({ "on": false }));
}

/// «Personalizza la barra»: its window, made the first time (async: a window
/// made from a synchronous command blocked the main thread), always above the
/// others beside the bar; the bar in its customize mode while it is shown.
#[tauri::command]
async fn open_bar_editor(app: AppHandle) -> Result<(), String> {
    show_bar_editor(&app)
}

pub(crate) fn show_bar_editor(app: &AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    if let Some(win) = app.get_webview_window(BAR_EDITOR_LABEL) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("bar-editor-shown", ());
        return Ok(());
    }
    let mut builder = WebviewWindowBuilder::new(app, BAR_EDITOR_LABEL, page_url(app, "barra.html"));
    if let Some(Some(dir)) = WEBVIEW_DIR.get() {
        builder = builder.data_directory(dir.clone());
    }
    let (w, h) = (440.0, 640.0);
    let win = builder
        .additional_browser_args(BROWSER_ARGS)
        .title(i18n::t("Personalizza la barra — EasyIsland"))
        .theme(Some(tauri::Theme::Dark))
        .inner_size(w, h)
        .min_inner_size(380.0, 420.0)
        .resizable(true)
        .always_on_top(true)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;
    // On the right of the screen with the bar, just inside the room the bar leaves.
    let top = app.try_state::<Shared>().map(|s| s.settings.lock().unwrap().fixed_bar != "bottom").unwrap_or(true);
    if let Some(m) = app.get_webview_window(CHARACTER_LABEL).and_then(|c| c.current_monitor().ok().flatten()).or_else(|| win.primary_monitor().ok().flatten()) {
        let scale = m.scale_factor();
        let (mx, my) = (m.position().x as f64, m.position().y as f64);
        let (mw, mh) = (m.size().width as f64, m.size().height as f64);
        let x = mx + mw - (w + 24.0) * scale;
        let y = if top { my + 96.0 * scale } else { my + mh - (h + 120.0) * scale };
        let _ = win.set_position(tauri::PhysicalPosition::new(x.round() as i32, y.max(my).round() as i32));
    }
    taskwin::own_window(&win);
    let hidden = win.clone();
    let handle = app.clone();
    win.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hidden.hide();
            bar_edit_off(&handle);
        }
    });
    let _ = win.show();
    let _ = win.set_focus();
    Ok(())
}

/// «Fine»: the window hidden, the bar back to normal.
#[tauri::command]
fn close_bar_editor(app: AppHandle) {
    if let Some(win) = app.get_webview_window(BAR_EDITOR_LABEL) {
        let _ = win.hide();
    }
    bar_edit_off(&app);
}

/// The island's context menu: the settings on one page, with one entry open
/// ("integrazioni" + "integration_zammad"). The settings page takes it from the event.
#[tauri::command]
fn open_settings_at(app: AppHandle, page: String, item: Option<String>) {
    show_settings_window(&app);
    let _ = app.emit_to(SETTINGS_LABEL, "settings-goto", serde_json::json!({ "page": page, "item": item.unwrap_or_default() }));
}

pub fn run() {
    // The taskbar's guard and «give it back» run without the app (taskbar_hide.rs).
    if taskbar_hide::handle_args() {
        return;
    }
    // Started by `restart`: only starts EasyIsland again once the old run is gone.
    if relaunch_helper() {
        return;
    }
    jumplist::set_app_id();
    // The release build aborts on a panic (panic = "abort"): without this the
    // reason is lost and Windows only reports 0xc0000409.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::line(format!("panic: {info}"));
        default_hook(info);
    }));
    // An update or a crash can leave the old WebView2 holding the profile:
    // then this run uses a spare one (see webview_profile.rs).
    let webview_dir = webview_profile::free();
    // First launch after the rename: bring Coucou's settings and keys over.
    let _moved = legacy::migrate();
    // No settings yet: a new install, which starts as the Launcher (settings.rs).
    let first_run = !settings::settings_path().exists();
    let mut loaded = settings::load();
    i18n::set(&loaded.language);
    cc_memory::set_on(loaded.memory_claude_code);
    // Zammad's address and token, when a widget became the integration (schema 5).
    settings::apply_pending_secrets(&mut loaded);
    // Island or Launcher: fixed for this run (a change restarts the app).
    island::init_launcher(loaded.launcher);
    LAUNCHER_OPEN_AT_START.store(loaded.launcher_open_at_start, Ordering::Relaxed);
    log::line(format!("modalità: {}", if loaded.launcher { "Launcher" } else { "isola" }));
    // The Launcher of a new install: its icon on the desktop, as when it is chosen.
    if first_run && loaded.launcher {
        startmenu::desktop_icon();
    }
    let gate = Arc::new(PollGate::new());

    let launch_args: Vec<String> = std::env::args().skip(1).collect();
    if is_search_arg(&launch_args) || jumplist::requested(&launch_args).as_deref() == Some("search") {
        OPEN_SEARCH_ON_BOOT.store(true, Ordering::Relaxed);
    } else if let Some(what) = jumplist::requested(&launch_args).filter(|w| w != "open") {
        *LAUNCH_DO.lock().unwrap() = Some(what);
    }
    // Explorer's right-click menu with EasyIsland closed (shell_menu.rs): the island takes them once up.
    if let Some((kind, paths)) = shell_menu::args(&launch_args) {
        shell_menu::keep(kind, paths);
    }

    tauri::Builder::default()
        // An integration's own page (custom.rs `page_response`), in a sandboxed frame of the island.
        // Its page in the Anteprima too (custom_view.rs): the wrapper, and the page's
        // requests passed to the island, answered when the island has answered.
        .register_asynchronous_uri_scheme_protocol(custom::PAGE_SCHEME, |ctx, req, responder| {
            let path = req.uri().path().to_string();
            if custom_view::is_op(&path) {
                let app = ctx.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    responder.respond(custom_view::op_response(&app, req).await);
                });
            } else if custom_view::is_view(&path) {
                responder.respond(custom_view::view_response(&path));
            } else {
                responder.respond(custom::page_response(&path));
            }
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            // Explorer's right-click menu (shell_menu.rs): chat or send with those paths.
            if let Some((kind, paths)) = shell_menu::args(&argv) {
                if let Some(win) = island::window(app) {
                    let _ = win.unminimize();
                }
                if island::launcher() {
                    island::set_want_focus(true);
                }
                shell_menu::deliver(app, kind, paths);
            // `easyisland.exe /search` or `--search` or `--do search` opens the standalone search bar.
            } else if is_search_arg(&argv) || jumplist::requested(&argv).as_deref() == Some("search") {
                island::prepare_search_focus(app);
                let _ = app.emit_to(island::WINDOW_LABEL, "hotkey", "search");
            // `easyisland.exe --settings` opens the settings window (a shortcut can use it).
            } else if argv.iter().any(|a| a == "--settings") {
                show_settings_window(app);
            } else if let Some(what) = jumplist::requested(&argv).filter(|w| w != "open") {
                // An entry of the taskbar menu (jumplist.rs): handled like its hotkey.
                if let Some(win) = island::window(app) {
                    let _ = win.unminimize();
                }
                let _ = app.emit_to(island::WINDOW_LABEL, "hotkey", what);
            } else {
                // Minimized as an app: back on screen first.
                if let Some(win) = island::window(app) {
                    let _ = win.unminimize();
                }
                // The Launcher opened by the user (icon, Start, second start): it takes the keyboard.
                if island::launcher() {
                    island::set_want_focus(true);
                }
                let _ = app.emit_to(island::WINDOW_LABEL, "tray", "open".to_string());
            }
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![AUTOSTART_ARG])))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Shared {
            settings: Mutex::new(loaded.clone()),
            gate: gate.clone(),
        })
        .manage(Pending::default())
        .manage(Chats::default())
        .invoke_handler(tauri::generate_handler![
            boot,
            save_settings,
            system_accent,
            system_light,
            system_fonts,
            set_window_light,
            tasks_list,
            task_new,
            task_control,
            task_answer,
            task_log,
            task_set_engines,
            task_set_may,
            tools_allow,
            tools_reversible,
            did_list,
            did_undo,
            daily_ai_text,
            daily_ai_write,
            heartbeat_set,
            heartbeat_open,
            digest_set,
            week_set,
            skills_list,
            customs_list,
            island_layout::island_layout,
            island_layout::island_layout_undo,
            island_layout::island_layout_remove,
            island_layout::island_layout_versions,
            island_layout::island_folder,
            island_layout::island_layout_apply,
            island_layout::island_recent,
            custom_save,
            custom_delete,
            custom_records,
            custom_record_save,
            custom_record_delete,
            custom_set_shared,
            custom_resolve_clash,
            custom_shared_status,
            custom_about,
            easymemory_set_open,
            easymemory_group_save,
            custom_open_window,
            custom_shared_versions,
            custom_shared_removed,
            custom_shared_check,
            custom_shared_restore,
            custom_document,
            custom_pdf,
            custom_asset,
            custom_counters,
            custom_preview_file,
            custom_preview_done,
            custom_page_relay_done,
            custom_copy,
            custom_fill,
            custom_http,
            custom_page_ask,
            custom_page_tool,
            custom_page_query,
            custom_page_integrations,
            custom_page_pick,
            artifact_scan,
            easymemory_files,
            easymemory_file_send,
            easymemory_file_take,
            shell_menu_status,
            shell_menu_set,
            shell_menu_take,
            easymemory_file_remove,
            easymemory_file_pick,
            artifact_read,
            artifact_analyse,
            artifact_preview,
            artifact_import,
            artifact_keep,
            artifact_pick,
            custom_page_save,
            custom_versions,
            custom_restore,
            custom_fetch,
            custom_keep,
            file_bytes,
            file_text,
            custom_to_notion,
            skill_save,
            skill_delete,
            skills_open,
            skill_prompt,
            skills_import_scan,
            skills_import,
            skill_adapt,
            engines_ready,
            set_collapsed,
            drag_island,
            copy_pc_info,
            netconfig::network_adapters,
            netconfig::network_apply,
            netconfig::network_vlan,
            netconfig::network_ping,
            presence_state,
            notify_test,
            end_drag,
            set_expanded,
            set_island_rect,
            focus_window,
            show_island_menu,
            is_folder,
            reposition,
            set_panel_size,
            panel_limits,
            open_url,
            open_in_vscode,
            session_reply::session_reply,
            set_app_mode,
            vscode_installed,
            island_to_front,
            minimize_island,
            file_thumb,
            chat_picture,
            collect_load,
            memory_link,
            collect_save,
            collect_source,
            program_icon,
            site_icon,
            logo_save,
            logo_load,
            logo_clear,
            flash_if_behind,
            claude_cli::session_ask,
            open_file_in_vscode,
            chat_models,
            open_session,
            update_check,
            update_install,
            quit_app,
            hooks_status,
            hooks_preview,
            hooks_apply,
            approval_decision,
            approval_answers,
            approval_ack,
            approval_decline,
            log_line,
            chat_send,
            chat_stop,
            chat_mates,
            chat_history_mates,
            chat_close,
            chat_session_of,
            notion_map_status,
            recipes_count,
            recipes_forget,
            router_stats,
            chat_vote,
            local_model_status,
            local_model_download,
            local_model_cancel,
            local_model_delete,
            local_model_pick,
            local_model_stop,
            local_model_bench,
            chat_memory_tips,
            votes_stats,
            votes_check,
            votes_forget,
            router_forget,
            meaning_local_status,
            meaning_local_download,
            meaning_local_remove,
            chat_command_run,
            portals_list,
            portals_delete,
            portals_export,
            portals_import,
            notion_map_sync,
            chat_reset,
            chat_history_list,
            chat_history_open,
            chat_interrupted,
            chat_words,
            chat_claude_commands,
            terminal_open,
            terminal_shells,
            save_code_as,
            terminal_write,
            terminal_resize,
            terminal_close,
            preview_to_chat,
            chat_pull_request,
            chat_steer,
            chat_steer_waiting,
            chat_context_usage,
            chat_worktree,
            chat_files_since,
            chat_files_restore,
            chat_claude_sessions,
            chat_claude_session_import,
            chat_pick_folder,
            chat_folders,
            chat_branch,
            chat_history_delete,
            chat_history_clear,
            claude_cli_status,
            mcp_servers_configured,
            settings_export,
            settings_import,
            action_open_app,
            action_run_script,
            action_kill,
            clipboard_text,
            hotkey_failures,
            hotkeys_suspend,
            widget_test,
            widget_refresh,
            widget_results,
            ingest_file,
            chat_paste,
            chat_image_save,
            chat_recap,
            start_menu_sync,
            chat_attach,
            chat_pick,
            custom_accept_extensions,
            webview_memory_low,
            chat_fork,
            chat_alts,
            chat_switch,
            chat_persona,
            chat_transcribe,
            chat_dictate_windows,
            chat_dictation,
            chat_day_prompt,
            memory_info,
            memory_note,
            memory_open,
            memory_graph,
            memory_conflict_resolve,
            memory_group_entry,
            popout_focus,
            popout_place,
            popout_take,
            popout_kind,
            search_window::search_window_show,
            search_window::search_window_fit,
            search_window::search_window_hide,
            notices_window::notices_show,
            notices_window::notices_hide,
            popout_title,
            popout_chat,
            popout_close,
            popout_widen,
            popout_maximize,
            memory_job,
            memory_node_open,
            memory_check_fine,
            memory_window_open,
            memory_inbox_add,
            memory_remember,
            memory_note_add,
            chat_history_search,
            memory_find,
            quick_answer,
            memory_chat,
            memory_chat_open,
            bar_edit_relay,
            bar_pin,
            open_bar_editor,
            close_bar_editor,
            memory_node_brief,
            memory_window_select,
            zammad_search,
            zammad_prepare,
            ticket_advice_get,
            paths_info,
            path_action,
            ticket_advice_question,
            ticket_advice_save,
            ticket_advice_refresh,
            zammad_tickets,
            zammad_ticket,
            zammad_find,
            zammad_tag,
            zammad_merge,
            zammad_history,
            zammad_text_modules,
            zammad_form,
            zammad_create,
            zammad_contacts,
            zammad_customer_create,
            zammad_article,
            zammad_signatures,
            zammad_own_signature,
            zammad_own_signature_save,
            zammad_save,
            client_card,
            client_page_make,
            client_list,
            zammad_image,
            zammad_attachment_save,
            talk_toggle,
            talk_cancel,
            talk_speak,
            chat_history_pin,
            chat_history_rename,
            chat_rewind,
            chat_to_desktop,
            chat_desktop_pull,
            chat_export,
            capture_begin,
            capture_frame,
            capture_show,
            capture_end,
            capture_save,
            capture_copy,
            capture_text,
            window_pick,
            carry_frame,
            window_under_cursor,
            window_drop,
            secret_present,
            secret_set,
            secret_clear,
            refresh_integration,
            clipboard_use,
            clipboard_pin,
            clipboard_ask,
            clipboard_picture,
            clipboard_remove,
            clipboard_clear,
            media_command,
            threecx_call,
            threecx_action,
            threecx_contacts,
            threecx_history,
            threecx_status,
            threecx_reset_missed,
            threecx_transfer,
            threecx_divert,
            threecx_pickup,
            threecx_webrtc,
            threecx_ringtone,
            threecx_set_ringtone,
            threecx_queue,
            threecx_chats,
            threecx_messages,
            threecx_chat_with,
            threecx_send,
            threecx_read,
            threecx_typing,
            threecx_voicemails,
            threecx_play_voicemail,
            threecx_voicemail_heard,
            zip_list,
            automations_log,
            flows_runs,
            flow_run,
            flow_rerun,
            flow_try_from,
            open_flows_window,
            preview_open,
            preview_show,
            preview_hide,
            preview_dock,
            preview_pane,
            preview_state,
            preview_page_kind,
            preview_select,
            preview_scope,
            chrome_status,
            chrome_store,
            chrome_connect,
            chrome_manage,
            preview_close,
            preview_layout,
            preview_nav,
            preview_view,
            preview_file,
            preview_console,
            preview_console_clear,
            preview_devtools,
            preview_servers,
            preview_external,
            preview_offer_answer,
            logins_list,
            logins_save,
            logins_delete,
            logins_forgive,
            logins_copy,
            flow_save,
            flow_delete,
            flow_ask_chat,
            flow_pending,
            automation_run_now,
            inbox_list,
            inbox_delete,
            inbox_clear,
            inbox_keep,
            start_apps,
            pc_files,
            pc_file_open,
            pc_windows,
            pc_window_focus,
            pc_page,
            windows_taskbar_restore,
            taskwin::apps_windows,
            taskwin::apps_do,
            taskwin::apps_rects,
            taskwin::apps_icons,
            taskwin::apps_catalog,
            winthumbs::apps_thumbs,
            barapps::apps_start,
            barapps::apps_pin,
            barapps::apps_unpin,
            barapps::apps_move,
            barapps::apps_menu,
            barapps::apps_recent_files,
            recap::recap_history,
            recap::recap_mark_shown,
            recap::recap_clear,
            recap::recap_mark_day,
            daily::daily_digest,
            file_open,
            moments::moment_card_answer,
            mcp_setup::mcp_claude_status,
            mcp_setup::mcp_claude_apply,
            chat_second,
            mcp_setup::mcp_agy_status,
            mcp_setup::mcp_agy_apply,
            mcp_setup::mcp_desktop_status,
            mcp_setup::mcp_desktop_apply,
            recap_show,
            daily_show,
            restart_app,
            inbox_open,
            inbox_copy,
            notion_search,
            notion_page_text,
            voice_models,
            antigravity_status,
            notion_page::notion_open_page,
            notion_page::notion_open_database,
            notion_page::notion_block_text,
            notion_page::notion_block_check,
            notion_page::notion_block_add,
            notion_page::notion_block_retype,
            notion_page::notion_block_delete,
            notion_page::notion_page_title,
            notion_page::notion_row_set,
            notion_page::notion_row_add,
            notion_page::notion_page_delete,
            notion_page::notion_image,
            notion_task_done,
            notion_properties,
            notion_add_task,
            notion_postpone,
            notion_suggest,
            rdm_search,
            rdm_by_host,
            rdm_open,
            rdm_recent_add,
            dvc_warm,
            rdm_edit,
            rdm_filter,
            rdm_quick,
            rdm_status,
            rdm_data_sources,
            dvc_status,
            dvc_test,
            dvc_browse,
            dvc_details,
            dvc_copy_password,
            dvc_reveal,
            dvc_otp,
            dvc_copy_otp,
            dvc_search,
            dvc_new_credential,
            dvc_new_password_list,
            dvc_new_entry,
            dvc_scan_qr,
            dvc_edit_values,
            dvc_edit_entry,
            dvc_delete_entry,
            notion_add_note,
            notion_forget_schemas,
            inbox_drag,
            mouse_button_down,
            zip_extract,
            foreground_app,
            capture_selection,
            rewrite_text,
            replace_selection,
            copy_rewrite,
            selection_menu,
            process_alive,
            open_n8n,
            open_zammad,
            open_integration,
            open_settings_window,
            open_settings_at,
            action_send_keys,
            teams_action,
            record_start,
            remote_connect,
            remote_disconnect,
            remote_link,
            record_stop,
            record_windows,
            window_pick_drop,
            window_shot,
            ms_status,
            ms_login,
            ms_logout,
            ms_teams_snapshot,
            teams_join_clipboard,
            teams_join,
            capture_window_text,
            set_paused,
            telegram_info,
            telegram_link_code,
            telegram_unlink,
            telegram_restart,
            easymemory_info,
            easymemory_create,
            easymemory_join,
            easymemory_invite,
            easymemory_invites,
            easymemory_invite_cancel,
            easymemory_unlink,
            easymemory_remove_person,
            easymemory_panel,
            easymemory_panel_at,
            chat_to_server,
            easymemory_restart,
            easymemory_catalog_own,
            easymemory_catalog_publish_preview,
            easymemory_catalog_publish,
            easymemory_catalog_withdraw,
            easymemory_catalog_list,
            easymemory_catalog_preview,
            easymemory_catalog_install,
            easymemory_catalog_uninstall,
            easymemory_share_preview,
            easymemory_share,
            easymemory_share_plan,
            easymemory_share_edited,
            share_window_pending,
            easymemory_share_overview,
            easymemory_entry_text,
            easymemory_clashes,
            easymemory_sync_now,
            easymemory_last_round,
            easymemory_clash_save,
            easymemory_clash_apart,
            easymemory_entry_save,
            open_share_window,
            close_share_window,
            easymemory_unshare,
            easymemory_shared,
            easymemory_notes,
            easymemory_note_send,
            easymemory_note_done,
            work_list,
            work_open,
            work_rename,
            work_mkdir,
            work_move,
            work_trash,
            work_to_inbox,
            inbox_to_work,
            work_drag,
            work_pick,
            character_rest,
            character_spot,
            character_clearance,
            bar_overflow_menu,
            bar_context_menu,
            app_menu_read,
            app_menu_run,
            bar_reveal,
            bar_grow,
            barsys::bar_sys_watch,
            barsys::bar_sys_do,
            barsys::recycle_files,
            news::news_proposals,
            news::news_items,
            news::news_refresh,
            news::news_save,
            news::news_taste,
            news::news_feedback,
            news::news_keep,
            news::news_auto,
            news::news_image,
            monitor_list,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            tray::build(&handle)?;
            // A new version: the right-click menu's package follows it (shell_menu.rs).
            tauri::async_runtime::spawn(shell_menu::refresh());
            // The island's window is in tauri.conf.json with "create": false:
            // built here so it can take the spare WebView2 profile.
            if let Some(cfg) = app.config().app.windows.iter().find(|w| w.label == island::WINDOW_LABEL).cloned() {
                let mut builder = WebviewWindowBuilder::from_config(&handle, &cfg)?;
                if let Some(dir) = &webview_dir {
                    builder = builder.data_directory(dir.clone());
                }
                // The Launcher: the same page in an ordinary window (island.rs `launcher`),
                // hidden until the page opens it (set_collapsed), where it was last time.
                if island::launcher() {
                    builder = builder
                        .decorations(true)
                        .transparent(false)
                        .shadow(true)
                        .always_on_top(false)
                        .skip_taskbar(false)
                        .resizable(true)
                        .maximizable(true)
                        .minimizable(true)
                        .closable(true)
                        .focused(false)
                        .visible(false)
                        .background_color(tauri::window::Color(17, 19, 23, 255))
                        .inner_size(LAUNCHER_W, LAUNCHER_H)
                        .min_inner_size(LAUNCHER_MIN_W, LAUNCHER_MIN_H);
                }
                // «Apri in una finestra» (src/island/popout.ts): the chat or an
                // integration's card drawn by the island in a window of its own.
                let opener = handle.clone();
                builder = builder.on_new_window(move |url, features| popout_window(&opener, url.as_str(), features));
                builder.build()?;
            }
            // Before the island's webview is ready: see create_settings_window.
            create_settings_window(&handle, webview_dir.as_deref());
            create_character_window(&handle, webview_dir.as_deref());
            // Windows shutting down while the chat works, and what it cut last time.
            closing::watch(&handle);
            chat_log::note_interrupted();
            // «Barra fissa», when it is on: the character's window becomes the band (appbar.rs).
            appbar::apply(&handle);
            create_memory_window(&handle, webview_dir.as_deref());
            let _ = WEBVIEW_DIR.set(webview_dir.clone());
            preview::init(&handle);
            claude_cli::init(&handle);

            if let Some(win) = island::window(&handle) {
                // "Chiudi finestra" from the taskbar (the island as an app) must not
                // destroy it: EasyIsland would go on running with nothing to show.
                // It closes the island instead, like its own ✕.
                let closing = handle.clone();
                win.on_window_event(move |event| match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        // The Launcher's ✕: kept where it is, hidden at once (the page closes too).
                        if island::launcher() {
                            launcher_hide(&closing);
                        }
                        let _ = closing.emit_to(island::WINDOW_LABEL, "tray", "close");
                    }
                    // Dragged, moved to another screen or resized: the resting character follows.
                    tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => sync_character(&closing),
                    // Once Win32/WebView2 grants keyboard focus, tell the front end so it can place the caret cleanly.
                    // Emitted a moment later, off this handler: the focus event arrives
                    // inside `Webview::set_focus` (apply_app_mode, activate_window), which
                    // holds the webview's `window_id` lock, and an emit to that webview
                    // takes it again. Emitted here, the main thread waited on itself and
                    // EasyIsland froze at start (1.0.50, Edoardo, 16 Nov 2026).
                    tauri::WindowEvent::Focused(true) => {
                        let h = closing.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = h.emit_to(island::WINDOW_LABEL, "island-focused", ());
                        });
                    }
                    // When another window or the desktop takes focus, stop pending auto-focus immediately.
                    tauri::WindowEvent::Focused(false) => {
                        island::set_want_focus(false);
                        let h = closing.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = h.emit_to(island::WINDOW_LABEL, "island-blurred", ());
                        });
                    }
                    _ => {}
                });
                island::make_non_activating(&win);
                island::apply_geometry(&handle, &gate, &loaded, false);
                if island::launcher() {
                    // Opened at once where it was (the page draws into it as it loads)
                    // only with «Apri la finestra all'avvio»; else EasyIsland waits in
                    // the notification area (27 Nov 2026), at sign-in and after a restart too.
                    if LAUNCHER_OPEN_AT_START.load(Ordering::Relaxed) {
                        island::set_want_focus(true);
                        launcher_show(&handle);
                    }
                } else {
                    let _ = win.show();
                }
            }
            island::apply_taskbar(&handle);
            jumplist::update(&loaded);
            gate.collapsed.store(false, Ordering::Relaxed);
            gate.set_active(true);
            island::spawn_cursor_poll(handle.clone(), gate.clone());
            barsys::start(handle.clone());
            // Hidden if chosen; given back if a run before left it hidden and it is not chosen now.
            taskbar_hide::apply(&handle, loaded.hide_windows_taskbar);
            news::start(handle.clone());
            ticket_advice::start_watch(handle.clone());
            giornata::start(handle.clone());
            island::spawn_fullscreen_watch(handle.clone(), gate.clone());
            island::spawn_drag_raise(handle.clone(), gate.clone());
            // The tray is temporary: every start begins with only the pinned files.
            std::thread::spawn(files::clear_inbox);
            hotkeys::spawn(handle.clone());
            clipboard::spawn(handle.clone());
            downloads::spawn(handle.clone());
            devservers::spawn(handle.clone());
            context::spawn(handle.clone());
            media::spawn(handle.clone());
            threecx::spawn(handle.clone());
            teams::spawn(handle.clone());
            brain_watch::init(&handle);
            local_model::init(&handle);
            telegram::spawn(handle.clone());
            easymemory::spawn(handle.clone());
            tasks::init(&handle);
            custom::spawn(handle.clone());
            custom::watch(handle.clone());
            msgraph::spawn(handle.clone());
            automations::spawn(handle.clone());
            forget_habits();
            opencode_agent::spawn(handle.clone());
            widgets::start(handle.clone());

            log::line(format!("--- EasyIsland {} started ---", env!("CARGO_PKG_VERSION")));
            // Passwords written before redact.rs existed: out of the history and the memory, once.
            std::thread::spawn(redact::scrub_once);
            std::thread::spawn(log::scrub_once);
            std::thread::spawn(checkpoints::prune);
            hooks::ensure_hook_exe(&handle);
            // Coucou's autostart entry starts Coucou, not this app; an entry
            // written before 26 Nov 2026 has no `--autostart`: written again.
            if loaded.autostart {
                if let Err(err) = handle.autolaunch().enable() {
                    log::line(format!("autostart: {err}"));
                }
            }
            pipe::start(handle.clone());
            drop::install(&handle);
            threecx::allow_microphone(&handle);
            presence::spawn(handle.clone());
            integrations::start(handle.clone());
            updates::spawn(handle.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running EasyIsland")
        .run(|app_handle, event| {
            // The chat's private opencode server goes with the app.
            if let tauri::RunEvent::Exit = event {
                // The Launcher open as EasyIsland quits (restart, Windows shutting down): its place kept.
                if island::launcher() {
                    if let Some(win) = island::window(app_handle) {
                        if win.is_visible().unwrap_or(false) {
                            popplace::remember(app_handle, island::WINDOW_LABEL);
                        }
                    }
                }
                tasks::on_exit();
                appbar::shutdown();
                taskbar_hide::shutdown();
                opencode::shutdown();
                claude_cli::shutdown();
                terminal::close(None);
                remote::shutdown();
            }
        });
}
