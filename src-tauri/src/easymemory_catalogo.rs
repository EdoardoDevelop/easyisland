// The group's catalogue through easymemory (easymemory.rs; contract:
// `easymemory/docs/api.md`, «Catalogo»). Edoardo, 27 Nov 2026: everyone
// publishes skills, personal integrations, portal recipes and MCP servers;
// the others install them from Impostazioni → Condivisione.
//
//   * Publishing is a click on one's own item, after a check: a line that
//     looks like a key or a password (a value, not a name) stops it — the
//     server refuses those too (422). Keys travel only as names; the values
//     are asked when installing and go to Gestione credenziali (an MCP
//     server's go to Claude Code's own configuration, as `claude mcp add`
//     writes them).
//   * Installing: the card first (what it runs, which servers it calls — as
//     the author declares them —, which keys it asks, where it writes), then
//     the click. Files are checked against the card's SHA-256 before anything
//     is written. An update shows the differences and is never automatic.
//   * An installed item is a local copy, editable like any other. What came
//     from the catalogue is in local_dir/easymemory/catalogo.json.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tauri::AppHandle;

use crate::easymemory::{self, ApiError, Server};
use crate::i18n::{t, tf};
use crate::log;

/// One item, at most (the contract's default).
const MAX_ITEM: usize = 20 * 1024 * 1024;
/// One own file of an integration, at most.
const MAX_FILE: usize = 5 * 1024 * 1024;

