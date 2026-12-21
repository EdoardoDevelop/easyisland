// Island window: placement on the chosen display, the two window sizes
// (full panel / rest icon or wake strip), click-through, the cursor poll and
// the full-screen watch.
//
// There is no notch on a PC, so the island is a shape drawn in a borderless,
// transparent, always-on-top window that never takes focus, pinned to the
// corner or edge the user picked in the settings.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use crate::settings::Settings;
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, FlashWindowEx, GetCursorPos, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsWindowVisible, SetWindowLongPtrW, SetWindowPos, FLASHWINFO, FLASHW_TIMERNOFG,
    FLASHW_TRAY, GWL_EXSTYLE, GWL_STYLE, GW_HWNDPREV, HWND_NOTOPMOST, HWND_TOPMOST, SWP_ASYNCWINDOWPOS,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, WS_EX_APPWINDOW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_MINIMIZEBOX,
};

/// Logical size of the full window while open, at least. Taller than any fixed
/// view so the island can grow with its content. MUST match PANEL_W / PANEL_H in
/// src/core/layout.ts. An island the user made bigger asks for a bigger window
/// (`set_panel_size`), up to the work area: the front end places the island
/// inside a window of exactly that size.
pub const PANEL_W: f64 = 720.0;
pub const PANEL_H: f64 = 560.0;
/// Logical size of the invisible strip that wakes the island when it is hidden.
pub const STRIP_W: f64 = 240.0;
pub const STRIP_H: f64 = 6.0;

pub const WINDOW_LABEL: &str = "island";

/// Margin around the island that still counts as "on the island", in logical px.
/// Wider than the macOS 6 pt because a click must never be swallowed.
const HIT_MARGIN: f64 = 14.0;
/// How far around the island shape a dragged file is still taken (same value
/// in src/core/bridge.ts → onDragDrop). Beyond it the window lets the drag
/// through, to whatever is underneath.
const DROP_MARGIN: f64 = 24.0;
/// How often the island takes the front back from the taskbar, when it sits over it.
const RAISE_EVERY: Duration = Duration::from_millis(150);
/// Beyond this distance from the island (logical px) the cursor is sampled at 20 Hz.
const FAR_FROM_ISLAND: f64 = 240.0;

#[derive(Serialize, Clone)]
pub struct CursorPayload {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Clone)]
pub struct ScreenInfo {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

/// The island shape in window-logical coordinates, pushed by the front end.
/// The poll thread owns the click-through decision so it lands in the same 16 ms
/// tick as the cursor read — an IPC round trip here loses clicks.
#[derive(Clone, Copy, Default)]
pub struct IslandRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Wakes / parks the cursor poll thread so a hidden island costs literally nothing.
pub struct PollGate {
    active: Mutex<bool>,
    cv: Condvar,
    pub collapsed: AtomicBool,
    pub rect: Mutex<IslandRect>,
    /// Mirrors the window flag so we only call into Win32 when it changes.
    ignoring: AtomicBool,
    /// Logical size of the window while collapsed: the rest icon's box, or the
    /// invisible wake strip. Set by the front end, which knows the icon size.
    pub collapsed_size: Mutex<(f64, f64)>,
    /// A full-screen app (video, game, presentation) is in front.
    pub fullscreen: AtomicBool,
    /// The character is being dragged: the window keeps the mouse even when a quick
    /// move leaves the cursor outside it for a moment.
    pub dragging: AtomicBool,
    /// Where the cursor holds the window during a drag (physical px from its
    /// top-left corner): the window follows the cursor, whatever the displays' scale.
    pub drag_grab: Mutex<Option<(f64, f64)>>,
    /// The island is open.
    pub expanded: AtomicBool,
    /// Where the open island was dragged to, from its usual place (logical px).
    /// Only for this opening: closing the island forgets it, so the character
    /// goes back to its place and the next opening starts from there.
    pub panel_offset: Mutex<(f64, f64)>,
    /// Logical size of the window while not collapsed, asked by the front end
    /// (never below PANEL_W × PANEL_H; clamped to the work area when applied).
    pub panel_size: Mutex<(f64, f64)>,
    /// Where this opening shows, instead of `island_place` (the launch greeting
    /// asks for the centre). Forgotten when the island closes.
    pub open_place: Mutex<Option<String>>,
}

impl PollGate {
    pub fn new() -> Self {
        Self {
            active: Mutex::new(false),
            cv: Condvar::new(),
            collapsed: AtomicBool::new(true),
            rect: Mutex::new(IslandRect::default()),
            ignoring: AtomicBool::new(false),
            collapsed_size: Mutex::new((STRIP_W, STRIP_H)),
            fullscreen: AtomicBool::new(false),
            dragging: AtomicBool::new(false),
            drag_grab: Mutex::new(None),
            expanded: AtomicBool::new(false),
            panel_offset: Mutex::new((0.0, 0.0)),
            panel_size: Mutex::new((PANEL_W, PANEL_H)),
            open_place: Mutex::new(None),
        }
    }

    pub fn set_rect(&self, rect: IslandRect) {
        *self.rect.lock().unwrap() = rect;
    }

    /// Forces the next poll tick to re-apply the flag (after a window resize).
    pub fn forget_ignore_state(&self) {
        self.ignoring.store(false, Ordering::Relaxed);
    }

    pub fn set_active(&self, on: bool) {
        let mut guard = self.active.lock().unwrap();
        *guard = on;
        self.cv.notify_all();
    }

    fn wait_until_active(&self) {
        let mut guard = self.active.lock().unwrap();
        while !*guard {
            guard = self.cv.wait(guard).unwrap();
        }
    }

    fn is_active(&self) -> bool {
        *self.active.lock().unwrap()
    }
}

/// The island's window. Taken as a window, not as a webview window: once the
/// Anteprima's page is a second webview in it (preview.rs, docked), Tauri no
/// longer counts it as a webview window and `get_webview_window` gives None,
/// so every move, resize and click-through of the island stopped silently
/// (26 Oct 2026). Its own page is `page(app)`.
pub fn window(app: &AppHandle) -> Option<tauri::Window> {
    app.get_window(WINDOW_LABEL)
}

/// The island's own page (the webview with the window's label).
pub fn page(app: &AppHandle) -> Option<tauri::Webview> {
    app.get_webview(WINDOW_LABEL)
}

pub fn cursor_physical() -> Option<(f64, f64)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x as f64, p.y as f64))
}

/// True while the left mouse button is held — the only signal we get that a
/// drag might be in flight before it reaches the window.
pub fn left_button_down() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

fn monitor_contains(m: &Monitor, x: f64, y: f64) -> bool {
    let p = m.position();
    let s = m.size();
    x >= p.x as f64
        && x < (p.x + s.width as i32) as f64
        && y >= p.y as f64
        && y < (p.y + s.height as i32) as f64
}

/// The display the island lives on: the primary one, the one under the cursor,
/// or the one the character was dragged to ("monitor:<name>"; back to the
/// primary one while that display is unplugged).
pub(crate) fn target_monitor(app: &AppHandle, pref: &str) -> Option<Monitor> {
    let monitors = app.available_monitors().ok()?;
    if let Some(name) = pref.strip_prefix("monitor:") {
        if let Some(m) = monitors.iter().find(|m| m.name().map(|n| n.as_str()) == Some(name)) {
            return Some(m.clone());
        }
    }
    if pref == "cursor" {
        if let Some((cx, cy)) = cursor_physical() {
            if let Some(m) = monitors.iter().find(|m| monitor_contains(m, cx, cy)) {
                return Some(m.clone());
            }
        }
    }
    app.primary_monitor()
        .ok()
        .flatten()
        .or_else(|| monitors.into_iter().next())
}

pub fn screen_info(app: &AppHandle, pref: &str) -> ScreenInfo {
    match target_monitor(app, pref) {
        Some(m) => {
            let scale = m.scale_factor();
            let p = m.position();
            let s = m.size();
            ScreenInfo {
                x: p.x as f64 / scale,
                y: p.y as f64 / scale,
                width: s.width as f64 / scale,
                height: s.height as f64 / scale,
                scale,
            }
        }
        None => ScreenInfo { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0, scale: 1.0 },
    }
}

