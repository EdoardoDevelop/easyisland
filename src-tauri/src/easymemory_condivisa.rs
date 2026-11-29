// The group's shared memory (the «master») through easymemory (easymemory.rs;
// contract: `easymemory/docs/api.md`, «Memoria condivisa»). Edoardo, 27 Nov 2026.
//
//   * «Condividi» on a page or a note of this PC's memory: a preview first,
//     with the lines that look like passwords or keys already taken out
//     (secret_line, the server's own rule; it refuses them too, 422). Only
//     after the click it goes up, as an entry of its author only.
//   * The entry stays linked: when the page changes here, the next round
//     sends it again (until «Smetti di condividere»). The list of what this
//     PC shares is in local_dir/easymemory/condivise.json.
//   * Only changes that add nothing go by themselves (Edoardo, 28 Nov 2026:
//     a private line added to a shared page, by hand or by the memory that
//     learns from the chat, must not reach the collaborators unseen). New
//     lines wait («attesa»), the island says it once, and they go from the
//     share window, which shows them (`Preview.nuove`). The text last sent is
//     kept in local_dir/easymemory/inviate/.
//   * The colleagues' entries come down, read only, into
//     config_dir/memoria-master/<persona>/ (pagine/*.md, and the notes in
//     MEMORIA.md), never mixed with this PC's memory; memory_search reads
//     them after its own.
//   * Notes for the author: anyone leaves one on an entry; the author adds it
//     to the page (or drops it) with one click.
//   * «Modificabile da tutti» (a page only, the author's switch; Edoardo,
//     28 Nov 2026: the group's procedures everyone corrects): the
//     collaborators edit it in the memory window and it goes up over its
//     version; on the author's PC the change is merged into the page (lines
//     against what was last sent, `merge3`), or, when the same lines changed
//     here too, kept beside it as «<pagina> (da <nome>).md» to choose.

use std::collections::{BTreeMap, HashMap};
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

// ── What the chat just saved ─────────────────────────────────────────────────

/// Something the chat put in this PC's memory (a tool of the engine, or the
/// memory after the answer): while this PC is linked, the chat shows
/// «Condividi» under the answer (chat.ts, "memory-saved").
pub fn saved(app: &tauri::AppHandle, kind: &str, key: &str, label: &str) {
    if key.trim().is_empty() || easymemory::connected().is_none() {
        return;
    }
    use tauri::Emitter;
    let label: String = label.trim().chars().take(80).collect();
    let _ = app.emit("memory-saved", json!({ "kind": kind, "key": key.trim(), "label": label }));
}

/// After memory::note: the line it wrote is the last one of MEMORIA.md.
pub fn saved_note(app: &tauri::AppHandle, result: &Result<String, String>) {
    if !matches!(result, Ok(m) if *m == t("Salvato in memoria.")) {
        return;
    }
    if let Some(line) = crate::memory::notes_of(&crate::memory::read_main()).last() {
        saved(app, "nota", line, &crate::brain::note_parts(line).1);
    }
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
    /// Its text written by hand in the share window: it no longer follows
    /// the page or the note (send_changed leaves it), until shared again as is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub a_mano: bool,
    /// The text (hash) whose new lines the island already pointed out.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub avvisata: String,
    /// Anyone in the group may change it (a page only).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aperta: bool,
}

/// The text last sent for an entry, to tell what a change adds.
fn sent_file(id: &str) -> PathBuf {
    let tag: String = hash(id).chars().take(24).collect();
    crate::settings::local_dir().join("easymemory").join("inviate").join(format!("{tag}.md"))
}

fn sent_text(id: &str) -> Option<String> {
    std::fs::read_to_string(sent_file(id)).ok()
}

fn keep_sent(id: &str, text: &str) {
    let file = sent_file(id);
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = crate::settings::write_atomic(&file, text.as_bytes());
}

/// The lines of `new` that `old` does not have (blank ones aside).
pub(crate) fn added_lines(old: &str, new: &str) -> Vec<String> {
    let before: std::collections::HashSet<&str> = old.lines().map(str::trim).collect();
    new.lines().map(str::trim).filter(|l| !l.is_empty() && !before.contains(l)).map(str::to_string).collect()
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
    /// Shared already: the lines added since it was last sent.
    pub nuove: Vec<String>,
}

/// The text without the lines that look like secrets, and which they were.
fn without_secrets(text: &str) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut gone = Vec::new();
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if secret_line(line) {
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
    let mut id: String = format!("{}:{name}", id_part(&me)).chars().take(160).collect();
    let fonte = if kind == "pagina" { crate::brain::slug(key) } else { text.trim().to_string() };
    let mine = easymemory::connected().map(|srv| load_mine(&srv)).unwrap_or_default();
    // A note changed after it was shared keeps the entry it had (send_changed).
    if let Some(m) = mine.iter().find(|m| kind == "nota" && m.tipo == "nota" && m.fonte == fonte) {
        id = m.id.clone();
    }
    let condivisa = mine.iter().any(|m| m.id == id);
    let nuove = if condivisa { sent_text(&id).map(|old| added_lines(&old, &testo)).unwrap_or_default() } else { Vec::new() };
    Ok(Preview { id, tipo: kind.into(), fonte, titolo, alias, riassunto, testo, tolte, condivisa, nuove })
}

pub fn preview(kind: &str, key: &str) -> Result<Preview, String> {
    preview_of(kind, key)
}

async fn put(srv: &Server, p: &Preview, base: i64) -> Result<i64, ApiError> {
    put_open(srv, p, base, None).await
}

/// `aperta`: Some to open or close it to the group (the author only).
async fn put_open(srv: &Server, p: &Preview, base: i64, aperta: Option<bool>) -> Result<i64, ApiError> {
    let mut body = json!({ "base": base, "tipo": p.tipo, "titolo": p.titolo, "alias": p.alias, "riassunto": p.riassunto, "testo": p.testo });
    if let Some(a) = aperta {
        body["aperta"] = json!(a);
    }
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
    share_edited(kind, key, None).await
}