fn hash(bytes: &[u8]) -> String {
    crate::msgraph::sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn id_part(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').chars().take(100).collect()
}

fn need() -> Result<Server, String> {
    easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory.").into())
}

// ── The card ──────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FileInfo {
    pub nome: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub dimensione: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Esegue {
    #[serde(default)]
    pub comandi: Vec<String>,
    #[serde(default)]
    pub script: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Scheda {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub descrizione: String,
    #[serde(default)]
    pub versione: i64,
    #[serde(default)]
    pub file: Vec<FileInfo>,
    #[serde(default)]
    pub esegue: Esegue,
    #[serde(default)]
    pub server: Vec<String>,
    #[serde(default)]
    pub chiavi: Vec<String>,
    #[serde(default)]
    pub cartelle: Vec<String>,
    #[serde(default)]
    pub note_versione: String,
}

/// An MCP server described by hand (its configuration is never read from
/// Claude Code's file: it may hold keys).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct McpDesc {
    pub nome: String,
    #[serde(default)]
    pub descrizione: String,
    pub comando: String,
    #[serde(default)]
    pub argomenti: Vec<String>,
    /// Names of the environment variables it needs (the values at install).
    #[serde(default)]
    pub chiavi: Vec<String>,
    /// Services it calls, as the author knows them.
    #[serde(default)]
    pub server: Vec<String>,
}

// ── What came from the catalogue, and what this PC published ────────────────

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Local {
    pub id: String,
    pub tipo: String,
    /// The item's id on this PC (skill id, integration id, recipe id, MCP name).
    pub locale: String,
    pub versione: i64,
    /// Published from here (else installed).
    #[serde(default)]
    pub mio: bool,
    #[serde(default)]
    pub server: String,
    /// For an MCP server published from here: its description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<McpDesc>,
}

fn local_file() -> PathBuf {
    crate::settings::local_dir().join("easymemory").join("catalogo.json")
}

fn load_all() -> Vec<Local> {
    std::fs::read_to_string(local_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn load(srv: &Server) -> Vec<Local> {
    load_all().into_iter().filter(|l| l.server == srv.url).collect()
}

fn save(srv: &Server, list: &[Local]) {
    let mut all = load_all();
    all.retain(|l| l.server != srv.url);
    all.extend(list.iter().cloned());
    let file = local_file();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if crate::settings::write_atomic(&file, serde_json::to_string_pretty(&all).unwrap_or_default().as_bytes()).is_err() {
        log::line("easymemory: elenco del catalogo non salvato");
    }
}

fn remember(srv: &Server, entry: Local) {
    let mut list = load(srv);
    list.retain(|l| !(l.id == entry.id && l.mio == entry.mio));
    list.push(entry);
    save(srv, &list);
}

// ── Building an item from this PC ─────────────────────────────────────────────

/// The host of an address («https://api.x.it/v1» → «api.x.it»); none for a
/// placeholder.
fn host_of(url: &str) -> Option<String> {
    let rest = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?.to_lowercase();
    (!host.is_empty() && !host.contains("{{")).then_some(host)
}

/// A line with something that looks like a key's value (not its name): a
/// known key prefix, or a secret word followed by a long mixed token.
pub(crate) fn secret_value(line: &str) -> bool {
    const PREFIXES: &[&str] = &["sk-", "sk_live_", "ghp_", "github_pat_", "xoxb-", "xoxp-", "akia", "eyj", "glpat-", "-----begin"];
    let low = line.to_lowercase();
    let tokens: Vec<&str> = line.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '=' | ':' | ',' | '`')).filter(|w| !w.is_empty()).collect();
    if tokens.iter().any(|w| {
        let l = w.to_lowercase();
        PREFIXES.iter().any(|p| l.starts_with(p) && w.len() >= 16)
    }) {
        return true;
    }
    if !crate::quick_answer::secret_like(line) || low.contains("{{secret:") {
        return false;
    }
    tokens.iter().any(|w| w.len() >= 12 && !w.contains("{{") && w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(|c| c.is_ascii_alphabetic()) && !w.contains('/'))
}

/// (file, line) of every suspect line of the text files.
fn suspects(files: &[(String, Vec<u8>)]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (name, bytes) in files {
        let Ok(text) = std::str::from_utf8(bytes) else { continue };
        for (i, line) in text.lines().enumerate() {
            if secret_value(line) {
                out.push((name.clone(), i + 1));
            }
        }
    }
    out
}

/// Files of an integration's own folder (pictures, templates), not its records.
fn folder_files(dir: &Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>, depth: usize) -> Result<(), String> {
    let Ok(list) = std::fs::read_dir(dir) else { return Ok(()) };
    for e in list.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = e.path();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if path.is_dir() {
            if depth < 3 {
                folder_files(&path, &r, out, depth + 1)?;
            }
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_FILE {
            return Err(tf("«{file}» è troppo grande per il catalogo (massimo 5 MB).", &[("file", &r)]));
        }
        out.push((format!("risorse/{r}"), bytes));
    }
    Ok(())
}

/// The card and the files of one of this PC's items.
fn build(kind: &str, key: &str, mcp: Option<&McpDesc>) -> Result<(Scheda, Vec<(String, Vec<u8>)>), String> {
    let mut s = Scheda { tipo: kind.into(), ..Scheda::default() };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    match kind {
        "abilita" => {
            let skill = crate::skills::list().into_iter().find(|x| x.id == key).ok_or_else(|| t("Abilità non trovata."))?;
            let bytes = std::fs::read(crate::skills::dir().join(format!("{}.md", skill.id))).map_err(|e| e.to_string())?;
            s.nome = skill.name;
            s.descrizione = skill.description;
            s.cartelle = vec!["abilita".into()];
            files.push((format!("{}.md", skill.id), bytes));
        }
        "integrazione" => {
            let c = crate::custom::get(key).ok_or_else(|| t("Integrazione non trovata."))?;
            s.nome = c.name.clone();
            s.descrizione = c.description.clone();
            s.chiavi = c.secrets.clone();
            let mut hosts: Vec<String> = c.hosts.iter().filter_map(|h| host_of(h).or_else(|| Some(h.trim().to_lowercase()).filter(|h| !h.is_empty()))).collect();
            hosts.extend(c.actions.iter().filter_map(|a| host_of(&a.url)));
            hosts.extend(c.sources.iter().filter_map(|x| host_of(&x.url)));
            hosts.sort();
            hosts.dedup();
            s.server = hosts;
            s.esegue.script = c.actions.iter().filter(|a| a.kind == "script" && !a.script.trim().is_empty()).map(|a| format!("{}: {}", a.label, a.script.trim())).collect();
            let mut folders: Vec<String> = c.actions.iter().map(|a| a.folder.trim().to_string()).filter(|f| !f.is_empty()).collect();
            folders.push("integrazioni".into());
            folders.sort();
            folders.dedup();
            s.cartelle = folders;
            files.push((format!("{}.json", c.id), serde_json::to_vec_pretty(&c).map_err(|e| e.to_string())?));
            folder_files(&crate::custom::dir().join(&c.id), "", &mut files, 0)?;
        }
        "ricetta" => {
            let p = crate::portals::list().into_iter().find(|x| x.id == key).ok_or_else(|| t("Ricetta non trovata."))?;
            s.nome = p.name.clone();
            s.descrizione = tf("Ricetta del portale {site}", &[("site", &p.site)]);
            s.server = host_of(&p.site).or_else(|| host_of(&p.search_url)).into_iter().collect();
            // What only this PC knows stays here: uses, errors, the login entry.
            let clean = crate::portals::Portal { last_ok: String::new(), last_error: String::new(), uses: 0, created: String::new(), dvc_entry: String::new(), ..p };
            files.push((format!("{}.json", clean.id), serde_json::to_vec_pretty(&clean).map_err(|e| e.to_string())?));
        }
        "mcp" => {
            let d = mcp.ok_or_else(|| t("Descrivi il server MCP."))?;
            if d.nome.trim().is_empty() || d.comando.trim().is_empty() {
                return Err(t("Servono il nome e il comando del server MCP.").into());
            }
            s.nome = d.nome.trim().into();
            s.descrizione = d.descrizione.trim().into();
            s.chiavi = d.chiavi.iter().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect();
            s.server = d.server.iter().map(|h| host_of(h).unwrap_or_else(|| h.trim().to_lowercase())).filter(|h| !h.is_empty()).collect();
            s.esegue.comandi = vec![std::iter::once(d.comando.trim().to_string()).chain(d.argomenti.iter().cloned()).collect::<Vec<_>>().join(" ")];
            s.cartelle = vec![t("configurazione di Claude Code (~/.claude.json)").into()];
            files.push(("server.json".into(), serde_json::to_vec_pretty(d).map_err(|e| e.to_string())?));
        }
        _ => return Err("tipo".into()),
    }
    let total: usize = files.iter().map(|(_, b)| b.len()).sum();
    if total > MAX_ITEM {
        return Err(t("Troppo grande per il catalogo (massimo 20 MB).").into());
    }
    s.file = files.iter().map(|(n, b)| FileInfo { nome: n.clone(), hash: hash(b), dimensione: b.len() as u64 }).collect();
    let local = if kind == "mcp" { mcp.map(|d| d.nome.clone()).unwrap_or_default() } else { key.to_string() };
    s.id = format!("{}:{kind}-{}", id_part(&easymemory::person_id()), id_part(&local)).chars().take(160).collect();
    Ok((s, files))
}

/// This PC's items that can be published, with what is already published.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Own {
    pub tipo: String,
    pub locale: String,
    pub nome: String,
    pub descrizione: String,
    pub pubblicata: Option<Local>,
}

