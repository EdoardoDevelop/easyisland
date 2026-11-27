// The group's shared memory (the «master») through easymemory (easymemory.rs;
// contract: `easymemory/docs/api.md`, «Memoria condivisa»). Edoardo, 27 Nov 2026.
//
//   * «Condividi» on a page or a note of this PC's memory: a preview first,
//     with the lines that look like passwords or keys already taken out
//     (quick_answer::secret_like; the server refuses them too, 422). Only
//     after the click it goes up, as an entry of its author only.
//   * The entry stays linked: when the page changes here, the next round
//     sends it again (until «Smetti di condividere»). The list of what this
//     PC shares is in local_dir/easymemory/condivise.json.
//   * The colleagues' entries come down, read only, into
//     config_dir/memoria-master/<persona>/ (pagine/*.md, and the notes in
//     MEMORIA.md), never mixed with this PC's memory; memory_search reads
//     them after its own.
//   * Notes for the author: anyone leaves one on an entry; the author adds it
//     to the page (or drops it) with one click.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::easymemory::{self, ApiError, Server};
use crate::i18n::{t, tf};
use crate::log;

static LOCK: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(|| tokio::sync::Mutex::new(()));

fn hash(text: &str) -> String {
    crate::msgraph::sha256(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// A piece of an entry's id: `[a-z0-9._-]`, at most 120 characters.
fn id_part(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            c => c,
        };
        if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').chars().take(120).collect()
}

// ── What is shared from here ──────────────────────────────────────────────────

/// One entry this PC shares: what it comes from, and what went up last.
#[derive(Clone, Serialize, Deserialize)]
pub struct Mine {
    pub id: String,
    /// "pagina" | "nota".
    pub tipo: String,
    /// The page's slug, or the note's line as it was shared.
    pub fonte: String,
    pub titolo: String,
    #[serde(default)]
    pub versione: i64,
    /// SHA-256 of the text sent (after the secret lines were taken out).
    #[serde(default)]
    pub hash: String,
    /// The server this list belongs to.
    #[serde(default)]
    pub server: String,
}

fn mine_file() -> PathBuf {
    crate::settings::local_dir().join("easymemory").join("condivise.json")
}

fn load_mine(srv: &Server) -> Vec<Mine> {
    std::fs::read_to_string(mine_file())
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Mine>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.server == srv.url)
        .collect()
}

fn save_mine(srv: &Server, list: &[Mine]) {
    let mut all: Vec<Mine> = std::fs::read_to_string(mine_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    all.retain(|m| m.server != srv.url);
    all.extend(list.iter().cloned());
    let file = mine_file();
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let temp = file.with_extension("tmp");
    if std::fs::write(&temp, serde_json::to_string_pretty(&all).unwrap_or_default()).and_then(|()| std::fs::rename(&temp, &file)).is_err() {
        log::line("easymemory: elenco delle voci condivise non salvato");
    }
}

/// What would go up: the entry's fields, and the lines taken out (1-based).
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub id: String,
    pub tipo: String,
    pub fonte: String,
    pub titolo: String,
    pub alias: Vec<String>,
    pub riassunto: String,
    pub testo: String,
    pub tolte: Vec<usize>,
    /// Already shared from here.
    pub condivisa: bool,
}

/// The text without the lines that look like secrets, and which they were.
fn without_secrets(text: &str) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut gone = Vec::new();
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if crate::quick_answer::secret_like(line) {
            gone.push(i + 1);
        } else {
            out.push_str(line);
        }
    }
    (out, gone)
}

fn person_id() -> Option<String> {
    let id = easymemory::person_id();
    (!id.is_empty()).then_some(id)
}

