// winview.rs — Windows programs seen as pictures (1 Dec 2026, Edoardo: the
// collaborators let an assistant use their PC a lot, but that takes the
// mouse and the PC while it works). For the programs UI Automation cannot read
// (old management programs, Java, windows drawn by the program itself) the
// chat gets a picture of one window, also when covered by others, with the
// lines Windows' OCR reads on it and where they are; then clicks, text and
// keys go to that window as its own messages (PostMessage): the user's mouse
// and keyboard never move and the window is not brought in front, so the
// user keeps working.
//
// - desktop_screenshot: read-only, no card, like desktop_snapshot. Never the
//   windows of winapps::NO_TOUCH; a window reduced to an icon has no picture.
// - desktop_click / desktop_type with x, y (pixels of the last picture of that
//   window) instead of a ref: as by ref (Consenti / Nega in «Manuale», none
//   in «Automatica»: claude_cli::ACT_IN_AUTO), «Sempre» = that program for the
//   conversation. Same «never» as winapps.rs: terminals, system tools, remote
//   sessions, the Run box (NO_ACT, can_act); password fields; a point whose
//   control (UI Automation), whose line read on the picture or whose `what`
//   says send, delete, pay or buy (BLOCKED_WORDS).
// - After an action a new picture of the window comes back, and a window the
//   program opened (a dialog) is named.
// - Drags (6 Dec 2026, Edoardo: «non supporta il trascinamento»):
//   desktop_drag, x, y to to_x, to_y in the same picture, without a card
//   (Edoardo: Consenti / Nega «limits» what EasyIsland can do; claude_cli
//   `no_card`): button down, moves with the
//   button held, button up, all posted to the control under the start (the one
//   that would hold the mouse capture). Works for what the program drags by
//   itself (sliders, splitters, rows of a list or grid, cards on a board,
//   text selection, drawing). Not between two programs nor files from Esplora
//   file: Windows' own drag-and-drop (OLE) follows the real mouse, which here
//   never moves. Dropping on a recycle bin is the user's (DROP_BLOCKED).
// - real_mouse / real_keys (6 Dec 2026, Edoardo: «più potente»): programs
//   that read the real cursor (Godot, Unity, games, canvases drawn by the GPU)
//   ignore posted mouse messages, Ctrl / Alt / Shift cannot be posted, and
//   Windows' drag-and-drop between two windows (files from Esplora file, a
//   program to another: to_window) follows the real mouse. Then the action
//   goes through the real mouse and keyboard for a moment (realinput.rs: waits
//   for a pause of the user, window in front, every point on that window in
//   sight, then cursor and window in front put back). Combinations that send,
//   delete or close are the user's (realinput::combo_blocked).
// - desktop_scroll: the wheel at x, y, posted to the control under the point
//   (or the real wheel), no card, like desktop_drag.
// - Every picture keeps a fingerprint of its pixels: after an action posted as
//   messages, the same picture = the program probably ignored them, and the
//   answer says to retry with real_mouse / real_keys (`finish`).

use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{MapVirtualKeyW, MAPVK_VK_TO_VSC};
use windows::Win32::UI::WindowsAndMessaging::{
    ChildWindowFromPointEx, GetAncestor, GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow,
    IsWindowVisible, PostMessageW, WindowFromPoint, CWP_SKIPINVISIBLE, CWP_SKIPTRANSPARENT, GA_ROOT, GWL_STYLE, GW_ENABLEDPOPUP,
    WM_CHAR, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_MOUSEWHEEL, WM_MOUSEHWHEEL,
};

use crate::clipimage::Rgba;
use crate::i18n::{t, tf};
use crate::winapps::{self, Win};

/// The widest picture sent: as the Anteprima's (preview.rs SHOT_WIDTH).
const VIEW_WIDTH: u32 = 1280;
/// Lines read on the picture given to the chat, at most.
const MAX_LINES: usize = 200;
/// A line longer than this is text, not the name of a button: not a guard.
const LABEL_CHARS: usize = 40;
/// Characters typed in one call, at most.
const MAX_TYPE: usize = 2000;
/// Mouse moves between the start and the end of a drag.
const DRAG_STEPS: i32 = 12;
/// Pictures kept, one per window, for a drag from one window to another.
const KEEP_VIEWS: usize = 8;
/// A drop there deletes: the user does it (besides winapps' BLOCKED_WORDS).
const DROP_BLOCKED: &[&str] = &["cestino", "recycle", "trash", "bin", "spazzatura"];

/// The last picture of a window: where it is on the screen and at what scale.
#[derive(Clone)]
struct View {
    hwnd: isize,
    exe: String,
    /// The picture's top-left corner on the screen (physical px).
    left: i32,
    top: i32,
    /// Picture px per screen px (≤ 1).
    scale: f64,
    w: u32,
    h: u32,
    /// Lines read on the picture, boxes in picture px.
    lines: Vec<(String, [f64; 4])>,
    /// The control the last click went to: typing without x, y goes there.
    target: isize,
    /// A fingerprint of the picture's pixels: unchanged after an action =
    /// the program ignored it (`finish`).
    sum: u64,
}