pub fn own() -> Vec<Own> {
    let published = easymemory::connected().map(|s| load(&s)).unwrap_or_default();
    let find = |tipo: &str, locale: &str| published.iter().find(|l| l.mio && l.tipo == tipo && l.locale == locale).cloned();
    let installed = |tipo: &str, locale: &str| published.iter().any(|l| !l.mio && l.tipo == tipo && l.locale == locale);
    let mut out = Vec::new();
    for s in crate::skills::list() {
        if !installed("abilita", &s.id) {
            out.push(Own { pubblicata: find("abilita", &s.id), tipo: "abilita".into(), locale: s.id, nome: s.name, descrizione: s.description });
        }
    }
    for c in crate::custom::list() {
        if !installed("integrazione", &c.id) {
            out.push(Own { pubblicata: find("integrazione", &c.id), tipo: "integrazione".into(), locale: c.id, nome: c.name, descrizione: c.description });
        }
    }
    for p in crate::portals::list() {
        if !installed("ricetta", &p.id) {
            out.push(Own { pubblicata: find("ricetta", &p.id), tipo: "ricetta".into(), locale: p.id, nome: p.name, descrizione: p.site });
        }
    }
    for l in published.iter().filter(|l| l.mio && l.tipo == "mcp") {
        let d = l.mcp.clone().unwrap_or_default();
        out.push(Own { tipo: "mcp".into(), locale: l.locale.clone(), nome: d.nome, descrizione: d.descrizione, pubblicata: Some(l.clone()) });
    }
    out
}