/// The share window's «Conferma»: `testo` is the text as the user left it
/// (None or unchanged: the page's own, which keeps following the page).
pub async fn share_edited(kind: &str, key: &str, testo: Option<String>) -> Result<Preview, String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    share_on(&srv, kind, key, testo).await
}

/// One entry of the share window: what would go up and, for the pages the
/// first one links to, whether EasyIsland suggests it and why.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    #[serde(flatten)]
    pub preview: Preview,
    pub suggerita: bool,
    pub motivo: String,
    /// Shared with a text written by hand (it does not follow the page).
    pub a_mano: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub principale: PlanItem,
    pub collegate: Vec<PlanItem>,
    /// Names it links to that have no page here.
    pub mancanti: Vec<String>,
}

/// The share window's summary: the entry and the pages it links to. Suggested:
/// the pages that link back or that a relation line names, never one with
/// lines that look like passwords.
pub fn plan(kind: &str, key: &str) -> Result<Plan, String> {
    let main = preview_of(kind, key)?;
    let mine = easymemory::connected().map(|srv| load_mine(&srv)).unwrap_or_default();
    let by_hand = |id: &str| mine.iter().any(|m| m.id == id && m.a_mano);
    let all = crate::brain::pages();
    let me = (kind == "pagina").then(|| all.iter().find(|p| p.slug == main.fonte)).flatten();
    let text = me.map_or_else(|| main.testo.clone(), |p| p.body.clone());
    let mut seen = std::collections::HashSet::new();
    let (mut collegate, mut mancanti) = (Vec::new(), Vec::new());
    for l in crate::brain::links_in(&text) {
        let s = crate::brain::slug(&l.target);
        let Some(p) = all.iter().find(|p| p.answers_to(&s)) else {
            if seen.insert(format!("?{s}")) {
                mancanti.push(l.target.clone());
            }
            continue;
        };
        if Some(p.slug.as_str()) == me.map(|m| m.slug.as_str()) || !seen.insert(p.slug.clone()) {
            continue;
        }
        let Ok(pv) = preview_of("pagina", &p.slug) else { continue };
        let back = me.is_some_and(|m| p.links.iter().any(|x| m.answers_to(&crate::brain::slug(&x.target))));
        let (suggerita, motivo) = if pv.condivisa {
            (false, t("già condivisa").to_string())
        } else if !pv.tolte.is_empty() {
            (false, t("ha righe che sembrano password o chiavi: guardala prima").to_string())
        } else if back {
            (true, t("si citano a vicenda").to_string())
        } else if !l.rel.is_empty() {
            (true, tf("collegata come «{rel}»", &[("rel", &l.rel)]))
        } else {
            (false, t("solo citata").to_string())
        };
        let a_mano = by_hand(&pv.id);
        collegate.push(PlanItem { preview: pv, suggerita, motivo, a_mano });
    }
    // The suggested ones first, then by title.
    collegate.sort_by(|a, b| b.suggerita.cmp(&a.suggerita).then_with(|| a.preview.titolo.to_lowercase().cmp(&b.preview.titolo.to_lowercase())));
    let a_mano = by_hand(&main.id);
    Ok(Plan { principale: PlanItem { preview: main, suggerita: true, motivo: String::new(), a_mano }, collegate, mancanti })
}

async fn share_on(srv: &Server, kind: &str, key: &str, testo: Option<String>) -> Result<Preview, String> {
    let srv = srv.clone();
    let _one = LOCK.lock().await;
    let mut p = preview_of(kind, key)?;
    // Written by hand in the window: its own text, the secret lines still out.
    let mut a_mano = false;
    if let Some(text) = testo.filter(|x| x.trim() != p.testo.trim()) {
        let (clean, gone) = without_secrets(&text);
        if clean.trim().is_empty() {
            return Err(t("Il testo da condividere è vuoto.").into());
        }
        p.testo = clean;
        p.tolte = gone;
        a_mano = true;
    }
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
    keep_sent(&p.id, &p.testo);
    let aperta = list.iter().find(|m| m.id == p.id).is_some_and(|m| m.aperta);
    list.retain(|m| m.id != p.id);
    list.push(Mine { id: p.id.clone(), tipo: p.tipo.clone(), fonte: p.fonte.clone(), titolo: p.titolo.clone(), versione, hash: hash(&p.testo), server: srv.url.clone(), a_mano, avvisata: String::new(), aperta });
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
    let others: Vec<String> = list.iter().filter(|m| m.tipo == "nota").map(|m| m.fonte.clone()).collect();
    for m in &mut list {
        // Written by hand in the share window: it stays as the user left it.
        if m.a_mano {
            continue;
        }
        let p = match preview_of(&m.tipo, &m.fonte) {
            Ok(p) if p.id == m.id => p,
            // A note changed here (by hand or by EasyIsland): the most alike one carries the entry on.
            _ if m.tipo == "nota" => {
                let taken: Vec<String> = others.iter().filter(|o| **o != m.fonte).cloned().collect();
                let Some(line) = changed_note(&m.fonte, &taken) else { continue };
                let Ok(mut p) = preview_of("nota", &line) else { continue };
                p.id = m.id.clone();
                p
            }
            // The page or the note is gone here: the entry stays as it was.
            _ => continue,
        };
        if hash(&p.testo) == m.hash && p.fonte == m.fonte {
            continue;
        }
        if hash(&p.testo) == m.hash {
            m.fonte = p.fonte.clone();
            dirty = true;
            continue;
        }
        // What went up last: kept here, or read once from the server.
        let old = match sent_text(&m.id) {
            Some(t) => Some(t),
            None => easymemory::call(srv, reqwest::Method::GET, &format!("/condivisa/{}", easymemory::query(&m.id)), None, 30)
                .await
                .ok()
                .and_then(|v| v.get("testo").and_then(Value::as_str).map(str::to_string))
                .inspect(|t| keep_sent(&m.id, t)),
        };
        let added = old.as_deref().map(|o| added_lines(o, &p.testo));
        if added.as_ref().is_none_or(|a| !a.is_empty()) {
            // New lines: they wait for the user's look, said once per text.
            let h = hash(&p.testo);
            if m.avvisata != h {
                m.avvisata = h;
                dirty = true;
                let n = added.map(|a| a.len()).unwrap_or(0);
                crate::easymemory::tell(&tf(
                    "«{title}» è condivisa e ha {n} righe nuove: partono per i collaboratori solo dopo che le controlli (Memoria → Condivisione → «Controlla e invia…»).",
                    &[("title", &m.titolo), ("n", &n.max(1).to_string())],
                ));
            }
            continue;
        }
        match put(srv, &p, m.versione).await {
            Ok(v) => {
                keep_sent(&m.id, &p.testo);
                m.versione = v;
                m.hash = hash(&p.testo);
                m.fonte = p.fonte.clone();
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

/// The note of MEMORIA.md that a shared one became: the same words for at
/// least half (none when it was archived or deleted). `taken`: the lines other
/// entries come from.
fn changed_note(old: &str, taken: &[String]) -> Option<String> {
    fn words(line: &str) -> std::collections::BTreeSet<String> {
        crate::brain::note_parts(line).1.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 2).map(str::to_lowercase).collect()
    }
    let before = words(old);
    if before.is_empty() {
        return None;
    }
    let mut best: Option<(f64, String)> = None;
    for line in crate::memory::notes_of(&crate::memory::read_main()) {
        if taken.iter().any(|t| t.trim() == line.trim()) {
            continue;
        }
        let now = words(&line);
        let same = before.intersection(&now).count() as f64;
        let all = before.union(&now).count() as f64;
        let score = if all > 0.0 { same / all } else { 0.0 };
        if score >= 0.5 && best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, line.trim().to_string()));
        }
    }
    best.map(|(_, l)| l)
}

