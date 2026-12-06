// realinput.rs — the real mouse and keyboard for the chat's Windows tools
// (6 Dec 2026, Edoardo: «rendere più potente easyisland»). winview.rs sends
// clicks, keys and drags to a window as its own messages, so the user keeps
// working; some programs ignore those: games and engines (Godot, Unity,
// canvases drawn by the GPU) read the real cursor, every program reads Ctrl,
// Alt and Shift from the real keyboard, and Windows' drag-and-drop (files from
// Esplora file, from one program to another) follows the real mouse.
//
// Here the same actions go through SendInput, for a moment:
// - wait until the user has not touched mouse or keyboard for a little
//   (`wait_idle`), never while they hold a mouse button;
// - the window comes in front (`to_front`, without keys), every point must be
//   on that window in sight (`in_sight_at`: a real click goes to whatever is
//   on top there);
// - after: the cursor goes back where it was and the window that was in front
//   comes back (`Takeover::end`).
// Combinations that send, delete or close (`combo_blocked`) are the user's.

use std::time::Duration;

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, LASTINPUTINFO, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL,
    MOUSEINPUT, MOUSE_EVENT_FLAGS, VIRTUAL_KEY, VK_LBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetCursorPos, GetForegroundWindow, GetSystemMetrics, IsWindow, SetCursorPos, WindowFromPoint, GA_ROOT,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::i18n::t;

fn h(i: isize) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(i as *mut _)
}

/// A point of the screen as SendInput's absolute coordinates on the virtual
/// desktop (0..65535 across every monitor). `desk`: its left, top, width, height.
pub fn absolute(p: POINT, desk: (i32, i32, i32, i32)) -> (i32, i32) {
    let (left, top, w, h) = desk;
    let n = |v: i32, start: i32, size: i32| (((v - start) as f64) * 65535.0 / ((size - 1).max(1) as f64)).round().clamp(0.0, 65535.0) as i32;
    (n(p.x, left, w), n(p.y, top, h))
}

/// `hwnd` in front without keys: the input of the window in front is shared
/// for a moment, as Windows lets only that window's program give the
/// foreground away.
pub fn to_front(hwnd: isize) {
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, GetWindowThreadProcessId, SetForegroundWindow};
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0 as isize == hwnd {
            return;
        }
        let theirs = GetWindowThreadProcessId(fg, None);
        let mine = GetCurrentThreadId();
        let joined = theirs != 0 && theirs != mine && AttachThreadInput(mine, theirs, true).as_bool();
        let _ = SetForegroundWindow(h(hwnd));
        let _ = BringWindowToTop(h(hwnd));
        if joined {
            let _ = AttachThreadInput(mine, theirs, false);
        }
    }
}

/// The window on top at a screen point is `hwnd` (or one of its own windows).
pub fn in_sight_at(hwnd: isize, p: POINT) -> bool {
    unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT) }.0 as isize == hwnd
}

/// Milliseconds since the user last touched mouse or keyboard.
fn idle_ms() -> u32 {
    let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return u32::MAX;
        }
        windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(info.dwTime)
    }
}

fn button_held() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0) || (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000 != 0) }
}