/// "Riquadra e chiedi" (screenshot.rs, capture.ts): the window covers a whole
/// screen with the frozen picture; geometry and the full-screen watch keep off it.
pub static CAPTURING: AtomicBool = AtomicBool::new(false);

/// Places and sizes the window. `collapsed` picks the rest icon / wake strip box
/// instead of the panel. Both are pinned to the same corner (or edge centre) of
/// the work area, so the island never jumps when the window grows or shrinks,
/// and nothing ever sits on the taskbar.
pub fn apply_geometry(app: &AppHandle, gate: &PollGate, settings: &Settings, collapsed: bool) {
    // The Launcher: the user's window, sized and placed by them (popplace.rs).
    if launcher() {
        return;
    }
    // Covering a frozen screen (screenshot.rs): nothing moves it until that ends.
    if CAPTURING.load(Ordering::Relaxed) {
        return;
    }
    let Some(win) = window(app) else { return };
    let Some(m) = target_monitor(app, &settings.screen) else { return };

    let scale = m.scale_factor();
    let work = island_area(&m, settings);

    let (pw, ph) = if collapsed {
        let (lw, lh) = *gate.collapsed_size.lock().unwrap();
        ((lw * scale).round().max(1.0) as u32, (lh * scale).round().max(1.0) as u32)
    } else {
        panel_physical(gate, work, scale)
    };
    let open = !collapsed && gate.expanded.load(Ordering::Relaxed);
    let place = gate.open_place.lock().unwrap().clone();
    let pop = place.as_deref().filter(|_| open).and_then(|p| pop_origin(work, (pw, ph), p, settings, scale));
    *POP_SHIFT.lock().unwrap() = pop.map_or(0.0, |p| p.1);
    POP_OPEN.store(pop.is_some() || (open && place.as_deref() == Some("search")), Ordering::Relaxed);
    let (x, y) = match pop {
        Some((o, _)) => o,
        None => open_origin(work, (pw, ph), settings, place.as_deref(), scale, open),
    };
    // Open at the character's place: beside the character's own window, not over it.
    let at_home = pop.is_none() && place_origin(work, (pw, ph), place.as_deref().unwrap_or(&settings.island_place)).is_none();
    let (x, y) = if open && at_home {
        let (cx, cy) = *OPEN_CLEARANCE.lock().unwrap();
        clamp_to_work(work, (pw, ph), x + (cx * scale).round() as i32, y + (cy * scale).round() as i32)
    } else {
        (x, y)
    };
    // The open island stays where it was dragged to; closed, it is back home.
    let (x, y) = if open {
        let (dx, dy) = *gate.panel_offset.lock().unwrap();
        clamp_to_work(work, (pw, ph), x + (dx * scale).round() as i32, y + (dy * scale).round() as i32)
    } else {
        (x, y)
    };

    // Never SetWindowPos here (25/11/2026): called off the main thread it waits
    // for it, and the app hung at start. Tauri's calls go through its event loop.
    let _ = win.set_size(PhysicalSize::new(pw, ph));
    let _ = win.set_position(PhysicalPosition::new(x, y));
    // Moving across displays can rescale the window: re-assert the physical size.
    let _ = win.set_size(PhysicalSize::new(pw, ph));
    // Pinned as an app it stays an ordinary window (set_app_mode).
    if !app_mode() && !is_behind() {
        let _ = win.set_always_on_top(true);
        keep_out_of_alt_tab(&win);
    }
}

/// An island come out of the fixed bar under one of its elements ("pop:<x>:<w>",
/// x in logical px from the bar's left end, w the island's width): how far the
/// island sits off the window's centre, logical px, for the front end to move
/// it inside the window by as much.
pub static POP_SHIFT: Mutex<f64> = Mutex::new(0.0);
/// An island come out of the bar is open: a click elsewhere closes it (the cursor poll).
static POP_OPEN: AtomicBool = AtomicBool::new(false);
/// Room left between an island come out of the bar and the screen's side, logical px.
const POP_SIDE: f64 = 8.0;

/// The window of an island come out of the bar: the island centred under the
/// element but never past the screen's sides, the window as close to centred
/// on it as the work area lets it, against the band; and the island's shift.
fn pop_origin(work: (i32, i32, u32, u32), size: (u32, u32), place: &str, settings: &Settings, scale: f64) -> Option<((i32, i32), f64)> {
    let mut parts = place.strip_prefix("pop:")?.split(':');
    let x: f64 = parts.next()?.parse().ok().filter(|x: &f64| x.is_finite())?;
    let w: f64 = parts.next().and_then(|w| w.parse().ok()).filter(|w: &f64| w.is_finite() && *w > 0.0).unwrap_or(0.0);
    let (wx, wy, ww, wh) = work;
    let (pw, ph) = (size.0 as i32, size.1 as i32);
    let left = crate::appbar::window_rect().map(|r| r.0).unwrap_or(wx);
    // The island's centre: under the element, its sides within the screen.
    let half = (w * scale / 2.0).round() as i32;
    let side = (POP_SIDE * scale).round() as i32;
    let lo = wx + side + half;
    let hi = (wx + ww as i32 - side - half).max(lo);
    let centre = (left + (x * scale).round() as i32).clamp(lo, hi);
    let at = (centre - pw / 2).clamp(wx, (wx + ww as i32 - pw).max(wx));
    let y = if settings.home_anchor().1 == "bottom" { wy + wh as i32 - ph } else { wy };
    Some(((at, y), (centre - (at + pw / 2)) as f64 / scale))
}

/// The shift `apply_geometry` will give an island come out of the bar, before
/// the window is shown (set_expanded while the island is still closed).
pub fn pop_shift(app: &AppHandle, gate: &PollGate, settings: &Settings) -> f64 {
    let place = gate.open_place.lock().unwrap().clone();
    let Some(place) = place else { return 0.0 };
    let Some(m) = target_monitor(app, &settings.screen) else { return 0.0 };
    let scale = m.scale_factor();
    let work = island_area(&m, settings);
    let size = panel_physical(gate, work, scale);
    pop_origin(work, size, &place, settings, scale).map_or(0.0, |p| p.1)
}

/// How far the open island moves away from its edge so it opens beside the
/// character's own window (logical px, set by the front end).
pub static OPEN_CLEARANCE: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));

/// Where the window's corner is when the island is home (compact), physical px,
/// with the display's scale: the character beside an open island stays there.
pub fn home_panel_origin(app: &AppHandle, gate: &PollGate, settings: &Settings) -> Option<(PhysicalPosition<i32>, f64)> {
    let m = target_monitor(app, &settings.screen)?;
    let scale = m.scale_factor();
    let work = island_area(&m, settings);
    let size = panel_physical(gate, work, scale);
    let (x, y) = home_origin(work, size, settings, scale);
    Some((PhysicalPosition::new(x, y), scale))
}

/// The panel in physical px: the size the front end asked for, within the work area.
fn panel_physical(gate: &PollGate, work: (i32, i32, u32, u32), scale: f64) -> (u32, u32) {
    let (lw, lh) = *gate.panel_size.lock().unwrap();
    let pw = ((lw.max(PANEL_W) * scale).round() as u32).min(work.2.max(1));
    let ph = ((lh.max(PANEL_H) * scale).round() as u32).min(work.3.max(1));
    (pw.max(1), ph.max(1))
}

/// Where the window goes: home, or, open with `island_place` (or this opening's
/// `place`) set, the top, centre or bottom of the work area (horizontally centred).
fn open_origin(work: (i32, i32, u32, u32), size: (u32, u32), settings: &Settings, place: Option<&str>, scale: f64, open: bool) -> (i32, i32) {
    if !open {
        return home_origin(work, size, settings, scale);
    }
    match place_origin(work, size, place.unwrap_or(&settings.island_place)) {
        Some(o) => o,
        None => home_origin(work, size, settings, scale),
    }
}

/// The window's corner for an island opened at `place`; None = where the character is.
fn place_origin(work: (i32, i32, u32, u32), size: (u32, u32), place: &str) -> Option<(i32, i32)> {
    let (wx, wy, ww, wh) = work;
    let (pw, ph) = (size.0 as i32, size.1 as i32);
    let x = wx + (ww as i32 - pw) / 2;
    let y = match place {
        "top" => wy,
        "center" | "search" => wy + (wh as i32 - ph) / 2,
        "bottom" => wy + wh as i32 - ph,
        _ => return None,
    };
    Some((x, y))
}