/// The entry for a page (by slug) or a note (by its line) of this PC.
fn preview_of(kind: &str, key: &str) -> Result<Preview, String> {
    let me = person_id().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    let (titolo, alias, riassunto, text, name) = match kind {
        "pagina" => {
            let slug = crate::brain::slug(key);
            let page = crate::brain::pages().into_iter().find(|p| p.slug == slug).ok_or_else(|| tf("Pagina «{p}» non trovata.", &[("p", &key)]))?;
            let text = std::fs::read_to_string(crate::memory::dir().join("pagine").join(format!("{slug}.md"))).map_err(|e| e.to_string())?;
            (page.title.clone(), page.aliases.clone(), page.summary.clone(), text, id_part(&slug))
        }
        "nota" => {
            // The whole line («- 2026-11-27: testo») or the text the window shows.
            let notes = crate::memory::notes_of(&crate::memory::read_main());
            let line = notes
                .iter()
                .find(|n| n.as_str() == key.trim() || crate::brain::note_parts(n).1 == key.trim())
                .cloned()
                .ok_or_else(|| t("Nota non trovata in MEMORIA.md."))?;
            let line = line.as_str();
            let body = crate::brain::note_parts(line).1;
            let title: String = body.chars().take(80).collect();
            let tag: String = hash(line).chars().take(12).collect();
            (title, Vec::new(), String::new(), format!("{line}\n"), format!("nota-{tag}"))
        }
        _ => return Err("tipo".into()),
    };
    let (testo, tolte) = without_secrets(&text);
    let id: String = format!("{}:{name}", id_part(&me)).chars().take(160).collect();
    let fonte = if kind == "pagina" { crate::brain::slug(key) } else { text.trim().to_string() };
    let condivisa = easymemory::connected().is_some_and(|srv| load_mine(&srv).iter().any(|m| m.id == id));
    Ok(Preview { id, tipo: kind.into(), fonte, titolo, alias, riassunto, testo, tolte, condivisa })
}

pub fn preview(kind: &str, key: &str) -> Result<Preview, String> {
    preview_of(kind, key)
}

async fn put(srv: &Server, p: &Preview, base: i64) -> Result<i64, ApiError> {
    let body = json!({ "base": base, "tipo": p.tipo, "titolo": p.titolo, "alias": p.alias, "riassunto": p.riassunto, "testo": p.testo });
    let v = easymemory::call(srv, reqwest::Method::PUT, &format!("/condivisa/{}", easymemory::query(&p.id)), Some(&body), 30).await?;
    Ok(v.get("versione").and_then(Value::as_i64).unwrap_or(base + 1))
}

fn refused_lines(e: &ApiError) -> String {
    let lines: Vec<String> = e.body.get("righe").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).map(|n| n.to_string()).collect()).unwrap_or_default();
    if lines.is_empty() {
        e.text.clone()
    } else {
        tf("easymemory ha rifiutato righe che sembrano chiavi o password (righe {list}): toglile dalla pagina e riprova.", &[("list", &lines.join(", "))])
    }
}

/// «Condividi», after the preview.
pub async fn share(kind: &str, key: &str) -> Result<Preview, String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    share_on(&srv, kind, key).await
}

async fn share_on(srv: &Server, kind: &str, key: &str) -> Result<Preview, String> {
    let srv = srv.clone();
    let _one = LOCK.lock().await;
    let p = preview_of(kind, key)?;
    let mut list = load_mine(&srv);
    let base = list.iter().find(|m| m.id == p.id).map_or(0, |m| m.versione);
    let versione = match put(&srv, &p, base).await {
        Ok(v) => v,
        Err(e) if e.status == 422 => return Err(refused_lines(&e)),
        Err(e) if e.status == 409 => {
            // Shared from another PC of mine meanwhile: over its version.
            let now = easymemory::call(&srv, reqwest::Method::GET, &format!("/condivisa/{}", easymemory::query(&p.id)), None, 30).await.map_err(|e| e.text)?;
            let v = now.get("versione").and_then(Value::as_i64).unwrap_or(base);
            put(&srv, &p, v).await.map_err(|e| if e.status == 422 { refused_lines(&e) } else { e.text })?
        }
        Err(e) => return Err(e.text),
    };
    list.retain(|m| m.id != p.id);
    list.push(Mine { id: p.id.clone(), tipo: p.tipo.clone(), fonte: p.fonte.clone(), titolo: p.titolo.clone(), versione, hash: hash(&p.testo), server: srv.url.clone() });
    save_mine(&srv, &list);
    log::line(format!("easymemory: condivisa {}", p.id));
    Ok(Preview { condivisa: true, ..p })
}

/// «Smetti di condividere»: own entries; `force` for someone else's (an administrator).
pub async fn unshare(id: &str, force: bool) -> Result<(), String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    unshare_on(&srv, id, force).await
}

