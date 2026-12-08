// System-wide keyboard shortcuts (RegisterHotKey), on a thread that sleeps in
// GetMessageW until one is pressed — no polling, no cost while idle.
//
// Shortcuts: open the island, ask about the clipboard, the clipboard history, capture a
// zone of the screen, the waiting request, the session's app, the next pill, sounds
// on/off, the menu on the selected text, and one per quick action that has one. They are re-registered whenever the settings change.
//
// While a full-screen app (a game, a video, a presentation) is in front they are all
// let go, unless «Anche a schermo intero» is on: a registered Ctrl+Space never reaches
// the game and opened the search mid-play (8 Dec 2026). Checked when the window in
// front changes (context.rs) and every two seconds, for a game that goes full screen
// after it came forward: one look at the front window, no cost otherwise.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PeekMessageW, PostThreadMessageW, SetTimer, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY,
    WM_TIMER,
};

const WM_RELOAD: u32 = WM_APP + 1;
const WM_CHECK: u32 = WM_APP + 2;
/// A full-screen app is in front and the shortcuts are let go.
static FULL_SCREEN: AtomicBool = AtomicBool::new(false);

static THREAD: AtomicU32 = AtomicU32::new(0);
/// While a shortcut field in the settings is listening, every shortcut is let
/// go, so the keys pressed reach the field instead of firing.
static SUSPENDED: AtomicBool = AtomicBool::new(false);
/// Shortcuts Windows refused (already taken by another app).
static FAILED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// "Ctrl+Alt+M" → (modifiers, virtual key). None when it can't be a hotkey.
pub fn parse(spec: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let mut mods = HOT_KEY_MODIFIERS(0);
    let mut key = None;
    for part in spec.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "alt" => mods |= MOD_ALT,
            "shift" | "maiusc" => mods |= MOD_SHIFT,
            "win" | "windows" | "super" | "meta" => mods |= MOD_WIN,
            "space" | "spazio" => key = Some(0x20),
            "enter" | "invio" => key = Some(0x0D),
            "tab" => key = Some(0x09),
            "esc" => key = Some(0x1B),
            p if p.len() > 1 && p.starts_with('f') => {
                let n: u32 = p[1..].parse().ok()?;
                if !(1..=24).contains(&n) {
                    return None;
                }
                key = Some(0x70 + n - 1);
            }
            p if p.len() == 1 => {
                let c = p.chars().next()?.to_ascii_uppercase();
                if !c.is_ascii_alphanumeric() {
                    return None;
                }
                key = Some(c as u32);
            }
            _ => return None,
        }
    }
    // A bare letter as a global shortcut would eat that letter everywhere.
    if mods.0 == 0 {
        return None;
    }
    Some((mods | MOD_NOREPEAT, key?))
}

