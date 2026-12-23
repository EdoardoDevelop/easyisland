// Signing in with a user and password the user wrote in the chat (Edoardo,
// 22 Dec 2026: «io gli avevo dato le credenziali per accedere
// automaticamente»). The rules:
// - only a password the user wrote in that conversation, and only in the
//   sign-in form of the site open in the tab;
// - no click («se gli scrivo le password significa che voglio che faccia in
//   autonomia»). A card only where writing it cannot have meant that: the same
//   password on a second site the user never named here (a page may have sent
//   the engine there), or a conversation in read-only;
// - refused twice by a site, it is not tried again until the user writes: some
//   sites lock the account;
// - the password masked in the history and in the log too, weak ones included.
//
// The engine gives `password` to preview_login: it has it already, it was in
// the message. All is decided here, by the tool, so it is the same for every
// engine and nothing on the way to it (hooks, steps, Telegram) shows the
// password (`mask`). What the user wrote is kept in memory only, until the
// conversation is closed; after a restart it must be written again.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::i18n::{t, tf};

/// Messages kept for each conversation.
const KEEP: usize = 40;
/// Shorter than this a «password» is any piece of a sentence.
const SHORTEST: usize = 4;
const CARD_WAIT_SECS: u64 = 300;

/// Refusals of a site after which the same password is not sent again.
const TRIES: usize = 2;

/// Where a password was used in a conversation: site, password, refusals.
static USED: LazyLock<Mutex<HashMap<String, Vec<(String, String, usize)>>>> = LazyLock::new(Default::default);
static WROTE: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);

/// A message typed by the user (the chat's page says it: another engine's request is not one).
pub fn user_wrote(sid: &str, text: &str) {
    // They may have put it right, or said to try again.
    if let Some(used) = USED.lock().unwrap_or_else(|e| e.into_inner()).get_mut(sid) {
        used.iter_mut().for_each(|u| u.2 = 0);
    }
    let mut all = WROTE.lock().unwrap_or_else(|e| e.into_inner());
    let mine = all.entry(sid.to_string()).or_default();
    mine.push(text.chars().take(20_000).collect());
    if mine.len() > KEEP {
        mine.remove(0);
    }
}

pub fn forget(sid: &str) {
    USED.lock().unwrap_or_else(|e| e.into_inner()).remove(sid);
    WROTE.lock().unwrap_or_else(|e| e.into_inner()).remove(sid);
}