async fn unshare_on(srv: &Server, id: &str, force: bool) -> Result<(), String> {
    let srv = srv.clone();
    let _one = LOCK.lock().await;
    let path = format!("/condivisa/{}{}", easymemory::query(id), if force { "?forza=1" } else { "" });
    match easymemory::call(&srv, reqwest::Method::DELETE, &path, None, 30).await {
        Ok(_) | Err(ApiError { status: 404, .. }) => {}
        Err(e) => return Err(e.text),
    }
    let mut list = load_mine(&srv);
    list.retain(|m| m.id != id);
    save_mine(&srv, &list);
    Ok(())
}

/// The linked entries: what changed here since it went up goes up again.
async fn send_changed(srv: &Server) {
    let mut list = load_mine(srv);
    let mut dirty = false;
    for m in &mut list {
        let Ok(p) = preview_of(&m.tipo, &m.fonte) else {
            // The page or the note is gone here: the entry stays as it was.
            continue;
        };
        if hash(&p.testo) == m.hash || p.id != m.id {
            continue;
        }
        match put(srv, &p, m.versione).await {
            Ok(v) => {
                m.versione = v;
                m.hash = hash(&p.testo);
                m.titolo = p.titolo.clone();
                dirty = true;
            }
            Err(e) => log::line(format!("easymemory: {} non aggiornata: {}", m.id, if e.status == 422 { refused_lines(&e) } else { e.text })),
        }
    }
    if dirty {
        save_mine(srv, &list);
    }
}

// ── The colleagues' entries, read only ────────────────────────────────────────