/// (name sent to the island, spec) for every shortcut the settings ask for.
fn wanted(app: &AppHandle) -> Vec<(String, String)> {
    let Some(shared) = app.try_state::<crate::Shared>() else { return Vec::new() };
    let s = shared.settings.lock().unwrap();
    let mut list = vec![
        ("open".to_string(), s.hotkey_open.clone()),
        ("ask".to_string(), s.hotkey_ask.clone()),
        ("clipboard".to_string(), s.hotkey_clipboard.clone()),
        ("screenshot".to_string(), s.hotkey_screenshot.clone()),
        ("pending".to_string(), s.hotkey_pending.clone()),
        ("session".to_string(), s.hotkey_session.clone()),
        ("nextPill".to_string(), s.hotkey_next_pill.clone()),
        ("mute".to_string(), s.hotkey_mute.clone()),
        ("selectionMenu".to_string(), s.hotkey_selection_menu.clone()),
        ("collect".to_string(), s.hotkey_collect.clone()),
        ("remember".to_string(), s.hotkey_remember.clone()),
        ("talk".to_string(), s.hotkey_talk.clone()),
    ];
    for a in &s.actions {
        let id = a.get("id").and_then(|v| v.as_str()).unwrap_or_default();
        let key = a.get("hotkey").and_then(|v| v.as_str()).unwrap_or_default();
        if !id.is_empty() && !key.trim().is_empty() {
            list.push((format!("action:{id}"), key.to_string()));
        }
    }
    list.retain(|(_, spec)| !spec.trim().is_empty());
    list
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || unsafe {
        // Make sure this thread has a message queue before anyone posts to it.
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);

        let mut registered: Vec<String> = Vec::new();
        let register = |registered: &mut Vec<String>| {
            for i in 0..registered.len() {
                let _ = UnregisterHotKey(None, i as i32 + 1);
            }
            registered.clear();
            if SUSPENDED.load(Ordering::Relaxed) || FULL_SCREEN.load(Ordering::Relaxed) {
                return;
            }
            let mut failed = Vec::new();
            for (name, spec) in wanted(&app) {
                let id = registered.len() as i32 + 1;
                match parse(&spec) {
                    Some((mods, vk)) if RegisterHotKey(None, id, mods, vk).is_ok() => {
                        registered.push(name);
                    }
                    _ => {
                        // Once, not at every registration (25 lines a day on the notebook, 20 Nov 2026).
                        if !FAILED.lock().unwrap().contains(&spec) {
                            crate::log::line(format!("hotkey not available: {spec}"));
                        }
                        failed.push(spec);
                        // Keep ids aligned with positions.
                        registered.push(String::new());
                    }
                }
            }
            *FAILED.lock().unwrap() = failed;
        };
        FULL_SCREEN.store(quiet_now(&app), Ordering::Relaxed);
        register(&mut registered);
        // Thread timer (no window): WM_TIMER lands in this queue.
        SetTimer(None, 0, 2000, None);

        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            match msg.message {
                WM_TIMER | WM_CHECK => {
                    let quiet = quiet_now(&app);
                    if FULL_SCREEN.swap(quiet, Ordering::Relaxed) != quiet {
                        crate::log::line(format!("hotkeys {} (full screen)", if quiet { "off" } else { "on" }));
                        register(&mut registered);
                    }
                }
                WM_HOTKEY => {
                    // Caught between two checks: this press is lost, the next ones reach the game.
                    if quiet_now(&app) {
                        FULL_SCREEN.store(true, Ordering::Relaxed);
                        register(&mut registered);
                        continue;
                    }
                    let idx = msg.wParam.0 as usize;
                    if let Some(name) = registered.get(idx.wrapping_sub(1)).filter(|n| !n.is_empty()) {
                        if matches!(name.as_str(), "open" | "ask" | "pending" | "nextPill") {
                            crate::island::prepare_search_focus(&app);
                        }
                        let _ = app.emit_to(crate::island::WINDOW_LABEL, "hotkey", name.clone());
                    }
                }
                WM_RELOAD => register(&mut registered),
                _ => {}
            }
        }
    });
}

/// Whether the shortcuts should keep quiet now: a full-screen app in front
/// (borderless or exclusive) and «Anche a schermo intero» off.
fn quiet_now(app: &AppHandle) -> bool {
    use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN};
    let on_anyway = app
        .try_state::<crate::Shared>()
        .map(|s| s.settings.lock().unwrap().hotkeys_in_fullscreen)
        .unwrap_or(false);
    if on_anyway {
        return false;
    }
    crate::taskwin::fullscreen_front().is_some()
        || matches!(unsafe { SHQueryUserNotificationState() },
            Ok(s) if s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE)
}

/// The window in front changed (context.rs): look again at once.
pub fn foreground_changed() {
    let tid = THREAD.load(Ordering::Relaxed);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_CHECK, WPARAM(0), LPARAM(0));
        }
    }
}

/// Re-read the shortcuts after a settings change.
pub fn reload() {
    let tid = THREAD.load(Ordering::Relaxed);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_RELOAD, WPARAM(0), LPARAM(0));
        }
    }
}

/// Each suspension gets a number, so a stale safety timer leaves a newer one alone.
static SUSPEND_ID: AtomicU32 = AtomicU32::new(0);
/// If the settings window goes away while a field listens, the shortcuts come back anyway.
const SUSPEND_AT_MOST: std::time::Duration = std::time::Duration::from_secs(120);

/// Lets every shortcut go (true) or takes them back (false).
pub fn suspend(on: bool) {
    let id = SUSPEND_ID.fetch_add(1, Ordering::Relaxed) + 1;
    if SUSPENDED.swap(on, Ordering::Relaxed) != on {
        reload();
    }
    if on {
        std::thread::spawn(move || {
            std::thread::sleep(SUSPEND_AT_MOST);
            if SUSPEND_ID.load(Ordering::Relaxed) == id {
                suspend(false);
            }
        });
    }
}

/// Shortcuts that could not be registered, for the settings window.
pub fn failures() -> Vec<String> {
    FAILED.lock().unwrap().clone()
}