static LAST: Mutex<Option<View>> = Mutex::new(None);
/// The last picture of each of the last windows seen (desktop_drag to_window).
static VIEWS: Mutex<Vec<View>> = Mutex::new(Vec::new());

/// FNV-1a over the pixels.
fn fingerprint(img: &Rgba) -> u64 {
    img.pixels.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// The program of the last picture ("gestionale.exe"), for «Sempre» (permits.rs).
pub fn app_now() -> Option<String> {
    LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|v| v.exe.clone())
}

// ── The picture ──────────────────────────────────────────────────────────────

/// Area-average reduction to `w` × `h`.
fn shrink(img: &Rgba, w: u32, h: u32) -> Rgba {
    if w >= img.width || h == 0 || w == 0 {
        return Rgba { width: img.width, height: img.height, pixels: img.pixels.clone() };
    }
    let (sx, sy) = (img.width as f64 / w as f64, img.height as f64 / h as f64);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let (y0, y1) = ((y as f64 * sy) as u32, (((y + 1) as f64 * sy).ceil() as u32).min(img.height).max((y as f64 * sy) as u32 + 1));
        for x in 0..w {
            let (x0, x1) = ((x as f64 * sx) as u32, (((x + 1) as f64 * sx).ceil() as u32).min(img.width).max((x as f64 * sx) as u32 + 1));
            let mut sum = [0u32; 3];
            let mut n = 0u32;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let i = ((yy * img.width + xx) * 4) as usize;
                    if let Some(p) = img.pixels.get(i..i + 3) {
                        sum[0] += p[0] as u32;
                        sum[1] += p[1] as u32;
                        sum[2] += p[2] as u32;
                        n += 1;
                    }
                }
            }
            let n = n.max(1);
            pixels.extend_from_slice(&[(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
        }
    }
    Rgba { width: w, height: h, pixels }
}

/// The window's picture and where it is: PrintWindow draws it also when
/// covered (window_drop.rs), cropped to its visible frame.
fn take(w: &Win) -> Result<(View, Rgba), String> {
    let hwnd = HWND(w.hwnd as *mut _);
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return Err(t("Quella finestra non c'è più: guarda le finestre con desktop_windows.").into());
        }
        if IsIconic(hwnd).as_bool() {
            return Err(t("La finestra è ridotta a icona: senza riaprirla non si può fotografare. Chiedi all'utente di riaprirla (anche dietro le altre va bene).").into());
        }
    }
    let full = crate::window_drop::capture(hwnd).ok_or_else(|| t("Il programma non si è lasciato fotografare.").to_string())?;
    let origin = unsafe {
        let mut rect = RECT::default();
        let _ = GetWindowRect(hwnd, &mut rect);
        crate::window_drop::frame(hwnd).unwrap_or(rect)
    };
    // Read before shrinking: small text reads better at full size.
    let lines = crate::screenshot::ocr_lines(&full).unwrap_or_default();
    let scale = if full.width > VIEW_WIDTH { VIEW_WIDTH as f64 / full.width as f64 } else { 1.0 };
    let (vw, vh) = ((full.width as f64 * scale).round() as u32, (full.height as f64 * scale).round() as u32);
    let img = if scale < 1.0 { shrink(&full, vw, vh) } else { full };
    let lines = lines
        .into_iter()
        .filter(|(text, _)| !text.trim().is_empty())
        .map(|(text, r)| (text, [r[0] * scale, r[1] * scale, r[2] * scale, r[3] * scale]))
        .collect();
    let view = View { hwnd: w.hwnd, exe: w.exe.clone(), left: origin.left, top: origin.top, scale, w: img.width, h: img.height, lines, target: 0, sum: fingerprint(&img) };
    Ok((view, img))
}

/// The picture as a file (its path rides back as an image, agent::call) and
/// the text for the chat.
fn describe(view: &View, img: &Rgba, title: &str) -> Result<String, String> {
    let png = crate::clipimage::encode_png(img)?;
    let path = std::env::temp_dir().join(format!("easyisland-finestra-{}.png", crate::memory::stamp().replace([':', ' '], "-")));
    std::fs::write(&path, &png).map_err(|e| e.to_string())?;
    let path = path.display().to_string();
    crate::preview::keep_shot(&path, crate::claude::base64_for(&png));
    let mut out = tf(
        "Finestra «{t}» (w{h}, {e}), foto di {w}×{hh} px: {p}\nPer desktop_click e desktop_type x e y sono i pixel di questa foto.",
        &[("t", &title), ("h", &view.hwnd.to_string()), ("e", &view.exe), ("w", &view.w.to_string()), ("hh", &view.h.to_string()), ("p", &path)],
    );
    if view.lines.is_empty() {
        out.push_str(&format!("\n{}", t("Nessun testo riconosciuto: guarda la foto.")));
    } else {
        out.push_str(&format!("\n{}", t("Testo letto nella finestra (x,y del centro):")));
        for (text, r) in view.lines.iter().take(MAX_LINES) {
            out.push_str(&format!("\n«{}» {},{}", text.trim(), (r[0] + r[2] / 2.0).round(), (r[1] + r[3] / 2.0).round()));
        }
        if view.lines.len() > MAX_LINES {
            out.push_str(&format!("\n{}", tf("…e altre {n} righe: guarda la foto.", &[("n", &(view.lines.len() - MAX_LINES).to_string())])));
        }
    }
    Ok(out)
}

