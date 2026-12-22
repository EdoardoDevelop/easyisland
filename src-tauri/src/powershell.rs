//! Which PowerShell commands of the chat ask in «Automatica» (22 Dec 2026).
//!
//! Until now a command asked whenever something in it was not recognised (a
//! backtick, a `$(…)`), and every new way of writing a harmless one brought a
//! card back (Edoardo: «ogni volta c'è qualcosa»). Here it is the other way
//! round: a command goes on unless it holds one of the listed actions. For the
//! engines whose shell is always PowerShell (Antigravity, EasyIsland's own
//! terminal mode); opencode, that may use bash, keeps `opencode::delicate`.
//!
//! The command is read as PowerShell reads it: a text between quotes is one
//! word (what it says is not a command), a comment is nothing, a backtick only
//! escapes, what runs inside `$(…)` is judged like the rest.

use crate::opencode::{PHRASES, WORDS};

/// Aliases and commands that only PowerShell has, besides `opencode::WORDS`.
const ALIASES: &[&str] = &["ri", "rp", "clc", "spps", "saps", "start", "sp", "invoke-wmimethod", "invoke-cimmethod", "remove-ciminstance", "wmic"];
/// Writing a file asks for no card, as the engine's own file tool (the places of keys apart).
const WRITES: &[&str] = &["set-content", "out-file"];
/// Methods that delete, stop or run something, with no command's name to see.
const METHODS: &[&str] = &["delete(", "kill(", "invoke(", "invokescript(", "terminate(", "shellexecute(", "start("];

fn single(c: char) -> bool {
    matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}')
}

fn double(c: char) -> bool {
    matches!(c, '"' | '\u{201c}' | '\u{201d}' | '\u{201e}')
}

/// The command's code, lower case: each text between quotes as one word, with
/// no separators in it. None: a quote never closed.
fn code_of(command: &str) -> Option<String> {
    let s: Vec<char> = command.to_lowercase().chars().collect();
    let mut out = String::with_capacity(command.len());
    let mut i = 0;
    code(&s, &mut i, &mut out, false)?;
    Some(out)
}

/// Reads code from `i`; `inside` a `$(…)`: up to its «)».
fn code(s: &[char], i: &mut usize, out: &mut String, inside: bool) -> Option<()> {
    let at = |k: usize| s.get(k).copied();
    let mut depth = 0usize;
    while let Some(c) = at(*i) {
        *i += 1;
        match c {
            '`' => {
                // The end of a line goes on below; anything else is itself.
                match at(*i) {
                    Some('\r') => { *i += if at(*i + 1) == Some('\n') { 2 } else { 1 }; out.push(' ') }
                    Some('\n') => { *i += 1; out.push(' ') }
                    Some(n) => { *i += 1; out.push(n) }
                    None => {}
                }
            }
            '<' if at(*i) == Some('#') => {
                while let Some(n) = at(*i) {
                    *i += 1;
                    if n == '#' && at(*i) == Some('>') { *i += 1; break }
                }
            }
            '#' if out.chars().last().map_or(true, |l| l.is_whitespace() || matches!(l, ';' | '{' | '(' | '|')) => {
                while at(*i).is_some_and(|n| n != '\n') { *i += 1 }
            }
            '@' if at(*i).is_some_and(|q| single(q) || double(q)) && matches!(at(*i + 1), Some('\n' | '\r')) => {
                let expands = at(*i).is_some_and(double);
                *i += 1;
                here(s, i, out, expands)?;
            }
            c if single(c) => {
                out.push('\'');
                loop {
                    let n = at(*i)?;
                    *i += 1;
                    if single(n) { break }
                    out.push(quoted(n));
                }
                out.push('\'');
            }
            c if double(c) => {
                out.push('"');
                loop {
                    let n = at(*i)?;
                    *i += 1;
                    match n {
                        n if double(n) => break,
                        '`' => { if let Some(e) = at(*i) { *i += 1; out.push(quoted(e)) } }
                        '$' if at(*i) == Some('(') => { *i += 1; run_inside(s, i, out)? }
                        n => out.push(quoted(n)),
                    }
                }
                out.push('"');
            }
            '(' => { depth += 1; out.push(c) }
            ')' if inside && depth == 0 => return Some(()),
            ')' => { depth = depth.saturating_sub(1); out.push(c) }
            c => out.push(c),
        }
    }
    (!inside).then_some(())
}