pub fn master_dir() -> PathBuf {
    crate::settings::config_dir().join("memoria-master")
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    #[serde(default)]
    pub autore: easymemory::Named,
    #[serde(default)]
    pub autore_uscito: bool,
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub titolo: String,
    #[serde(default)]
    pub riassunto: String,
    #[serde(default)]
    pub versione: i64,
    #[serde(default)]
    pub aggiornata: String,
    /// The file in the copy, relative to memoria-master/<persona>.
    #[serde(default)]
    pub file: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Copy {
    #[serde(default)]
    server: String,
    #[serde(default)]
    rev: i64,
    #[serde(default)]
    voci: BTreeMap<String, Entry>,
}

fn copy_index() -> PathBuf {
    master_dir().join("voci.json")
}

fn load_copy(srv: &Server) -> Copy {
    let c: Copy = std::fs::read_to_string(copy_index()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if c.server == srv.url { c } else { Copy { server: srv.url.clone(), ..Copy::default() } }
}

fn save_copy(c: &Copy) {
    let _ = std::fs::create_dir_all(master_dir());
    let temp = master_dir().join("voci.json.tmp");
    if std::fs::write(&temp, serde_json::to_string_pretty(c).unwrap_or_default()).and_then(|()| std::fs::rename(&temp, copy_index())).is_err() {
        log::line("easymemory: copia della memoria condivisa non salvata");
    }
}

/// A folder name for a person: their id, made safe.
fn person_dir(id: &str) -> Option<PathBuf> {
    let safe = id_part(id);
    (!safe.is_empty()).then(|| master_dir().join(safe))
}

/// The notes of a person's entries in one MEMORIA.md of their copy, so the
/// copy reads like a memory (memshare::search_copy).
fn rebuild_notes(c: &Copy, person: &str) {
    let Some(dir) = person_dir(person) else { return };
    let mut lines = Vec::new();
    for e in c.voci.values().filter(|e| e.autore.id == person && e.tipo == "nota") {
        if let Ok(t) = std::fs::read_to_string(dir.join(&e.file)) {
            lines.extend(t.lines().filter(|l| !l.trim().is_empty()).map(str::to_string));
        }
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("MEMORIA.md"), format!("# {}\n{}\n", t("Note condivise"), lines.join("\n")));
}

async fn pull(srv: &Server) -> Result<(), ApiError> {
    let mut c = load_copy(srv);
    let me = easymemory::person_id();
    let v = easymemory::call(srv, reqwest::Method::GET, &format!("/condivisa?dopo={}", c.rev), None, 60).await?;
    let rev = v.get("rev").and_then(Value::as_i64).unwrap_or(c.rev);
    let list = v.get("voci").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut touched: Vec<String> = Vec::new();
    for item in list {
        let Ok(mut e) = serde_json::from_value::<Entry>(item.clone()) else { continue };
        let gone = item.get("tolta").and_then(Value::as_bool) == Some(true);
        let Some(dir) = person_dir(&e.autore.id) else { continue };
        // Old file of this entry out.
        if let Some(old) = c.voci.remove(&e.id) {
            if !old.file.is_empty() {
                let _ = std::fs::remove_file(dir.join(&old.file));
            }
        }
        touched.push(e.autore.id.clone());
        if gone || e.autore.id == me {
            continue;
        }
        let one = easymemory::call(srv, reqwest::Method::GET, &format!("/condivisa/{}", easymemory::query(&e.id)), None, 30).await?;
        let text = one.get("testo").and_then(Value::as_str).unwrap_or_default();
        let name = id_part(e.id.rsplit(':').next().unwrap_or(&e.id));
        e.file = if e.tipo == "nota" { format!("note/{name}.md") } else { format!("pagine/{name}.md") };
        let path = dir.join(&e.file);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::write(&path, text).is_err() {
            log::line(format!("easymemory: {} non scritta nella copia", e.id));
            continue;
        }
        c.voci.insert(e.id.clone(), e);
    }
    touched.sort();
    touched.dedup();
    for p in &touched {
        rebuild_notes(&c, p);
    }
    c.rev = rev;
    save_copy(&c);
    Ok(())
}

/// `azzera`: the whole list again next round.
pub(crate) fn reset(srv: &Server) {
    let mut c = load_copy(srv);
    c.rev = 0;
    save_copy(&c);
}

/// One round: this PC's linked entries up, the colleagues' down.
pub(crate) async fn sync(srv: &Server) -> Result<(), ApiError> {
    let _one = LOCK.lock().await;
    send_changed(srv).await;
    pull(srv).await
}

/// memory_search, after this PC's memory: the shared entries' lines.
pub fn search(query: &str) -> Option<String> {
    let c: Copy = std::fs::read_to_string(copy_index()).ok().and_then(|t| serde_json::from_str(&t).ok())?;
    let mut people: BTreeMap<String, String> = BTreeMap::new();
    for e in c.voci.values() {
        people.insert(e.autore.id.clone(), e.autore.name.clone());
    }
    let mut out = Vec::new();
    for (id, name) in people {
        let Some(dir) = person_dir(&id) else { continue };
        let found = crate::memshare::search_copy(&dir, query);
        if !found.is_empty() {
            out.push(tf("Dalla memoria condivisa, voci di {name} (si legge soltanto):", &[("name", &name)]));
            out.extend(found);
        }
    }
    (!out.is_empty()).then(|| out.join("\n"))
}

/// Impostazioni → Condivisione: what this PC shares and what the others do.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub mine: Vec<Mine>,
    pub others: Vec<Entry>,
}

pub fn listing() -> Listing {
    let Some(srv) = easymemory::connected() else { return Listing { mine: Vec::new(), others: Vec::new() } };
    let c = load_copy(&srv);
    Listing { mine: load_mine(&srv), others: c.voci.into_values().collect() }
}

// ── Notes for the author ──────────────────────────────────────────────────────

pub async fn note_send(id: &str, text: &str) -> Result<(), String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    let text = crate::redact::redact(text.trim());
    if text.is_empty() {
        return Err(t("Nota vuota.").into());
    }
    easymemory::call(&srv, reqwest::Method::POST, &format!("/condivisa/{}/note", easymemory::query(id)), Some(&json!({ "testo": text })), 30)
        .await
        .map(|_| ())
        .map_err(|e| e.text)
}

/// The notes left on this person's entries.
pub async fn notes() -> Result<Value, String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    easymemory::call(&srv, reqwest::Method::GET, "/note", None, 30).await.map_err(|e| e.text)
}

/// «Unisci»: the note goes into the page (a line at the end) or, for a shared
/// note, into MEMORIA.md; then it leaves the server. «Scarta»: it only leaves.
pub async fn note_done(note_id: &str, entry: &str, text: &str, merge: bool) -> Result<(), String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    if merge {
        let m = load_mine(&srv).into_iter().find(|m| m.id == entry).ok_or_else(|| t("Questa voce non è condivisa da questo PC."))?;
        let who = text.trim();
        if m.tipo == "pagina" {
            let path = crate::memory::dir().join("pagine").join(format!("{}.md", m.fonte));
            let mut page = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            if !page.ends_with('\n') {
                page.push('\n');
            }
            page.push_str(&format!("- {who}\n"));
            crate::memory::write_whole(&path, &page)?;
        } else {
            crate::memory::note(who)?;
        }
    }
    match easymemory::call(&srv, reqwest::Method::DELETE, &format!("/note/{}", easymemory::query(note_id)), None, 30).await {
        Ok(_) | Err(ApiError { status: 404, .. }) => Ok(()),
        Err(e) => Err(e.text),
    }
}

