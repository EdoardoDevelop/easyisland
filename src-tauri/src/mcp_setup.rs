// EasyIsland as an MCP server for Claude Code everywhere (terminal, VS Code,
// the desktop app), not only for the island's chat: Impostazioni → Claude Code
// → «Strumenti di EasyIsland in Claude Code».
//
// The entry lives in Claude Code's user configuration (~/.claude.json,
// `mcpServers`). We never write that file ourselves: Claude Code's own
// `claude mcp add` / `claude mcp remove` do, after a dated copy of the file
// beside it and only on the user's click on «Conferma» (CLAUDE.md → Regole).
// The status is read from the file, read-only.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

const NAME: &str = "easyisland";
const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    /// Claude Code is installed (its `claude` command was found).
    cli: bool,
    /// The entry is there.
    installed: bool,
    /// …and points at this PC's easyisland-hook.exe.
    current: bool,
    /// The entry `claude mcp add` writes, to show before the click.
    entry: String,
}

pub(crate) fn config_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".claude.json"))
}

fn hook() -> String {
    crate::settings::hook_exe_path().to_string_lossy().into_owned()
}

/// The `easyisland` entry of `mcpServers` in Claude Code's user configuration.
fn entry_in(config: &Value) -> Option<&Value> {
    config.get("mcpServers")?.get(NAME)
}

/// Same program, ignoring case and slash direction.
fn same_program(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim_matches('"').replace('/', "\\").to_lowercase();
    norm(a) == norm(b)
}

#[tauri::command]
pub fn mcp_claude_status() -> McpStatus {
    let config: Value = config_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null);
    let entry = entry_in(&config);
    let current = entry
        .and_then(|e| e.get("command"))
        .and_then(Value::as_str)
        .is_some_and(|c| same_program(c, &hook()))
        && entry.and_then(|e| e.get("args")).and_then(Value::as_array).is_some_and(|a| a.first().and_then(Value::as_str) == Some("mcp"));
    let wanted = serde_json::json!({ NAME: { "type": "stdio", "command": hook(), "args": ["mcp"], "env": {} } });
    McpStatus {
        cli: crate::claude_cli::find_claude().is_some(),
        installed: entry.is_some(),
        current,
        entry: serde_json::to_string_pretty(&wanted).unwrap_or_default(),
    }
}

pub(crate) async fn claude(args: &[&str]) -> Result<(), String> {
    let exe = crate::claude_cli::find_claude().ok_or_else(|| crate::i18n::t("Claude Code non è installato.").to_string())?;
    let mut cmd = crate::claude_cli::command(&exe);
    cmd.args(args).stdin(Stdio::null());
    let out = tokio::time::timeout(TIMEOUT, cmd.output())
        .await
        .map_err(|_| crate::i18n::t("Claude Code non ha risposto in tempo.").to_string())?
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let msg = if err.trim().is_empty() { String::from_utf8_lossy(&out.stdout).into_owned() } else { err.into_owned() };
    Err(msg.trim().chars().take(300).collect())
}

/// «Conferma»: adds (or removes) the entry with Claude Code's own command,
/// after a dated copy of ~/.claude.json. Returns the copy's path ("" when there was no file).
#[tauri::command]
pub async fn mcp_claude_apply(install: bool) -> Result<String, String> {
    let backup = match config_path().filter(|p| p.exists()) {
        Some(p) => {
            let copy = p.with_file_name(format!(".claude.json.bak-{}", crate::hooks::stamp()));
            std::fs::copy(&p, &copy).map_err(|e| crate::i18n::tf("Copia di sicurezza non riuscita: {e}", &[("e", &e)]))?;
            copy.to_string_lossy().into_owned()
        }
        None => String::new(),
    };
    let status = mcp_claude_status();
    // An entry pointing elsewhere (an old install) is replaced.
    if status.installed {
        claude(&["mcp", "remove", "--scope", "user", NAME]).await?;
    }
    if install {
        let exe = hook();
        claude(&["mcp", "add", "--scope", "user", NAME, "--", &exe, "mcp"]).await?;
    }
    crate::log::line(format!("server MCP in Claude Code: {}", if install { "aggiunto" } else { "tolto" }));
    Ok(backup)
}

// ── Antigravity ──────────────────────────────────────────────────────────────
// The same server for Antigravity (asked by Edoardo on 19 October 2026: every
// engine of the chat should reach EasyIsland's integrations). `agy` has no
// option for one run only, so the entry goes in its own configuration
// (~/.gemini/config/mcp_config.json) with its own `agy mcp add` / `remove`,
// after a dated copy of the file and only on «Conferma», like Claude Code's.