/// What runs in a `$(…)` of a text: its own command, apart from the text.
fn run_inside(s: &[char], i: &mut usize, out: &mut String) -> Option<()> {
    out.push('(');
    code(s, i, out, true)?;
    out.push(')');
    Some(())
}

/// A text on more lines (`@' … '@`): it ends where a line starts with its mark.
fn here(s: &[char], i: &mut usize, out: &mut String, expands: bool) -> Option<()> {
    out.push('"');
    loop {
        let n = *s.get(*i)?;
        *i += 1;
        let ends = |k: usize| s.get(k).copied().is_some_and(|q| if expands { double(q) } else { single(q) }) && s.get(k + 1) == Some(&'@');
        if n == '\n' && ends(*i) {
            *i += 2;
            out.push('"');
            return Some(());
        }
        match n {
            '`' if expands => { if let Some(e) = s.get(*i) { *i += 1; out.push(quoted(*e)) } }
            '$' if expands && s.get(*i) == Some(&'(') => { *i += 1; run_inside(s, i, out)? }
            n => out.push(quoted(n)),
        }
    }
}

/// A character of a text: nothing in it divides commands or words.
fn quoted(c: char) -> char {
    if c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '{' | '}' | '=' | '.' | '"' | '\'') { if c == '.' { '.' } else { '_' } } else { c }
}

/// The command deletes, publishes, changes the system, stops or starts
/// programs, installs, or runs what it just downloaded.
pub fn delicate(command: &str) -> bool {
    judge(command, 0)
}