/// What would be published, and the lines that stop it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishPreview {
    pub scheda: Scheda,
    /// «file:line» of the lines that look like keys or passwords.
    pub sospette: Vec<String>,
}

pub fn publish_preview(kind: &str, key: &str, mcp: Option<McpDesc>) -> Result<PublishPreview, String> {
    let (scheda, files) = build(kind, key, mcp.as_ref())?;
    let sospette = suspects(&files).into_iter().map(|(f, n)| format!("{f}:{n}")).collect();
    Ok(PublishPreview { scheda, sospette })
}

fn refused(e: &ApiError) -> String {
    let lines: Vec<String> = e
        .body
        .get("righe")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|r| format!("{}:{}", r.get("file").and_then(Value::as_str).unwrap_or("scheda"), r.get("riga").and_then(Value::as_i64).unwrap_or(0))).collect())
        .unwrap_or_default();
    if lines.is_empty() {
        e.text.clone()
    } else {
        tf("easymemory ha rifiutato righe che sembrano chiavi o password ({list}): toglile e riprova.", &[("list", &lines.join(", "))])
    }
}

/// «Pubblica» (or a new version): only after `publish_preview` said nothing.
pub async fn publish(kind: &str, key: &str, mcp: Option<McpDesc>, note: &str) -> Result<Local, String> {
    publish_on(&need()?, kind, key, mcp, note).await
}

async fn publish_on(srv: &Server, kind: &str, key: &str, mcp: Option<McpDesc>, note: &str) -> Result<Local, String> {
    let srv = srv.clone();
    let (mut scheda, files) = build(kind, key, mcp.as_ref())?;
    if !suspects(&files).is_empty() {
        return Err(t("Ci sono righe che sembrano chiavi o password: toglile prima di pubblicare.").into());
    }
    scheda.note_versione = note.trim().into();
    let mut parts: Vec<(String, Option<String>, Vec<u8>)> = vec![("scheda".into(), None, serde_json::to_vec(&scheda).map_err(|e| e.to_string())?)];
    for (name, bytes) in files {
        let short = name.rsplit('/').next().unwrap_or(&name).to_string();
        parts.push((format!("file:{name}"), Some(short), bytes));
    }
    let v = easymemory::call_multipart(&srv, reqwest::Method::PUT, &format!("/catalogo/{}", easymemory::query(&scheda.id)), &parts).await.map_err(|e| if e.status == 422 { refused(&e) } else { e.text })?;
    let versione = v.get("versione").and_then(Value::as_i64).unwrap_or(1);
    let local = if kind == "mcp" { scheda.nome.clone() } else { key.to_string() };
    let entry = Local { id: scheda.id.clone(), tipo: kind.into(), locale: local, versione, mio: true, server: srv.url.clone(), mcp };
    remember(&srv, entry.clone());
    log::line(format!("easymemory: pubblicata nel catalogo {} v{versione}", scheda.id));
    Ok(entry)
}

/// Takes an item of mine out of the catalogue (`force`: someone else's, as administrator).
pub async fn withdraw(id: &str, force: bool) -> Result<(), String> {
    let srv = need()?;
    let path = format!("/catalogo/{}{}", easymemory::query(id), if force { "?forza=1" } else { "" });
    match easymemory::call(&srv, reqwest::Method::DELETE, &path, None, 30).await {
        Ok(_) | Err(ApiError { status: 404, .. }) => {}
        Err(e) => return Err(e.text),
    }
    let mut list = load(&srv);
    list.retain(|l| !(l.id == id && l.mio));
    save(&srv, &list);
    Ok(())
}