/// The window's place when the island is not open: the side it is pinned to,
/// plus where the user dragged the character, kept on screen whatever the display.
fn home_origin(work: (i32, i32, u32, u32), size: (u32, u32), settings: &Settings, scale: f64) -> (i32, i32) {
    // With the fixed bar: at the character's slot, against the band (the work area ends there).
    let (h, v, ox, oy) = settings.home_anchor();
    let (x, y) = anchored_origin(work, size, h, v);
    clamp_to_work(
        work,
        size,
        x + (ox * scale).round() as i32,
        y + (oy * scale).round() as i32,
    )
}

/// cubic-bezier(.45, 0, .2, 1): the island's own closing curve (src/core/anim.ts).
fn close_curve(t: f64) -> f64 {
    let (x1, y1, x2, y2) = (0.45, 0.0, 0.2, 1.0);
    let at = |s: f64, a: f64, b: f64| 3.0 * (1.0 - s) * (1.0 - s) * s * a + 3.0 * (1.0 - s) * s * s * b + s * s * s;
    // x(s) grows with s: find the s whose x is t, then read y there.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if at(mid, x1, x2) < t { lo = mid } else { hi = mid }
    }
    at((lo + hi) / 2.0, y1, y2)
}

/// Same length as the island's closing animation.
const GLIDE_MS: f64 = 340.0;
static GLIDE: AtomicU64 = AtomicU64::new(0);

/// Ends a glide in progress (the island opened again).
pub fn stop_glide() {
    GLIDE.fetch_add(1, Ordering::SeqCst);
}

/// The open island was dragged away and is closing: the window slides back to
/// the character's place along the closing curve while the island shrinks,
/// instead of jumping there first.
pub fn glide_home(app: &AppHandle, gate: Arc<PollGate>, settings: &Settings) {
    if launcher() {
        return;
    }
    let Some(win) = window(app) else { return };
    let Some(m) = target_monitor(app, &settings.screen) else { return };
    let scale = m.scale_factor();
    let work = island_area(&m, settings);
    let size = panel_physical(&gate, work, scale);
    let to = home_origin(work, size, settings, scale);
    let Ok(from) = win.outer_position() else { return };
    if (from.x, from.y) == to {
        return;
    }
    let id = GLIDE.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        let start = Instant::now();
        loop {
            // Opened again, or already folded into the rest icon: stop here.
            if GLIDE.load(Ordering::SeqCst) != id || gate.expanded.load(Ordering::Relaxed) || gate.collapsed.load(Ordering::Relaxed) {
                return;
            }
            let t = (start.elapsed().as_secs_f64() * 1000.0 / GLIDE_MS).min(1.0);
            let e = close_curve(t);
            let x = from.x + ((to.0 - from.x) as f64 * e).round() as i32;
            let y = from.y + ((to.1 - from.y) as f64 * e).round() as i32;
            let _ = win.set_position(PhysicalPosition::new(x, y));
            if t >= 1.0 {
                return;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
    });
}

/// The open island was dropped with its window at `win_origin`: how far that is
/// from home, in logical px. Near home it snaps back (it touches the edge again),
/// and past the screen's edge it counts as at the edge, where the window is kept.
pub fn panel_offset_from_drop(app: &AppHandle, gate: &PollGate, settings: &Settings, win_origin: (i32, i32), win_size: (u32, u32)) -> Option<(f64, f64)> {
    let m = target_monitor(app, &settings.screen)?;
    let scale = m.scale_factor();
    let work = island_area(&m, settings);
    let place = gate.open_place.lock().unwrap().clone();
    let (hx, hy) = open_origin(work, win_size, settings, place.as_deref(), scale, true);
    let snap = |d: i32| if (d as f64 / scale).abs() < SNAP { 0 } else { d };
    let (x, y) = clamp_to_work(work, win_size, hx + snap(win_origin.0 - hx), hy + snap(win_origin.1 - hy));
    Some(((x - hx) as f64 / scale, (y - hy) as f64 / scale))
}

/// The largest the window may be on the island's screen, logical px (the work
/// area, or the whole screen over the taskbar).
pub fn panel_limits(app: &AppHandle, settings: &Settings) -> (f64, f64) {
    match target_monitor(app, &settings.screen) {
        Some(m) => {
            let (_, _, w, h) = island_area(&m, settings);
            let scale = m.scale_factor();
            (w as f64 / scale, h as f64 / scale)
        }
        None => (PANEL_W, PANEL_H),
    }
}

/// Top-left corner, in physical px, of a `size` window pinned to the requested
/// side of the `work` area (x, y, width, height).
fn anchored_origin(
    work: (i32, i32, u32, u32),
    size: (u32, u32),
    anchor_h: &str,
    anchor_v: &str,
) -> (i32, i32) {
    let (wx, wy, ww, wh) = work;
    let (pw, ph) = (size.0 as i32, size.1 as i32);
    let x = match anchor_h {
        "left" => wx,
        "right" => wx + ww as i32 - pw,
        _ => wx + (ww as i32 - pw) / 2,
    };
    let y = if anchor_v == "bottom" { wy + wh as i32 - ph } else { wy };
    (x, y)
}

fn clamp_to_work(work: (i32, i32, u32, u32), size: (u32, u32), x: i32, y: i32) -> (i32, i32) {
    let (wx, wy, ww, wh) = work;
    let max_x = (wx + ww as i32 - size.0 as i32).max(wx);
    let max_y = (wy + wh as i32 - size.1 as i32).max(wy);
    (x.clamp(wx, max_x), y.clamp(wy, max_y))
}

/// Snaps within this many logical px of an edge or of the centre line.
const SNAP: f64 = 16.0;

/// Where a drag left the character, turned into settings: the side the island opens
/// from (the third / half of the screen the icon is in, so the panel grows
/// towards the middle) and the offset from that side's home position, logical px.
/// `box_origin` is the rest box's top-left corner, `box_size` its size, both physical.
pub fn placement_from_drop(
    work: (i32, i32, u32, u32),
    box_origin: (i32, i32),
    box_size: (u32, u32),
    scale: f64,
) -> (String, String, f64, f64) {
    let (wx, wy, ww, wh) = work;
    let cx = box_origin.0 + box_size.0 as i32 / 2 - wx;
    let cy = box_origin.1 + box_size.1 as i32 / 2 - wy;
    let anchor_h = if cx < ww as i32 / 3 {
        "left"
    } else if cx > ww as i32 * 2 / 3 {
        "right"
    } else {
        "center"
    };
    let anchor_v = if cy > wh as i32 / 2 { "bottom" } else { "top" };
    let (hx, hy) = anchored_origin(work, box_size, anchor_h, anchor_v);
    let snap = |d: i32| {
        let d = d as f64 / scale;
        if d.abs() < SNAP { 0.0 } else { d.round() }
    };
    (
        anchor_h.to_string(),
        anchor_v.to_string(),
        snap(box_origin.0 - hx),
        snap(box_origin.1 - hy),
    )
}

/// The rest box's top-left corner for a window at `win_origin` of `win_size`:
/// both are pinned to the same side, so the box sits in the matching corner.
pub fn box_in_window(
    win_origin: (i32, i32),
    win_size: (u32, u32),
    box_size: (u32, u32),
    anchor_h: &str,
    anchor_v: &str,
) -> (i32, i32) {
    let (dw, dh) = (win_size.0 as i32 - box_size.0 as i32, win_size.1 as i32 - box_size.1 as i32);
    let x = match anchor_h {
        "left" => win_origin.0,
        "right" => win_origin.0 + dw,
        _ => win_origin.0 + dw / 2,
    };
    let y = if anchor_v == "bottom" { win_origin.1 + dh } else { win_origin.1 };
    (x, y)
}