// ── Lines with a real secret ───────────────────────────────────────────────
// The same rule as easymemory's server (segreti.rs), so what goes up is never
// refused: a value after «password:», «token =», «la chiave è …» (not a
// reference such as $env:PW or «nel gestore»), a known key shape (sk-…,
// ghp_…, AKIA…, a JWT, a private key) or a long random run. A line that only
// names a password («la password è in Devolutions», «parola chiave») passes.

const SECRET_WORDS: &[&str] = &["password", "passwd", "pwd", "passphrase", "secret", "segreto", "api_key", "api-key", "apikey", "access_key", "access-key", "client_secret", "client-secret", "token", "bearer", "chiave"];

pub(crate) fn secret_line(line: &str) -> bool {
    known_shape(line) || assigned(line) || long_random(line)
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `password: valore`, `api_key = valore`, `la password è valore`.
fn assigned(line: &str) -> bool {
    let low = line.to_lowercase();
    let chars: Vec<char> = low.chars().collect();
    let text: String = chars.iter().collect();
    for w in SECRET_WORDS {
        let mut from = 0;
        while let Some(at) = text.get(from..).and_then(|r| r.find(w)).map(|i| i + from) {
            from = at + w.len();
            let before = text.get(..at).and_then(|b| b.chars().last());
            let after_word = text.get(from..).unwrap_or_default();
            if before.is_some_and(word_char) || after_word.chars().next().is_some_and(word_char) {
                continue;
            }
            let mut rest = after_word.trim_start_matches(['"', '\'']).trim_start();
            if let Some(r) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('=')) {
                rest = r;
            } else if let Some(r) = rest.strip_prefix("è").or_else(|| rest.strip_prefix("is")) {
                if r.chars().next().is_some_and(word_char) {
                    continue;
                }
                rest = r;
            } else {
                continue;
            }
            let value: String = rest.trim_start().chars().take_while(|c| !c.is_whitespace()).collect();
            if value.chars().count() >= 6 && !reference(&value) {
                return true;
            }
        }
    }
    false
}

/// A value that only names where the secret comes from, not the secret.
fn reference(v: &str) -> bool {
    let v = v.trim_matches(|c| c == '"' || c == '\'' || c == ',' || c == ';');
    let l = v.to_lowercase();
    v.is_empty()
        || v.starts_with(['$', '{', '<', '%', '(', '[', '*'])
        || l.contains("env")
        || l.contains("read-host")
        || l.contains("input(")
        || l.contains("credential")
        || l.contains("gestione")
        || l.chars().all(|c| c == '*' || c == '•' || c == 'x')
}

/// The shapes of known keys.
fn known_shape(line: &str) -> bool {
    if line.contains("-----BEGIN") && line.contains("PRIVATE KEY-----") {
        return true;
    }
    for token in line.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))) {
        let run = |s: &str, ok: fn(char) -> bool| s.chars().take_while(|c| ok(*c)).count();
        let alnum = |c: char| c.is_ascii_alphanumeric();
        let key = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        if let Some(r) = token.strip_prefix("AKIA") {
            if r.len() == 16 && r.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
                return true;
            }
        }
        if token.strip_prefix("sk-").is_some_and(|r| run(r, key) >= 20) {
            return true;
        }
        if token.len() > 4 && token.starts_with("gh") && matches!(token.as_bytes().get(2), Some(b'p' | b'o' | b'u' | b's' | b'r')) && token.as_bytes().get(3) == Some(&b'_') && token.get(4..).is_some_and(|r| run(r, alnum) >= 30) {
            return true;
        }
        if token.strip_prefix("github_pat_").is_some_and(|r| run(r, |c| c.is_ascii_alphanumeric() || c == '_') >= 30) {
            return true;
        }
        if token.starts_with("xox") && matches!(token.as_bytes().get(3), Some(b'a' | b'b' | b'p' | b'r' | b's')) && token.as_bytes().get(4) == Some(&b'-') && token.get(5..).is_some_and(|r| run(r, |c| c.is_ascii_alphanumeric() || c == '-') >= 10) {
            return true;
        }
        if token.strip_prefix("AIza").is_some_and(|r| run(r, key) >= 35) {
            return true;
        }
        if let Some(r) = token.strip_prefix("eyJ") {
            let parts: Vec<&str> = r.split('.').collect();
            if parts.len() >= 3 && parts.first().is_some_and(|p| p.len() >= 10) && parts.get(1).is_some_and(|p| p.len() >= 10) && parts.get(2).is_some_and(|p| p.len() >= 5) {
                return true;
            }
        }
    }
    false
}

