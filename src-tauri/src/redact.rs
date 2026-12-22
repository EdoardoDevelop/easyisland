// Passwords and keys written in the chat stay out of what EasyIsland keeps on
// disk: the history (chat_log.rs), the diary and the notes of the memory
// (memory.rs). The engine still gets the message as written: the user gave the
// password to have it used. On the laptop (8 Nov 2026) the passwords of
// Proxmox, Windows Server and an SSH login were in the diary, where
// memory_search finds them and hands them to any engine.
//
// What counts as a password: a word with letters and digits and a capital or a
// symbol that is *said* to be one: «password: X», «la password è X», «pwd X»,
// «utente // X», «root / X»; or that has a password's shape and comes a few
// words after «password» in the same sentence; or a key or token
// (moments::looks_secret). A password seen once is masked everywhere after,
// until EasyIsland closes (kept in memory only): so a code taken for one is
// lost in every page. 22 Dec 2026, on the laptop: any «X / Y» was a login and
// its password, and «3CXBackupCmd / 3CXRestoreCmd», «*77* / *77*EXT*» and a
// server's model became «••••••» in the memory.

use std::collections::HashSet;
use std::sync::Mutex;

pub const MASK: &str = "••••••";

/// Passwords seen since EasyIsland started: masked wherever they come back.
static KNOWN: Mutex<Option<HashSet<String>>> = Mutex::new(None);

const KEYWORDS: &[&str] = &[
    "password", "passwd", "passw", "pwd", "psw", "pass", "pw", "passphrase", "secret", "segreto", "segreta", "token", "apikey",
    "chiave", "pin", "credenziali", "credenziale", "parola",
];
/// How many words after a keyword a password may be ("la password del Proxmox è …").
const NEAR: usize = 5;