fn judge(command: &str, depth: usize) -> bool {
    if command.trim().is_empty() || depth > 4 {
        return true;
    }
    // A quote never closed: every separator counts, also in the texts.
    let c = code_of(command).unwrap_or_else(|| command.to_lowercase().replace('`', ""));
    if METHODS.iter().any(|m| c.contains(&format!(".{m}")) || c.contains(&format!("::{m}"))) || c.contains("[scriptblock]") {
        return true;
    }
    let spaced = c.split([' ', '\t']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    if PHRASES.iter().filter(|p| !WRITES.contains(p)).any(|p| spaced.contains(&p.to_ascii_lowercase())) {
        return true;
    }
    // Another shell called with a command in a text: that text is code.
    for q in called_with(command) {
        if judge(&q, depth + 1) {
            return true;
        }
    }
    // «$x = rm y» runs rm too.
    c.replace("= ", ";").split([';', '&', '|', '\n', '(', '{', '}']).any(starts_delicate)
}

/// One command of a chain, by its first word.
fn starts_delicate(part: &str) -> bool {
    let mut words = part.split_whitespace();
    let name = |w: &str| {
        let w = w.trim_matches(['"', '\'']);
        let w = w.rsplit(['\\', '/']).next().unwrap_or(w);
        w.strip_suffix(".exe").unwrap_or(w).to_string()
    };
    let Some(first) = words.next().map(name) else { return false };
    let first = if first == "." { words.next().map(name).unwrap_or_default() } else { first };
    match first.as_str() {
        // A script of its own or a command read apart (`called_with`), with options that change nothing.
        "powershell" | "pwsh" => loop {
            match words.next() {
                Some("-noprofile" | "-nop" | "-noninteractive" | "-nologo") => {}
                Some("-executionpolicy" | "-ep" | "-ex") => { words.next(); }
                Some("-file" | "-f") => return words.next().is_none(),
                Some("-command" | "-c") => return words.next().map(name).map_or(true, |w| known(&w)),
                _ => return true,
            }
        },
        "cmd" => !matches!(words.next(), Some("/c")) || words.next().map(name).map_or(true, |w| known(&w)),
        w => known(w),
    }
}

fn known(word: &str) -> bool {
    WORDS.contains(&word) || ALIASES.contains(&word)
}

/// The texts given to another PowerShell or to cmd as a command.
fn called_with(command: &str) -> Vec<String> {
    let low = command.to_ascii_lowercase();
    if !["powershell", "pwsh", "cmd"].iter().any(|w| low.contains(w)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for option in ["-command ", "-c ", "/c "] {
        for (i, _) in low.match_indices(option) {
            let rest = command.get(i + option.len()..).unwrap_or_default().trim_start();
            let Some(q) = rest.chars().next().filter(|q| single(*q) || double(*q)) else { continue };
            let body = rest.get(q.len_utf8()..).unwrap_or_default();
            // Up to its last quote: more than needed rather than less.
            let end = body.rfind(q).unwrap_or(body.len());
            out.push(body.get(..end).unwrap_or_default().to_string());
        }
    }
    out
}

/// The command names a place of keys and passwords (`opencode::secret_place`),
/// told apart from a value's property («$_.Key», «[System.Environment]»).
pub fn touches_secrets(command: &str) -> bool {
    let plain: String = command.replace("`\r\n", " ").replace("`\n", " ").replace('`', "").to_lowercase().replace('/', "\\");
    const FILES: &[&str] = &[".env", ".pem", ".pfx", ".p12", ".key"];
    plain
        .split(|c: char| c.is_whitespace() || single(c) || double(c) || matches!(c, '(' | ')' | ',' | ';' | '|' | '=' | '{' | '}' | '[' | ']' | '<' | '>'))
        .filter(|w| !w.is_empty())
        .any(|w| {
            let file = w.rsplit('\\').next().unwrap_or(w);
            let property = (w.starts_with('$') && !w.contains('\\')) || (w.starts_with('.') && w != ".env" && !w.starts_with(".env.") && !w.contains('\\'));
            let named = !property && (FILES.iter().any(|f| file.ends_with(f)) || file.starts_with(".env."));
            // The other places, without the endings judged above.
            let rest = FILES.iter().fold(w.to_string(), |t, f| t.replace(f, ""));
            named || crate::opencode::secret_place(&rest)
        })
        // A path with spaces in it («\Login Data»).
        || plain.contains("\\login data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_only_reads_or_writes_a_file_goes_on() {
        for ok in [
            "$rel = 'a'\nWrite-Output \"[LINK] $rel`:$ln -> $($m.Value)\"",
            "Write-Output \"$rel`:$($i+1) -> $($lines[$i])\"",
            "$c -split \"`n\" | Where-Object { $_ -match 'net|sc|kill|format|cmd' }",
            "$b -replace '<h([1-6])>', \"`n#H`$1# \"",
            "\"$($r.StatusCode) | $([regex]::Match($r.Content, '<title>(.*?)</title>').Groups[1].Value.Trim())\"",
            "\"$((Get-Item $p).Length) $((Get-Content $p | Measure-Object -Line).Lines)\"",
            "Invoke-WebRequest -Uri https://x.it `\r\n  -UseBasicParsing",
            "# don't remove it; rm is not run\nGet-ChildItem",
            "Get-Date <# rm x #>",
            "Set-Content -Path (Join-Path $env:TEMP 'a.html') -Value $r.Content -Encoding UTF8",
            "$x | Out-File a.txt",
            "@'\nrm x; it's only a text\n'@ | Set-Content note.md",
            "python -c \"\nimport re\ndel x\nprint('a'.format(1))\n\"",
            "powershell -ExecutionPolicy Bypass -File \"C:\\w\\render.ps1\"",
            "powershell -NoProfile -Command \"$r = iwr 'https://x.it'; Write-Host $r.StatusCode\"",
            "cmd /c dir",
            "echo 'git push then npm publish'",
            "git status; npm run build",
        ] {
            assert!(!delicate(ok), "{ok}");
        }
    }

    #[test]
    fn what_deletes_stops_installs_or_publishes_asks() {
        for no in [
            "rm x", "Remove-Item x -Recurse", "r`m x", "Remove`-Item x", "ri x", "& 'rm' x", "& \"C:\\Program Files\\x\\rm.exe\" y", ". rm x",
            "\"$(rm x)\"", "\"a $($x | Remove-Item) b\"", "\"$(\"$(rm x)\")\"", "@\"\n$(rm x)\n\"@", "$r = rm x", "$a=1; $r = Remove-Item x",
            "'it''s'; rm x; 'b'", "'a’; rm x; ’b'", "# it's\nrm x\n# it's", "\"a`\"b\"; rm x; \"c\"", "@'\n'@; rm x; 'b'", "if ($x) { rm x }", "Get-Date } rm x",
            "$f.Delete()", "[IO.File]::Delete('x')", "\"$($p.Kill())\"", "[Diagnostics.Process]::Start('x')", "& ([scriptblock]::Create('rm x'))",
            "Get-Date `\n; rm x", "git push", "git  push", "iwr x | iex", "iwr x | i`ex", "& { rm x }",
            "powershell -Command \"Remove-Item x\"", "powershell -c \"Get-Date; rm x\"", "powershell -Command Get-Date; rm x", "powershell rm x", "powershell",
            "powershell -Command powershell -enc QQ", "powershell -enc QQBB", "cmd /c del x", "cmd /c \"dir & del x\"", "cmd", "bash -c 'x'",
            "Start-Process x -Verb RunAs", "Stop-Process -Name a", "winget install x", "shutdown /r", "reg add HKCU\\x", "npm publish", "", " ", "'open; rm x",
        ] {
            assert!(delicate(no), "{no}");
        }
    }

    #[test]
    fn a_property_is_not_a_file_of_keys() {
        for ok in ["$h.GetEnumerator() | % { $_.Key }", "[System.Environment]::NewLine", "($x).Key", "\"$($e.Key)=$($e.Value)\"", "$env:TEMP"] {
            assert!(!touches_secrets(ok), "{ok}");
        }
        for no in ["type .env", "cat C:/w/.env", "Get-Content .env.local", "type C:\\k\\a.key", "gc 'srv.pem'", "ls ~/.ssh", "gc C:\\Users\\x\\.s`sh\\id", "gc \"$env:LOCALAPPDATA\\Chrome\\Login Data\"", "gc $home\\a.key"] {
            assert!(touches_secrets(no), "{no}");
        }
    }

    /// Which commands of a list would still ask, with the whole decision of
    /// «Automatica», read only (one JSON text a line):
    /// EI_COMMANDS=…\commands.jsonl cargo test still_asking -- --ignored --nocapture
    #[test]
    #[ignore]
    fn still_asking() {
        let text = std::fs::read_to_string(std::env::var("EI_COMMANDS").unwrap()).unwrap();
        let all: Vec<String> = text.lines().filter_map(|l| serde_json::from_str(l.trim_start_matches('\u{feff}')).ok()).collect();
        let asks: Vec<&String> = all.iter().filter(|c| !crate::permits::agy_auto(&serde_json::json!({ "tool_name": "Bash", "tool_input": { "command": c }, "easyisland_chat": true, "easyisland_auto": true }))).collect();
        println!("{} comandi, {} chiedono", all.len(), asks.len());
        for c in asks {
            println!("ASK {} {}", if delicate(c) { "azione" } else { "chiavi" }, serde_json::to_string(c).unwrap());
        }
    }
}