/// A run of 40 key characters with capitals, small letters and digits.
fn long_random(line: &str) -> bool {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '_' | '-')))
        .filter(|r| r.len() >= 40)
        .any(|r| r.chars().any(|c| c.is_ascii_uppercase()) && r.chars().any(|c| c.is_ascii_lowercase()) && r.chars().any(|c| c.is_ascii_digit()) && !r.contains("--"))
}

#[cfg(test)]
mod secret_tests {
    use super::secret_line;

    #[test]
    fn values_not_mentions() {
        // The same lines as the server's test (segreti.rs): 3, 6 and 10 only.
        let t = "# Accesso\nutente: mario\npassword: Segreta123!\n$pw = Read-Host -AsSecureString\npassword = $env:PW\nchiave: sk-abcdefghijklmnopqrstuvwxyz\nla password è nel gestore\ntoken: ********\nhash 3f2a9c0e1b7d4a6f8e2c5b9a1d3f7e6c0b8a2d4f\nZXlKaGJHY2lPaUpJVXpJMU5pSjkuZXlKemRXSWlPaUl4TWpNME5UWTNPRGt3SW4w";
        let found: Vec<usize> = t.lines().enumerate().filter(|(_, l)| secret_line(l)).map(|(i, _)| i + 1).collect();
        assert_eq!(found, vec![3, 6, 10]);
        for ok in ["- 2026-11-10: la chiave di WINFARM è in Devolutions", "La chiavetta USB del cliente", "Il token si rinnova ogni mese", "OTP via SMS al referente", "PIN della stampante nel gestore"] {
            assert!(!secret_line(ok), "{ok}");
        }
        assert!(secret_line("La password è Ciao2026!x"));
    }
}

// ── The same page from more people: unified, or to look at ─────────────────
// (Edoardo, 28 Nov 2026: «possono crearsi conflitti con dati da più
// collaboratori».) The versions of a title (this PC's and the collaborators',
// or two collaborators') are compared by their lines: the same lines, or this
// PC's already holding every other one = unified, nothing to do. One holding
// all the others = «contenuta», the proposal is that one. Otherwise
// «diverse»: the proposal is this PC's text (or the first) with the lines
// only the others have added at the end. The user changes it, saves it in
// their page (a shared one goes up by itself), sends it to an author as a note,
// or keeps them apart (until one of them changes: `separate.json`).

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    /// The node: p:<slug> for this PC's, g:<persona>|p:<slug> for a collaborator's.
    pub id: String,
    /// "" for this PC's.
    pub autore: String,
    pub testo: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clash {
    pub chiave: String,
    pub titolo: String,
    /// "contenuta" | "diverse".
    pub stato: String,
    pub versioni: Vec<Version>,
    pub proposta: String,
    /// Of the texts as they are: «Tieni separate» holds until one changes.
    pub impronta: String,
}

fn apart_file() -> PathBuf {
    crate::settings::local_dir().join("easymemory").join("separate.json")
}

