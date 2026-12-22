// Small append-only log at %LOCALAPPDATA%\EasyIsland\easyisland.log — the Windows
// equivalent of nbLog() in HookServer.swift. Nothing leaves the machine.

use std::io::Write;

use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::settings;

pub fn line(message: impl AsRef<str>) {
    let t = unsafe { GetLocalTime() };
    let stamp = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    );
    let dir = settings::local_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("easyisland.log");
    turn_over(&path, MAX_LOG);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        // One write per line: writeln! on a File writes in pieces, and two threads
        // mixed their lines ("10:44:312026-11-30 10:44:31 ...", laptop log, 30 Nov 2026).
        let _ = file.write_all(format!("{stamp} {}\n", mask(message.as_ref())).as_bytes());
    }
}

/// Past this the log becomes `easyisland.prima.log` and a new one starts: before
/// 22 Dec 2026 it was deleted, and a day of work with several engines left hours.
const MAX_LOG: u64 = 2_000_000;

/// Keeps the log from growing forever: the full one takes the place of the previous one.
fn turn_over(path: &std::path::Path, max: u64) {
    if !std::fs::metadata(path).is_ok_and(|m| m.len() > max) {
        return;
    }
    // Held by another program: start fresh rather than grow.
    if std::fs::rename(path, path.with_file_name("easyisland.prima.log")).is_err() {
        let _ = std::fs::remove_file(path);
    }
}

/// Words after which a token follows ("Authorization: Bearer x", "-Token x").
const BEFORE_SECRET: &[&str] = &["bearer", "basic", "token", "-token", "--token", "-password", "--password", "-apikey", "--api-key"];
/// Names of URL or command parameters that hold a secret ("?token=x", "key=x").
const SECRET_PARAMS: &[&str] = &["token", "access_token", "refresh_token", "key", "api_key", "apikey", "password", "pwd", "secret", "client_secret", "auth", "sig"];
/// Where a word ends in a command or URL.
const SEPARATORS: &[char] = &['"', '\'', '`', '(', ')', '{', '}', '[', ']', ',', ';', '<', '>'];