/// Waits for a pause of the user (600 ms without input), at most 4 s.
async fn wait_idle() -> Result<(), String> {
    for _ in 0..40 {
        if idle_ms() >= 600 && !button_held() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(t("Stai usando mouse o tastiera: con il mouse e la tastiera veri aspetto una pausa. Riprova tra poco, o senza real_mouse / real_keys.").into())
}

/// The real mouse and keyboard taken for a moment: where the cursor was and
/// which window was in front, given back by `end`.
pub struct Takeover {
    saved: POINT,
    before: isize,
    windows: Vec<isize>,
}

impl Takeover {
    /// Waits for the user's pause, brings the windows in front (the last one
    /// on top) and checks every (window, point) is in sight.
    pub async fn begin(windows: &[isize], points: &[(isize, POINT)]) -> Result<Takeover, String> {
        wait_idle().await?;
        let mut saved = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut saved);
        }
        let take = Takeover { saved, before: unsafe { GetForegroundWindow() }.0 as isize, windows: windows.to_vec() };
        for w in windows {
            to_front(*w);
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
        if points.iter().any(|(w, p)| !in_sight_at(*w, *p)) {
            take.end();
            return Err(t("Con il mouse vero il punto deve essere sulla finestra in vista: lì c'è un'altra finestra o è fuori dallo schermo. Sposta la finestra sullo schermo (affiancata, se sono due), o fallo senza real_mouse.").into());
        }
        Ok(take)
    }

    /// The cursor where it was, the window that was in front back in front.
    pub fn end(self) {
        unsafe {
            let _ = SetCursorPos(self.saved.x, self.saved.y);
        }
        if self.before != 0 && !self.windows.contains(&self.before) && unsafe { IsWindow(Some(h(self.before))).as_bool() } {
            to_front(self.before);
        }
    }
}

fn desk() -> (i32, i32, i32, i32) {
    unsafe {
        (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN))
    }
}