async fn picture(w: Win) -> Result<String, String> {
    let title = w.title.clone();
    let keep = LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|v| v.hwnd == w.hwnd).map(|v| v.target).unwrap_or(0);
    let (mut view, img) = tokio::task::spawn_blocking(move || take(&w)).await.map_err(|e| e.to_string())??;
    view.target = keep;
    let out = describe(&view, &img, &title)?;
    {
        let mut views = VIEWS.lock().unwrap_or_else(|e| e.into_inner());
        views.retain(|v| v.hwnd != view.hwnd);
        views.insert(0, view.clone());
        views.truncate(KEEP_VIEWS);
    }
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(view);
    Ok(out)
}

// ── Where a point goes ───────────────────────────────────────────────────────

/// A point of the picture on the screen.
fn on_screen(v: &View, x: f64, y: f64) -> Result<POINT, String> {
    if !(x >= 0.0 && y >= 0.0 && x < v.w as f64 && y < v.h as f64) {
        return Err(tf("{x},{y} è fuori dalla foto ({w}×{h}).", &[("x", &x.to_string()), ("y", &y.to_string()), ("w", &v.w.to_string()), ("h", &v.h.to_string())]));
    }
    Ok(POINT { x: v.left + (x / v.scale).round() as i32, y: v.top + (y / v.scale).round() as i32 })
}

/// The deepest visible child window of `top` under the screen point.
unsafe fn deepest(top: HWND, screen: POINT) -> HWND {
    let mut cur = top;
    for _ in 0..30 {
        let mut p = screen;
        let _ = ScreenToClient(cur, &mut p);
        let child = ChildWindowFromPointEx(cur, p, CWP_SKIPINVISIBLE | CWP_SKIPTRANSPARENT);
        if child.0.is_null() || child == cur {
            break;
        }
        cur = child;
    }
    cur
}

/// x, y in a window's client area, as mouse messages want them.
fn mouse_lparam(hwnd: HWND, screen: POINT) -> LPARAM {
    let mut p = screen;
    unsafe {
        let _ = ScreenToClient(hwnd, &mut p);
    }
    LPARAM(((p.y as u16 as u32) << 16 | (p.x as u16 as u32)) as isize)
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(buf.get(..n.max(0) as usize).unwrap_or(&[]))
}

/// An Edit control that hides what is typed.
fn is_password_edit(hwnd: HWND) -> bool {
    const ES_PASSWORD: isize = 0x20;
    class_of(hwnd).to_lowercase().contains("edit") && unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } & ES_PASSWORD != 0
}

/// What UI Automation says is at the point: (name, password field). Only
/// where the window is in sight there (else the point is another window's),
/// or the control's own child window.
async fn control_at(top: isize, child: isize, screen: POINT) -> (String, bool) {
    let in_sight = unsafe { GetAncestor(WindowFromPoint(screen), GA_ROOT) }.0 as isize == top;
    winapps::with_uia(move |uia| unsafe {
        use windows::Win32::UI::Accessibility::IUIAutomationElement;
        let el: Option<IUIAutomationElement> = if in_sight {
            uia.ElementFromPoint(screen).ok()
        } else if child != top {
            uia.ElementFromHandle(HWND(child as *mut _)).ok()
        } else {
            None
        };
        el.map(|e| {
            (e.CurrentName().map(|b| b.to_string()).unwrap_or_default(), e.CurrentIsPassword().map(|b| b.as_bool()).unwrap_or(false))
        })
        .unwrap_or_default()
    })
    .await
    .unwrap_or_default()
}

/// The short line read on the picture under the point, if any.
fn label_at(v: &View, x: f64, y: f64) -> Option<String> {
    v.lines
        .iter()
        .find(|(text, r)| text.chars().count() <= LABEL_CHARS && x >= r[0] - 4.0 && x <= r[0] + r[2] + 4.0 && y >= r[1] - 4.0 && y <= r[1] + r[3] + 4.0)
        .map(|(text, _)| text.clone())
}

fn h(i: isize) -> HWND {
    HWND(i as *mut _)
}

// ── Messages ─────────────────────────────────────────────────────────────────

fn post(hwnd: HWND, msg: u32, w: usize, l: LPARAM) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), msg, WPARAM(w), l);
    }
}

fn click(target: HWND, screen: POINT, button: &str) {
    const MK_LBUTTON: usize = 1;
    const MK_RBUTTON: usize = 2;
    let l = mouse_lparam(target, screen);
    post(target, WM_MOUSEMOVE, 0, l);
    match button {
        "right" => {
            post(target, WM_RBUTTONDOWN, MK_RBUTTON, l);
            post(target, WM_RBUTTONUP, 0, l);
        }
        "double" => {
            post(target, WM_LBUTTONDOWN, MK_LBUTTON, l);
            post(target, WM_LBUTTONUP, 0, l);
            post(target, WM_LBUTTONDBLCLK, MK_LBUTTON, l);
            post(target, WM_LBUTTONUP, 0, l);
        }
        _ => {
            post(target, WM_LBUTTONDOWN, MK_LBUTTON, l);
            post(target, WM_LBUTTONUP, 0, l);
        }
    }
}

