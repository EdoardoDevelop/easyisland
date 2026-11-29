// Claude's artifacts made into personal integrations (Edoardo, 28 Nov 2026:
// «possibilità di convertire gli artefatti in integrazione di easyisland?»).
//
// The artifacts of a claude.ai account cannot be listed from another app, so
// they come from the PC: the .html/.jsx/.tsx files in Downloads, Desktop,
// Documents, the working folder and Claude Code's scratchpads (`scan`), a file
// picked by hand or code pasted. `analyse` says what the page loads and what is
// adapted; `convert` makes the integration's page:
//   * HTML stays as it is, with the mark `<meta name="easyisland-artifact">`;
//   * JSX/TSX goes in a page that compiles it when it opens (Sucrase from
//     esm.sh), React 18 and the libraries from esm.sh, Tailwind from its CDN,
//     the `@/components/ui/…` pieces from `artifact_ui.js` (a blob: module made in the page).
// A page with the mark gets `artifact_compat.js` after the bridge (custom.rs
// `page_response`): `window.storage`, `localStorage` and `sessionStorage` (an
// opaque frame has none), `window.claude.complete` and the Claude API's
// /v1/messages, answered by the chat's engine (`easyisland.ask`). What the page
// keeps goes into the integration's records (fields `chiave`, `valore`), so it
// is in the backup and, with the integration shared, with the group; the page
// gets them back inline when it opens (`window.__eiKV`).

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{json, Map, Value};
use tauri::{AppHandle, Emitter};

use crate::custom::{self, Custom, Record};
use crate::i18n::{t, tf};

/// The mark of a page made from an artifact.
pub const MARK: &str = "easyisland-artifact";
/// The id the preview in Impostazioni is served at (not a valid integration id).
pub const PREVIEW_ID: &str = "_anteprima-artefatto";
const MAX_SOURCE: u64 = 250_000;
const MAX_FOUND: usize = 150;
/// Files looked at in a scan, at most (folders full of files stay quick).
const MAX_VISITED: usize = 20_000;
/// Hosts the page's CSP lets scripts come from (custom.rs `PAGE_CSP`).
const SCRIPT_HOSTS: &[&str] = &["cdnjs.cloudflare.com", "cdn.jsdelivr.net", "unpkg.com", "esm.sh", "cdn.tailwindcss.com", "fonts.googleapis.com", "fonts.gstatic.com", "eipage.localhost"];

/// The page shown by the preview of Impostazioni (only one at a time).
static PREVIEW: Mutex<String> = Mutex::new(String::new());

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub path: String,
    pub name: String,
    /// The folder, as the user knows it ("Download", "Claude Code"…).
    pub place: String,
    /// "html" | "jsx".
    pub kind: String,
    pub title: String,
    pub size: u64,
    /// ms since 1970.
    pub modified: u64,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub kind: String,
    pub title: String,
    pub size: usize,
    /// Libraries and sites the page loads its code from.
    pub libraries: Vec<String>,
    /// Sites it reads data from.
    pub network: Vec<String>,
    /// What EasyIsland does in place of claude.ai.
    pub adapted: Vec<String>,
    /// What will not work.
    pub missing: Vec<String>,
}

/// "html" or "jsx" from the name, or from the code when pasted.
pub fn kind_of(name: &str, source: &str) -> String {
    let ext = Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "html".into(),
        "jsx" | "tsx" | "js" | "ts" => "jsx".into(),
        _ => {
            let head = source.trim_start().get(..200).unwrap_or(source.trim_start()).to_lowercase();
            if head.starts_with('<') && !head.starts_with("<>") { "html".into() } else { "jsx".into() }
        }
    }
}

/// Looks like an artifact and not like any web page or script.
fn looks_like(kind: &str, source: &str) -> bool {
    if kind == "html" {
        let low = source.to_ascii_lowercase();
        (low.contains("<script") || low.contains("<style")) && !low.contains("<frameset")
    } else {
        source.contains("export default") && (source.contains("return (") || source.contains("return <") || source.contains("=> ("))
    }
}

fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let low = s.to_ascii_lowercase();
    let a = low.find(open)?;
    let a = a + low.get(a..)?.find('>')? + 1;
    let b = a + low.get(a..)?.find(close)?;
    s.get(a..b)
}

/// "BudgetTracker" → "Budget Tracker".
fn words_of(name: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for c in name.chars() {
        if c == '_' || c == '-' {
            out.push(' ');
            prev_lower = false;
            continue;
        }
        if c.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        out.push(c);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The name the artifact gives itself: <title> or <h1>, the component's name, else the file's.
pub fn title_of(kind: &str, source: &str, file: &str) -> String {
    let strip = |s: &str| -> String {
        let mut out = String::new();
        let mut tag = false;
        for c in s.chars() {
            match c {
                '<' => tag = true,
                '>' => tag = false,
                c if !tag => out.push(c),
                _ => {}
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let found = if kind == "html" {
        between(source, "<title", "</title>").map(strip).filter(|s| !s.is_empty()).or_else(|| between(source, "<h1", "</h1>").map(strip))
    } else {
        source.find("export default function").and_then(|i| {
            let rest = source.get(i + "export default function".len()..)?.trim_start();
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            (!name.is_empty() && name != "App").then(|| words_of(&name))
        })
    };
    let stem = Path::new(file).file_stem().map(|s| words_of(&s.to_string_lossy())).unwrap_or_default();
    let name = found.filter(|s| !s.trim().is_empty()).unwrap_or(stem);
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() { t("Artefatto").into() } else { name }
}

/// Where artifacts usually end up, with the name shown for each place.
fn places(app: &AppHandle) -> Vec<(PathBuf, String, usize)> {
    let mut out = Vec::new();
    if let Some(d) = crate::downloads::downloads_dir() {
        out.push((d, t("Download").into(), 2));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(home);
        out.push((home.join("Desktop"), t("Desktop").into(), 2));
        out.push((home.join("OneDrive").join("Desktop"), t("Desktop").into(), 2));
        out.push((home.join("Documents"), t("Documenti").into(), 3));
        out.push((home.join("OneDrive").join("Documenti"), t("Documenti").into(), 3));
    }
    if let Some(w) = crate::workdir::root(app) {
        out.push((w, t("Cartella di lavoro").into(), 3));
    }
    // Claude Code's scratchpads: %TEMP%\claude\<project>\<session>\scratchpad.
    out.push((std::env::temp_dir().join("claude"), "Claude Code".into(), 5));
    out
}

fn skip_dir(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().as_str(), "node_modules" | ".git" | "target" | "dist" | "build" | ".next" | "vendor" | "site-packages" | "__pycache__")
}

fn ms(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// The artifacts found on this PC, newest first (at most a year old).
pub fn scan(app: &AppHandle) -> Vec<Found> {
    let year_ago = ms(SystemTime::now()).saturating_sub(365 * 24 * 3600 * 1000);
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut visited = 0usize;
    for (root, place, depth) in places(app) {
        let mut stack = vec![(root, 0usize)];
        while let Some((dir, level)) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                visited += 1;
                if visited > MAX_VISITED {
                    break;
                }
                let path = e.path();
                let Ok(meta) = e.metadata() else { continue };
                let name = e.file_name().to_string_lossy().to_string();
                if meta.is_dir() {
                    if level < depth && !name.starts_with('.') && !skip_dir(&name) {
                        stack.push((path, level + 1));
                    }
                    continue;
                }
                let ext = path.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                if !matches!(ext.as_str(), "html" | "htm" | "jsx" | "tsx") || meta.len() < 200 || meta.len() > MAX_SOURCE {
                    continue;
                }
                let modified = meta.modified().map(ms).unwrap_or(0);
                if modified < year_ago {
                    continue;
                }
                let key = path.to_string_lossy().to_lowercase();
                if !seen.insert(key) {
                    continue;
                }
                let Ok(source) = std::fs::read_to_string(&path) else { continue };
                let kind = kind_of(&name, &source);
                if !looks_like(&kind, &source) {
                    continue;
                }
                found.push(Found {
                    path: path.to_string_lossy().to_string(),
                    title: title_of(&kind, &source, &name),
                    name,
                    place: place.clone(),
                    kind,
                    size: meta.len(),
                    modified,
                });
            }
        }
    }
    found.sort_by(|a, b| b.modified.cmp(&a.modified));
    found.truncate(MAX_FOUND);
    found
}

/// An artifact read from a file: its code, kind and name.
pub fn read(path: &str) -> Result<(String, String, String), String> {
    let p = Path::new(path);
    let meta = std::fs::metadata(p).map_err(|_| t("File non trovato."))?;
    if meta.len() > MAX_SOURCE {
        return Err(t("Il file è troppo grande per un artefatto (massimo 250 KB).").into());
    }
    let source = std::fs::read_to_string(p).map_err(|_| t("Il file non è testo leggibile."))?;
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let kind = kind_of(&name, &source);
    let title = title_of(&kind, &source, &name);
    Ok((source, kind, title))
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let host = rest.split(['/', '?', '#', ':', '"', '\'', '`', ')']).next()?.to_lowercase();
    (!host.is_empty() && host.contains('.')).then_some(host)
}

/// The modules a JSX artifact imports ("react", "lucide-react", "@/components/ui/card"…).
pub fn imports_of(source: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in source.lines() {
        let l = line.trim();
        if !(l.starts_with("import ") || l.starts_with("} from ") || (l.starts_with("export ") && l.contains(" from "))) {
            continue;
        }
        let at = l.rfind(" from ").map(|i| i + 6).or_else(|| l.strip_prefix("import ").map(|_| 7));
        let Some(at) = at else { continue };
        let rest = l.get(at..).unwrap_or_default().trim_start();
        let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        if let Some(spec) = rest.get(1..).and_then(|r| r.split(q).next()) {
            let spec = spec.to_string();
            if !spec.is_empty() && !out.contains(&spec) {
                out.push(spec);
            }
        }
    }
    out
}

/// The URLs in the code after `marker` (`src="`, `fetch("`…).
fn urls_after(source: &str, markers: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for m in markers {
        let mut from = 0;
        while let Some(i) = source.get(from..).and_then(|s| s.find(m)) {
            let at = from + i + m.len();
            if let Some(h) = source.get(at..).filter(|r| r.starts_with("https://") || r.starts_with("http://")).and_then(host_of) {
                if !out.contains(&h) {
                    out.push(h);
                }
            }
            from = at;
        }
    }
    out
}

/// The package of an import ("lodash/debounce" → "lodash", "@radix-ui/x/y" → "@radix-ui/x").
fn package_of(spec: &str) -> String {
    let parts: Vec<&str> = spec.split('/').collect();
    if spec.starts_with('@') { parts.iter().take(2).copied().collect::<Vec<_>>().join("/") } else { parts.first().copied().unwrap_or_default().to_string() }
}

/// What the artifact loads, what EasyIsland does in place of claude.ai and what will not work.
pub fn analyse(kind: &str, source: &str, title: &str) -> Analysis {
    let mut a = Analysis { kind: kind.into(), title: title.into(), size: source.len(), ..Default::default() };
    if kind == "html" {
        for h in urls_after(source, &["src=\"", "src='", "href=\"", "href='", "@import url(", "@import \"", "from \"", "from '"]) {
            if SCRIPT_HOSTS.iter().any(|x| h == *x || h.ends_with(&format!(".{x}"))) {
                if !a.libraries.contains(&h) {
                    a.libraries.push(h);
                }
            } else if !is_picture_or_link(source, &h) {
                a.missing.push(tf("Il codice da {host} non si carica: solo cdnjs, jsdelivr, unpkg, esm.sh e Tailwind.", &[("host", &h)]));
            }
        }
    } else {
        a.adapted.push(t("Compilato all'apertura, con React 18 e le librerie da esm.sh: serve internet.").into());
        a.adapted.push(t("Stili di Tailwind dal suo sito.").into());
        let mut ui = false;
        for spec in imports_of(source) {
            if spec.starts_with("@/components/ui/") || spec == "@/lib/utils" {
                ui = true;
            } else if spec.starts_with('.') || spec.starts_with('/') {
                if !spec.ends_with(".css") {
                    a.missing.push(tf("Il file accanto «{file}» non c'è: va incollato dentro l'artefatto.", &[("file", &spec)]));
                }
            } else if !spec.starts_with("http") {
                let p = package_of(&spec);
                if !a.libraries.contains(&p) {
                    a.libraries.push(p);
                }
            }
        }
        if ui {
            a.adapted.push(t("I componenti dell'interfaccia (pulsanti, schede, campi, finestre) rifatti da EasyIsland con lo stesso aspetto.").into());
        }
    }
    if source.contains("window.storage") || source.contains("localStorage") {
        a.adapted.push(t("I dati che salva vanno nelle schede dell'integrazione: restano, finiscono nel backup e, se la condividi, arrivano al gruppo.").into());
    }
    if source.contains("window.claude") || source.contains("api.anthropic.com") {
        a.adapted.push(t("Le domande a Claude passano dal motore della chat di EasyIsland.").into());
    }
    let reads: Vec<String> = urls_after(source, &["fetch(\"", "fetch('", "fetch(`", "axios.get(\"", "axios.get('"])
        .into_iter()
        .filter(|h| h != "api.anthropic.com")
        .collect();
    a.network = reads;
    a
}

/// A host used only by <a href> or <img src> is no code to load.
fn is_picture_or_link(source: &str, host: &str) -> bool {
    let low = source.to_ascii_lowercase();
    let mut from = 0;
    let mut as_code = false;
    while let Some(i) = low.get(from..).and_then(|s| s.find(host)) {
        let at = from + i;
        let before = low.get(at.saturating_sub(200)..at).unwrap_or_default();
        let tag = before.rfind('<').and_then(|j| before.get(j..)).unwrap_or_default();
        if tag.starts_with("<script") || tag.starts_with("<link") || before.ends_with("@import url(") || before.ends_with("@import \"") || before.trim_end().ends_with("from \"") || before.trim_end().ends_with("from '") {
            as_code = true;
        }
        from = at + host.len();
    }
    !as_code
}

/// Tailwind's play CDN with the shadcn colours (bg-primary, text-muted-foreground…).
const TAILWIND: &str = r#"<script src="https://cdn.tailwindcss.com/3.4.17"></script>
<script>tailwind.config={theme:{extend:{colors:{border:"hsl(214.3 31.8% 91.4% / <alpha-value>)",input:"hsl(214.3 31.8% 91.4% / <alpha-value>)",ring:"hsl(222.2 84% 4.9% / <alpha-value>)",background:"hsl(0 0% 100% / <alpha-value>)",foreground:"hsl(222.2 84% 4.9% / <alpha-value>)",primary:{DEFAULT:"hsl(222.2 47.4% 11.2% / <alpha-value>)",foreground:"hsl(210 40% 98% / <alpha-value>)"},secondary:{DEFAULT:"hsl(210 40% 96.1% / <alpha-value>)",foreground:"hsl(222.2 47.4% 11.2% / <alpha-value>)"},destructive:{DEFAULT:"hsl(0 84.2% 60.2% / <alpha-value>)",foreground:"hsl(210 40% 98% / <alpha-value>)"},muted:{DEFAULT:"hsl(210 40% 96.1% / <alpha-value>)",foreground:"hsl(215.4 16.3% 46.9% / <alpha-value>)"},accent:{DEFAULT:"hsl(210 40% 96.1% / <alpha-value>)",foreground:"hsl(222.2 47.4% 11.2% / <alpha-value>)"},popover:{DEFAULT:"hsl(0 0% 100% / <alpha-value>)",foreground:"hsl(222.2 84% 4.9% / <alpha-value>)"},card:{DEFAULT:"hsl(0 0% 100% / <alpha-value>)",foreground:"hsl(222.2 84% 4.9% / <alpha-value>)"}}}}};</script>"#;

/// React and react-dom for the artifact and for every library from esm.sh (`?external=react,react-dom`).
const IMPORT_MAP: &str = r#"<script type="importmap">{"imports":{"react":"https://esm.sh/react@18.3.1","react/":"https://esm.sh/react@18.3.1/","react-dom":"https://esm.sh/react-dom@18.3.1?external=react","react-dom/client":"https://esm.sh/react-dom@18.3.1/client?external=react","react-dom/server":"https://esm.sh/react-dom@18.3.1/server?external=react"}}</script>"#;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The integration's page made from the artifact.
pub fn convert(kind: &str, source: &str, title: &str) -> Result<String, String> {
    if source.trim().is_empty() {
        return Err(t("L'artefatto è vuoto.").into());
    }
    if kind == "html" {
        let meta = format!("<meta name=\"{MARK}\" content=\"html\">");
        if source.contains(MARK) {
            return Ok(source.to_string());
        }
        let low = source.to_ascii_lowercase();
        if let Some(at) = low.find("<head").and_then(|i| low.get(i..).and_then(|r| r.find('>')).map(|j| i + j + 1)) {
            return Ok(format!("{}{meta}{}", source.get(..at).unwrap_or_default(), source.get(at..).unwrap_or_default()));
        }
        return Ok(format!("<!doctype html><html><head><meta charset=\"utf-8\">{meta}</head><body>{source}</body></html>"));
    }
    // The code stays readable in the page (a chat engine may change it later):
    // only «</script» is written «<\/script» and put back before compiling.
    let code = source.replace("</script", "<\\/script").replace("</SCRIPT", "<\\/SCRIPT");
    // Only the code: how it is compiled and run (Tailwind, React, the
    // libraries, the loader) comes with EasyIsland when the page opens
    // (`compat_for`), so a better loader reaches the integrations made before.
    Ok(format!(
        r#"<!doctype html>
<html lang="it">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="{MARK}" content="jsx">
<title>{title}</title>
</head>
<body>
<div id="root"></div>
<script type="text/plain" id="ei-artifact-source">
{code}
</script>
</body>
</html>
"#,
        title = html_escape(title),
    ))
}

/// The page was made from an artifact.
pub fn is_artifact(page: &str) -> bool {
    page.contains(&format!("name=\"{MARK}\""))
}

const KEY: &str = "chiave";
const VALUE: &str = "valore";

/// The records of the page's data (key → value).
fn kept(id: &str) -> Map<String, Value> {
    let mut out = Map::new();
    for r in custom::records(id) {
        if let (Some(k), Some(v)) = (r.values.get(KEY).and_then(Value::as_str), r.values.get(VALUE).and_then(Value::as_str)) {
            out.insert(k.to_string(), Value::String(v.to_string()));
        }
    }
    out
}

/// What goes into an artifact's page before its code: the compatibility layer and its data.
pub fn compat_for(id: &str, preview: bool, page: &str) -> String {
    let data = if preview { Map::new() } else { kept(id) };
    let json = serde_json::to_string(&Value::Object(data)).unwrap_or_else(|_| "{}".into()).replace('<', "\\u003c");
    let failed = serde_json::to_string(&t("L'artefatto non parte:")).unwrap_or_default().replace('<', "\\u003c");
    // A React artifact: Tailwind and React in front of its code (the loader is in the compat script).
    let is_jsx = page.contains(&format!("name=\"{MARK}\" content=\"jsx\""));
    let jsx = if is_jsx { format!("{TAILWIND}{IMPORT_MAP}") } else { String::new() };
    // The ui pieces travel in the page and run as a blob: module: a frame in
    // a window of its own cannot load them from eipage (28 Nov 2026), and so
    // they work without the internet too.
    let ui = if is_jsx {
        format!("window.__eiUi={};", serde_json::to_string(include_str!("artifact_ui.js")).unwrap_or_default().replace('<', "\\u003c"))
    } else {
        String::new()
    };
    format!(
        "<style id=\"ei-artifact\">:root{{color-scheme:light}}html{{background:#fff;color:#111}}.ei-artifact-error{{white-space:pre-wrap;font:12px/1.5 ui-monospace,Consolas,monospace;color:#b91c1c;background:#fef2f2;border:1px solid #fecaca;border-radius:8px;padding:12px;margin:12px}}</style><script>window.__eiKV={json};window.__eiPreview={preview};window.__eiFailed={failed};{ui}</script><script>{}</script>{jsx}",
        include_str!("artifact_compat.js")
    )
}

/// The record id of a key: the same key, the same record.
fn record_id(key: &str) -> String {
    format!("kv-{:016x}", fnv(key))
}

fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The page keeps (or forgets, `value` None) a value: one record per key, written at once.
pub fn keep(app: &AppHandle, id: &str, key: &str, value: Option<&str>) -> Result<(), String> {
    let c = custom::get(id).ok_or(t("Integrazione non trovata."))?;
    if !is_artifact(&c.page) {
        return Err(t("Solo le pagine nate da un artefatto salvano così.").into());
    }
    if key.is_empty() || key.len() > 400 {
        return Err(t("Chiave non valida.").into());
    }
    if value.is_some_and(|v| v.len() > 60_000) {
        return Err(t("Valore troppo grande (massimo 60.000 caratteri).").into());
    }
    let rid = record_id(key);
    {
        let _lock = custom::RECORDS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = custom::records(id);
        let stamp = custom::now();
        match value {
            None => all.retain(|r| r.id != rid),
            Some(v) => {
                let me = if c.shared { crate::easymemory::person_name() } else { String::new() };
                if let Some(r) = all.iter_mut().find(|r| r.id == rid) {
                    if r.values.get(VALUE).and_then(Value::as_str) == Some(v) {
                        return Ok(());
                    }
                    r.values.insert(VALUE.into(), Value::String(v.into()));
                    r.updated = stamp;
                    r.clash = None;
                    if !me.is_empty() {
                        r.editor = me;
                    }
                } else {
                    let mut values = Map::new();
                    values.insert(KEY.into(), Value::String(key.into()));
                    values.insert(VALUE.into(), Value::String(v.into()));
                    all.push(Record { id: rid, created: stamp.clone(), updated: stamp, values, author: me.clone(), editor: me, clash: None });
                }
            }
        }
        custom::write_records(id, &all)?;
    }
    let _ = app.emit("custom-records", json!({ "id": id }));
    if c.shared {
        crate::easymemory_personale::nudge();
    }
    Ok(())
}

/// The preview of Impostazioni: the page as it will be, without data.
pub fn set_preview(kind: &str, source: &str, title: &str) -> Result<String, String> {
    let page = convert(kind, source, title)?;
    *PREVIEW.lock().unwrap_or_else(|e| e.into_inner()) = page;
    Ok(format!("http://eipage.localhost/{PREVIEW_ID}?v={}", ms(SystemTime::now())))
}

pub fn preview_page() -> String {
    PREVIEW.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// A free id for the name ("budget", "budget-2"…).
fn free_id(name: &str) -> String {
    let mut base: String = crate::skills::slug(name).chars().take(34).collect();
    base = base.trim_matches('-').to_string();
    if base.is_empty() {
        base = "artefatto".into();
    }
    let mut id = base.clone();
    let mut n = 2;
    while custom::get(&id).is_some() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// The integration made from the artifact, saved and on in the menu.
pub fn import(app: &AppHandle, kind: &str, source: &str, name: &str, icon: &str, from: &str) -> Result<Custom, String> {
    let title = if name.trim().is_empty() { title_of(kind, source, from) } else { name.trim().to_string() };
    let page = convert(kind, source, &title)?;
    let what = if from.is_empty() { t("codice incollato").to_string() } else { Path::new(from).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default() };
    let c: Custom = serde_json::from_value(json!({
        "id": free_id(&title),
        "name": title,
        "icon": if icon.trim().is_empty() { "✨" } else { icon.trim() },
        "color": "#D97757",
        "description": tf("Artefatto di Claude importato da {da}.", &[("da", &what)]),
        "enabled": true,
        "fields": [
            { "id": KEY, "label": t("Chiave"), "kind": "text", "help": t("Il nome con cui la pagina salva il dato.") },
            { "id": VALUE, "label": t("Valore"), "kind": "textarea" }
        ],
        "titleField": KEY,
        "page": page,
    }))
    .map_err(|e| e.to_string())?;
    let saved = custom::save(app, c, true)?;
    crate::log::line(format!("artefatti: importato {} ({kind}, {} caratteri)", saved.id, source.len()));
    Ok(saved)
}

/// The analysis as the chat reads it.
pub fn analysis_text(a: &Analysis) -> String {
    let mut out = format!("{} ({}, {} KB)", a.title, if a.kind == "html" { "HTML" } else { "React" }, a.size.div_ceil(1024));
    let list = |label: &str, items: &[String]| if items.is_empty() { String::new() } else { format!("\n{label}: {}", items.join("; ")) };
    out.push_str(&list(&t("Librerie"), &a.libraries));
    out.push_str(&list(&t("Legge da"), &a.network));
    out.push_str(&list(&t("Adattato"), &a.adapted));
    out.push_str(&list(&t("Non funziona"), &a.missing));
    out
}

/// `artifact_list`: what was found on the PC.
pub fn tool_list(app: &AppHandle) -> String {
    let found = scan(app);
    if found.is_empty() {
        return t("Nessun artefatto trovato in Download, Desktop, Documenti, cartella di lavoro e pagine di Claude Code. L'utente può incollare il codice nella chat o in Impostazioni → Integrazioni → Importa un artefatto.").into();
    }
    let mut out = tf("{n} artefatti trovati (dal più recente):", &[("n", &found.len().to_string())]);
    for f in found.iter().take(40) {
        out.push_str(&format!("\n- {} · {} · {} · {}", f.title, if f.kind == "html" { "HTML" } else { "React" }, f.place, f.path));
    }
    out
}

/// `artifact_import` from the chat (after Consenti): a path or the code.
pub fn tool_import(app: &AppHandle, args: &Value) -> Result<String, String> {
    let s = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let (path, code) = (s("path"), args.get("code").and_then(Value::as_str).unwrap_or_default().to_string());
    let (source, kind, from) = if !path.is_empty() {
        let (source, kind, _) = read(&path)?;
        (source, kind, path)
    } else if !code.trim().is_empty() {
        let kind = match s("kind").as_str() {
            "html" | "jsx" => s("kind"),
            _ => kind_of("", &code),
        };
        (code, kind, String::new())
    } else {
        return Err(t("path: il file dell'artefatto, oppure code: il suo codice.").into());
    };
    let title = if s("name").is_empty() { title_of(&kind, &source, &from) } else { s("name") };
    let a = analyse(&kind, &source, &title);
    let c = import(app, &kind, &source, &title, &s("icon"), &from)?;
    Ok(format!("{}\n{}\n{}", tf("Creata l'integrazione «{name}» (id {id}): è nel menu dell'isola e nello Start.", &[("name", &c.name), ("id", &c.id)]), analysis_text(&a), t("Per cambiarla usa custom_update con part page.")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSX: &str = r#"import React, { useState, useEffect } from 'react';
import { Card, CardContent } from "@/components/ui/card";
import { Plus } from 'lucide-react';
import debounce from "lodash/debounce";
import "./styles.css";

export default function BudgetTracker() {
  const [items, setItems] = useState([]);
  useEffect(() => { window.storage.get("items").then((r) => r && setItems(JSON.parse(r.value))); }, []);
  const ask = () => window.claude.complete("ciao");
  return (<Card><CardContent>{items.length}</CardContent></Card>);
}
"#;

    #[test]
    fn kinds_titles_and_imports() {
        assert_eq!(kind_of("a.tsx", ""), "jsx");
        assert_eq!(kind_of("", "<!doctype html><html>"), "html");
        assert_eq!(kind_of("", "export default function A() { return <div/>; }"), "jsx");
        assert_eq!(title_of("jsx", JSX, "x.jsx"), "Budget Tracker");
        assert_eq!(title_of("html", "<html><head><title> Il mio <b>quiz</b> </title></head></html>", "q.html"), "Il mio quiz");
        assert_eq!(title_of("jsx", "export default function App() {}", "spese_casa.jsx"), "spese casa");
        assert_eq!(imports_of(JSX), vec!["react", "@/components/ui/card", "lucide-react", "lodash/debounce", "./styles.css"]);
        assert!(looks_like("jsx", JSX));
        assert!(!looks_like("html", "<html><body>solo testo</body></html>"));
    }

    #[test]
    fn analysis_of_jsx_and_html() {
        let a = analyse("jsx", JSX, "Budget");
        assert_eq!(a.libraries, vec!["react", "lucide-react", "lodash"]);
        assert!(a.missing.is_empty(), "{:?}", a.missing);
        assert_eq!(a.adapted.len(), 5, "{:?}", a.adapted);
        let html = r#"<html><head><script src="https://cdn.tailwindcss.com"></script><script src="https://code.jquery.com/jquery.js"></script></head>
<body><a href="https://example.com/x">x</a><img src="https://img.example.org/a.png"><script>fetch("https://api.open-meteo.com/v1/x")</script></body></html>"#;
        let a = analyse("html", html, "Meteo");
        assert_eq!(a.libraries, vec!["cdn.tailwindcss.com"]);
        assert_eq!(a.missing.len(), 1, "{:?}", a.missing);
        assert!(a.missing[0].contains("code.jquery.com"));
        assert_eq!(a.network, vec!["api.open-meteo.com"]);
    }

    #[test]
    fn pages_made() {
        let page = convert("html", "<html><head><title>T</title></head><body><script>1</script></body></html>", "T").unwrap();
        assert!(page.starts_with("<html><head><meta name=\"easyisland-artifact\" content=\"html\"><title>"));
        assert!(is_artifact(&page));
        assert_eq!(convert("html", &page, "T").unwrap(), page);
        let bare = convert("html", "<div>x</div><script>1</script>", "T").unwrap();
        assert!(bare.contains(MARK) && bare.contains("<body><div>x</div>"));
        let jsx = convert("jsx", "export default function A(){ const s = \"</script>\"; return <div>{s}</div>; }", "A <b>").unwrap();
        assert!(is_artifact(&jsx));
        assert!(jsx.contains("<title>A &lt;b&gt;</title>"));
        assert!(jsx.contains("const s = \"<\\/script>\""));
        assert_eq!(jsx.matches("</script>").count(), 1, "{jsx}");
        assert!(compat_for("x", true, &jsx).contains("<script type=\"importmap\">"));
        assert!(!compat_for("x", true, &page).contains("<script type=\"importmap\">"));
        assert!(!is_artifact("<html><body>normale</body></html>"));
        assert!(convert("jsx", "  ", "x").is_err());
        assert_eq!(record_id("a"), record_id("a"));
        assert_ne!(record_id("a"), record_id("b"));
        assert!(custom::valid_record_id(&record_id("una chiave qualsiasi")));
    }

    /// The page as the frame gets it, for a look in a browser: ARTEFATTO=file DUMP=out.html.
    #[test]
    #[ignore]
    fn dump_page() {
        let (Ok(src), Ok(out)) = (std::env::var("ARTEFATTO"), std::env::var("DUMP")) else { return };
        let (source, kind, title) = read(&src).unwrap();
        let page = convert(&kind, &source, &title).unwrap();
        let full = crate::custom::put_first_for_test(&page, &format!("<script>{}</script>{}", crate::custom::bridge_for_test(), compat_for("x", true, &page)));
        std::fs::write(out, full).unwrap();
    }
}