/// A line as it goes to disk: tokens, keys and passwords in commands and URLs
/// become "••••••" (CLAUDE.md: never a secret on disk). Until 9 Nov 2026 a
/// command opencode asked to run wrote its `Authorization: Bearer …` here.
pub(crate) fn mask(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, prev: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        out.push_str(&mask_word(word, prev));
        *prev = word.trim_end_matches(':').to_lowercase();
        word.clear();
    };
    for c in text.chars() {
        if c.is_whitespace() || SEPARATORS.contains(&c) {
            flush(&mut word, &mut prev, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut prev, &mut out);
    crate::redact::redact(&out)
}

fn mask_word(word: &str, prev: &str) -> String {
    let mask = crate::redact::MASK;
    if BEFORE_SECRET.contains(&prev) && word.chars().count() >= 8 {
        return mask.into();
    }
    if crate::moments::looks_secret(word) || (["ac_", "ow_"].iter().any(|p| word.starts_with(p)) && word.len() >= 20) {
        return mask.into();
    }
    // "url?token=x&room=y", "key=x": only the values of the secret ones.
    if word.contains('=') {
        let (head, query) = match word.split_once('?') {
            Some((h, q)) => (format!("{h}?"), q),
            None => (String::new(), word),
        };
        let parts: Vec<String> = query
            .split('&')
            .map(|pair| match pair.split_once('=') {
                Some((k, v)) if !v.is_empty() && SECRET_PARAMS.contains(&k.trim_start_matches('-').to_lowercase().as_str()) => format!("{k}={mask}"),
                _ => pair.to_string(),
            })
            .collect();
        return format!("{head}{}", parts.join("&"));
    }
    word.to_string()
}

/// Once per PC (mark `log-pulito-1`): the log written before [`mask`] existed,
/// masked the same way. No copy is kept.
pub fn scrub_once() {
    let dir = settings::local_dir();
    let mark = dir.join("log-pulito-1");
    if mark.exists() {
        return;
    }
    let path = dir.join("easyisland.log");
    if let Ok(text) = std::fs::read_to_string(&path) {
        let clean: Vec<String> = text.lines().map(mask).collect();
        let _ = std::fs::write(&path, clean.join("\n") + "\n");
    }
    let _ = std::fs::write(&mark, "");
}

/// The errors of a loop that keeps reaching a server (Telegram, Agent Chat).
/// The same error is logged once and the wait grows 10, 20, 40, 60 s: with
/// no network on 20 Nov 2026 each wrote a line every 10 s for 15 minutes.
#[derive(Default)]
pub struct Retry {
    fails: u32,
    last: String,
}

impl Retry {
    /// One more failure: logs it if new, and says how long to wait.
    pub fn failed(&mut self, area: &str, error: &str) -> std::time::Duration {
        self.fails += 1;
        if self.fails == 1 || error != self.last {
            line(format!("{area}: {error}"));
            self.last = error.to_string();
        }
        std::time::Duration::from_secs((10u64 << (self.fails - 1).min(3)).min(60))
    }

    /// It answered: after failures, says so once.
    pub fn ok(&mut self, area: &str) {
        if self.fails > 1 {
            line(format!("{area}: di nuovo raggiungibile dopo {} tentativi", self.fails));
        }
        self.fails = 0;
        self.last.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::mask;

    #[test]
    fn retry_waits_longer_and_resets() {
        let mut r = super::Retry::default();
        let waits: Vec<u64> = (0..5).map(|_| r.failed("prova", "rete").as_secs()).collect();
        assert_eq!(waits, [10, 20, 40, 60, 60]);
        r.ok("prova");
        assert_eq!(r.failed("prova", "rete").as_secs(), 10);
    }

    #[test]
    fn a_full_log_is_kept_once() {
        let dir = std::env::temp_dir().join(format!("easyisland-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (log, before) = (dir.join("easyisland.log"), dir.join("easyisland.prima.log"));
        for text in ["primo giorno", "secondo giorno"] {
            std::fs::write(&log, text).unwrap();
            super::turn_over(&log, 1000);
            assert!(log.exists(), "sotto il limite resta");
            super::turn_over(&log, 5);
            assert!(!log.exists());
            assert_eq!(std::fs::read_to_string(&before).unwrap(), text);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tokens_and_keys_never_reach_the_log() {
        let m = crate::redact::MASK;
        let line = mask(r#"opencode chiede: shell Invoke-RestMethod -Uri "https://chat.example/api/messages?room=general&token=abcd1234efgh5678" -Headers @{ Authorization = "Bearer yiwOPPqY1_Kq1opYobRh1_sen11BLt39xx" }"#);
        assert!(!line.contains("yiwOPPqY1"), "{line}");
        assert!(!line.contains("abcd1234efgh5678"), "{line}");
        assert!(line.contains("room=general"), "{line}");
        assert!(line.contains(&format!("Bearer {m}")), "{line}");
        assert!(!mask("curl -H 'Authorization: Basic dXNlcjpwYXNzd29yZA=='").contains("dXNlcjpw"));
        assert!(!mask("token ac_Abcdefghijklmnop1234567890xyz salvato").contains("ac_Abc"));
        assert!(!mask("chiave sk-ant-api03-abcdefghijklmnopqrstuvwxyz123456").contains("abcdefghijklmnop"));
        // Ordinary lines stay as they are.
        let plain = "2 chat: turno opencode in 26.1 s (primo testo 1.2 s), con ricetta";
        assert_eq!(mask(plain), plain);
        assert_eq!(mask("agentchat: collegato come casa"), "agentchat: collegato come casa");
        assert_eq!(mask("Token di Agent Chat non valido: creane uno"), "Token di Agent Chat non valido: creane uno");
    }
}

#[cfg(test)]
mod live {
    /// The real log, masked, without writing it: `cargo test --lib log::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_real_log_masked() {
        let path = crate::settings::local_dir().join("easyisland.log");
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let (mut changed, mut bearer) = (0, 0);
        for l in text.lines() {
            let m = super::mask(l);
            if m != l {
                changed += 1;
                if changed <= 15 {
                    println!("{}", m.chars().take(160).collect::<String>());
                }
            }
            bearer += usize::from(m.contains("Bearer ") && !m.contains(&format!("Bearer {}", crate::redact::MASK)));
        }
        println!("righe cambiate {changed} su {}, Bearer rimasti {bearer}", text.lines().count());
    }
}