/// A drag inside one window: down at `from`, moves with the left button held,
/// up at `to`, all to `target` (the control under `from`), with a little time
/// between the moves for programs that wait for the mouse to travel.
async fn drag(target: isize, from: POINT, to: POINT) {
    const MK_LBUTTON: usize = 1;
    let at = |p: POINT| mouse_lparam(h(target), p);
    post(h(target), WM_MOUSEMOVE, 0, at(from));
    post(h(target), WM_LBUTTONDOWN, MK_LBUTTON, at(from));
    tokio::time::sleep(Duration::from_millis(60)).await;
    for i in 1..=DRAG_STEPS {
        let p = POINT { x: from.x + (to.x - from.x) * i / DRAG_STEPS, y: from.y + (to.y - from.y) * i / DRAG_STEPS };
        post(h(target), WM_MOUSEMOVE, MK_LBUTTON, at(p));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(60)).await;
    post(h(target), WM_LBUTTONUP, 0, at(to));
}

/// A drop point whose name says it deletes (a recycle bin) or sends.
fn drop_blocked(name: &str) -> bool {
    winapps::blocked_name(name) || name.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| DROP_BLOCKED.contains(&w))
}

/// A key's name → its virtual-key code. No modifiers: a posted message
/// cannot hold Ctrl or Alt down.
fn vk_of(name: &str) -> Option<u16> {
    let n = name.trim().to_lowercase();
    let vk = match n.as_str() {
        "enter" | "invio" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "backspace" => 0x08,
        "delete" | "canc" | "del" => 0x2E,
        "space" | "spazio" => 0x20,
        "up" | "su" | "arrowup" => 0x26,
        "down" | "giù" | "giu" | "arrowdown" => 0x28,
        "left" | "sinistra" | "arrowleft" => 0x25,
        "right" | "destra" | "arrowright" => 0x27,
        "home" | "inizio" => 0x24,
        "end" | "fine" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        _ => {
            let f: u16 = n.strip_prefix('f')?.parse().ok()?;
            if (1..=12).contains(&f) {
                0x6F + f
            } else {
                return None;
            }
        }
    };
    Some(vk)
}

fn key(target: HWND, vk: u16) {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as isize;
    post(target, WM_KEYDOWN, vk as usize, LPARAM(1 | (scan << 16)));
    post(target, WM_KEYUP, vk as usize, LPARAM(1 | (scan << 16) | (1 << 30) | (1 << 31)));
}

fn type_text(target: HWND, text: &str) {
    for unit in text.replace("\r\n", "\r").replace('\n', "\r").encode_utf16() {
        post(target, WM_CHAR, unit as usize, LPARAM(1));
    }
}

// ── The tools ────────────────────────────────────────────────────────────────

pub async fn screenshot(args: &Value) -> Result<String, String> {
    let s = args.get("window").and_then(Value::as_str).unwrap_or_default();
    picture(winapps::window_of(s)?).await
}

/// The field that has the keyboard hides what is typed (UI Automation, or an
/// Edit control with ES_PASSWORD).
async fn focused_is_password() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetGUIThreadInfo, GUITHREADINFO};
    let edit = {
        let mut gui = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        unsafe { GetGUIThreadInfo(0, &mut gui) }.is_ok() && !gui.hwndFocus.0.is_null() && is_password_edit(gui.hwndFocus)
    };
    if edit {
        return true;
    }
    winapps::with_uia(|uia| unsafe { uia.GetFocusedElement().and_then(|e| e.CurrentIsPassword()).map(|b| b.as_bool()).unwrap_or(false) })
        .await
        .unwrap_or(false)
}

/// The wheel posted to the control under the point: `notches` > 0 = down /
/// right. WM_MOUSEWHEEL: positive = up, x, y on the screen.
fn wheel(target: HWND, screen: POINT, notches: i32, horizontal: bool) {
    let l = LPARAM(((screen.y as u16 as u32) << 16 | (screen.x as u16 as u32)) as isize);
    let delta: i16 = if horizontal { 120 * notches.signum() as i16 } else { -120 * notches.signum() as i16 };
    for _ in 0..notches.unsigned_abs() {
        post(target, if horizontal { WM_MOUSEHWHEEL } else { WM_MOUSEWHEEL }, (delta as u16 as usize) << 16, l);
    }
}

/// "su", "giù", "sinistra", "destra" (or English) → (sign, horizontal).
fn direction(d: &str) -> Option<(i32, bool)> {
    Some(match d.trim().to_lowercase().as_str() {
        "" | "down" | "giù" | "giu" => (1, false),
        "up" | "su" => (-1, false),
        "right" | "destra" => (1, true),
        "left" | "sinistra" => (-1, true),
        _ => return None,
    })
}

