// Signing in with a user and password the user wrote in the chat (Edoardo,
// 22 Dec 2026: «io gli avevo dato le credenziali per accedere
// automaticamente»). His three rules:
// - only a password the user wrote in that conversation, and only in the
//   sign-in form of the site open in the tab;
// - Consenti every time, on a card with the site and the user, never the password;
// - the password masked in the history and in the log too, weak ones included.
//
// The engine gives `password` to preview_login: it has it already, it was in
// the message. The card is asked here, by the tool, so it is the same for
// every engine and nothing on the way to it (hooks, steps, Telegram) shows the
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

static WROTE: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);

/// A message typed by the user (the chat's page says it: another engine's request is not one).
pub fn user_wrote(sid: &str, text: &str) {
    let mut all = WROTE.lock().unwrap_or_else(|e| e.into_inner());
    let mine = all.entry(sid.to_string()).or_default();
    mine.push(text.chars().take(20_000).collect());
    if mine.len() > KEEP {
        mine.remove(0);
    }
}

pub fn forget(sid: &str) {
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

/// The three rules, then the card. Ok: the user clicked Consenti for this
/// site and this user, and the page is still there.
pub async fn ask(app: &AppHandle, tab: u32, host: &str, user: &str, password: &str) -> Result<(), String> {
    let sid = crate::preview::conv_now().unwrap_or_default();
    if sid.is_empty() || !written_by_user(&sid, password) {
        return Err(t("Questa password non l'ha scritta l'utente in questa conversazione (o EasyIsland è stata riavviata da allora): non la uso. Chiedi all'utente di scriverla qui, di salvarla in Impostazioni → Chat → Strumenti e lavoro o di entrare lui.").into());
    }
    // From now on it is masked, whatever the answer; also where it already is.
    crate::redact::learn_given(password, user);
    if let Some(id) = app.state::<crate::Chats>().find(&sid).and_then(|c| c.log_id()) {
        crate::chat_log::scrub_one(&id);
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
    fn the_password_never_goes_around() {
        let mut a = json!({ "tab": "1", "user": "root", "password": "sole.mare" });
        mask(&mut a);
        assert!(!a.to_string().contains("sole.mare") && given(&a).is_some());
        let mut b = json!({ "tab": "1" });
        mask(&mut b);
        assert_eq!(b, json!({ "tab": "1" }));
    }
}