fn apart() -> Vec<String> {
    std::fs::read_to_string(apart_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The lines that count: not empty, without the spaces around.
fn line_set(text: &str) -> std::collections::BTreeSet<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// `base` with the lines of the others it lacks, in their order, at the end.
fn merged(base: &str, others: &[&Version]) -> String {
    let mut have = line_set(base);
    let mut out = base.trim_end().to_string();
    out.push('\n');
    for v in others {
        let new: Vec<&str> = v.testo.lines().filter(|l| !l.trim().is_empty() && !have.contains(l.trim())).collect();
        if new.is_empty() {
            continue;
        }
        out.push('\n');
        for l in new {
            have.insert(l.trim().to_string());
            out.push_str(l.trim_end());
            out.push('\n');
        }
    }
    out
}

pub fn clashes() -> Vec<Clash> {
    let mut by_title: BTreeMap<String, (String, Vec<Version>)> = BTreeMap::new();
    for p in crate::brain::pages() {
        let testo = std::fs::read_to_string(crate::brain::page_file(&p.slug)).unwrap_or_default();
        by_title.entry(p.title.to_lowercase()).or_insert_with(|| (p.title.clone(), Vec::new())).1.push(Version { id: format!("p:{}", p.slug), autore: String::new(), testo });
    }
    for (tag, name, dir) in people() {
        let pages = dir.join("pagine");
        for p in crate::brain::pages_in(&pages) {
            let testo = std::fs::read_to_string(pages.join(format!("{}.md", p.slug))).unwrap_or_default();
            by_title.entry(p.title.to_lowercase()).or_insert_with(|| (p.title.clone(), Vec::new())).1.push(Version { id: format!("g:{tag}|p:{}", p.slug), autore: name.clone(), testo });
        }
    }
    let kept = apart();
    let mut out = Vec::new();
    for (_, (titolo, versioni)) in by_title {
        if versioni.len() < 2 || !versioni.iter().any(|v| !v.autore.is_empty()) {
            continue;
        }
        let sets: Vec<_> = versioni.iter().map(|v| line_set(&v.testo)).collect();
        let all: std::collections::BTreeSet<String> = sets.iter().flatten().cloned().collect();
        let mine = versioni.iter().position(|v| v.autore.is_empty());
        // Unified: every version the same, or this PC's already has every line.
        if sets.iter().all(|s| *s == all) || mine.is_some_and(|i| sets.get(i).is_some_and(|s| *s == all)) {
            continue;
        }
        let impronta = hash(&versioni.iter().map(|v| v.testo.as_str()).collect::<Vec<_>>().join("\u{0}"));
        if kept.contains(&impronta) {
            continue;
        }
        let (stato, proposta) = match sets.iter().position(|s| *s == all) {
            Some(i) => ("contenuta", versioni.get(i).map(|v| v.testo.clone()).unwrap_or_default()),
            None => {
                let base = mine.unwrap_or(0);
                let others: Vec<&Version> = versioni.iter().enumerate().filter(|(i, _)| *i != base).map(|(_, v)| v).collect();
                ("diverse", merged(&versioni.get(base).map(|v| v.testo.clone()).unwrap_or_default(), &others))
            }
        };
        let chiave = crate::brain::slug(&titolo);
        out.push(Clash { chiave, titolo, stato: stato.into(), versioni, proposta, impronta });
    }
    out
}

/// «Tieni separate»: this set of texts is not asked again.
pub fn clash_keep_apart(impronta: &str) -> Result<(), String> {
    let mut list = apart();
    if !list.iter().any(|x| x == impronta) {
        list.push(impronta.to_string());
    }
    let file = apart_file();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, serde_json::to_string_pretty(&list).unwrap_or_default()).map_err(|e| e.to_string())
}

/// «Salva nella mia pagina»: the unified text in this PC's page of that title,
/// made when there is none (a shared one goes up by itself at the next round).
pub fn clash_save(chiave: &str, testo: &str) -> Result<(), String> {
    if testo.trim().is_empty() {
        return Err(t("Il testo è vuoto.").into());
    }
    let slug = crate::brain::slug(chiave);
    let path = crate::brain::page_file(&slug);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut text = testo.replace("\r\n", "\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    crate::memory::write_whole(&path, &text)?;
    log::line(format!("easymemory: versioni di {slug} unite"));
    Ok(())
}

#[cfg(test)]
mod clash_tests {
    use super::{merged, Version};

    #[test]
    fn merged_adds_only_the_missing_lines() {
        let other = Version { id: "g:x|p:a".into(), autore: "Marco".into(), testo: "# Rossi\nCliente di Milano.\nNAS: Synology DS920\n".into() };
        let out = merged("# Rossi\nCliente di Milano.\nReferente: Paolo\n", &[&other]);
        assert_eq!(out, "# Rossi\nCliente di Milano.\nReferente: Paolo\n\nNAS: Synology DS920\n");
    }
}

// ── The memory window's «Condivisione» view (src/memory/sharing.ts) ──────────

/// One row of the view: a page or a note of this PC, or a collaborator's entry.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewRow {
    /// The node of the memory window (p:<slug>, n:<n>, g:<persona>|…).
    pub id: String,
    /// "pagina" | "nota".
    pub tipo: String,
    /// What share/plan/save take: the page's slug, the note's whole line.
    pub chiave: String,
    pub titolo: String,
    pub data: String,
    /// "mia" (only here), "auto" (shared, follows it), "attesa" (shared,
    /// changed here and not sent yet), "mano" (shared with a text written by
    /// hand), "gruppo" (a collaborator's).
    pub stato: String,
    /// The collaborator's name for "gruppo".
    pub autore: String,
    /// Lines that look like passwords: not to tick, only from the summary.
    pub bloccata: bool,
    /// A page with the same title on the other side (mine ↔ the group's).
    pub anche: String,
    /// The shared entry's id (for «Smetti di condividere»), "" when not shared.
    pub voce: String,
    /// Open to the group's changes (mine: I opened it; a collaborator's: I may change it).
    pub aperta: bool,
}

/// A collaborator's page row («g:<tag>|p:<slug>») that its author opened.
fn group_open(row: &str) -> bool {
    let Some((tag, slug)) = row.strip_prefix("g:").and_then(|r| r.split_once("|p:")) else { return false };
    let file = format!("pagine/{slug}.md");
    copy_on_disk().is_some_and(|c| c.voci.values().any(|e| id_part(&e.autore.id) == tag && e.file == file && e.aperta))
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// "collegate" (pages a shared one names), "uguali" (same title in the group).
    pub tipo: String,
    pub testo: String,
    /// The rows it is about (ids), the first one is the subject.
    pub voci: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub collegato: bool,
    pub righe: Vec<ViewRow>,
    pub suggerimenti: Vec<Suggestion>,
}

/// Everything the view lists: this PC's pages and notes with their state, the
/// collaborators' entries, and what EasyIsland suggests sharing.
pub fn overview() -> Overview {
    let srv = easymemory::connected();
    let mine = srv.as_ref().map(load_mine).unwrap_or_default();
    let pages = crate::brain::pages();
    let mut rows = Vec::new();
    let voce_of = |tipo: &str, fonte: &str| mine.iter().find(|m| m.tipo == tipo && m.fonte == fonte).map(|m| m.id.clone()).unwrap_or_default();
    let state_of = |tipo: &str, fonte: &str, text: &str| -> String {
        let Some(m) = mine.iter().find(|m| m.tipo == tipo && m.fonte == fonte) else { return "mia".into() };
        if m.a_mano {
            "mano".into()
        } else if hash(&without_secrets(text).0) != m.hash {
            "attesa".into()
        } else {
            "auto".into()
        }
    };
    for p in &pages {
        let text = std::fs::read_to_string(crate::brain::page_file(&p.slug)).unwrap_or_default();
        let bloccata = !without_secrets(&text).1.is_empty();
        rows.push(ViewRow { id: format!("p:{}", p.slug), tipo: "pagina".into(), chiave: p.slug.clone(), titolo: p.title.clone(), data: p.updated.clone(), stato: state_of("pagina", &p.slug, &text), autore: String::new(), bloccata, anche: String::new(), voce: voce_of("pagina", &p.slug), aperta: mine.iter().any(|m| m.tipo == "pagina" && m.fonte == p.slug && m.aperta) });
    }
    for (i, line) in crate::memory::notes().iter().enumerate() {
        let (date, body) = crate::brain::note_parts(line);
        let text = format!("{line}\n");
        rows.push(ViewRow {
            id: format!("nota:{i}"),
            tipo: "nota".into(),
            chiave: line.clone(),
            titolo: body.chars().take(140).collect(),
            data: date,
            stato: state_of("nota", line.trim(), &text),
            autore: String::new(),
            bloccata: secret_line(line),
            anche: String::new(),
            voce: voce_of("nota", line.trim()),
            aperta: false,
        });
    }
    for (tag, name, dir) in people() {
        for p in crate::brain::pages_in(&dir.join("pagine")) {
            rows.push(ViewRow { id: format!("g:{tag}|p:{}", p.slug), tipo: "pagina".into(), chiave: p.slug.clone(), titolo: p.title.clone(), data: p.updated.clone(), stato: "gruppo".into(), autore: name.clone(), bloccata: false, anche: String::new(), voce: String::new(), aperta: false });
            let last = rows.len() - 1;
            if let Some(r) = rows.get_mut(last) {
                r.aperta = group_open(&r.id);
            }
        }
        let notes = crate::memory::notes_of(&std::fs::read_to_string(dir.join("MEMORIA.md")).unwrap_or_default());
        for (i, line) in notes.iter().enumerate() {
            let (date, body) = crate::brain::note_parts(line);
            rows.push(ViewRow { id: format!("g:{tag}|nota:{i}"), tipo: "nota".into(), chiave: line.clone(), titolo: body.chars().take(140).collect(), data: date, stato: "gruppo".into(), autore: name.clone(), bloccata: false, anche: String::new(), voce: String::new(), aperta: false });
        }
    }
    // The same title on both sides.
    let group_titles: HashMap<String, (String, String)> = rows.iter().filter(|r| r.stato == "gruppo" && r.tipo == "pagina").map(|r| (r.titolo.to_lowercase(), (r.id.clone(), r.autore.clone()))).collect();
    let my_titles: HashMap<String, String> = rows.iter().filter(|r| r.stato != "gruppo" && r.tipo == "pagina").map(|r| (r.titolo.to_lowercase(), r.id.clone())).collect();
    let mut same = Vec::new();
    for r in &mut rows {
        if r.tipo != "pagina" {
            continue;
        }
        if r.stato == "gruppo" {
            if let Some(id) = my_titles.get(&r.titolo.to_lowercase()) {
                r.anche = id.clone();
            }
        } else if let Some((id, who)) = group_titles.get(&r.titolo.to_lowercase()) {
            r.anche = id.clone();
            if r.stato == "mia" {
                same.push(Suggestion { tipo: "uguali".into(), testo: tf("Anche {who} ha «{title}»: confrontale prima di condividere la tua.", &[("who", who), ("title", &r.titolo)]), voci: vec![r.id.clone(), id.clone()] });
            }
        }
    }
    // Pages a shared one names that are still only here.
    let by_slug: HashMap<&str, &ViewRow> = rows.iter().filter(|r| r.stato != "gruppo" && r.tipo == "pagina").map(|r| (r.chiave.as_str(), r)).collect();
    let mut linked = Vec::new();
    for p in &pages {
        let Some(me) = by_slug.get(p.slug.as_str()) else { continue };
        if me.stato == "mia" {
            continue;
        }
        let mut seen = std::collections::HashSet::new();
        let only: Vec<&ViewRow> = p
            .links
            .iter()
            .filter_map(|l| {
                let s = crate::brain::slug(&l.target);
                pages.iter().find(|x| x.answers_to(&s)).and_then(|x| by_slug.get(x.slug.as_str()).copied())
            })
            .filter(|r| r.stato == "mia" && !r.bloccata && seen.insert(r.id.clone()))
            .collect();
        if only.is_empty() {
            continue;
        }
        let names: Vec<String> = only.iter().take(4).map(|r| r.titolo.clone()).collect();
        let more = if only.len() > 4 { tf(" e altre {n}", &[("n", &(only.len() - 4).to_string())]) } else { String::new() };
        linked.push((only.len(), Suggestion {
            tipo: "collegate".into(),
            testo: tf("«{title}» è condivisa e cita {n} pagine solo tue: {list}{more}", &[("title", &p.title), ("n", &only.len().to_string()), ("list", &names.join(", ")), ("more", &more)]),
            voci: std::iter::once(me.id.clone()).chain(only.iter().map(|r| r.id.clone())).collect(),
        }));
    }
    linked.sort_by(|a, b| b.0.cmp(&a.0));
    // The same title with different texts is a clash (`clashes`), not a suggestion.
    let _ = same;
    let suggerimenti = linked.into_iter().map(|(_, s)| s).take(6).collect();
    Overview { collegato: srv.is_some(), righe: rows, suggerimenti }
}

/// The whole text of a row, for the view's editor: a page's file, a note's
/// line without its date, a collaborator's file (read only).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryText {
    pub testo: String,
    pub sola_lettura: bool,
}