/// Where the island may sit on `m`, physical px: the work area, or the whole
/// screen when the user wants it over the taskbar too.
fn island_area(m: &Monitor, settings: &Settings) -> (i32, i32, u32, u32) {
    // Open as an app it is an ordinary window: it stays off the taskbar, also in full screen.
    // With the fixed bar the work area (without the band) is the island's.
    if settings.over_taskbar && !app_mode() && settings.bar_edge().is_none() {
        let (p, s) = (m.position(), m.size());
        (p.x, p.y, s.width, s.height)
    } else {
        let wa = m.work_area();
        let (x, mut y, w, mut h) = (wa.position.x, wa.position.y, wa.size.width, wa.size.height);
        // The bar that hides by itself keeps no band, but the island opened
        // from it must not end up under it.
        if settings.bar_auto_hide() {
            let thick = (settings.bar_thickness() * m.scale_factor()).round() as u32;
            match settings.bar_edge() {
                Some("top") => {
                    y += thick as i32;
                    h = h.saturating_sub(thick);
                }
                Some(_) => h = h.saturating_sub(thick),
                None => {}
            }
        }
        (x, y, w, h)
    }
}

/// The `screen` setting for a character dropped with its centre at (x, y),
/// physical px: unchanged on the same display (or with "cursor"), otherwise
/// the display it was dropped on.
pub fn screen_for_drop(app: &AppHandle, settings: &Settings, x: f64, y: f64) -> String {
    if settings.screen == "cursor" {
        return settings.screen.clone();
    }
    let Ok(monitors) = app.available_monitors() else { return settings.screen.clone() };
    let Some(m) = monitors.iter().find(|m| monitor_contains(m, x, y)) else { return settings.screen.clone() };
    let primary = app.primary_monitor().ok().flatten();
    if primary.as_ref().map(|p| p.position()) == Some(m.position()) {
        return "primary".to_string();
    }
    match m.name() {
        Some(name) => format!("monitor:{name}"),
        None => settings.screen.clone(),
    }
}

/// The island's area (physical) and scale on its screen.
pub fn work_area(app: &AppHandle, settings: &Settings) -> Option<((i32, i32, u32, u32), f64)> {
    let m = target_monitor(app, &settings.screen)?;
    Some((island_area(&m, settings), m.scale_factor()))
}

/// Set by the foreground and minimize hooks (context.rs): look again now.
static FULLSCREEN_WAKE: Mutex<bool> = Mutex::new(false);
static FULLSCREEN_CV: Condvar = Condvar::new();

/// Another window came to the front or was minimized/restored: the full-screen
/// watch looks at once instead of up to two seconds later. Cheap, from a hook.
pub fn wake_fullscreen_watch() {
    if let Ok(mut w) = FULLSCREEN_WAKE.lock() {
        *w = true;
        FULLSCREEN_CV.notify_one();
    }
}

/// Waits for a wake or `max`; true when woken.
fn wait_fullscreen_wake(max: Duration) -> bool {
    let Ok(g) = FULLSCREEN_WAKE.lock() else {
        std::thread::sleep(max);
        return false;
    };
    match FULLSCREEN_CV.wait_timeout_while(g, max, |woken| !*woken) {
        Ok((mut g, _)) => std::mem::replace(&mut *g, false),
        Err(_) => false,
    }
}

/// Is a full-screen app in front? Looked at when the window in front changes or
/// one is minimized/restored (hooks in context.rs, after a short settle: a game
/// or a video takes the whole screen a moment after it comes forward), and every
/// two seconds as a safety net for what sends no event (F11 in the same window).
/// Cheap (one shell call).
pub fn spawn_fullscreen_watch(app: AppHandle, gate: Arc<PollGate>) {
    // The Launcher is an ordinary window: a full-screen app simply covers it.
    if launcher() {
        return;
    }
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    std::thread::spawn(move || loop {
        if wait_fullscreen_wake(Duration::from_secs(2)) {
            // Let the window settle into full screen; the events of a burst are one look.
            std::thread::sleep(Duration::from_millis(250));
            if let Ok(mut w) = FULLSCREEN_WAKE.lock() {
                *w = false;
            }
        }
        // Resting over the taskbar the cursor poll is parked: keep the icon in front from here.
        let over = app
            .try_state::<crate::Shared>()
            .map(|s| s.settings.lock().unwrap().over_taskbar)
            .unwrap_or(false);
        if over && gate.collapsed.load(Ordering::Relaxed) {
            raise_over_taskbar(&app);
        }
        // The fixed bar steps away from a full-screen app also when the shell does
        // not say so (the Windows taskbar hidden): one look at the window in front.
        if crate::appbar::window_rect().is_some() {
            crate::appbar::full_screen_seen(crate::taskwin::fullscreen_front());
        }
        // Our own full-screen overlay is not a full-screen app.
        if CAPTURING.load(Ordering::Relaxed) {
            continue;
        }
        let wanted = app
            .try_state::<crate::Shared>()
            .map(|s| s.settings.lock().unwrap().quiet_fullscreen)
            .unwrap_or(false);
        // QUNS_BUSY also when the window in front is our own (the island once
        // activated and then hidden): it hid the resting island for good, the
        // hidden island staying in front (26 Nov 2026). Never a full-screen app of ours.
        let busy = wanted
            && match unsafe { SHQueryUserNotificationState() } {
                Ok(s) if s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE => true,
                Ok(s) if s == QUNS_BUSY => !crate::taskwin::front_is_ours(),
                _ => false,
            };
        if gate.fullscreen.swap(busy, Ordering::Relaxed) == busy {
            continue;
        }
        crate::log::line(format!("full screen: {busy}"));
        // Only the resting icon goes away; an open island (a permission request)
        // stays where it is.
        if gate.collapsed.load(Ordering::Relaxed) {
            if let Some(win) = window(&app) {
                let _ = if busy { win.hide() } else { win.show() };
            }
        }
        let _ = app.emit_to(WINDOW_LABEL, "fullscreen", busy);
    });
}

/// A file dragged from Explorer onto the resting island over the taskbar: the
/// taskbar comes forward as soon as the drag crosses it, takes the drop itself,
/// and the island never sees the file. Resting, the cursor poll is parked and
/// the watch above only raises every two seconds, so while a button is held
/// the island takes the front back every 100 ms. One GetAsyncKeyState per tick,
/// and only while the user wants the island over the taskbar.
pub fn spawn_drag_raise(app: AppHandle, gate: Arc<PollGate>) {
    if launcher() {
        return;
    }
    let _ = RAISE_ON_FOREGROUND.set((app.clone(), gate.clone()));
    std::thread::spawn(move || {
        let mut over = false;
        let mut ticks: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(if over { 100 } else { 1000 }));
            ticks = ticks.wrapping_add(1);
            if !over || ticks % 10 == 0 {
                over = app
                    .try_state::<crate::Shared>()
                    .map(|s| s.settings.lock().unwrap().over_taskbar)
                    .unwrap_or(false);
            }
            // Open, the cursor poll already raises on its own.
            if over && gate.collapsed.load(Ordering::Relaxed) && left_button_down() {
                raise_over_taskbar(&app);
            }
        }
    });
}

static RAISE_ON_FOREGROUND: std::sync::OnceLock<(AppHandle, Arc<PollGate>)> = std::sync::OnceLock::new();

/// Another window came to the front (context.rs follows the foreground): the
/// Start menu, the search or a click on the taskbar bring the taskbar forward
/// and the resting island would stay behind it until the next two-second
/// raise. Raise now and again while the Start menu finishes opening or closing.
pub fn on_foreground_change(fg: HWND) {
    let Some((app, gate)) = RAISE_ON_FOREGROUND.get() else { return };
    step_aside_for(app, gate, fg);
    let over = app
        .try_state::<crate::Shared>()
        .map(|s| s.settings.lock().unwrap().over_taskbar)
        .unwrap_or(false);
    if !over || !gate.collapsed.load(Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        for ms in [0, 120, 350, 800] {
            std::thread::sleep(Duration::from_millis(ms));
            raise_over_taskbar(&app);
        }
    });
}

/// The open island stepped back behind a window that came to the front over it
/// (asked by Edoardo on 24 Oct 2026: the folder dialog of the Vassoio, a program
/// opened from the island… ended up under it). It is not closed: it waits right
/// behind that window and comes forward again with `come_forward`.
static BEHIND: AtomicBool = AtomicBool::new(false);

pub fn is_behind() -> bool {
    BEHIND.load(Ordering::Relaxed)
}