// ── Installing ────────────────────────────────────────────────────────────────

/// The catalogue, with what is installed here.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(flatten)]
    pub voce: Value,
    pub installata: Option<i64>,
    pub mia: bool,
}

pub async fn list() -> Result<Vec<Item>, String> {
    let srv = need()?;
    let v = easymemory::call(&srv, reqwest::Method::GET, "/catalogo?dopo=0", None, 30).await.map_err(|e| e.text)?;
    let here = load(&srv);
    let me = easymemory::person_id();
    Ok(v.get("voci")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|x| x.get("tolta").and_then(Value::as_bool) != Some(true))
        .map(|voce| {
            let id = voce.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
            let author = voce.get("autore").and_then(|a| a.get("id").or(Some(a))).and_then(Value::as_str).unwrap_or_default().to_string();
            let installata = here.iter().find(|l| l.id == id && !l.mio).map(|l| l.versione);
            Item { voce, installata, mia: author == me || here.iter().any(|l| l.id == id && l.mio) }
        })
        .collect())
}

/// What installing (or updating) would do.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPreview {
    pub scheda: Scheda,
    pub installata: Option<i64>,
    /// `GET /differenze` from the installed version, for an update.
    pub differenze: Value,
    /// Something of this PC with the same name, not from the catalogue.
    pub conflitto: Option<String>,
}

fn local_name(s: &Scheda) -> String {
    match s.tipo.as_str() {
        "mcp" => s.nome.clone(),
        _ => s.file.first().map(|f| f.nome.trim_end_matches(".md").trim_end_matches(".json").to_string()).unwrap_or_default(),
    }
}

fn clash(s: &Scheda, installed: bool) -> Option<String> {
    if installed {
        return None;
    }
    let name = local_name(s);
    let taken = match s.tipo.as_str() {
        "abilita" => crate::skills::list().iter().any(|x| x.id == name),
        "integrazione" => crate::custom::list().iter().any(|x| x.id == name),
        "ricetta" => crate::portals::list().iter().any(|x| x.id == name),
        "mcp" => crate::claude_cli::configured_mcp_servers().iter().any(|x| *x == name),
        _ => false,
    };
    taken.then(|| tf("Su questo PC c'è già «{name}»: installando la sostituisci.", &[("name", &name)]))
}

pub async fn install_preview(id: &str) -> Result<InstallPreview, String> {
    install_preview_on(&need()?, id).await
}

async fn install_preview_on(srv: &Server, id: &str) -> Result<InstallPreview, String> {
    let srv = srv.clone();
    let v = easymemory::call(&srv, reqwest::Method::GET, &format!("/catalogo/{}", easymemory::query(id)), None, 30).await.map_err(|e| e.text)?;
    let scheda: Scheda = serde_json::from_value(v).map_err(|e| e.to_string())?;
    let installata = load(&srv).iter().find(|l| l.id == id && !l.mio).map(|l| l.versione);
    let differenze = match installata {
        Some(from) if from < scheda.versione => easymemory::call(&srv, reqwest::Method::GET, &format!("/catalogo/{}/differenze?da={from}&a={}", easymemory::query(id), scheda.versione), None, 30)
            .await
            .unwrap_or(Value::Null),
        _ => Value::Null,
    };
    let conflitto = clash(&scheda, installata.is_some());
    Ok(InstallPreview { scheda, installata, differenze, conflitto })
}

/// A path inside `root` from a name of the card; None for anything that climbs out.
fn inside(root: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains('\\') || rel.contains(':') || rel.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return None;
    }
    Some(rel.split('/').fold(root.to_path_buf(), |p, part| p.join(part)))
}

/// Downloads the files of a version and checks them against its card.
async fn fetch(srv: &Server, s: &Scheda) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut out = BTreeMap::new();
    let mut total = 0usize;
    for f in &s.file {
        let path = format!("/catalogo/{}/file/{}?versione={}", easymemory::query(&s.id), easymemory::query(&f.nome), s.versione);
        let bytes = easymemory::call_bytes(srv, &path, MAX_ITEM).await.map_err(|e| e.text)?;
        total += bytes.len();
        if hash(&bytes) != f.hash || total > MAX_ITEM {
            return Err(tf("«{file}» non corrisponde alla scheda: non installo niente.", &[("file", &f.nome)]));
        }
        out.insert(f.nome.clone(), bytes);
    }
    Ok(out)
}