pub fn entry_text(id: &str, tipo: &str, chiave: &str) -> Result<EntryText, String> {
    if let Some((person, _)) = id.strip_prefix("g:").and_then(|r| r.split_once('|')) {
        let (_, _, dir) = people().into_iter().find(|(t, _, _)| t == person).ok_or_else(|| t("Collaboratore non trovato."))?;
        let testo = if tipo == "pagina" {
            std::fs::read_to_string(dir.join("pagine").join(format!("{}.md", crate::brain::slug(chiave)))).map_err(|e| e.to_string())?
        } else {
            crate::brain::note_parts(chiave).1
        };
        return Ok(EntryText { testo, sola_lettura: !(tipo == "pagina" && group_open(id)) });
    }
    let testo = if tipo == "pagina" {
        std::fs::read_to_string(crate::brain::page_file(&crate::brain::slug(chiave))).map_err(|e| e.to_string())?
    } else {
        crate::brain::note_parts(chiave).1
    };
    Ok(EntryText { testo, sola_lettura: false })
}

/// «Salva» in the view's editor: the page's file, or the note's line (its date
/// kept). A shared entry follows: it goes up again at the next round, and a
/// note keeps its entry (its new line in condivise.json). Returns the new key.
pub fn entry_save(tipo: &str, chiave: &str, testo: &str) -> Result<String, String> {
    if testo.trim().is_empty() {
        return Err(t("Il testo è vuoto: per togliere una voce usa la memoria della chat.").into());
    }
    if tipo == "pagina" {
        let path = crate::brain::page_file(&crate::brain::slug(chiave));
        if !path.exists() {
            return Err(tf("Pagina «{p}» non trovata.", &[("p", &chiave)]));
        }
        let mut text = testo.replace("\r\n", "\n");
        if !text.ends_with('\n') {
            text.push('\n');
        }
        crate::memory::write_whole(&path, &text)?;
        return Ok(chiave.to_string());
    }
    let main = crate::memory::ensure_main()?;
    let current = std::fs::read_to_string(&main).map_err(|e| e.to_string())?;
    let old = chiave.trim();
    if !current.lines().any(|l| l.trim() == old) {
        return Err(t("La nota è cambiata nel frattempo: ricarica la vista.").into());
    }
    let (date, _) = crate::brain::note_parts(old);
    let body = testo.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = if date.is_empty() { format!("- {body}") } else { format!("- {date}: {body}") };
    let mut out = String::new();
    let mut done = false;
    for l in current.lines() {
        if !done && l.trim() == old {
            out.push_str(&line);
            done = true;
        } else {
            out.push_str(l);
        }
        out.push('\n');
    }
    crate::memory::write_whole(&main, &out)?;
    // A shared note stays the same entry with its new line.
    if let Some(srv) = easymemory::connected() {
        let mut list = load_mine(&srv);
        let mut moved = false;
        for m in list.iter_mut().filter(|m| m.tipo == "nota" && m.fonte.trim() == old) {
            m.fonte = line.clone();
            moved = true;
        }
        if moved {
            save_mine(&srv, &list);
        }
    }
    Ok(line)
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
    /// The author lets everyone change it.
    #[serde(default)]
    pub aperta: bool,
    /// Who changed it last.
    #[serde(default)]
    pub ultimo: Option<easymemory::Named>,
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

// ── For the memory window (brain::graph_of), read only ───────────────────────

/// The copy as it is on disk, whatever server it came from.
fn copy_on_disk() -> Option<Copy> {
    std::fs::read_to_string(copy_index()).ok().and_then(|t| serde_json::from_str(&t).ok())
}

/// The people whose entries are copied here: (folder name, name, folder).
pub(crate) fn people() -> Vec<(String, String, PathBuf)> {
    let Some(c) = copy_on_disk() else { return Vec::new() };
    let mut out: Vec<(String, String, PathBuf)> = Vec::new();
    for e in c.voci.values() {
        let Some(dir) = person_dir(&e.autore.id) else { continue };
        let tag = id_part(&e.autore.id);
        if !out.iter().any(|(t, _, _)| *t == tag) && dir.is_dir() {
            let name = if e.autore.name.is_empty() { tag.clone() } else { e.autore.name.clone() };
            out.push((tag, name, dir));
        }
    }
    out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
    out
}

/// The entry behind a file of a person's copy («pagine/rossi.md»): its id and
/// whether its author left the group.
pub(crate) fn entry_of(person: &str, file: &str) -> Option<(String, bool)> {
    let c = copy_on_disk()?;
    c.voci.values().find(|e| id_part(&e.autore.id) == person && e.file == file).map(|e| (e.id.clone(), e.autore_uscito))
}

/// What this PC shares (any server): (kind, source) — the page's slug or
/// the note's line.
pub(crate) fn shared_here() -> Vec<(String, String)> {
    std::fs::read_to_string(mine_file())
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Mine>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|m| (m.tipo, m.fonte))
        .collect()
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
/// copy reads like a memory (search_copy).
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
        if !gone && e.autore.id == me {
            // Mine, changed by a collaborator (an open page): into my page.
            let by = e.ultimo.as_ref().filter(|u| u.id != me).map(|u| u.name.clone());
            if let Some(by) = by {
                take_theirs(srv, &e, &by).await;
            }
            continue;
        }
        if gone {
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

/// A collaborator's change to an open page of mine: merged into the page
/// against what was last sent; the same lines changed here too → kept beside
/// it, «<pagina> (da <nome>).md», for the memory window's choice.
async fn take_theirs(srv: &Server, e: &Entry, by: &str) {
    let mut list = load_mine(srv);
    let Some(m) = list.iter_mut().find(|m| m.id == e.id && m.tipo == "pagina") else { return };
    if e.versione <= m.versione {
        return;
    }
    let Ok(one) = easymemory::call(srv, reqwest::Method::GET, &format!("/condivisa/{}", easymemory::query(&e.id)), None, 30).await else { return };
    let theirs = one.get("testo").and_then(Value::as_str).unwrap_or_default().to_string();
    let path = crate::brain::page_file(&m.fonte);
    let mine = std::fs::read_to_string(&path).unwrap_or_default();
    let base = sent_text(&m.id).unwrap_or_default();
    match crate::easymemory_personale::merge3(&base, &mine, &theirs) {
        Some(merged) => {
            if merged != mine && crate::memory::write_whole(&path, &merged).is_err() {
                return;
            }
            crate::easymemory::tell(&tf("{who} ha corretto «{title}», che hai aperto al gruppo: unita alla tua pagina.", &[("who", &by), ("title", &m.titolo)]));
        }
        None => {
            let who = by.replace(['/', '\\', ':'], "-");
            let aside = crate::memory::dir().join("pagine").join(format!("{} (da {who}).md", m.fonte));
            if std::fs::write(&aside, &theirs).is_err() {
                return;
            }
            crate::easymemory::tell(&tf("{who} ha corretto «{title}» negli stessi punti che hai cambiato tu: scegli nella finestra Memoria.", &[("who", &by), ("title", &m.titolo)]));
        }
    }
    keep_sent(&m.id, &theirs);
    m.versione = e.versione;
    m.hash = hash(&theirs);
    save_mine(srv, &list);
}

/// The author opens or closes a shared page to the group's changes.
pub async fn set_open(id: &str, open: bool) -> Result<(), String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    let _one = LOCK.lock().await;
    let mut list = load_mine(&srv);
    let m = list.iter_mut().find(|m| m.id == id).ok_or_else(|| t("Voce non trovata."))?;
    if m.tipo != "pagina" {
        return Err(t("Solo le pagine si aprono al gruppo.").into());
    }
    let mut p = preview_of("pagina", &m.fonte)?;
    // The text as the group has it: opening does not send what waits here.
    if let Some(sent) = sent_text(&m.id) {
        p.testo = sent;
    }
    p.id = m.id.clone();
    let v = match put_open(&srv, &p, m.versione, Some(open)).await {
        Ok(v) => v,
        Err(e) if e.status == 409 => return Err(t("La pagina è cambiata nel frattempo: aspetta il prossimo giro e riprova.").into()),
        Err(e) => return Err(e.text),
    };
    m.versione = v;
    m.aperta = open;
    m.hash = hash(&p.testo);
    keep_sent(&m.id, &p.testo);
    save_mine(&srv, &list);
    Ok(())
}

/// A collaborator's open page changed in the memory window: up over the
/// version this PC has; refused if it changed meanwhile.
pub async fn group_save(row: &str, testo: &str) -> Result<(), String> {
    let srv = easymemory::connected().ok_or_else(|| t("Questo PC non è collegato a easymemory."))?;
    let (tag, slug) = row.strip_prefix("g:").and_then(|r| r.split_once("|p:")).ok_or_else(|| t("Voce non trovata."))?;
    let mut c = load_copy(&srv);
    let file = format!("pagine/{slug}.md");
    let e = c.voci.values().find(|e| id_part(&e.autore.id) == tag && e.file == file).cloned().ok_or_else(|| t("Voce non trovata."))?;
    if !e.aperta {
        return Err(t("L'autore non l'ha aperta al gruppo: lasciagli una nota.").into());
    }
    let (clean, gone) = without_secrets(&testo.replace("\r\n", "\n"));
    if !gone.is_empty() {
        return Err(tf("Le righe {list} sembrano password o chiavi: toglile, non vanno al gruppo.", &[("list", &gone.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "))]));
    }
    let one = easymemory::call(&srv, reqwest::Method::GET, &format!("/condivisa/{}", easymemory::query(&e.id)), None, 30).await.map_err(|x| x.text)?;
    let now = one.get("versione").and_then(Value::as_i64).unwrap_or(0);
    if now != e.versione {
        return Err(t("Nel frattempo è cambiata: ricarica la vista e rifai la modifica.").into());
    }
    let alias: Vec<String> = one.get("alias").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let body = json!({ "base": now, "tipo": "pagina", "titolo": e.titolo, "alias": alias, "riassunto": e.riassunto, "testo": clean });
    let v = easymemory::call(&srv, reqwest::Method::PUT, &format!("/condivisa/{}", easymemory::query(&e.id)), Some(&body), 30).await.map_err(|x| x.text)?;
    let versione = v.get("versione").and_then(Value::as_i64).unwrap_or(now + 1);
    if let Some(dir) = person_dir(&e.autore.id) {
        let _ = std::fs::write(dir.join(&e.file), &clean);
    }
    if let Some(x) = c.voci.get_mut(&e.id) {
        x.versione = versione;
    }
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
        let found = search_copy(&dir, query);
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
    #[test]
    fn added_lines_only_new() {
        let old = "# Rossi\n- cliente\n- Milano\n";
        assert!(super::added_lines(old, "# Rossi\n- cliente\n").is_empty(), "a removal adds nothing");
        assert!(super::added_lines(old, "# Rossi\n- Milano\n- cliente\n\n").is_empty(), "order and blanks add nothing");
        assert_eq!(super::added_lines(old, "# Rossi\n- cliente\n- Milano\n- moglie: Anna\n"), vec!["- moglie: Anna".to_string()]);
    }

    use super::{id_part, without_secrets};

    #[test]
    fn ids() {
        assert_eq!(id_part("Città di Milano"), "citta-di-milano");
        assert_eq!(id_part("studio-rossi"), "studio-rossi");
        assert_eq!(id_part("  "), "");
    }

    #[test]
    fn changed_note_follows() {
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("easymemory-nota-{}", std::process::id()));
        std::env::set_var("APPDATA", &dir);
        std::env::set_var("LOCALAPPDATA", dir.join("local"));
        crate::memory::note("il NAS di Rossi è su 192.168.1.20, utente admin").unwrap();
        crate::memory::note("Bianchi vuole le fatture il venerdì").unwrap();
        let old = "- 2026-11-01: il NAS di Rossi è su 192.168.1.10, utente admin";
        let found = super::changed_note(old, &[]).unwrap();
        assert!(found.contains("192.168.1.20"), "{found}");
        assert_eq!(super::changed_note(old, &[found.clone()]), None);
        assert_eq!(super::changed_note("- 2026-11-01: tutt'altra cosa sul meteo", &[]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn secrets_stay() {
        let (text, gone) = without_secrets("# Rossi\nCliente di Milano.\nNAS password: Rossi2026!\nLa password del NAS è in Devolutions.\n");
        assert_eq!(text, "# Rossi\nCliente di Milano.\nLa password del NAS è in Devolutions.\n");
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
        let p = rt.block_on(super::share_on(&a, "pagina", &slug, None)).unwrap();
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

/// The lines of a copy (pagine/, MEMORIA.md, archivio.md) with every word of the query: at most 20.
pub(crate) fn search_copy(dir: &std::path::Path, query: &str) -> Vec<String> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).filter(|w| w.chars().count() > 1).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut files: Vec<(String, std::path::PathBuf)> = std::fs::read_dir(dir.join("pagine"))
        .map(|r| r.flatten().map(|e| (e.path().file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), e.path())).collect())
        .unwrap_or_default();
    files.sort();
    files.push((String::new(), dir.join("MEMORIA.md")));
    files.push((String::new(), dir.join("archivio.md")));
    let mut found = Vec::new();
    for (title, path) in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let in_title = !title.is_empty() && words.iter().all(|w| title.to_lowercase().contains(w.as_str()));
        let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).collect();
        if title.is_empty() {
            lines.reverse();
        }
        for l in lines {
            let low = l.to_lowercase();
            if in_title || words.iter().all(|w| low.contains(w.as_str())) {
                found.push(if title.is_empty() { l.trim().to_string() } else { format!("[{title}] {}", l.trim()) });
                if found.len() >= 20 {
                    return found;
                }
            }
        }
    }
    found
}