/// desktop_click, desktop_type, desktop_drag and desktop_scroll with x, y of
/// the last picture (or typing where the last click went).
pub async fn act(name: &str, args: &Value) -> Result<String, String> {
    let s = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let num = |k: &str| args.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())));
    let flag = |k: &str| args.get(k).and_then(|v| v.as_bool().or_else(|| v.as_str().map(|s| s.trim() == "true"))).unwrap_or(false);
    let typing = name == "desktop_type";
    let dragging = name == "desktop_drag";
    let scrolling = name == "desktop_scroll";
    let real_mouse = flag("real_mouse");
    let real_keys = flag("real_keys");
    if real_keys && !typing {
        return Err(t("real_keys vale per desktop_type; per il mouse vero c'è real_mouse.").into());
    }
    if real_mouse && typing {
        return Err(t("Per scrivere con la tastiera vera usa real_keys.").into());
    }
    let (hwnd, exe, target_before, sum_before) = {
        let g = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let v = g.as_ref().ok_or_else(|| t("Prima fotografa la finestra con desktop_screenshot: x e y sono i pixel di quella foto.").to_string())?;
        (v.hwnd, v.exe.clone(), v.target, v.sum)
    };
    let wanted = s("window");
    if !wanted.is_empty() && winapps::window_of(&wanted).map(|w| w.hwnd).ok() != Some(hwnd) {
        return Err(t("x e y sono della foto di un'altra finestra: prima desktop_screenshot di questa.").into());
    }
    if !unsafe { IsWindow(Some(h(hwnd))).as_bool() && IsWindowVisible(h(hwnd)).as_bool() } {
        return Err(t("Quella finestra non c'è più: guarda le finestre con desktop_windows.").into());
    }
    let title = winapps::title_of(h(hwnd));
    let win = Win { hwnd, exe: exe.clone(), title: title.clone() };
    winapps::can_act(&win)?;
    let what = s("what");
    let point = match (num("x"), num("y")) {
        (Some(x), Some(y)) => Some((x, y)),
        (None, None) => None,
        _ => return Err(t("Servono sia x sia y.").into()),
    };
    if !typing && point.is_none() {
        return Err(t("Manca ref, oppure x e y di desktop_screenshot.").into());
    }
    if point.is_some() && what.is_empty() && !scrolling {
        return Err(t("Manca what: cosa clicchi, con le parole della finestra (es. «pulsante Cerca»), per la conferma dell'utente.").into());
    }
    if winapps::blocked_name(&what) && !scrolling {
        return Err(tf("«{w}» lo clicca l'utente: EasyIsland nei programmi non invia, non elimina, non paga e non acquista.", &[("w", &what)]));
    }
    let text = args.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
    let keys: Vec<String> = s("keys").split(|c: char| c.is_whitespace() || c == ',').filter(|k| !k.is_empty()).map(str::to_string).collect();
    if typing && text.is_empty() && keys.is_empty() {
        return Err(t("Manca text (da scrivere) o keys (tasti, es. «Tab» o «Enter»).").into());
    }
    if text.chars().count() > MAX_TYPE {
        return Err(tf("Al massimo {n} caratteri per volta.", &[("n", &MAX_TYPE.to_string())]));
    }
    let mut combos = Vec::new();
    for k in &keys {
        let c = crate::realinput::parse_combo(k, vk_of)?;
        if crate::realinput::combo_blocked(&c, &exe) {
            return Err(tf("«{k}» lo preme l'utente: in questo programma invia, elimina o chiude.", &[("k", k)]));
        }
        if (c.ctrl || c.alt || c.shift) && !real_keys {
            return Err(tf("«{k}» ha Ctrl, Alt o Shift: un tasto mandato alla finestra non li tiene premuti. Usa real_keys: true (la tastiera vera, per un attimo).", &[("k", k)]));
        }
        combos.push(c);
    }

    // Where it goes: the control under the point, else the one clicked last.
    let mut done = String::new();
    // Sent as the window's own messages: `finish` checks the program took them.
    let mut posted = false;
    let mut real_at = None;
    let target = if let Some((x, y)) = point {
        let screen = {
            let g = LAST.lock().unwrap_or_else(|e| e.into_inner());
            on_screen(g.as_ref().ok_or("")?, x, y)?
        };
        let child = unsafe { deepest(h(hwnd), screen) }.0 as isize;
        let (name, password) = control_at(hwnd, child, screen).await;
        let label = { LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|v| label_at(v, x, y)) };
        for word in [Some(name.clone()), label.clone()].into_iter().flatten() {
            if !typing && !scrolling && winapps::blocked_name(&word) {
                return Err(tf("«{w}» lo clicca l'utente: EasyIsland nei programmi non invia, non elimina, non paga e non acquista.", &[("w", &word)]));
            }
        }
        if typing && (password || is_password_edit(h(child))) {
            return Err(t("Le password le scrive l'utente.").into());
        }
        let button = s("button");
        let seen = if !name.trim().is_empty() { name } else { label.unwrap_or_default() };
        if scrolling {
            let (sign, horizontal) = direction(&s("direction")).ok_or_else(|| t("direction: su, giù, sinistra o destra.").to_string())?;
            let notches = sign * num("amount").unwrap_or(3.0).round().clamp(1.0, 30.0) as i32;
            if real_mouse {
                crate::realinput::wheel(hwnd, screen, notches, horizontal).await?;
            } else {
                wheel(h(child), screen, notches, horizontal);
            }
            let towards = match (sign, horizontal) {
                (1, false) => t("il basso"),
                (_, false) => t("l'alto"),
                (1, true) => t("destra"),
                _ => t("sinistra"),
            };
            let done = tf("Rotella: {n} scatti verso {d} in {x},{y}.", &[("n", &notches.abs().to_string()), ("d", &towards), ("x", &x.to_string()), ("y", &y.to_string())]);
            return finish(hwnd, done, (!real_mouse).then_some(sum_before)).await;
        }
        if dragging {
            let (tx, ty) = match (num("to_x"), num("to_y")) {
                (Some(tx), Some(ty)) => (tx, ty),
                _ => return Err(t("Per trascinare servono to_x e to_y: dove lasciarlo, nella stessa foto (o in quella di to_window).").into()),
            };
            let to_what = s("to_what");
            if to_what.is_empty() {
                return Err(t("Manca to_what: dove lo lasci, con le parole della finestra (es. «colonna Fatto»), per la conferma dell'utente.").into());
            }
            // To another window: its own last picture, its own «never».
            let to_window = s("to_window");
            let (to_hwnd, to_view) = if to_window.is_empty() {
                (hwnd, LAST.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or("")?)
            } else {
                let w = winapps::window_of(&to_window)?;
                winapps::can_act(&w)?;
                let v = VIEWS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|v| v.hwnd == w.hwnd).cloned();
                let v = v.ok_or_else(|| t("Prima fotografa anche la finestra dove lasciarlo (desktop_screenshot): to_x e to_y sono i pixel di quella foto.").to_string())?;
                (w.hwnd, v)
            };
            let other = to_hwnd != hwnd;
            let to = on_screen(&to_view, tx, ty)?;
            let to_child = unsafe { deepest(h(to_hwnd), to) }.0 as isize;
            let (to_name, _) = control_at(to_hwnd, to_child, to).await;
            let to_label = label_at(&to_view, tx, ty);
            for word in [Some(to_what.clone()), Some(to_name.clone()), to_label.clone()].into_iter().flatten() {
                if drop_blocked(&word) {
                    return Err(tf("Lasciare su «{w}» lo fa l'utente: EasyIsland nei programmi non elimina, non invia, non paga e non acquista.", &[("w", &word)]));
                }
            }
            // Between two windows Windows' drag-and-drop follows the real mouse.
            let real = real_mouse || other;
            if real {
                crate::realinput::drag((hwnd, screen), (to_hwnd, to)).await?;
            } else {
                drag(child, screen, to).await;
            }
            let there = [to_name, to_label.unwrap_or_default()].into_iter().find(|n| !n.trim().is_empty()).unwrap_or(to_what);
            let from = if seen.trim().is_empty() { what.clone() } else { seen.trim().to_string() };
            let mut done = tf("Trascinato «{a}» da {x},{y} a «{b}» in {tx},{ty}.", &[("a", &from), ("x", &x.to_string()), ("y", &y.to_string()), ("b", &there.trim()), ("tx", &tx.to_string()), ("ty", &ty.to_string())]);
            if other {
                done.push_str(&format!(" {}", tf("Nella finestra «{t}»: qui sotto la sua foto.", &[("t", &winapps::title_of(h(to_hwnd)))])));
            }
            if real {
                done.push_str(&format!(" {}", t("Con il mouse vero, rimesso dov'era.")));
            }
            if let Some(v) = LAST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                v.target = child;
            }
            return finish(to_hwnd, done, (!real).then_some(to_view.sum)).await;
        }
        if typing && real_keys {
            // The real click comes with the keys (realinput::keys).
            real_at = Some(screen);
        } else if real_mouse {
            crate::realinput::click(hwnd, screen, &button).await?;
        } else {
            click(h(child), screen, if typing { "" } else { button.as_str() });
            posted = true;
        }
        done = if seen.trim().is_empty() {
            tf("Cliccato in {x},{y} ({w}).", &[("x", &x.to_string()), ("y", &y.to_string()), ("w", &what)])
        } else {
            tf("Cliccato su «{s}» in {x},{y}.", &[("s", &seen.trim()), ("x", &x.to_string()), ("y", &y.to_string())])
        };
        if real_mouse {
            done.push_str(&format!(" {}", t("Con il mouse vero, rimesso dov'era.")));
        }
        if let Some(v) = LAST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            v.target = child;
        }
        child
    } else if real_keys {
        // The keyboard goes where the window has it.
        0
    } else if target_before != 0 && unsafe { IsWindow(Some(h(target_before))).as_bool() } {
        target_before
    } else {
        return Err(t("Dove scrivere? Dai x e y del campo (da desktop_screenshot).").into());
    };
    if typing {
        if real_keys {
            crate::realinput::keys(hwnd, real_at, &text, &combos, focused_is_password()).await?;
        } else {
            if is_password_edit(h(target)) {
                return Err(t("Le password le scrive l'utente.").into());
            }
            if point.is_some() {
                // The program puts the cursor in the field on the click.
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
            if !text.is_empty() {
                type_text(h(target), &text);
            }
            for c in &combos {
                key(h(target), c.vk);
            }
            posted = true;
        }
        if !text.is_empty() {
            done.push_str(&format!("{}{}", if done.is_empty() { "" } else { " " }, tf("Scritti {n} caratteri.", &[("n", &text.chars().count().to_string())])));
        }
        if !keys.is_empty() {
            done.push_str(&format!("{}{}", if done.is_empty() { "" } else { " " }, tf("Tasti: {k}.", &[("k", &keys.join(" "))])));
        }
        if real_keys {
            done.push_str(&format!(" {}", t("Con la tastiera vera; la finestra di prima è tornata davanti.")));
        }
    }

    finish(hwnd, done, posted.then_some(sum_before)).await
}