/// A word as written, without what wraps it: "(Abc123!)" → "Abc123!".
fn core(word: &str) -> &str {
    word.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' | '`' | ',' | ';' | '«' | '»' | '“' | '”' | '*'))
        .trim_end_matches(['.', ':'])
}

/// A word that can only be a password: letters, digits, and a capital or a symbol.
fn strong(word: &str) -> bool {
    let w = core(word);
    let n = w.chars().count();
    if !(6..=64).contains(&n) || w.contains("://") || w.contains(":\\") || w.starts_with('\\') || w.starts_with('/') || w.contains('@') && w.contains('.') && !w.contains('!') {
        return false;
    }
    // A file name ("comunale1.xlsx", "COMUNALE1.rdm").
    if w.rsplit_once('.').is_some_and(|(a, ext)| !a.is_empty() && (2..=4).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphabetic())) {
        return false;
    }
    let alpha = w.chars().any(char::is_alphabetic);
    let digit = w.chars().any(|c| c.is_ascii_digit());
    let upper = w.chars().any(char::is_uppercase);
    let lower = w.chars().any(char::is_lowercase);
    // A host name or a code has only "-", "_" and "." ("falchi-pve01", "DDT-2026-002"): not a symbol here.
    let symbol = w.chars().any(|c| "!@#$%^&*?+=~;,|<>".contains(c));
    // Without a symbol: capitals, small letters and digits only ("Estate2026"), never a name with "_.-" ("EasyIsland_0.2.0").
    alpha && digit && (symbol || (upper && lower && w.chars().all(char::is_alphanumeric)))
}

/// A code to dial or a placeholder («*77*EXT*», «#21#»), not a password.
fn dial_code(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !matches!(c, '*' | '#') && !c.is_alphanumeric());
    w.starts_with(['*', '#']) && w.chars().nth(1).is_some_and(|c| c.is_ascii_digit())
        && w.chars().all(|c| matches!(c, '*' | '#') || c.is_ascii_digit() || c.is_ascii_uppercase())
}

/// The shape of a password also when nothing says it is one: a symbol in it, or
/// digits at its end or in two places («Estate2026», «xK7mP2qa»). Not a
/// model or a command («R740xd», «3CXRestoreCmd»).
fn shaped(word: &str) -> bool {
    let w = core(word);
    if dial_code(word) {
        return false;
    }
    if w.chars().any(|c| !c.is_alphanumeric()) {
        return true;
    }
    let groups = w.split(|c: char| !c.is_ascii_digit()).filter(|g| !g.is_empty()).count();
    let tail = w.chars().rev().take_while(char::is_ascii_digit).count();
    (tail >= 2 && w.starts_with(char::is_alphabetic)) || (groups >= 2 && w.chars().count() >= 8)
}

/// The word before says that a password comes now: «password:», «è», «=».
fn says_so(before: &str) -> bool {
    keyword(before) || before.ends_with([':', '=']) || matches!(before.to_lowercase().as_str(), "è" | "e'" | "é" | "is" | "//")
}

/// A user's name, for «root / X».
fn login_name(word: &str) -> bool {
    matches!(core(word).to_lowercase().as_str(), "root" | "admin" | "administrator" | "amministratore" | "utente" | "user" | "username" | "login" | "sa" | "ubnt" | "calvin" | "guest" | "operator")
}

fn keyword(word: &str) -> bool {
    let w = core(word).to_lowercase();
    let w = w.trim_end_matches(['=', ':']);
    KEYWORDS.contains(&w) || w.starts_with("password") || w.starts_with("pwd")
}

/// The passwords in a text (see the top of the file), to mask.
fn found(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        for (i, w) in words.iter().enumerate() {
            // "password: X", "pwd=X": the value glued to the keyword.
            if let Some((k, v)) = w.split_once(['=', ':']) {
                if keyword(k) && strong(v) {
                    out.push(core(v).to_string());
                }
            }
            if keyword(w) {
                let mut before = *w;
                for x in words.iter().skip(i + 1).take(NEAR) {
                    if strong(x) && (says_so(before) || shaped(x)) {
                        out.push(core(x).to_string());
                    }
                    // The sentence ends: what follows speaks of something else.
                    if x.ends_with(['.', ';']) || x.ends_with(").") {
                        break;
                    }
                    before = *x;
                }
            }
            // "root // X", "admin / X": a login, then its password.
            // A single «/» divides anything («3CXBackupCmd / 3CXRestoreCmd»): only
            // after a user's name, or where a password is spoken of just before.
            let login = i > 0 && (*w == "//" || (*w == "/" && words.get(..i).is_some_and(|b| {
                b.last().is_some_and(|u| login_name(u)) || b.iter().rev().take(NEAR).any(|u| keyword(u))
            })));
            if login {
                if let Some(x) = words.get(i + 1).filter(|x| strong(x) && !dial_code(x)) {
                    out.push(core(x).to_string());
                }
            }
            if crate::moments::looks_secret(core(w)) {
                out.push(core(w).to_string());
            }
        }
    }
    out
}

/// Learns the passwords of `text` without changing it (for a file read as a whole).
pub fn learn(text: &str) {
    let seen = found(text);
    if seen.is_empty() {
        return;
    }
    // Also without its last symbols: a command writes "Abc123!" as 'Abc123'\!'' (seen on the laptop).
    let stems: Vec<String> = seen
        .iter()
        .map(|s| s.trim_end_matches(|c: char| !c.is_alphanumeric()).to_string())
        .filter(|s| s.chars().count() >= 8 && s.chars().any(|c| c.is_ascii_digit()) && s.chars().any(char::is_alphabetic))
        .collect();
    let mut known = KNOWN.lock().unwrap();
    known.get_or_insert_with(HashSet::new).extend(seen.into_iter().chain(stems));
}

/// Weak passwords the user gave for a sign-in (chat_login.rs), with their user:
/// a plain word («calvin»), so masked only as a whole word and only in a text
/// that speaks of a password or of that user, or any note with the word would lose it.
static WEAK: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// A password known for certain: the user wrote it and it is used to sign in.
pub fn learn_given(password: &str, user: &str) {
    if strong(password) && password.chars().count() >= 8 {
        KNOWN.lock().unwrap().get_or_insert_with(HashSet::new).insert(password.to_string());
        return;
    }
    let mut weak = WEAK.lock().unwrap();
    let pair = (password.to_string(), user.to_string());
    if !password.is_empty() && !weak.contains(&pair) {
        weak.push(pair);
    }
}

fn mask_weak(text: String) -> String {
    let weak = WEAK.lock().unwrap();
    let mut out = text;
    for (password, user) in weak.iter() {
        if !out.contains(password.as_str()) {
            continue;
        }
        let about = out.split(|c: char| c.is_whitespace() || matches!(c, ':' | '=' | '/' | ',')).any(|w| {
            let w = core(w);
            keyword(w) || (w == user && user != password && !user.is_empty())
                || matches!(w.to_lowercase().as_str(), "utente" | "user" | "username" | "login" | "accesso")
        });
        if !about {
            continue;
        }
        let mut masked = String::with_capacity(out.len());
        let mut from = 0;
        for (i, m) in out.match_indices(password.as_str()) {
            let end = i + m.len();
            let inside = out.get(..i).and_then(|s| s.chars().next_back()).is_some_and(char::is_alphanumeric)
                || out.get(end..).and_then(|s| s.chars().next()).is_some_and(char::is_alphanumeric);
            masked.push_str(out.get(from..i).unwrap_or_default());
            masked.push_str(if inside { m } else { MASK });
            from = end;
        }
        masked.push_str(out.get(from..).unwrap_or_default());
        out = masked;
    }
    out
}

/// `text` with its passwords, and the ones seen before, as "••••••".
pub fn redact(text: &str) -> String {
    mask_weak(redact_known(text))
}

fn redact_known(text: &str) -> String {
    learn(text);
    let known = KNOWN.lock().unwrap();
    let Some(known) = known.as_ref().filter(|k| !k.is_empty()) else { return text.to_string() };
    let mut out = text.to_string();
    // Longest first: a password that contains another is masked whole.
    let mut list: Vec<&String> = known.iter().collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for s in list {
        if out.contains(s.as_str()) {
            out = out.replace(s.as_str(), MASK);
        }
    }
    out
}

/// Once per PC (the mark `redatto-1` in %LOCALAPPDATA%\EasyIsland): the
/// passwords already in the history and in the memory's files become "••••••".
/// No copy is kept: a copy would keep the passwords.
pub fn scrub_once() {
    let mark = crate::settings::local_dir().join("redatto-1");
    if mark.exists() {
        return;
    }
    let files = md_files(&crate::memory::dir());
    let texts: Vec<(std::path::PathBuf, String)> = files.into_iter().filter_map(|p| std::fs::read_to_string(&p).ok().map(|t| (p, t))).collect();
    // First everything is read, so a password seen in one place is masked in all.
    for (_, t) in &texts {
        learn(t);
    }
    crate::chat_log::learn_secrets();
    let mut changed = crate::chat_log::scrub();
    for (p, t) in &texts {
        let clean = redact(t);
        if clean != *t && crate::memory::write_whole(p, &clean).is_ok() {
            changed += 1;
        }
    }
    let _ = std::fs::write(&mark, "");
    if changed > 0 {
        crate::log::line(format!("password tolte da cronologia e memoria: {changed} file o conversazioni"));
    }
}

/// The .md files of a folder and its subfolders.
fn md_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(list) = std::fs::read_dir(&d) else { continue };
        for e in list.flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")) {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weak_password_given_for_a_sign_in_goes_too() {
        let text = "se chiede l'accesso: utente capo, password di default: girasole";
        assert_eq!(redact(text), text);
        learn_given("girasole", "capo");
        assert_eq!(redact(text), format!("se chiede l'accesso: utente capo, password di default: {MASK}"));
        assert_eq!(redact("capo girasole"), format!("capo {MASK}"));
        // The word elsewhere, or inside another one, stays.
        assert_eq!(redact("olio di girasole"), "olio di girasole");
        assert_eq!(redact("password: girasoleX"), "password: girasoleX");
    }

    #[test]
    fn passwords_go_words_stay() {
        assert_eq!(redact("prova a verificare in ssh la pwd: Zx9trader@2026"), format!("prova a verificare in ssh la pwd: {MASK}"));
        assert_eq!(redact("se vuoi la password è root // Qw3rtyTrinit!"), format!("se vuoi la password è root // {MASK}"));
        assert_eq!(redact("password del Proxmox (Qw3rtyTrinit!) è corretta"), format!("password del Proxmox ({MASK}) è corretta"));
        assert_eq!(redact("riprova le pass: Lilium456!"), format!("riprova le pass: {MASK}"));
        // Seen once, masked elsewhere too.
        assert_eq!(redact("1: Lilium456! 2: DHCP"), format!("1: {MASK} 2: DHCP"));
        for (text, secret) in [
            ("la password del server è Passw0rdXy", "Passw0rdXy"), ("root / Tramonto77", "Tramonto77"), ("credenziali admin / Vento!88", "Vento!88"),
            ("pwd=aB3dE5fG", "aB3dE5fG"), ("password del NAS in sede Estate2031", "Estate2031"), ("password: R750xa", "R750xa"), ("la pass `Sole*4433`", "Sole*4433"),
        ] {
            assert_eq!(redact(text), text.replace(secret, MASK), "{text}");
        }
        // Not passwords: codes, versions, paths, addresses, plain words.
        for keep in [
            "Linux `sudo -u phonesystem 3CXBackupCmd ...` / `3CXRestoreCmd ...`; `--pwd=`, `-l/--log=`",
            "in conflitto con l'Hot Desking (`*77*EXT*` / `*77*5*`) e danno forbidden",
            "- Login: primo tasto BLF, `*77*` / `*77*EXT*` (EXT = interno, poi PIN voicemail). Logout `*77*5*`",
            "PIN della voicemail, poi `*77*EXT*`",
            "non c'è una password salvata per il R740xd",
            "una password. Il server R640xs2 è di prova",
            "la password di Windows la trovi in RDM",
            "il DDT-2026-002 per COM3-DC, versione 1.0.33",
            "password in C:\\Users\\Edoardo\\Desktop\\Rubrica2024.csv",
            "token: 22 nuovi, 809163 in cache",
            "pin del server 192.168.0.248 su https://pve01.locale:8006",
        ] {
            assert_eq!(redact(keep), keep, "{keep}");
        }
    }
}

#[cfg(test)]
mod live {
    /// What the rule finds in the .md files under EI_DIRS (`;` between them), and
    /// what the one before 22 Dec 2026 found and this does not: shapes only
    /// (A a 9), never the words. Read only.
    /// EI_DIRS=… cargo test --lib redact::live::on_a_real_memory -- --ignored --nocapture
    #[test]
    #[ignore]
    fn on_a_real_memory() {
        use super::*;
        let before = |text: &str| -> Vec<(String, String)> {
            let mut out = Vec::new();
            for line in text.lines() {
                let words: Vec<&str> = line.split_whitespace().collect();
                for (i, w) in words.iter().enumerate() {
                    if keyword(w) {
                        out.extend(words.iter().skip(i + 1).take(NEAR).filter(|x| strong(x)).map(|x| (core(x).to_string(), "vicina".to_string())));
                    }
                    if matches!(*w, "//" | "/") && i > 0 {
                        out.extend(words.get(i + 1).filter(|x| strong(x)).map(|x| (core(x).to_string(), format!("dopo {w}"))));
                    }
                }
            }
            out
        };
        let shape = |s: &str| s.chars().map(|c| if c.is_ascii_digit() { '9' } else if c.is_uppercase() { 'A' } else if c.is_alphabetic() { 'a' } else { c }).collect::<String>();
        let (mut now, mut gone) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for dir in std::env::var("EI_DIRS").unwrap().split(';') {
            for f in md_files(std::path::Path::new(dir)) {
                let text = std::fs::read_to_string(&f).unwrap_or_default();
                let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let found = found(&text);
                for (w, how) in before(&text) {
                    if !found.contains(&w) {
                        gone.insert((shape(&w), how, name.clone()));
                    }
                }
                now.extend(found.iter().map(|w| (shape(w), name.clone())));
            }
        }
        for (s, n) in &now { println!("COPERTA {s} · {n}") }
        for (s, h, n) in &gone { println!("NON PIU' {s} · {h} · {n}") }
    }

    /// `EI_TEXT=<file> EI_OUT=<file> cargo test --lib redact::live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn redact_file() {
        let text = std::fs::read_to_string(std::env::var("EI_TEXT").expect("EI_TEXT")).unwrap();
        super::learn(&text);
        let out = super::redact(&text);
        std::fs::write(std::env::var("EI_OUT").expect("EI_OUT"), &out).unwrap();
    }
}