fn agy_config() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".gemini").join("config").join("mcp_config.json"))
}

async fn agy(args: &[&str]) -> Result<String, String> {
    let exe = crate::antigravity::find_exe().ok_or_else(|| crate::i18n::t("Antigravity (agy) non è installato su questo PC.").to_string())?;
    let mut cmd = crate::antigravity::command(&exe);
    cmd.args(args);
    let out = tokio::time::timeout(TIMEOUT, cmd.output())
        .await
        .map_err(|_| crate::i18n::t("Antigravity non ha risposto in tempo.").to_string())?
        .map_err(|e| e.to_string())?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if out.status.success() {
        Ok(text)
    } else {
        Err(text.trim().chars().take(300).collect())
    }
}

/// (installed, points at this PC's hook) from what `agy mcp list` prints.
fn agy_listed(list: &str) -> (bool, bool) {
    let norm = |s: &str| s.replace('/', "\\").to_lowercase();
    let list = norm(list);
    let installed = list.lines().any(|l| l.contains(NAME));
    (installed, installed && list.contains(&norm(&hook())))
}

#[tauri::command]
pub async fn mcp_agy_status() -> McpStatus {
    let cli = crate::antigravity::find_exe().is_some();
    let (installed, current) = if cli { agy(&["mcp", "list"]).await.map(|l| agy_listed(&l)).unwrap_or((false, false)) } else { (false, false) };
    let wanted = serde_json::json!({ NAME: { "command": hook(), "args": ["mcp"] } });
    McpStatus { cli, installed, current, entry: serde_json::to_string_pretty(&wanted).unwrap_or_default() }
}

/// «Conferma»: `agy mcp add` (or `remove`) after a dated copy of its
/// mcp_config.json. Returns the copy's path ("" when there was nothing to copy).
#[tauri::command]
pub async fn mcp_agy_apply(install: bool) -> Result<String, String> {
    let backup = match agy_config().filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() > 0)) {
        Some(p) => {
            let copy = p.with_file_name(format!("mcp_config.json.bak-{}", crate::hooks::stamp()));
            std::fs::copy(&p, &copy).map_err(|e| crate::i18n::tf("Copia di sicurezza non riuscita: {e}", &[("e", &e)]))?;
            copy.to_string_lossy().into_owned()
        }
        None => String::new(),
    };
    if mcp_agy_status().await.installed {
        agy(&["mcp", "remove", NAME]).await?;
    }
    if install {
        let exe = hook();
        agy(&["mcp", "add", NAME, &exe, "mcp"]).await?;
    }
    crate::log::line(format!("server MCP in Antigravity: {}", if install { "aggiunto" } else { "tolto" }));
    Ok(backup)
}

// ── Claude Desktop (its chat; the Code tab uses Claude Code's ~/.claude.json) ──
// Asked by Edoardo on 1 Dec 2026: keep using Claude with EasyIsland added,
// above all the memory. Claude Desktop has no command to add a server, so
// EasyIsland merges its entry into claude_desktop_config.json itself: dated
// copy beside it, the entry shown, written only on «Conferma», every other key
// kept as it was. A file that is not valid JSON is never touched.

/// claude_desktop_config.json: the installer's version keeps it in its
/// package (MSIX), the classic one in %APPDATA%\Claude. None: not installed.
fn desktop_config() -> Option<PathBuf> {
    let file = "claude_desktop_config.json";
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let packages = PathBuf::from(local).join("Packages");
        if let Ok(list) = std::fs::read_dir(&packages) {
            for e in list.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let dir = e.path().join("LocalCache").join("Roaming").join("Claude");
                if name.starts_with("Claude_") && dir.is_dir() {
                    return Some(dir.join(file));
                }
            }
        }
    }
    let dir = PathBuf::from(std::env::var_os("APPDATA")?).join("Claude");
    dir.is_dir().then(|| dir.join(file))
}

fn read_desktop(path: &std::path::Path) -> Result<Value, String> {
    match std::fs::read(path) {
        Ok(b) if b.iter().all(u8::is_ascii_whitespace) => Ok(serde_json::json!({})),
        Ok(b) => serde_json::from_slice(&b).map_err(|_| crate::i18n::t("Il file di configurazione di Claude Desktop non è JSON valido: non lo tocco.").to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::json!({})),
        Err(e) => Err(e.to_string()),
    }
}