/// «Installa» / «Aggiorna» after the preview. `keys`: the values the user typed.
pub async fn install(app: &AppHandle, id: &str, version: i64, keys: Map<String, Value>) -> Result<String, String> {
    install_on(Some(app), &need()?, id, version, keys).await
}

/// `app` is needed only for an integration (it tells the island).
async fn install_on(app: Option<&AppHandle>, srv: &Server, id: &str, version: i64, keys: Map<String, Value>) -> Result<String, String> {
    let srv = srv.clone();
    let path = if version > 0 { format!("/catalogo/{}?versione={version}", easymemory::query(id)) } else { format!("/catalogo/{}", easymemory::query(id)) };
    let v = easymemory::call(&srv, reqwest::Method::GET, &path, None, 30).await.map_err(|e| e.text)?;
    let s: Scheda = serde_json::from_value(v).map_err(|e| e.to_string())?;
    let files = fetch(&srv, &s).await?;
    let key = |name: &str| keys.get(name).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
    let locale = match s.tipo.as_str() {
        "abilita" => {
            let (name, bytes) = files.iter().find(|(n, _)| n.ends_with(".md")).ok_or_else(|| t("Il file dell'abilità manca."))?;
            let skill_id = name.trim_end_matches(".md");
            if !crate::skills::valid_id(skill_id) {
                return Err(t("Nome dell'abilità non valido.").into());
            }
            std::fs::create_dir_all(crate::skills::dir()).map_err(|e| e.to_string())?;
            crate::settings::write_atomic(&crate::skills::dir().join(name), bytes).map_err(|e| e.to_string())?;
            skill_id.to_string()
        }
        "integrazione" => {
            let (_, def) = files.iter().find(|(n, _)| !n.starts_with("risorse/") && n.ends_with(".json")).ok_or_else(|| t("La descrizione dell'integrazione manca."))?;
            let c: crate::custom::Custom = serde_json::from_slice(def).map_err(|e| e.to_string())?;
            if !crate::custom::valid_id(&c.id) {
                return Err(t("Nome dell'integrazione non valido.").into());
            }
            let own = crate::custom::dir().join(&c.id);
            for (name, bytes) in files.iter().filter(|(n, _)| n.starts_with("risorse/")) {
                let rel = name.trim_start_matches("risorse/");
                let target = inside(&own, rel).ok_or_else(|| tf("Nome di file non valido: {file}", &[("file", &name)]))?;
                if let Some(dir) = target.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                std::fs::write(&target, bytes).map_err(|e| e.to_string())?;
            }
            for name in &s.chiavi {
                if let Some(value) = key(name) {
                    crate::secrets::set(&format!("custom:{}:{name}", c.id), &value)?;
                }
            }
            let id = c.id.clone();
            crate::custom::save(app.ok_or("app")?, c, false)?;
            id
        }
        "ricetta" => {
            let (_, bytes) = files.iter().next().ok_or_else(|| t("La ricetta manca."))?;
            let text = String::from_utf8(bytes.clone()).map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            crate::portals::import(&text)?;
            v.get("id").and_then(Value::as_str).unwrap_or_default().to_string()
        }
        "mcp" => {
            let (_, bytes) = files.iter().find(|(n, _)| n.as_str() == "server.json").ok_or_else(|| t("La descrizione del server MCP manca."))?;
            let d: McpDesc = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            let env: Vec<(String, String)> = s.chiavi.iter().filter_map(|k| key(k).map(|v| (k.clone(), v))).collect();
            install_mcp(&d, &env).await?;
            d.nome
        }
        _ => return Err(t("Tipo di voce sconosciuto.").into()),
    };
    let _ = easymemory::call(&srv, reqwest::Method::POST, &format!("/catalogo/{}/installato", easymemory::query(id)), Some(&json!({ "versione": s.versione })), 20).await;
    remember(&srv, Local { id: s.id.clone(), tipo: s.tipo.clone(), locale, versione: s.versione, mio: false, server: srv.url.clone(), mcp: None });
    log::line(format!("easymemory: installata dal catalogo {} v{}", s.id, s.versione));
    Ok(tf("Installata «{name}», versione {v}.", &[("name", &s.nome), ("v", &s.versione)]))
}

