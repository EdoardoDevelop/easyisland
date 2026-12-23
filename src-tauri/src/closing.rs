// Windows shuts down, restarts or signs out while the chat is working (Edoardo,
// 22 Dec 2026: the laptop went off in the middle of a turn on a server's iDRAC,
// and that answer was lost). Windows' own screen says what is going on, with its
// «Spegni comunque»: EasyIsland never cancels a shutdown by itself, and one that
// is forced or critical goes on at once. What was cut is offered again at the
// next start (chat_log::interrupted).
//
// The question (WM_QUERYENDSESSION) reaches the character's window, the one that
// is always there, through a subclass as in appbar.rs: at rest nothing runs.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager};
use windows::core::HSTRING;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{WM_ENDSESSION, WM_QUERYENDSESSION};

use crate::i18n::{t, tf};

const SUBCLASS_ID: usize = 0xEA5D;
/// lParam of both messages: an installer that wants the files, a forced end.
const ENDSESSION_CLOSEAPP: isize = 0x1;
const ENDSESSION_CRITICAL: isize = 0x4000_0000;

/// The session is ending: a turn that fails now was cut, not wrong (chat_log::failed).
static ENDING: AtomicBool = AtomicBool::new(false);

pub fn ending() -> bool {
    ENDING.load(Ordering::Relaxed)
}

/// Windows is asked to wait only for work going on, and never when it cannot.
fn waits(running: usize, flags: isize) -> bool {
    running > 0 && flags & (ENDSESSION_CLOSEAPP | ENDSESSION_CRITICAL) == 0
}

/// Called on the main thread at start, once the character's window is there.
pub fn watch(app: &AppHandle) {
    let Some(h) = app.get_window(crate::CHARACTER_LABEL).and_then(|w| crate::island::hwnd_of(&w)) else { return };
    unsafe {
        let _ = SetWindowSubclass(h, Some(subclass), SUBCLASS_ID, 0);
    }
}

unsafe extern "system" fn subclass(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    match msg {
        WM_QUERYENDSESSION => {
            let n = crate::team::running_count();
            if waits(n, lp.0) {
                let why = if n == 1 {
                    t("La chat sta ancora lavorando: se spegni ora la risposta si interrompe.").to_string()
                } else {
                    tf("{n} conversazioni della chat stanno ancora lavorando: se spegni ora si interrompono.", &[("n", &n)])
                };
                let _ = ShutdownBlockReasonCreate(h, &HSTRING::from(why));
                crate::log::line(format!("spegnimento chiesto con la chat al lavoro ({n}): Windows avvisa"));
                return LRESULT(0);
            }
        }
        WM_ENDSESSION => {
            let _ = ShutdownBlockReasonDestroy(h);
            if wp.0 != 0 {
                ENDING.store(true, Ordering::Relaxed);
            }
        }
        _ => {}
    }
    DefSubclassProc(h, msg, wp, lp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_work_going_on_makes_windows_ask() {
        assert!(waits(1, 0));
        assert!(!waits(0, 0));
        assert!(!waits(2, ENDSESSION_CRITICAL));
        assert!(!waits(2, ENDSESSION_CLOSEAPP));
        // Signing out (ENDSESSION_LOGOFF) asks as a shutdown does.
        assert!(waits(1, 0x8000_0000u32 as i32 as isize));
    }
}