fn mouse(p: POINT, flags: MOUSE_EVENT_FLAGS, data: i32) {
    let (dx, dy) = absolute(p, desk());
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data as u32,
                dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK | flags,
                ..Default::default()
            },
        },
    };
    unsafe {
        let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

async fn pause(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// A click with the real mouse: left, right or double.
pub async fn click(hwnd: isize, p: POINT, button: &str) -> Result<(), String> {
    let take = Takeover::begin(&[hwnd], &[(hwnd, p)]).await?;
    mouse(p, MOUSE_EVENT_FLAGS(0), 0);
    pause(40).await;
    let (down, up) = if button == "right" { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    for i in 0..(if button == "double" { 2 } else { 1 }) {
        if i > 0 {
            pause(60).await;
        }
        mouse(p, down, 0);
        pause(30).await;
        mouse(p, up, 0);
    }
    pause(50).await;
    take.end();
    Ok(())
}

/// A drag with the real mouse from (window, point) to (window, point): one
/// window, or two (from Esplora file to a program, one program to another;
/// the target comes in front first, then the source, both must be in sight).
pub async fn drag(from: (isize, POINT), to: (isize, POINT)) -> Result<(), String> {
    const STEPS: i32 = 20;
    let windows: Vec<isize> = if from.0 == to.0 { vec![from.0] } else { vec![to.0, from.0] };
    let take = Takeover::begin(&windows, &[from, to]).await?;
    let (a, b) = (from.1, to.1);
    mouse(a, MOUSE_EVENT_FLAGS(0), 0);
    pause(40).await;
    mouse(a, MOUSEEVENTF_LEFTDOWN, 0);
    pause(60).await;
    for i in 1..=STEPS {
        let p = POINT { x: a.x + (b.x - a.x) * i / STEPS, y: a.y + (b.y - a.y) * i / STEPS };
        mouse(p, MOUSE_EVENT_FLAGS(0), 0);
        // Windows' drag-and-drop wants the mouse to rest over the target a moment.
        pause(if i == STEPS { 150 } else { 15 }).await;
    }
    mouse(b, MOUSEEVENTF_LEFTUP, 0);
    pause(80).await;
    take.end();
    Ok(())
}

/// The real wheel at a point: `notches` > 0 = down / right, < 0 = up / left.
pub async fn wheel(hwnd: isize, p: POINT, notches: i32, horizontal: bool) -> Result<(), String> {
    let take = Takeover::begin(&[hwnd], &[(hwnd, p)]).await?;
    mouse(p, MOUSE_EVENT_FLAGS(0), 0);
    pause(40).await;
    for _ in 0..notches.unsigned_abs() {
        // WHEEL: positive = away from the user (up); HWHEEL: positive = right.
        let (flag, delta) = if horizontal { (MOUSEEVENTF_HWHEEL, 120 * notches.signum()) } else { (MOUSEEVENTF_WHEEL, -120 * notches.signum()) };
        mouse(p, flag, delta);
        pause(30).await;
    }
    pause(50).await;
    take.end();
    Ok(())
}

// ── Keys ─────────────────────────────────────────────────────────────────────

/// A key with its modifiers ("Ctrl+Shift+S" → [Ctrl, Shift], S).
#[derive(Debug, PartialEq, Clone)]
pub struct Combo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub vk: u16,
    pub name: String,
}

const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_RETURN: u16 = 0x0D;
const VK_DELETE: u16 = 0x2E;

/// "Ctrl+S", "Shift+Tab", "Alt+F", "Enter", "F5": a key and its modifiers.
/// The Windows key never (Win+R is «Esegui»).
pub fn parse_combo(token: &str, key_of: impl Fn(&str) -> Option<u16>) -> Result<Combo, String> {
    let mut c = Combo { ctrl: false, alt: false, shift: false, vk: 0, name: token.trim().to_string() };
    let parts: Vec<&str> = token.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let Some((last, mods)) = parts.split_last() else { return Err(t("Tasto vuoto.").into()) };
    for m in mods {
        match m.to_lowercase().as_str() {
            "ctrl" | "control" | "ctl" => c.ctrl = true,
            "alt" => c.alt = true,
            "shift" | "maiusc" | "maiuscolo" => c.shift = true,
            "win" | "windows" | "meta" | "super" => return Err(t("Il tasto Windows no: le sue combinazioni aprono «Esegui» e le impostazioni.").into()),
            other => return Err(crate::i18n::tf("«{m}» non è un tasto modificatore: Ctrl, Alt o Shift.", &[("m", &other)])),
        }
    }
    let l = last.to_lowercase();
    c.vk = if let Some(vk) = key_of(&l) {
        vk
    } else if l.chars().count() == 1 && l.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        l.to_ascii_uppercase().chars().next().unwrap_or('A') as u16
    } else {
        return Err(crate::i18n::tf("Tasto «{k}» non previsto: lettere, cifre, Enter, Tab, Esc, Backspace, Canc, Spazio, frecce, Home, Fine, PagSu, PagGiù, F1–F12, con Ctrl, Alt, Shift.", &[("k", &last)]));
    };
    Ok(c)
}

/// A combination that sends, deletes or closes: the user's. `exe`: the
/// program it goes to (in Esplora file Canc and Ctrl+D delete files).
pub fn combo_blocked(c: &Combo, exe: &str) -> bool {
    let explorer = exe.eq_ignore_ascii_case("explorer.exe");
    let key = c.vk;
    // Ctrl+Enter and Alt+S send (Outlook, Teams…), Alt+F4 closes the program,
    // Shift+Canc deletes for good.
    (c.ctrl && key == VK_RETURN)
        || (c.alt && key == b'S' as u16)
        || (c.alt && key == 0x73)
        || (c.shift && key == VK_DELETE)
        || (explorer && (key == VK_DELETE || (c.ctrl && key == b'D' as u16)))
}

fn key_event(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, ..Default::default() } } }
}