/// A moment for the program, then how the window looks now and the window it
/// opened, if any. `before`: the fingerprint of the picture before an action
/// sent as messages; the same picture after it = the program probably ignored
/// them: the chat is told to try the real mouse or keyboard.
async fn finish(hwnd: isize, done: String, before: Option<u64>) -> Result<String, String> {
    tokio::time::sleep(Duration::from_millis(700)).await;
    let note = {
        let top = h(hwnd);
        let popup = unsafe { GetWindow(top, GW_ENABLEDPOPUP) }.ok().filter(|p| !p.0.is_null() && *p != top);
        popup
            .map(|p| {
                tf(
                    "\n\nIl programma ha aperto «{t}» (w{h}): per vederla desktop_screenshot con window w{h}.",
                    &[("t", &winapps::title_of(p)), ("h", &(p.0 as isize).to_string())],
                )
            })
            .unwrap_or_default()
    };
    let after = match winapps::window_of(&format!("w{hwnd}")) {
        Ok(w) => picture(w).await.unwrap_or_else(|e| e),
        Err(_) => t("La finestra si è chiusa.").to_string(),
    };
    let same = before.is_some() && note.is_empty() && LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|v| v.hwnd == hwnd && Some(v.sum) == before).unwrap_or(false);
    let hint = if same {
        format!("\n\n{}", t("La finestra è uguale a prima: forse il programma non prende i clic e i tasti mandati alla finestra. Riprova con real_mouse: true (clic, rotella, trascinamenti) o real_keys: true (testo e tasti): il mouse e la tastiera veri per un attimo, poi tornano come prima."))
    } else {
        String::new()
    };
    Ok(format!("{done}\n\n{after}{note}{hint}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_on_a_bin_are_the_users() {
        assert!(drop_blocked("Cestino"));
        assert!(drop_blocked("Recycle Bin"));
        assert!(drop_blocked("Elimina"));
        assert!(!drop_blocked("colonna Fatto"));
        assert!(!drop_blocked("Binario 3"), "a whole word only");
    }

    #[test]
    fn keys_by_name_without_modifiers() {
        assert_eq!(vk_of("Enter"), Some(0x0D));
        assert_eq!(vk_of("invio"), Some(0x0D));
        assert_eq!(vk_of("F5"), Some(0x74));
        assert_eq!(vk_of("f12"), Some(0x7B));
        assert_eq!(vk_of("f13"), None);
        assert_eq!(vk_of("Ctrl"), None);
    }

    #[test]
    fn points_of_the_picture_go_to_the_screen() {
        let v = View { hwnd: 1, exe: "x.exe".into(), left: 100, top: 50, scale: 0.5, w: 640, h: 400, lines: vec![("Cerca".into(), [10.0, 10.0, 40.0, 12.0]), ("Un testo lungo che non è il nome di nessun pulsante".into(), [0.0, 100.0, 300.0, 12.0])], target: 0, sum: 0 };
        let p = on_screen(&v, 20.0, 30.0).unwrap();
        assert_eq!((p.x, p.y), (140, 110));
        assert!(on_screen(&v, 640.0, 10.0).is_err());
        assert!(on_screen(&v, -1.0, 10.0).is_err());
        assert_eq!(label_at(&v, 30.0, 15.0).as_deref(), Some("Cerca"));
        // A long line is text, not a button.
        assert_eq!(label_at(&v, 50.0, 105.0), None);
    }

    #[test]
    fn shrinks_by_averaging() {
        let img = Rgba { width: 2, height: 2, pixels: vec![0, 0, 0, 255, 200, 200, 200, 255, 100, 100, 100, 255, 100, 100, 100, 255] };
        let one = shrink(&img, 1, 1);
        assert_eq!(one.pixels, vec![100, 100, 100, 255]);
    }

    /// By hand (`cargo test winview -- --ignored --nocapture`): a window of its
    /// own, off the screen and never activated (the user's PC is not touched),
    /// with a field and a check box: picture, OCR, then a click and typing by
    /// the points of the picture, as the chat does.
    #[test]
    #[ignore]
    fn drives_a_window_off_screen() {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::*;
        // As the app (Tauri's manifest): per-monitor DPI aware, or window and frame sizes disagree.
        #[link(name = "user32")]
        extern "system" {
            fn SetProcessDpiAwarenessContext(value: isize) -> i32;
        }
        unsafe {
            SetProcessDpiAwarenessContext(-4);
        }
        let (tx, rx) = std::sync::mpsc::channel::<(isize, isize, isize, isize)>();
        std::thread::spawn(move || unsafe {
            let top = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!("EI prova winview"), WS_OVERLAPPEDWINDOW, -3000, 100, 420, 200, None, None, None, None).unwrap();
            let edit = CreateWindowExW(WS_EX_CLIENTEDGE, w!("EDIT"), w!("Cliente"), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(0x80), 10, 10, 300, 28, Some(top), None, None, None).unwrap();
            let check = CreateWindowExW(WINDOW_EX_STYLE(0), w!("BUTTON"), w!("Spunta prova"), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(3), 10, 60, 200, 28, Some(top), None, None, None).unwrap();
            let lines: String = (1..=40).map(|i| format!("riga {i}\r\n")).collect();
            let lines: Vec<u16> = lines.encode_utf16().chain([0]).collect();
            // ES_MULTILINE | WS_VSCROLL
            let memo = CreateWindowExW(WS_EX_CLIENTEDGE, w!("EDIT"), windows::core::PCWSTR(lines.as_ptr()), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(0x4 | 0x0020_0000), 10, 95, 300, 50, Some(top), None, None, None).unwrap();
            let _ = ShowWindow(top, SW_SHOWNOACTIVATE);
            tx.send((top.0 as isize, edit.0 as isize, check.0 as isize, memo.0 as isize)).unwrap();
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
        let (top, edit, check, memo) = rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let (view, img) = take(&Win { hwnd: top, exe: "prova.exe".into(), title: "EI prova winview".into() }).unwrap();
        println!("foto {}×{} in {},{}; righe: {:?}", img.width, img.height, view.left, view.top, view.lines);
        let find = |word: &str| view.lines.iter().find(|(t, _)| t.contains(word)).map(|(_, r)| (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0));
        // The check box, by its label read on the picture.
        let (x, y) = find("Spunta").expect("«Spunta prova» read on the picture");
        let screen = on_screen(&view, x, y).unwrap();
        let child = unsafe { deepest(h(top), screen) };
        assert_eq!(child.0 as isize, check, "the point is on the check box");
        click(child, screen, "");
        std::thread::sleep(Duration::from_millis(300));
        const BM_GETCHECK: u32 = 0x00F0;
        let checked = unsafe { SendMessageW(h(check), BM_GETCHECK, None, None) }.0;
        assert_eq!(checked, 1, "ticked by the posted click");
        // The field: click at the end of its text, then type and a key.
        let (x, y) = find("Cliente").expect("«Cliente» read on the picture");
        let screen = on_screen(&view, x + 60.0, y).unwrap();
        let child = unsafe { deepest(h(top), screen) };
        assert_eq!(child.0 as isize, edit, "the point is on the field");
        click(child, screen, "");
        std::thread::sleep(Duration::from_millis(200));
        key(child, 0x23); // End
        type_text(child, " Rossi");
        std::thread::sleep(Duration::from_millis(300));
        let mut buf = [0u16; 64];
        let n = unsafe { GetWindowTextW(h(edit), &mut buf) };
        let text = String::from_utf16_lossy(&buf[..n as usize]);
        println!("campo: {text:?}");
        assert_eq!(text, "Cliente Rossi");
        // A drag: from before the text to past its end selects it all (posted
        // button down, moves with the button held, button up).
        let (x, y) = find("Cliente").expect("«Cliente» read on the picture");
        let from = on_screen(&view, x - 20.0, y).unwrap();
        let to = on_screen(&view, x + 160.0, y).unwrap();
        let child = unsafe { deepest(h(top), from) };
        assert_eq!(child.0 as isize, edit, "the drag starts on the field");
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(drag(child.0 as isize, from, to));
        std::thread::sleep(Duration::from_millis(300));
        const EM_GETSEL: u32 = 0x00B0;
        let sel = unsafe { SendMessageW(h(edit), EM_GETSEL, None, None) }.0 as u32;
        let (start, end) = (sel & 0xFFFF, sel >> 16);
        println!("selezione: {start}..{end}");
        assert_eq!((start, end), (0, 13), "the drag selected «Cliente Rossi»");
        // The wheel, posted to the long field under the point: it scrolls.
        const EM_GETFIRSTVISIBLELINE: u32 = 0x00CE;
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(h(memo), &mut r);
        }
        let at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        assert_eq!(unsafe { deepest(h(top), at) }.0 as isize, memo, "the point is on the long field");
        wheel(h(memo), at, 3, false);
        std::thread::sleep(Duration::from_millis(300));
        let first = unsafe { SendMessageW(h(memo), EM_GETFIRSTVISIBLELINE, None, None) }.0;
        println!("prima riga visibile dopo la rotella: {first}");
        assert!(first > 0, "scrolled down by the posted wheel");
        unsafe {
            let _ = PostMessageW(Some(h(top)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    /// By hand (`cargo test winview -- --ignored --nocapture`): the picture of
    /// the window in front, and the lines read on it.
    #[test]
    #[ignore]
    fn pictures_the_window_in_front() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        println!("{}", rt.block_on(screenshot(&serde_json::json!({}))).unwrap());
    }
}