/// Another window is in front: the open island goes just behind it, like any
/// window when another is activated (docs/due-webview.md, step 3), while the
/// character stays in front in its own window. A click on the island brings it
/// forward again (the cursor poll). The taskbar, Start, the desktop and
/// EasyIsland's own windows (settings, preview, memory) change nothing.
fn step_aside_for(app: &AppHandle, gate: &PollGate, fg: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_ROOT};
    if app_mode() || gate.collapsed.load(Ordering::Relaxed) || !gate.expanded.load(Ordering::Relaxed) {
        return;
    }
    let Some(win) = window(app) else { return };
    let Some(me) = hwnd_of(&win) else { return };
    let fg = unsafe { GetAncestor(fg, GA_ROOT) };
    if fg.0.is_null() || fg == me || is_shell(fg) {
        return;
    }
    if app.get_window(crate::SETTINGS_LABEL).and_then(|w| hwnd_of(&w)) == Some(fg) {
        return;
    }
    let mut pid = 0u32;
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(fg, Some(&mut pid)) };
    if pid == std::process::id() {
        return;
    }
    let was_behind = BEHIND.swap(true, Ordering::Relaxed);
    // Tao's flag too: any later style change of its (set_ignore_cursor_events,
    // as the cursor crosses the island) rewrites WS_EX_TOPMOST from it, and the
    // island jumped back over the dialog (1.0.1, seen by Edoardo).
    let _ = win.set_always_on_top(false);
    keep_out_of_alt_tab(&win);
    unsafe {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
        let _ = SetWindowPos(me, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
        let _ = SetWindowPos(me, Some(fg), 0, 0, 0, 0, flags);
    }
    if !was_behind {
        crate::log::line("island behind the window in front");
    }
}

/// Taskbar, Start, search, notification area, desktop, task switcher: never a reason to
/// step back, nor the window in front for the fixed bar's title (fgwin.rs).
pub(crate) fn is_shell(hwnd: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    let class = String::from_utf16_lossy(buf.get(..n.max(0) as usize).unwrap_or_default());
    matches!(
        class.as_str(),
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow" | "Progman" | "WorkerW"
            | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland" | "XamlExplorerHostIslandWindow"
            | "MultitaskingViewFrame" | "ForegroundStaging" | "TaskListThumbnailWnd"
    )
}

/// An ordinary window (the Launcher) brought above the windows covering it,
/// without taking the keyboard from the app in use.
pub fn to_top_quietly(win: &tauri::Window) {
    let Some(hwnd) = hwnd_of(win) else { return };
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, flags);
    }
}

/// Back on top after `step_aside_for`: a click on the island, a permission, a
/// call or a question for it, the island closing or opening again.
pub fn come_forward(app: &AppHandle) {
    if !BEHIND.swap(false, Ordering::Relaxed) || app_mode() {
        return;
    }
    let Some(win) = window(app) else { return };
    let _ = win.set_always_on_top(true);
        keep_out_of_alt_tab(&win);
    let Some(hwnd) = hwnd_of(&win) else { return };
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
    raise_character(app);
}

/// A click on the character (beside the open island or in the fixed bar):
/// the open island hidden behind another window comes to the front, and only
/// one already in front is closed (asked by Edoardo on 4 Nov 2026). True when
/// it was behind and is now in front; false when it was in front already.
/// The character's window never activates, so the foreground still is the
/// window the user was in before the click.
/// Remember whether the UI asked to focus the island before it became visible.
static WANT_FOCUS: AtomicBool = AtomicBool::new(false);

pub fn set_want_focus(want: bool) {
    WANT_FOCUS.store(want, Ordering::Relaxed);
}

pub fn wants_focus() -> bool {
    WANT_FOCUS.load(Ordering::Relaxed)
}