fn send(inputs: &[INPUT]) {
    unsafe {
        let _ = SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn press(c: &Combo) {
    let mods: Vec<u16> = [(c.ctrl, VK_CONTROL), (c.alt, VK_MENU), (c.shift, VK_SHIFT)].iter().filter(|m| m.0).map(|m| m.1).collect();
    let mut v: Vec<INPUT> = mods.iter().map(|m| key_event(*m, 0, KEYBD_EVENT_FLAGS(0))).collect();
    v.push(key_event(c.vk, 0, KEYBD_EVENT_FLAGS(0)));
    v.push(key_event(c.vk, 0, KEYEVENTF_KEYUP));
    v.extend(mods.iter().rev().map(|m| key_event(*m, 0, KEYEVENTF_KEYUP)));
    send(&v);
}

/// Text with the real keyboard, as characters (any layout), new lines as Enter.
fn type_unicode(text: &str) {
    for ch in text.replace("\r\n", "\n").chars() {
        if ch == '\n' {
            send(&[key_event(VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)), key_event(VK_RETURN, 0, KEYEVENTF_KEYUP)]);
            continue;
        }
        let mut buf = [0u16; 2];
        let units: Vec<INPUT> = ch
            .encode_utf16(&mut buf)
            .iter()
            .flat_map(|u| [key_event(0, *u, KEYEVENTF_UNICODE), key_event(0, *u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)])
            .collect();
        send(&units);
    }
}

/// Text and keys with the real keyboard into `hwnd` (in front for the time),
/// after a real click at `at` if given (the field gets the keyboard).
pub async fn keys(hwnd: isize, at: Option<POINT>, text: &str, combos: &[Combo], is_password: impl std::future::Future<Output = bool>) -> Result<(), String> {
    let points: Vec<(isize, POINT)> = at.map(|p| vec![(hwnd, p)]).unwrap_or_default();
    let take = Takeover::begin(&[hwnd], &points).await?;
    if let Some(p) = at {
        mouse(p, MOUSE_EVENT_FLAGS(0), 0);
        pause(40).await;
        mouse(p, MOUSEEVENTF_LEFTDOWN, 0);
        pause(30).await;
        mouse(p, MOUSEEVENTF_LEFTUP, 0);
        pause(150).await;
    }
    // The field that has the keyboard now: never a password.
    if is_password.await {
        take.end();
        return Err(t("Le password le scrive l'utente.").into());
    }
    if !text.is_empty() {
        type_unicode(text);
        pause(60).await;
    }
    for c in combos {
        press(c);
        pause(60).await;
    }
    pause(50).await;
    take.end();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(n: &str) -> Option<u16> {
        match n {
            "enter" => Some(0x0D),
            "tab" => Some(0x09),
            "canc" | "delete" => Some(0x2E),
            "f4" => Some(0x73),
            _ => None,
        }
    }

    #[test]
    fn absolute_points_span_the_virtual_desktop() {
        // Two monitors, the second on the left: the desktop starts at -1920.
        let desk = (-1920, 0, 3840, 1080);
        assert_eq!(absolute(POINT { x: -1920, y: 0 }, desk), (0, 0));
        assert_eq!(absolute(POINT { x: 1919, y: 1079 }, desk), (65535, 65535));
        let (mx, _) = absolute(POINT { x: 0, y: 540 }, desk);
        assert!((32760..=32780).contains(&mx), "{mx}");
        assert_eq!(absolute(POINT { x: 5000, y: -10 }, desk), (65535, 0), "clamped");
    }

    #[test]
    fn combos_with_modifiers() {
        let c = parse_combo("Ctrl+Shift+s", named).unwrap();
        assert!(c.ctrl && c.shift && !c.alt && c.vk == b'S' as u16);
        assert_eq!(parse_combo("Shift+Tab", named).unwrap().vk, 0x09);
        assert_eq!(parse_combo("7", named).unwrap().vk, b'7' as u16);
        assert!(parse_combo("Win+R", named).is_err(), "never the Windows key");
        assert!(parse_combo("Ctrl+Pippo", named).is_err());
    }

    #[test]
    fn combos_that_send_delete_or_close_are_the_users() {
        let c = |s: &str| parse_combo(s, named).unwrap();
        assert!(combo_blocked(&c("Ctrl+Enter"), "outlook.exe"));
        assert!(combo_blocked(&c("Alt+S"), "outlook.exe"));
        assert!(combo_blocked(&c("Alt+F4"), "notepad.exe"));
        assert!(combo_blocked(&c("Shift+Canc"), "gestionale.exe"));
        assert!(combo_blocked(&c("Canc"), "explorer.exe"));
        assert!(combo_blocked(&c("Ctrl+D"), "Explorer.EXE"));
        assert!(!combo_blocked(&c("Canc"), "gestionale.exe"));
        assert!(!combo_blocked(&c("Ctrl+S"), "notepad.exe"));
        assert!(!combo_blocked(&c("Ctrl+D"), "notepad.exe"));
    }
}