/// The configuration with the `easyisland` entry added (or removed), the rest as it was.
fn with_entry(mut config: Value, install: bool) -> Result<Value, String> {
    let root = config.as_object_mut().ok_or_else(|| crate::i18n::t("Il file di configurazione di Claude Desktop non è JSON valido: non lo tocco.").to_string())?;
    let servers = root.entry("mcpServers").or_insert_with(|| serde_json::json!({}));
    let servers = servers.as_object_mut().ok_or_else(|| crate::i18n::t("Il file di configurazione di Claude Desktop non è JSON valido: non lo tocco.").to_string())?;
    if install {
        servers.insert(NAME.into(), serde_json::json!({ "command": hook(), "args": ["mcp"] }));
    } else {
        servers.remove(NAME);
    }
    Ok(config)
}

#[tauri::command]
pub fn mcp_desktop_status() -> McpStatus {
    let path = desktop_config();
    let config = path.as_deref().and_then(|p| read_desktop(p).ok()).unwrap_or(Value::Null);
    let entry = entry_in(&config);
    let current = entry.and_then(|e| e.get("command")).and_then(Value::as_str).is_some_and(|c| same_program(c, &hook()))
        && entry.and_then(|e| e.get("args")).and_then(Value::as_array).is_some_and(|a| a.first().and_then(Value::as_str) == Some("mcp"));
    let wanted = serde_json::json!({ "mcpServers": { NAME: { "command": hook(), "args": ["mcp"] } } });
    McpStatus { cli: path.is_some(), installed: entry.is_some(), current, entry: serde_json::to_string_pretty(&wanted).unwrap_or_default() }
}

/// «Conferma»: the entry merged into (or taken out of) claude_desktop_config.json,
/// after a dated copy. Returns the copy's path ("" when there was no file).
#[tauri::command]
pub fn mcp_desktop_apply(install: bool) -> Result<String, String> {
    let path = desktop_config().ok_or_else(|| crate::i18n::t("Claude Desktop non è installato su questo PC.").to_string())?;
    let config = with_entry(read_desktop(&path)?, install)?;
    let backup = if path.exists() {
        let copy = path.with_file_name(format!("claude_desktop_config.json.bak-{}", crate::hooks::stamp()));
        std::fs::copy(&path, &copy).map_err(|e| crate::i18n::tf("Copia di sicurezza non riuscita: {e}", &[("e", &e)]))?;
        copy.to_string_lossy().into_owned()
    } else {
        String::new()
    };
    let text = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    crate::kept::save(&path, text.as_bytes()).map_err(|e| e.to_string())?;
    crate::log::line(format!("server MCP in Claude Desktop: {}", if install { "aggiunto" } else { "tolto" }));
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn desktop_entry_is_merged() {
        let before = json!({ "globalShortcut": "Ctrl+Space", "mcpServers": { "altro": { "command": "x.exe" } } });
        let after = with_entry(before.clone(), true).unwrap();
        assert_eq!(after["globalShortcut"], "Ctrl+Space");
        assert_eq!(after["mcpServers"]["altro"]["command"], "x.exe");
        assert_eq!(after["mcpServers"]["easyisland"]["args"][0], "mcp");
        let removed = with_entry(after, false).unwrap();
        assert_eq!(removed, before);
        assert!(with_entry(json!([1]), true).is_err());
        assert!(with_entry(json!({ "mcpServers": [] }), true).is_err());
        assert!(with_entry(json!({}), true).unwrap()["mcpServers"]["easyisland"].is_object());
    }

    #[test]
    fn reads_the_entry() {
        let config = json!({ "mcpServers": { "easyisland": { "command": "C:/Users/x/AppData/Local/EasyIsland/bin/easyisland-hook.exe", "args": ["mcp"] } } });
        let e = entry_in(&config).unwrap();
        assert!(same_program(e["command"].as_str().unwrap(), "c:\\users\\X\\AppData\\Local\\EasyIsland\\bin\\easyisland-hook.exe"));
        assert!(entry_in(&json!({})).is_none());
        assert!(entry_in(&json!({ "mcpServers": [] })).is_none());
        assert!(!same_program("a.exe", "b.exe"));
        assert_eq!(agy_listed("No MCP servers configured."), (false, false));
        assert!(agy_listed("easyisland  stdio  C:/somewhere/else.exe mcp").0);
    }
}