/// True if any visible non-EasyIsland window sits above the island in Z-order
/// and overlaps its rectangle (even when `BEHIND` was not tripped by a focus change).
fn is_obscured(app: &AppHandle) -> bool {
    let Some(win) = window(app) else { return false };
    let Some(me) = hwnd_of(&win) else { return false };
    let own_pid = std::process::id();
    unsafe {
        if !IsWindowVisible(me).as_bool() {
            return false;
        }
        let mut me_rect = RECT::default();
        if GetWindowRect(me, &mut me_rect).is_err() {
            return false;
        }
        let mut cur = me;
        while let Ok(prev) = GetWindow(cur, GW_HWNDPREV) {
            if prev.0.is_null() {
                break;
            }
            cur = prev;
            if IsWindowVisible(prev).as_bool() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(prev, Some(&mut pid));
                if pid != own_pid {
                    let mut cloaked: u32 = 0;
                    let is_cloaked = DwmGetWindowAttribute(
                        prev,
                        DWMWA_CLOAKED,
                        &mut cloaked as *mut u32 as *mut _,
                        std::mem::size_of::<u32>() as u32,
                    )
                    .is_ok()
                        && cloaked != 0;
                    let ex = GetWindowLongPtrW(prev, GWL_EXSTYLE);
                    let click_through = (ex & (WS_EX_TRANSPARENT.0 as isize)) != 0;
                    if !is_cloaked && !click_through {
                        let mut r = RECT::default();
                        if GetWindowRect(prev, &mut r).is_ok()
                            && r.right - r.left > 2
                            && r.bottom - r.top > 2
                            && r.left < me_rect.right
                            && r.right > me_rect.left
                            && r.top < me_rect.bottom
                            && r.bottom > me_rect.top
                        {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

/// Prepares the island window to take keyboard focus cleanly from a hotkey, CLI flag, or hook.
pub fn prepare_search_focus(app: &AppHandle) {
    set_want_focus(true);
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX);
    }
    if let Some(win) = window(app) {
        let _ = win.unminimize();
        set_activating(&win, true);
    }
}

/// The first time the window shows after a start, WebView2 can miss the focus
/// it is given (its page is not up yet): the keys stayed on the window and the
/// chat's field got none (21 Dec 2026). Given again until the page has it, only
/// while the window itself holds it: never taken from another page or program.
fn keys_to_page(app: AppHandle, win: tauri::Window) {
    std::thread::spawn(move || {
        for ms in [60, 140, 300, 600, 1200] {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            let (a, w) = (app.clone(), win.clone());
            let (tx, rx) = std::sync::mpsc::channel();
            let _ = app.run_on_main_thread(move || {
                let stuck = wants_focus()
                    && hwnd_of(&w).is_some_and(|h| unsafe {
                        GetForegroundWindow() == h && windows::Win32::UI::Input::KeyboardAndMouse::GetFocus() == h
                    });
                if stuck {
                    if let Some(wv) = page(&a) {
                        let _ = wv.set_focus();
                    }
                }
                let _ = tx.send(stuck);
            });
            if !rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or(false) {
                return;
            }
        }
        crate::log::line("isola: la pagina non ha preso la tastiera");
    });
}

/// Unlocks Windows foreground activation and gives keyboard focus to the island window and its webview.
pub fn activate_window(app: &AppHandle, win: &tauri::Window) {
    set_activating(win, true);
    let app_handle = app.clone();
    let win_clone = win.clone();
    let run = move || {
        if !wants_focus() {
            return;
        }
        let Some(hwnd) = hwnd_of(&win_clone) else { return };
        let gained_fg = unsafe {
            use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                GetFocus, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_MENU,
            };
            use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, IsChild, SetForegroundWindow};

            let fg = GetForegroundWindow();
            let focus = GetFocus();
            // The window itself does not count: the keys stop there, the page's field gets none.
            let webview_focused = !focus.0.is_null() && IsChild(hwnd, focus).as_bool();
            if fg == hwnd && webview_focused {
                return;
            }
            let was_fg = fg == hwnd;
            if !was_fg {
                let cur_tid = GetCurrentThreadId();
                let fg_tid = if !fg.0.is_null() {
                    GetWindowThreadProcessId(fg, None)
                } else {
                    0
                };
                let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, true).as_bool();
                let _ = SetForegroundWindow(hwnd);
                let _ = BringWindowToTop(hwnd);
                if attached {
                    let _ = AttachThreadInput(cur_tid, fg_tid, false);
                }
                if GetForegroundWindow() != hwnd {
                    let key = |flags| INPUT {
                        r#type: INPUT_KEYBOARD,
                        Anonymous: INPUT_0 {
                            ki: KEYBDINPUT { wVk: VK_MENU, dwFlags: flags, ..Default::default() },
                        },
                    };
                    let _ = SendInput(
                        &[key(Default::default()), key(KEYEVENTF_KEYUP)],
                        std::mem::size_of::<INPUT>() as i32,
                    );
                    let _ = SetForegroundWindow(hwnd);
                    let _ = BringWindowToTop(hwnd);
                }
            }
            !was_fg
        };
        if let Some(wv) = page(&app_handle) {
            let _ = wv.set_focus();
            keys_to_page(app_handle.clone(), win_clone.clone());
        } else {
            let _ = win_clone.set_focus();
        }
        if !app_mode() {
            raise_over_taskbar(&app_handle);
        }
        if gained_fg {
            let _ = app_handle.emit_to(WINDOW_LABEL, "island-focused", ());
        }
    };
    let on_win_thread = hwnd_of(win)
        .map(|hwnd| unsafe {
            GetWindowThreadProcessId(hwnd, None) == windows::Win32::System::Threading::GetCurrentThreadId()
        })
        .unwrap_or(false);
    if on_win_thread {
        run();
    } else {
        let _ = app.run_on_main_thread(run);
    }
}

pub fn to_front(app: &AppHandle) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_ROOT};
    if !app_mode() {
        // On top unless it stepped back behind a window or another window covers it.
        if !is_behind() && !is_obscured(app) {
            return false;
        }
        come_forward(app);
        if wants_focus() {
            if let Some(win) = window(app) {
                activate_window(app, &win);
            }
        }
        return true;
    }
    let Some(win) = window(app) else { return false };
    let Some(me) = hwnd_of(&win) else { return false };
    if win.is_minimized().unwrap_or(false) {
        let _ = win.unminimize();
    } else {
        let fg = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOT) };
        if fg == me && !is_obscured(app) {
            return false;
        }
    }
    // Lift above any covering window while remaining HWND_NOTOPMOST in app mode.
    unsafe {
        let _ = SetWindowPos(
            me,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
        let _ = SetWindowPos(
            me,
            Some(HWND_NOTOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
    activate_window(app, &win);
    raise_character(app);
    true
}

/// Puts the island back at the top of the topmost band. The taskbar is topmost
/// too and comes forward whenever it is touched; Tauri's set_always_on_top does
/// nothing when the flag is already set, so this goes to Win32 directly.
///
/// While a file is being dragged, the picture under the cursor is a topmost
/// window of its own (`SysDragImage`, from the shell). Going to the very top
/// would cover it, and the file would vanish behind the island: then the
/// island goes just below it instead, still above the taskbar.
pub fn raise_over_taskbar(app: &AppHandle) {
    // Pinned as an app, or stepped back behind a window: nothing pulls it forward.
    if app_mode() || is_behind() {
        return;
    }
    let Some(win) = window(app) else { return };
    let Some(hwnd) = hwnd_of(&win) else { return };
    unsafe {
        let after = match FindWindowW(windows::core::w!("SysDragImage"), None) {
            Ok(drag) if !drag.is_invalid() && IsWindowVisible(drag).as_bool() => drag,
            _ => settings_in_front(app).unwrap_or(HWND_TOPMOST),
        };
        let _ = SetWindowPos(
            hwnd,
            Some(after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        );
    }
    raise_character(app);
}

/// True while the settings window is the active window (`keep_settings_above`).
static SETTINGS_FRONT: AtomicBool = AtomicBool::new(false);

/// The settings window, when it is in use and must stay above the island.
fn settings_in_front(app: &AppHandle) -> Option<HWND> {
    if !SETTINGS_FRONT.load(Ordering::Relaxed) {
        return None;
    }
    let win = app.get_window(crate::SETTINGS_LABEL)?;
    let hwnd = hwnd_of(&win)?;
    unsafe { IsWindowVisible(hwnd).as_bool() }.then_some(hwnd)
}

/// The island is topmost and covers the top of the screen, so the settings
/// window went behind it. While the settings window is active it joins the
/// topmost band above the island (and raise_over_taskbar puts the island just
/// below it); once another window is activated it is an ordinary window again,
/// so it never covers other programs.
pub fn keep_settings_above(app: &AppHandle, active: bool) {
    SETTINGS_FRONT.store(active, Ordering::Relaxed);
    let Some(win) = app.get_window(crate::SETTINGS_LABEL) else { return };
    let Some(hwnd) = hwnd_of(&win) else { return };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(if active { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// The island is the window under the cursor (not covered there).
fn hit_is(win: &tauri::Window, cx: f64, cy: f64) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT};
    let Some(me) = hwnd_of(win) else { return false };
    unsafe {
        let hit = WindowFromPoint(POINT { x: cx as i32, y: cy as i32 });
        !hit.0.is_null() && GetAncestor(hit, GA_ROOT) == me
    }
}

pub fn hwnd_of(win: &tauri::Window) -> Option<HWND> {
    let raw = win.hwnd().ok()?.0 as isize;
    if raw == 0 {
        return None;
    }
    Some(HWND(raw as *mut _))
}

/// Tao rewrites the extended style from its own flags at every change of them
/// Forces a window out of Alt+Tab and out of the Windows taskbar unconditionally
/// (used directly for auxiliary overlay windows like `personaggio`).
pub fn force_toolwindow(win: &tauri::Window) {
    let Some(hwnd) = hwnd_of(win) else { return };
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let want = (ex & !(WS_EX_APPWINDOW.0 as isize)) | (WS_EX_TOOLWINDOW.0 as isize);
        if want != ex {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    let _ = win.set_skip_taskbar(true);
}

/// (ignore cursor events, always on top) and drops WS_EX_TOOLWINDOW: the closed
/// island then showed in Alt+Tab. Put back unless it is open as an app.
pub fn keep_out_of_alt_tab(win: &tauri::Window) {
    if app_mode() {
        return;
    }
    force_toolwindow(win);
}

/// `set_ignore_cursor_events`, keeping the island out of Alt+Tab.
pub fn ignore_cursor(win: &tauri::Window, ignore: bool) {
    let _ = win.set_ignore_cursor_events(ignore && !launcher());
    keep_out_of_alt_tab(win);
}

/// WS_EX_NOACTIVATE keeps clicks from stealing focus; WS_EX_TOOLWINDOW keeps the
/// island out of Alt-Tab.
pub fn make_non_activating(win: &tauri::Window) {
    if launcher() {
        return;
    }
    let Some(hwnd) = hwnd_of(win) else { return };
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let want = (ex & !(WS_EX_APPWINDOW.0 as isize))
            | (WS_EX_NOACTIVATE.0 as isize)
            | (WS_EX_TOOLWINDOW.0 as isize);
        if want != ex {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    let _ = win.set_skip_taskbar(true);
}

/// The character's own window back at the top of the topmost band, above the
/// island it lies over (docs/due-webview.md). Called after every raise of the
/// island; when the island steps behind another window, the character stays
/// in front. Tauri's set_always_on_top does nothing once the flag is set.
pub fn raise_character(app: &AppHandle) {
    let Some(win) = app.get_window(crate::CHARACTER_LABEL) else { return };
    let Some(hwnd) = hwnd_of(&win) else { return };
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return;
        }
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        );
    }
}

/// Temporarily allow activation so a text field inside the island can be typed in.
/// Pinned as an app the window is always activatable, like any other.
pub fn set_activating(win: &tauri::Window, activating: bool) {
    if !activating && app_mode() {
        return;
    }
    let Some(hwnd) = hwnd_of(win) else { return };
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let base = if app_mode() {
            ex
        } else {
            (ex & !(WS_EX_APPWINDOW.0 as isize)) | (WS_EX_TOOLWINDOW.0 as isize)
        };
        let want = if activating {
            base & !(WS_EX_NOACTIVATE.0 as isize)
        } else {
            base | WS_EX_NOACTIVATE.0 as isize
        };
        if want != ex {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    if !app_mode() {
        let _ = win.set_skip_taskbar(true);
    }
}

/// 📌 "Tieni aperta": the open island is an ordinary window while it is pinned.
static APP_MODE: AtomicBool = AtomicBool::new(false);
static WANT_APP_MODE: AtomicBool = AtomicBool::new(false);

/// The Launcher (settings.rs `launcher`, 27 Nov 2026): the island's own window
/// is an ordinary Windows window (frame, taskbar, Alt+Tab, not on top), built so
/// at start and the same for the whole run: a change of the setting restarts
/// the app (lib.rs apply_settings), WebView2 transparency is fixed at creation.
/// Everything that shapes, moves or hides the island is off; open/closed is
/// shown/hidden (lib.rs set_collapsed).
static LAUNCHER: AtomicBool = AtomicBool::new(false);

/// Called once, before the windows are built.
pub fn init_launcher(on: bool) {
    LAUNCHER.store(on, Ordering::Relaxed);
}

pub fn launcher() -> bool {
    LAUNCHER.load(Ordering::Relaxed)
}

/// An ordinary window: pinned as an app, or the Launcher.
pub fn app_mode() -> bool {
    launcher() || APP_MODE.load(Ordering::Relaxed)
}

pub fn wants_app_mode() -> bool {
    WANT_APP_MODE.load(Ordering::Relaxed)
}

/// 📌 on: the open island becomes an ordinary app window — a button on the
/// taskbar and in Alt+Tab, activatable, no longer always on top (other windows
/// may cover it), and a click on its taskbar button minimises it (that needs
/// WS_MINIMIZEBOX). 📌 off (or the island closing, which drops the pin): back to
/// the usual tool window, non-activating, out of the taskbar and on top.
/// Every place that raises the island (apply_geometry, raise_over_taskbar,
/// set_activating) checks `app_mode` first.
pub fn set_app_mode(app: &AppHandle, on: bool) {
    WANT_APP_MODE.store(on, Ordering::Relaxed);
    if on && app.try_state::<crate::Shared>().is_some_and(|s| s.gate.collapsed.load(Ordering::Relaxed)) {
        return;
    }
    apply_app_mode(app, on);
}

/// Applies `app_mode` immediately without overwriting `WANT_APP_MODE` (used when collapsing/expanding).
pub fn apply_app_mode(app: &AppHandle, on: bool) {
    if launcher() || APP_MODE.swap(on, Ordering::Relaxed) == on {
        return;
    }
    let Some(win) = window(app) else { return };
    if !on && win.is_minimized().unwrap_or(false) {
        let _ = win.unminimize();
    }
    if let Some(hwnd) = hwnd_of(&win) {
        let (tool, noact, appw) = (WS_EX_TOOLWINDOW.0 as isize, WS_EX_NOACTIVATE.0 as isize, WS_EX_APPWINDOW.0 as isize);
        let minbox = WS_MINIMIZEBOX.0 as isize;
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let ex = if on { (ex & !tool & !noact) | appw } else { (ex & !appw) | tool | noact };
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            SetWindowLongPtrW(hwnd, GWL_STYLE, if on { style | minbox } else { style & !minbox });
            let _ = SetWindowPos(
                hwnd,
                Some(if on { HWND_NOTOPMOST } else { HWND_TOPMOST }),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    // Tao's own flags follow, so its later calls agree with the window.
    let _ = win.set_always_on_top(!on);
    let _ = win.set_skip_taskbar(!on);
    if !on {
        make_non_activating(&win);
    } else if wants_focus() {
        activate_window(app, &win);
    } else if let Some(wv) = page(app) {
        // Just pinned with a click on it: keep focus inside the webview instead of bouncing it.
        let _ = wv.set_focus();
    } else {
        let _ = win.set_focus();
    }
    crate::log::line(format!("island as an app: {on}"));
}

/// The taskbar button only while the island is open as an app: closed, nothing
/// shows as running (asked by Edoardo on 24 Oct 2026). EasyIsland pinned to the
/// taskbar opens it with a click: a second start lands in the single-instance
/// handler (lib.rs), which opens the island.
pub fn apply_taskbar(app: &AppHandle) {
    let Some(win) = window(app) else { return };
    let _ = win.set_skip_taskbar(!app_mode());
    keep_out_of_alt_tab(&win);
}

/// A permission or a question while the pinned island is behind other windows:
/// its taskbar button flashes until the island is brought forward (FLASHW_TIMERNOFG).
/// Nothing when it is not pinned (it is on top anyway) or already in front.
pub fn flash_if_behind(app: &AppHandle) {
    if !app_mode() {
        // Stepped back behind a window: a request comes forward by itself.
        come_forward(app);
        return;
    }
    let Some(win) = window(app) else { return };
    let Some(hwnd) = hwnd_of(&win) else { return };
    unsafe {
        if GetForegroundWindow() == hwnd {
            return;
        }
        let info = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd,
            dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG,
            uCount: 0,
            dwTimeout: 0,
        };
        let _ = FlashWindowEx(&info);
    }
}

/// Position, size and scale of the monitor the island lives on. Any change here
/// means the island has to be placed again.
fn current_screen_key(app: &AppHandle) -> Option<(i32, i32, u32, u32, u64)> {
    let pref = app
        .try_state::<crate::Shared>()
        .map(|s| s.settings.lock().unwrap().screen.clone())
        .unwrap_or_else(|| "primary".into());
    let m = target_monitor(app, &pref)?;
    let p = m.position();
    let size = m.size();
    Some((p.x, p.y, size.width, size.height, m.scale_factor().to_bits()))
}

/// Emits `cursor` (window-logical coordinates) at ~60 Hz while the island is
/// visible. Parked on a condvar the rest of the time.
pub fn spawn_cursor_poll(app: AppHandle, gate: Arc<PollGate>) {
    // The Launcher: no click-through, no opening on hover, nothing to watch.
    if launcher() {
        return;
    }
    std::thread::spawn(move || {
        // Remembered across wakes so a display change while hidden is noticed the
        // moment the island comes back.
        let mut last_screen: Option<(i32, i32, u32, u32, u64)> = None;
        loop {
            gate.wait_until_active();
            let mut last = (f64::MIN, f64::MIN);
            let mut ticks: u32 = 0;
            let mut over_taskbar = false;
            // Far from the island nothing needs 60 Hz: the gaze barely changes
            // there and nothing can be clicked. Sample at 20 Hz until it comes close.
            let mut slow = false;
            let mut last_raise = Instant::now();
            let mut was_down = left_button_down();
            while gate.is_active() {
                std::thread::sleep(Duration::from_millis(if slow { 50 } else { 16 }));
                // The island may have collapsed during the sleep: a tick on stale
                // data would turn click-through back on over the rest icon.
                if !gate.is_active() {
                    break;
                }

                ticks = ticks.wrapping_add(1);
                // The taskbar comes forward on every touch: over it, take the
                // front back within a few frames (one cheap async SetWindowPos).
                if over_taskbar && last_raise.elapsed() >= RAISE_EVERY {
                    last_raise = Instant::now();
                    raise_over_taskbar(&app);
                }
                // Monitors get plugged in, unplugged, rearranged and rescaled, and
                // an island pinned to coordinates that no longer exist is an island
                // nobody can reach. Checked about twice a second — the cursor poll
                // is already running, so this costs one monitor query.
                if ticks % 30 == 0 {
                    over_taskbar = app
                        .try_state::<crate::Shared>()
                        .map(|s| s.settings.lock().unwrap().over_taskbar)
                        .unwrap_or(false);
                    let now = current_screen_key(&app);
                    if now.is_some() && now != last_screen {
                        let first = last_screen.is_none();
                        last_screen = now;
                        if !first {
                            crate::log::line("display layout changed — repositioning".to_string());
                            let _ = app.emit_to(WINDOW_LABEL, "screen-changed", ());
                        }
                    }
                }

                let Some(win) = window(&app) else { continue };
                // An island come out of the bar closes at a press anywhere but on
                // it or on the bar (where the element's own click decides).
                let down_now = left_button_down();
                if down_now && !was_down && POP_OPEN.load(Ordering::Relaxed) && pressed_away(&win, &gate) {
                    let _ = app.emit_to(WINDOW_LABEL, "click-away", ());
                }
                was_down = down_now;
                // Pinned as an app and minimised: nothing to look at or click.
                if app_mode() && win.is_minimized().unwrap_or(false) {
                    slow = true;
                    continue;
                }
                let Ok(origin) = win.outer_position() else { continue };
                let scale = win.scale_factor().unwrap_or(1.0);
                let Some((cx, cy)) = cursor_physical() else { continue };
                let x = (cx - origin.x as f64) / scale;
                let y = (cy - origin.y as f64) / scale;
                let size = match win.inner_size() {
                    Ok(s) => (s.width as f64 / scale, s.height as f64 / scale),
                    Err(_) => (PANEL_W, PANEL_H),
                };
                if (x - last.0).abs() < 1.0 && (y - last.1).abs() < 1.0 {
                    continue;
                }
                last = (x, y);

                // Click-through: the window only takes the mouse over the island
                // shape. A small entry margin means the flag is already off by the
                // time a moving cursor reaches a button.
                let r = *gate.rect.lock().unwrap();
                let on_island = r.w > 0.0
                    && x >= r.x - HIT_MARGIN
                    && x <= r.x + r.w + HIT_MARGIN
                    && y >= r.y - HIT_MARGIN
                    && y <= r.y + r.h + HIT_MARGIN;

                // A file being dragged has to be able to find us. WS_EX_TRANSPARENT
                // — what click-through is on Windows — hides the window from
                // WindowFromPoint, so OLE finds no drop target. So while a button is
                // held *near the island* (its shape plus DROP_MARGIN), the window
                // takes the mouse. Only there: the whole panel used to, and the panel
                // is much larger than the island (and grows when a drag opens it), so
                // a file dragged near the top of the screen and dropped somewhere else
                // was swallowed. Elsewhere the drag goes through to the app below.
                let down = left_button_down();

                let near_island = r.w > 0.0
                    && x >= r.x - DROP_MARGIN
                    && x <= r.x + r.w + DROP_MARGIN
                    && y >= r.y - DROP_MARGIN
                    && y <= r.y + r.h + DROP_MARGIN;
                let dragging = down && near_island && x >= 0.0 && x <= size.0 && y >= 0.0 && y <= size.1;

                // Collapsed, the whole window is the rest icon or the wake strip,
                // and it must always take the mouse. Checked here too because
                // set_collapsed can land between the check above and this line.
                let accept = on_island
                    || dragging
                    || gate.dragging.load(Ordering::Relaxed)
                    || gate.collapsed.load(Ordering::Relaxed);
                if gate.ignoring.load(Ordering::Relaxed) == accept {
                    gate.ignoring.store(!accept, Ordering::Relaxed);
                    ignore_cursor(&win, !accept);
                    // Reaching the character over the taskbar: be in front before the click.
                    if accept && over_taskbar {
                        raise_over_taskbar(&app);
                    }
                }

                // Behind a window, a click on the part of the island still in view
                // brings it forward.
                if is_behind() && on_island && down && hit_is(&win, cx, cy) {
                    come_forward(&app);
                }

                let dx = (r.x - x).max(x - (r.x + r.w)).max(0.0);
                let dy = (r.y - y).max(y - (r.y + r.h)).max(0.0);
                slow = !down && !gate.dragging.load(Ordering::Relaxed)
                    && (r.w <= 0.0 || dx.hypot(dy) > FAR_FROM_ISLAND);
                let _ = win.emit("cursor", CursorPayload { x, y });
            }
            // Parking: this thread is the last one to touch the flag, so it has
            // the final say — a resting island takes the mouse.
            if gate.collapsed.load(Ordering::Relaxed) {
                if let Some(win) = window(&app) {
                    ignore_cursor(&win, false);
                }
                gate.forget_ignore_state();
            }
        }
    });
}

/// The cursor is neither on the island's shape nor on the fixed bar.
fn pressed_away(win: &tauri::Window, gate: &PollGate) -> bool {
    let Some((cx, cy)) = cursor_physical() else { return false };
    if let Some((bx, by, bw, bh)) = crate::appbar::window_rect() {
        if cx >= bx as f64 && cx < (bx + bw as i32) as f64 && cy >= by as f64 && cy < (by + bh as i32) as f64 {
            return false;
        }
    }
    let Ok(origin) = win.outer_position() else { return false };
    let scale = win.scale_factor().unwrap_or(1.0);
    let (x, y) = ((cx - origin.x as f64) / scale, (cy - origin.y as f64) / scale);
    let r = *gate.rect.lock().unwrap();
    !(r.w > 0.0 && x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h)
}

pub fn set_ignore_cursor(app: &AppHandle, ignore: bool) {
    if let Some(win) = window(app) {
        ignore_cursor(&win, ignore);
    }
}

#[cfg(test)]
mod tests {
    use super::{box_in_window, clamp_to_work, place_origin, placement_from_drop, PANEL_H, PANEL_W};

    const WORK: (i32, i32, u32, u32) = (0, 0, 1920, 1040);

    #[test]
    fn open_place_is_centred_on_the_work_area() {
        let size = (720, 560);
        assert_eq!(place_origin(WORK, size, "top"), Some((600, 0)));
        assert_eq!(place_origin(WORK, size, "center"), Some((600, 240)));
        assert_eq!(place_origin(WORK, size, "search"), Some((600, 240)));
        assert_eq!(place_origin(WORK, size, "bottom"), Some((600, 480)));
        assert_eq!(place_origin(WORK, size, "character"), None);
    }

    /// The front end lays the island out inside a window of this size: if the two
    /// disagree, a bottom-anchored island ends up outside the window, invisible.
    #[test]
    fn panel_size_matches_the_front_end() {
        let layout = include_str!("../../src/core/layout.ts");
        assert!(layout.contains(&format!("export const PANEL_W = {};", PANEL_W as i64)), "PANEL_W differs from layout.ts");
        assert!(layout.contains(&format!("export const PANEL_H = {};", PANEL_H as i64)), "PANEL_H differs from layout.ts");
    }

    #[test]
    fn drop_picks_the_nearest_side_and_keeps_the_spot() {
        // Top centre, a few px off: snaps back home.
        let (h, v, ox, oy) = placement_from_drop(WORK, (944, 6), (40, 40), 1.0);
        assert_eq!((h.as_str(), v.as_str(), ox, oy), ("center", "top", 0.0, 0.0));
        // Left third, halfway down the top half.
        let (h, v, ox, oy) = placement_from_drop(WORK, (300, 200), (40, 40), 1.0);
        assert_eq!((h.as_str(), v.as_str(), ox, oy), ("left", "top", 300.0, 200.0));
        // Bottom right, offsets are measured from that corner.
        let (h, v, ox, oy) = placement_from_drop(WORK, (1700, 900), (40, 40), 1.0);
        assert_eq!((h.as_str(), v.as_str(), ox, oy), ("right", "bottom", -180.0, -100.0));
        // HiDPI: offsets are logical.
        let (_, _, ox, _) = placement_from_drop(WORK, (400, 0), (80, 80), 2.0);
        assert_eq!(ox, 200.0);
    }

    #[test]
    fn rest_box_sits_in_the_anchored_corner() {
        assert_eq!(box_in_window((100, 0), (720, 320), (40, 40), "center", "top"), (440, 0));
        assert_eq!(box_in_window((100, 50), (720, 320), (40, 40), "right", "bottom"), (780, 330));
        assert_eq!(box_in_window((100, 50), (720, 320), (40, 40), "left", "top"), (100, 50));
    }

    #[test]
    fn window_stays_on_screen() {
        assert_eq!(clamp_to_work(WORK, (720, 320), -50, 900), (0, 720));
        assert_eq!(clamp_to_work(WORK, (720, 320), 1500, 10), (1200, 10));
    }
}

#[cfg(test)]
mod glide_tests {
    use super::close_curve;

    #[test]
    fn closing_curve_starts_slow_and_lands() {
        assert!(close_curve(0.0).abs() < 1e-6);
        assert!((close_curve(1.0) - 1.0).abs() < 1e-6);
        assert!(close_curve(0.2) < 0.2, "eases in");
        assert!(close_curve(0.8) > 0.9, "lands softly");
        let mut prev = 0.0;
        for i in 1..=20 {
            let v = close_curve(i as f64 / 20.0);
            assert!(v >= prev);
            prev = v;
        }
    }
}