#[cfg(test)]
mod tests {
    use super::{id_part, without_secrets};

    #[test]
    fn ids() {
        assert_eq!(id_part("Città di Milano"), "citta-di-milano");
        assert_eq!(id_part("studio-rossi"), "studio-rossi");
        assert_eq!(id_part("  "), "");
    }

    #[test]
    fn secrets_stay() {
        let (text, gone) = without_secrets("# Rossi\nCliente di Milano.\nPassword del NAS: x\n");
        assert_eq!(text, "# Rossi\nCliente di Milano.\n");
        assert_eq!(gone, vec![3]);
    }

    /// Two people against a real easymemory (a local copy): A shares a page,
    /// C reads it in its copy and finds it with the search; A stops sharing.
    /// EM_URL=… EM_TA=<token of A> EM_TC=<token of a colleague>
    /// cargo test easymemory_condivisa::tests::live_two_people -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_two_people() {
        use crate::easymemory::Server;
        let (Ok(url), Ok(ta), Ok(tc)) = (std::env::var("EM_URL"), std::env::var("EM_TA"), std::env::var("EM_TC")) else {
            eprintln!("EM_URL, EM_TA, EM_TC mancanti");
            return;
        };
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let temp = std::env::temp_dir().join(format!("easymemory-condivisa-{}", std::process::id()));
        let (da, dc) = (temp.join("a"), temp.join("c"));
        let pc = |dir: &std::path::Path| {
            std::env::set_var("APPDATA", dir);
            std::env::set_var("LOCALAPPDATA", dir.join("local"));
        };
        let a = Server { url: url.clone(), token: ta };
        let c = Server { url, token: tc };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let run = std::process::id();
        let title = format!("Cliente Prova {run}");
        let slug = crate::brain::slug(&title);

        // A: a page with a password line; the preview takes it out.
        pc(&da);
        rt.block_on(crate::easymemory::hello(&a)).map_err(|e| e.text).unwrap();
        let dir = crate::memory::dir().join("pagine");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{slug}.md")), format!("# {title}
Sede a Bergamo, fibra {run}.
Password del router: segreta
")).unwrap();
        let p = rt.block_on(super::share_on(&a, "pagina", &slug)).unwrap();
        assert_eq!(p.tolte, vec![3]);
        assert!(!p.testo.contains("segreta"));

        // C: the entry in its copy, found by the search, without the password.
        pc(&dc);
        rt.block_on(crate::easymemory::hello(&c)).map_err(|e| e.text).unwrap();
        rt.block_on(super::sync(&c)).map_err(|e| e.text).unwrap();
        let found = super::search(&format!("bergamo {run}")).unwrap_or_default();
        assert!(found.contains("Bergamo"), "{found}");
        assert!(!found.contains("segreta"));

        // C leaves a note; A sees it.
        rt.block_on(crate::easymemory::call(&c, reqwest::Method::POST, &format!("/condivisa/{}/note", crate::easymemory::query(&p.id)), Some(&serde_json::json!({ "testo": format!("Nuovo numero {run}") })), 30)).map_err(|e| e.text).unwrap();
        pc(&da);
        rt.block_on(crate::easymemory::hello(&a)).map_err(|e| e.text).unwrap();
        let notes = rt.block_on(crate::easymemory::call(&a, reqwest::Method::GET, "/note", None, 30)).map_err(|e| e.text).unwrap();
        assert!(notes.to_string().contains(&format!("Nuovo numero {run}")), "{notes}");

        // A stops sharing: gone from C's copy.
        rt.block_on(super::unshare_on(&a, &p.id, false)).unwrap();
        pc(&dc);
        rt.block_on(crate::easymemory::hello(&c)).map_err(|e| e.text).unwrap();
        rt.block_on(super::sync(&c)).map_err(|e| e.text).unwrap();
        assert!(super::search(&format!("bergamo {run}")).is_none());

        let _ = std::fs::remove_dir_all(&temp);
    }
}