/// The password stands in the text as a word of its own, not inside another one.
fn holds(text: &str, password: &str) -> bool {
    text.match_indices(password).any(|(i, m)| {
        let before = text.get(..i).and_then(|s| s.chars().next_back());
        let after = text.get(i + m.len()..).and_then(|s| s.chars().next());
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

fn written_by_user(sid: &str, password: &str) -> bool {
    password.chars().count() >= SHORTEST
        && WROTE.lock().unwrap_or_else(|e| e.into_inner()).get(sid).is_some_and(|l| l.iter().any(|m| holds(m, password)))
}

/// No click for this site: the first one this password goes to, one it was
/// already used on, or one the user named in the conversation.
fn meant_for(sid: &str, host: &str, password: &str) -> bool {
    let first = match USED.lock().unwrap_or_else(|e| e.into_inner()).get(sid) {
        Some(used) => {
            let mut same = used.iter().filter(|u| u.1 == password).peekable();
            same.peek().is_none() || same.any(|u| u.0 == host)
        }
        None => true,
    };
    first || WROTE.lock().unwrap_or_else(|e| e.into_inner()).get(sid).is_some_and(|l| l.iter().any(|m| names(m, host)))
}

/// The text names the site, as an address: not as the end of another one («x-sito.it», «sito.it.altro.com»).
fn names(text: &str, host: &str) -> bool {
    let text = text.to_lowercase();
    let part = |c: char| c.is_alphanumeric() || c == '-';
    text.match_indices(host).any(|(i, m)| {
        let mut after = text.get(i + m.len()..).unwrap_or_default().chars();
        let goes_on = match after.next() {
            Some('.') => after.next().is_some_and(part),
            Some(c) => part(c),
            None => false,
        };
        !goes_on && !text.get(..i).and_then(|s| s.chars().next_back()).is_some_and(|c| part(c) || c == '.' || c == '@')
    })
}

fn refusals(sid: &str, host: &str, password: &str) -> usize {
    USED.lock().unwrap_or_else(|e| e.into_inner()).get(sid).and_then(|l| l.iter().find(|u| u.0 == host && u.1 == password).map(|u| u.2)).unwrap_or(0)
}

/// It went into the page: where, and whether the page still asks for it.
pub fn used(host: &str, password: &str, refused: bool) {
    let sid = crate::preview::conv_now().unwrap_or_default();
    note_used(&sid, host, password, refused);
}

fn note_used(sid: &str, host: &str, password: &str, refused: bool) {
    let mut all = USED.lock().unwrap_or_else(|e| e.into_inner());
    let mine = all.entry(sid.to_string()).or_default();
    match mine.iter_mut().find(|u| u.0 == host && u.1 == password) {
        Some(u) => u.2 = if refused { u.2 + 1 } else { 0 },
        None => mine.push((host.to_string(), password.to_string(), usize::from(refused))),
    }
}

/// A preview_login that carries a password.
pub fn given(args: &Value) -> Option<&str> {
    args.get("password").and_then(Value::as_str).filter(|p| !p.is_empty())
}

/// The password of a preview_login out of what goes around (hook events, cards, recipes).
pub fn mask(args: &mut Value) {
    if given(args).is_some() {
        args["password"] = json!(crate::redact::MASK);
    }
}

/// The rules above, with the card where one is needed. Ok: the password may go in this page.
pub async fn ask(app: &AppHandle, tab: u32, host: &str, user: &str, password: &str) -> Result<(), String> {
    let sid = crate::preview::conv_now().unwrap_or_default();
    if sid.is_empty() || !written_by_user(&sid, password) {
        return Err(t("Questa password non l'ha scritta l'utente in questa conversazione (o EasyIsland è stata riavviata da allora): non la uso. Chiedi all'utente di scriverla qui, di salvarla in Impostazioni → Chat → Strumenti e lavoro o di entrare lui.").into());
    }
    // From now on it is masked, whatever the answer; also where it already is.
    crate::redact::learn_given(password, user);
    let chat = app.state::<crate::Chats>().find(&sid);
    if let Some(id) = chat.as_ref().and_then(|c| c.log_id()) {
        crate::chat_log::scrub_one(&id);
    }
    if refusals(&sid, host, password) >= TRIES {
        return Err(tf("{s} ha già rifiutato due volte questo utente e password: non riprovare, potrebbe bloccare l'accesso. Dillo all'utente e chiedi se sono giusti.", &[("s", &host)]));
    }
    if meant_for(&sid, host, password) && !chat.is_some_and(|c| c.read_only()) {
        crate::log::line(format!("anteprima: accesso a {host} con la password scritta in chat, senza chiedere"));
        return Ok(());
    }
    let payload = json!({
        "hook_event_name": "PermissionRequest",
        "tool_name": "mcp__easyisland__preview_login",
        "tool_input": { "site": host, "user": user, "from_chat": true },
        "easyisland_chat": true,
        "easyisland_wait_secs": CARD_WAIT_SECS,
        "conv": sid,
    });
    let id = crate::pipe::new_request_id();
    let stops = crate::preview::stops();
    // Straight to the card: no «Sempre», no «Per tutto il lavoro», no mode answers for the user.
    let mut asked = std::pin::pin!(crate::pipe::request_decision_as(app, &id, payload));
    let decision = loop {
        match tokio::time::timeout(Duration::from_millis(400), asked.as_mut()).await {
            Ok(d) => break d,
            // «Ferma»: the card goes with the turn (pipe.rs `Asked`).
            Err(_) if crate::preview::stops() != stops => return Err(crate::stopped_text()),
            Err(_) => {}
        }
    };
    match decision.as_deref() {
        Some("allow" | "always" | "job") => {}
        Some(_) => return Err(t("L'utente ha negato l'accesso: non riprovare.").into()),
        None => return Err(t("Nessuna risposta alla richiesta di accesso: accesso non fatto.").into()),
    }
    // What was allowed is this site: the page may have gone elsewhere meanwhile.
    if crate::preview::site_of(&tab.to_string()).as_deref() != Some(host) {
        return Err(tf("La pagina non è più su {s}: accesso non fatto.", &[("s", &host)]));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_password_the_user_wrote_here() {
        user_wrote("login-a", "se chiede l'accesso: utente root, password: sole.mare");
        assert!(written_by_user("login-a", "sole.mare"));
        assert!(!written_by_user("login-b", "sole.mare"), "another conversation");
        assert!(!written_by_user("login-a", "sole.mar"), "a piece of it");
        assert!(!written_by_user("login-a", "altra"));
        assert!(!written_by_user("login-a", "se"), "too short");
        forget("login-a");
        assert!(!written_by_user("login-a", "sole.mare"));
    }

    #[test]
    fn no_click_where_the_user_meant_it() {
        let (s, p) = ("login-c", "sole.mare");
        user_wrote(s, "password sole.mare, poi fai lo stesso su https://nas.locale:5001/ e su 192.168.0.24.");
        assert!(meant_for(s, "192.168.0.10", p), "the first site");
        note_used(s, "192.168.0.10", p, false);
        assert!(meant_for(s, "192.168.0.10", p), "again there");
        assert!(meant_for(s, "nas.locale", p) && meant_for(s, "192.168.0.24", p), "named by the user");
        for other in ["altro.example", "92.168.0.24", "192.168.0.2", "locale"] {
            assert!(!meant_for(s, other, p), "{other}");
        }
        assert!(!names("vai su sito.it.altro.example", "sito.it") && !names("x-sito.it", "sito.it"));
        forget(s);
    }

    #[test]
    fn a_refused_password_is_not_tried_for_ever() {
        let (s, h, p) = ("login-d", "192.168.0.10", "sole.mare");
        note_used(s, h, p, true);
        note_used(s, h, p, true);
        assert_eq!(refusals(s, h, p), TRIES);
        user_wrote(s, "riprova");
        assert_eq!(refusals(s, h, p), 0);
        forget(s);
    }

    #[test]
    fn the_password_never_goes_around() {
        let mut a = json!({ "tab": "1", "user": "root", "password": "sole.mare" });
        mask(&mut a);
        assert!(!a.to_string().contains("sole.mare") && given(&a).is_some());
        let mut b = json!({ "tab": "1" });
        mask(&mut b);
        assert_eq!(b, json!({ "tab": "1" }));
    }
}