/// `claude mcp add` after a dated copy of ~/.claude.json, like mcp_setup.rs.
async fn install_mcp(d: &McpDesc, env: &[(String, String)]) -> Result<(), String> {
    let name = d.nome.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err(t("Nome del server MCP non valido.").into());
    }
    if let Some(p) = crate::mcp_setup::config_path().filter(|p| p.exists()) {
        let copy = p.with_file_name(format!(".claude.json.bak-{}", crate::hooks::stamp()));
        std::fs::copy(&p, &copy).map_err(|e| tf("Copia di sicurezza non riuscita: {e}", &[("e", &e)]))?;
    }
    if crate::claude_cli::configured_mcp_servers().iter().any(|x| x == name) {
        crate::mcp_setup::claude(&["mcp", "remove", "--scope", "user", name]).await?;
    }
    let mut args: Vec<String> = vec!["mcp".into(), "add".into(), "--scope".into(), "user".into(), name.into()];
    for (k, v) in env {
        args.push("-e".into());
        args.push(format!("{k}={v}"));
    }
    args.push("--".into());
    args.push(d.comando.trim().into());
    args.extend(d.argomenti.iter().cloned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    crate::mcp_setup::claude(&refs).await
}

/// «Disinstalla»: the local copy goes, as from its own page.
pub async fn uninstall(app: &AppHandle, id: &str) -> Result<(), String> {
    let srv = need()?;
    let mut list = load(&srv);
    let Some(l) = list.iter().find(|l| l.id == id && !l.mio).cloned() else { return Err(t("Non è installata da qui.").into()) };
    match l.tipo.as_str() {
        "abilita" if crate::skills::valid_id(&l.locale) => {
            let _ = std::fs::remove_file(crate::skills::dir().join(format!("{}.md", l.locale)));
        }
        "integrazione" => crate::custom::delete(app, &l.locale)?,
        "ricetta" => crate::portals::delete(&l.locale)?,
        "mcp" => {
            if let Some(p) = crate::mcp_setup::config_path().filter(|p| p.exists()) {
                let copy = p.with_file_name(format!(".claude.json.bak-{}", crate::hooks::stamp()));
                std::fs::copy(&p, &copy).map_err(|e| tf("Copia di sicurezza non riuscita: {e}", &[("e", &e)]))?;
            }
            crate::mcp_setup::claude(&["mcp", "remove", "--scope", "user", &l.locale]).await?;
        }
        _ => {}
    }
    let _ = easymemory::call(&srv, reqwest::Method::DELETE, &format!("/catalogo/{}/installato", easymemory::query(id)), None, 20).await;
    list.retain(|x| !(x.id == id && !x.mio));
    save(&srv, &list);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{host_of, inside, secret_value};
    use std::path::Path;

    #[test]
    fn hosts() {
        assert_eq!(host_of("https://api.example.it/v1/x?y=1").as_deref(), Some("api.example.it"));
        assert_eq!(host_of("https://{{secret:host}}/x"), None);
        assert_eq!(host_of("ftp://x"), None);
    }

    #[test]
    fn key_values_not_key_names() {
        assert!(!secret_value(r#"  "secrets": ["api_token", "password"],"#));
        assert!(!secret_value(r#"  "Authorization": "Bearer {{secret:token}}""#));
        assert!(!secret_value("Chiedi la password al cliente."));
        assert!(secret_value("token: a8f3k2m9x7q1w5e4r6t0"));
        assert!(secret_value(r#"const key = "sk-ant-api03-abcdefghijklmnop";"#));
    }

    #[test]
    fn files_stay_inside() {
        let root = Path::new("C:/x/integrazioni/preventivi");
        assert!(inside(root, "logo.png").is_some());
        assert!(inside(root, "img/logo.png").is_some());
        assert!(inside(root, "../altro.json").is_none());
        assert!(inside(root, "C:/Windows/x").is_none());
        assert!(inside(root, "a\\b").is_none());
    }

    /// A skill published by A and installed by a colleague C, against a real
    /// easymemory (EM_URL, EM_TA, EM_TC as in easymemory_condivisa).
    #[test]
    #[ignore]
    fn live_skill_from_a_to_c() {
        use crate::easymemory::Server;
        let (Ok(url), Ok(ta), Ok(tc)) = (std::env::var("EM_URL"), std::env::var("EM_TA"), std::env::var("EM_TC")) else {
            eprintln!("EM_URL, EM_TA, EM_TC mancanti");
            return;
        };
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let temp = std::env::temp_dir().join(format!("easymemory-catalogo-{}", std::process::id()));
        let pc = |dir: &std::path::Path| {
            std::env::set_var("APPDATA", dir);
            std::env::set_var("LOCALAPPDATA", dir.join("local"));
        };
        let a = Server { url: url.clone(), token: ta };
        let c = Server { url, token: tc };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let run = std::process::id();

        // A: a skill, and one with a key in it that must not go.
        pc(&temp.join("a"));
        rt.block_on(crate::easymemory::hello(&a)).map_err(|e| e.text).unwrap();
        let skill = crate::skills::Skill { name: format!("Resoconto prova {run}"), description: "quando serve un resoconto".into(), body: "1. Leggi i ticket.
2. Scrivi il riassunto.".into(), ..Default::default() };
        let saved = crate::skills::save(&skill, "").unwrap();
        let leaky = crate::skills::Skill { name: format!("Con chiave {run}"), description: "x".into(), body: "token: a8f3k2m9x7q1w5e4r6t0".into(), ..Default::default() };
        let leaky = crate::skills::save(&leaky, "").unwrap();
        assert!(!super::publish_preview("abilita", &leaky.id, None).unwrap().sospette.is_empty());
        assert!(rt.block_on(super::publish_on(&a, "abilita", &leaky.id, None, "")).is_err());
        let published = rt.block_on(super::publish_on(&a, "abilita", &saved.id, None, "prima")).unwrap();

        // C: the card says what it is; installing writes the skill.
        pc(&temp.join("c"));
        rt.block_on(crate::easymemory::hello(&c)).map_err(|e| e.text).unwrap();
        let p = rt.block_on(super::install_preview_on(&c, &published.id)).unwrap();
        assert_eq!(p.scheda.tipo, "abilita");
        assert!(p.installata.is_none());
        rt.block_on(super::install_on(None, &c, &published.id, 0, Default::default())).unwrap();
        let got = crate::skills::list().into_iter().find(|s| s.id == saved.id).expect("installata");
        assert!(got.body.contains("Scrivi il riassunto"));

        // A publishes a new version: C sees the update with the differences.
        pc(&temp.join("a"));
        rt.block_on(crate::easymemory::hello(&a)).map_err(|e| e.text).unwrap();
        let skill2 = crate::skills::Skill { body: "1. Leggi i ticket.
2. Scrivi il riassunto.
3. Mandalo.".into(), ..skill };
        crate::skills::save(&skill2, &saved.id).unwrap();
        let v2 = rt.block_on(super::publish_on(&a, "abilita", &saved.id, None, "seconda")).unwrap();
        assert!(v2.versione > published.versione);
        pc(&temp.join("c"));
        let p = rt.block_on(super::install_preview_on(&c, &published.id)).unwrap();
        assert_eq!(p.installata, Some(published.versione));
        assert!(!p.differenze.is_null());

        assert!(p.scheda.versione == v2.versione);
        pc(&temp.join("a"));
        let _ = rt.block_on(crate::easymemory::call(&a, reqwest::Method::DELETE, &format!("/catalogo/{}", crate::easymemory::query(&published.id)), None, 20));
        let _ = std::fs::remove_dir_all(&temp);
    }
}
