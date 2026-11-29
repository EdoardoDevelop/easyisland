// The personal memory kept the same on all of a person's PCs through
// easymemory (easymemory.rs; contract: `easymemory/docs/api.md`, «Memoria
// personale»). Edoardo, 27 Nov 2026.
//
//   * What travels: MEMORIA.md, archivio.md, pagine/**.md, diario/**.md. Not
//     da-leggere/ (PDFs, pictures), nor indexes and caches that are rebuilt.
//   * How changes are found: not at each of the many places that write (and
//     the user edits by hand), but by comparing each file's SHA-256 with the
//     last synced one — on a nudge after a write, on a server event, and once
//     a minute.
//   * The last synced text of each file (the base of a three-way merge) lives
//     outside the memory folder, in local_dir/easymemory/personale/<server>/.
//   * A 409 (another PC changed it meanwhile): a line merge against the base.
//     Lines added on both sides are both kept, the server's first (MEMORIA.md
//     is almost always lines added). Two different changes to the same lines: both versions
//     are kept, the other one beside the file as «<nome> (da <pc>).md», and
//     the user is told.
//   * Without network everything works on the local copy and goes later.
//   * A deletion goes to the server only for a file that was synced and is
//     gone here — never when the whole folder looks empty or most of it
//     disappeared at once (a moved or wiped folder must not empty the server).

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::easymemory::{self, ApiError, Server};
use crate::i18n::tf;
use crate::log;

/// Largest file the server keeps (the contract's default).
const MAX_FILE: usize = 1024 * 1024;
/// Files per `POST /personale/leggi`.
const READ_BATCH: usize = 100;
/// Line pairs the merge compares at most; beyond, it keeps both versions.
const MERGE_CELLS: usize = 4_000_000;

static LOCK: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(|| tokio::sync::Mutex::new(()));
static NUDGE: LazyLock<tokio::sync::Notify> = LazyLock::new(tokio::sync::Notify::new);
/// The last round: when it went well, and what went wrong after it (Impostazioni → Condivisione).
static LAST: std::sync::Mutex<(String, String)> = std::sync::Mutex::new((String::new(), String::new()));

pub fn last_round() -> (String, String) {
    LAST.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// ── What is synced ────────────────────────────────────────────────────────────

fn root() -> PathBuf {
    crate::memory::dir()
}

/// A relative path («pagine/rossi.md») that travels.
pub(crate) fn synced(rel: &str) -> bool {
    if rel.is_empty() || rel.len() > 300 || rel.contains('\\') || rel.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return false;
    }
    if rel.contains(".tmp") {
        return false;
    }
    rel == "MEMORIA.md" || rel == "archivio.md" || ((rel.starts_with("pagine/") || rel.starts_with("diario/")) && rel.ends_with(".md"))
}

fn local_path(rel: &str) -> PathBuf {
    rel.split('/').fold(root(), |p, part| p.join(part))
}

/// Every file here that travels: relative path → full path.
fn local_files() -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    for top in ["MEMORIA.md", "archivio.md"] {
        let p = root().join(top);
        if p.is_file() {
            out.insert(top.to_string(), p);
        }
    }
    for dir in ["pagine", "diario"] {
        walk(&root().join(dir), dir, &mut out, 0);
    }
    out
}

fn walk(dir: &Path, rel: &str, out: &mut BTreeMap<String, PathBuf>, depth: usize) {
    if depth > 6 {
        return;
    }
    let Ok(list) = std::fs::read_dir(dir) else { return };
    for e in list.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = e.path();
        let r = format!("{rel}/{name}");
        if path.is_dir() {
            walk(&path, &r, out, depth + 1);
        } else if synced(&r) {
            out.insert(r, path);
        }
    }
}

fn hash(text: &str) -> String {
    crate::msgraph::sha256(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The file's text, when it is text and not too big.
fn read_text(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() > MAX_FILE {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn write_local(rel: &str, text: &str) -> Result<(), String> {
    let path = local_path(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    crate::memory::write_whole(&path, text)
}

// ── State: what was last synced ───────────────────────────────────────────────

#[derive(Clone, Default, Serialize, Deserialize)]
struct Known {
    versione: i64,
    hash: String,
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    #[serde(default)]
    rev: i64,
    #[serde(default)]
    file: BTreeMap<String, Known>,
}

/// One folder per server, so a second group never mixes with the first.
fn state_dir(srv: &Server) -> PathBuf {
    let tag: String = hash(&srv.url).chars().take(12).collect();
    crate::settings::local_dir().join("easymemory").join("personale").join(tag)
}

fn load_state(srv: &Server) -> State {
    std::fs::read_to_string(state_dir(srv).join("stato.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save_state(srv: &Server, st: &State) {
    let dir = state_dir(srv);
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("stato.json");
    let temp = dir.join("stato.json.tmp");
    let text = serde_json::to_string(st).unwrap_or_default();
    if std::fs::write(&temp, text).and_then(|()| std::fs::rename(&temp, &file)).is_err() {
        log::line("easymemory: stato della memoria personale non salvato");
    }
}

fn base_path(srv: &Server, rel: &str) -> PathBuf {
    rel.split('/').fold(state_dir(srv).join("base"), |p, part| p.join(part))
}

fn read_base(srv: &Server, rel: &str) -> String {
    std::fs::read_to_string(base_path(srv, rel)).unwrap_or_default()
}

fn save_base(srv: &Server, rel: &str, text: &str) {
    let p = base_path(srv, rel);
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, text);
}

fn drop_base(srv: &Server, rel: &str) {
    let _ = std::fs::remove_file(base_path(srv, rel));
}

// ── Three-way line merge ──────────────────────────────────────────────────────

fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// Line pairs (i in a, j in b) of a longest common subsequence. The common
/// start and end are matched first; the middle by dynamic programming, given
/// up (None) when it is too big.
fn matches(a: &[&str], b: &[&str]) -> Option<Vec<(usize, usize)>> {
    let mut pre = 0;
    while pre < a.len() && pre < b.len() && a.get(pre) == b.get(pre) {
        pre += 1;
    }
    let mut suf = 0;
    while suf < a.len() - pre && suf < b.len() - pre && a.get(a.len() - 1 - suf) == b.get(b.len() - 1 - suf) {
        suf += 1;
    }
    let (am, bm) = (a.get(pre..a.len() - suf)?, b.get(pre..b.len() - suf)?);
    if am.len().saturating_mul(bm.len()) > MERGE_CELLS {
        return None;
    }
    let (n, m) = (am.len(), bm.len());
    // table[i][j] = LCS length of am[i..], bm[j..]
    let w = m + 1;
    let mut table = vec![0u32; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let v = if am.get(i) == bm.get(j) {
                table.get((i + 1) * w + j + 1).copied().unwrap_or(0) + 1
            } else {
                table.get((i + 1) * w + j).copied().unwrap_or(0).max(table.get(i * w + j + 1).copied().unwrap_or(0))
            };
            if let Some(c) = table.get_mut(i * w + j) {
                *c = v;
            }
        }
    }
    let mut out: Vec<(usize, usize)> = (0..pre).map(|k| (k, k)).collect();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if am.get(i) == bm.get(j) {
            out.push((pre + i, pre + j));
            i += 1;
            j += 1;
        } else if table.get((i + 1) * w + j) >= table.get(i * w + j + 1) {
            i += 1;
        } else {
            j += 1;
        }
    }
    out.extend((0..suf).map(|k| (a.len() - suf + k, b.len() - suf + k)));
    Some(out)
}

/// Merges two changes of the same base, by lines. None: both changed the same
/// lines differently (or the files are too big to compare).
pub(crate) fn merge3(base: &str, mine: &str, theirs: &str) -> Option<String> {
    if mine == theirs || theirs == base {
        return Some(mine.to_string());
    }
    if mine == base {
        return Some(theirs.to_string());
    }
    let (o, a, b) = (lines(base), lines(mine), lines(theirs));
    let ma: BTreeMap<usize, usize> = matches(&o, &a)?.into_iter().collect();
    let mb: BTreeMap<usize, usize> = matches(&o, &b)?.into_iter().collect();
    // Base lines kept by both sides: the anchors between which chunks differ.
    let mut anchors: Vec<(usize, usize, usize)> = o.iter().enumerate().filter_map(|(k, _)| Some((k, *ma.get(&k)?, *mb.get(&k)?))).collect();
    anchors.push((o.len(), a.len(), b.len()));
    let mut out = String::new();
    let (mut po, mut pa, mut pb) = (0, 0, 0);
    for (ko, ka, kb) in anchors {
        let co = o.get(po..ko)?;
        let ca = a.get(pa..ka)?;
        let cb = b.get(pb..kb)?;
        if ca == co {
            cb.iter().for_each(|l| out.push_str(l));
        } else if cb == co || ca == cb {
            ca.iter().for_each(|l| out.push_str(l));
        } else if co.is_empty() {
            // Lines added on both sides: theirs (already on the server, so
            // written first), then mine not already there.
            let have: HashSet<&str> = cb.iter().map(|l| l.trim_end()).collect();
            cb.iter().for_each(|l| out.push_str(l));
            for l in ca.iter().filter(|l| !have.contains(l.trim_end())) {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(l);
            }
        } else {
            return None;
        }
        if let Some(l) = o.get(ko) {
            out.push_str(l);
        }
        (po, pa, pb) = (ko + 1, ka + 1, kb + 1);
    }
    Some(out)
}

/// Two versions that cannot be merged: this PC's stays in the file, the
/// other one goes beside it, and the user is told.
fn keep_both(rel: &str, theirs: &str, from_pc: &str) {
    let who = if from_pc.trim().is_empty() { "altro PC".to_string() } else { from_pc.trim().replace(['/', '\\', ':'], "-") };
    let stem = rel.strip_suffix(".md").unwrap_or(rel);
    // One copy per file and PC: a newer clash from the same PC replaces the
    // one still waiting, instead of piling up «(da casa 2)», «(da casa 3)»…
    let aside = format!("{stem} (da {who}).md");
    if write_local(&aside, theirs).is_ok() {
        let msg = tf("Memoria: «{file}» cambiata qui e su {pc} negli stessi punti. Tenute tutte e due: l'altra versione è in «{aside}».", &[("file", &rel), ("pc", &who), ("aside", &aside)]);
        log::line(format!("easymemory: {msg}"));
        crate::easymemory::tell(&msg);
    }
}

// ── Sync ──────────────────────────────────────────────────────────────────────

/// The memory window's choice for two versions of a file (brain::conflicts):
/// "questa" keeps this PC's, "quella" the other PC's, "unisci" adds to this
/// PC's the other's lines it lacks. The «(da <pc>)» file goes; the change
/// travels to the other PCs at the next round.
pub fn resolve(file: &str, keep: &str) -> Result<(), String> {
    let c = crate::brain::conflicts().into_iter().find(|c| c.file == file).ok_or_else(|| crate::i18n::t("Questa versione non c'è più."))?;
    let (aside, original) = (local_path(&c.file), local_path(&c.original));
    let theirs = std::fs::read_to_string(&aside).map_err(|e| e.to_string())?;
    match keep {
        "questa" => {}
        "quella" => crate::memory::write_whole(&original, &theirs)?,
        "unisci" => {
            let mine = std::fs::read_to_string(&original).unwrap_or_default();
            let have: HashSet<&str> = mine.lines().map(str::trim_end).collect();
            let mut out = mine.clone();
            for l in theirs.lines().filter(|l| !l.trim().is_empty() && !have.contains(l.trim_end())) {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(l);
                out.push('\n');
            }
            crate::memory::write_whole(&original, &out)?;
        }
        _ => return Err("scelta".into()),
    }
    std::fs::remove_file(&aside).map_err(|e| e.to_string())?;
    nudge();
    log::line(format!("easymemory: scelta «{keep}» per {}", c.original));
    Ok(())
}

/// `azzera` from the server: the next round reads the whole list again (the
/// bases stay, so nothing already merged is merged twice).
pub(crate) fn reset(srv: &Server) {
    let mut st = load_state(srv);
    if st.rev != 0 {
        st.rev = 0;
        save_state(srv, &st);
    }
}

/// A write in the memory folder: sync soon.
pub fn nudge() {
    NUDGE.notify_one();
}

#[derive(Deserialize)]
struct Listed {
    percorso: String,
    #[serde(default)]
    versione: i64,
    #[serde(default)]
    hash: String,
    #[serde(default)]
    cancellato: bool,
    #[serde(default)]
    da_pc: String,
}

#[derive(Deserialize)]
struct Got {
    percorso: String,
    #[serde(default)]
    versione: i64,
    #[serde(default)]
    testo: String,
}

/// A text from the server onto this PC's file, merged with a local change.
fn take_remote(srv: &Server, st: &mut State, rel: &str, versione: i64, text: &str, from_pc: &str) {
    let path = local_path(rel);
    let local = read_text(&path);
    let known = st.file.get(rel).cloned();
    let untouched = match (&local, &known) {
        (None, _) => true,
        (Some(l), Some(k)) => hash(l) == k.hash,
        (Some(l), None) => l == text,
    };
    let written = if untouched {
        write_local(rel, text)
    } else {
        let mine = local.unwrap_or_default();
        match merge3(&read_base(srv, rel), &mine, text) {
            Some(merged) => write_local(rel, &merged),
            None => {
                keep_both(rel, text, from_pc);
                Ok(())
            }
        }
    };
    if let Err(e) = written {
        log::line(format!("easymemory: {rel} non scritto: {e}"));
        return;
    }
    st.file.insert(rel.to_string(), Known { versione, hash: hash(text) });
    save_base(srv, rel, text);
}

/// What changed on the server since the last time.
async fn pull(srv: &Server, st: &mut State) -> Result<(), ApiError> {
    let v = easymemory::call(srv, reqwest::Method::GET, &format!("/personale?dopo={}", st.rev), None, 60).await?;
    let rev = v.get("rev").and_then(Value::as_i64).unwrap_or(st.rev);
    let list: Vec<Listed> = v.get("file").cloned().and_then(|f| serde_json::from_value(f).ok()).unwrap_or_default();
    let mut need: Vec<(String, String)> = Vec::new();
    for f in list {
        if !synced(&f.percorso) {
            continue;
        }
        let rel = f.percorso;
        let known = st.file.get(&rel).cloned();
        if f.cancellato {
            let local = read_text(&local_path(&rel));
            let untouched = match (&local, &known) {
                (None, _) => true,
                (Some(l), Some(k)) => hash(l) == k.hash,
                (Some(_), None) => false,
            };
            if untouched {
                let _ = std::fs::remove_file(local_path(&rel));
            }
            // A local change after the deletion goes back up as a new file.
            st.file.remove(&rel);
            drop_base(srv, &rel);
            continue;
        }
        if known.as_ref().is_some_and(|k| k.hash == f.hash && k.versione == f.versione) {
            continue;
        }
        if read_text(&local_path(&rel)).is_some_and(|l| hash(&l) == f.hash) {
            // Same text here already (the first sync of a PC that had it).
            if let Some(l) = read_text(&local_path(&rel)) {
                save_base(srv, &rel, &l);
            }
            st.file.insert(rel, Known { versione: f.versione, hash: f.hash });
            continue;
        }
        need.push((rel, f.da_pc));
    }
    for chunk in need.chunks(READ_BATCH) {
        let paths: Vec<&str> = chunk.iter().map(|(p, _)| p.as_str()).collect();
        let got = easymemory::call(srv, reqwest::Method::POST, "/personale/leggi", Some(&json!({ "percorsi": paths })), 60).await?;
        let files: Vec<Got> = got.get("file").cloned().and_then(|f| serde_json::from_value(f).ok()).unwrap_or_default();
        for g in files {
            let from = chunk.iter().find(|(p, _)| *p == g.percorso).map(|(_, pc)| pc.clone()).unwrap_or_default();
            if synced(&g.percorso) {
                take_remote(srv, st, &g.percorso, g.versione, &g.testo, &from);
            }
        }
    }
    st.rev = rev;
    Ok(())
}

async fn put(srv: &Server, rel: &str, base: i64, text: &str) -> Result<i64, ApiError> {
    let v = easymemory::call(srv, reqwest::Method::PUT, "/personale/file", Some(&json!({ "percorso": rel, "base": base, "testo": text })), 60).await?;
    Ok(v.get("versione").and_then(Value::as_i64).unwrap_or(base + 1))
}

/// This PC's changes onto the server.
async fn push(srv: &Server, st: &mut State) -> Result<(), ApiError> {
    let here = local_files();
    for (rel, path) in &here {
        let Some(text) = read_text(path) else { continue };
        let h = hash(&text);
        let known = st.file.get(rel).cloned();
        if known.as_ref().is_some_and(|k| k.hash == h) {
            continue;
        }
        let base = known.map_or(0, |k| k.versione);
        match put(srv, rel, base, &text).await {
            Ok(versione) => {
                st.file.insert(rel.clone(), Known { versione, hash: h });
                save_base(srv, rel, &text);
            }
            Err(e) if e.status == 409 => {
                let now = e.body.get("attuale").cloned().unwrap_or(Value::Null);
                let theirs = now.get("testo").and_then(Value::as_str).unwrap_or_default().to_string();
                let versione = now.get("versione").and_then(Value::as_i64).unwrap_or(base);
                let from_pc = now.get("da_pc").and_then(Value::as_str).unwrap_or_default().to_string();
                match merge3(&read_base(srv, rel), &text, &theirs) {
                    Some(merged) => {
                        if merged != text {
                            if let Err(e) = write_local(rel, &merged) {
                                log::line(format!("easymemory: {rel} non scritto: {e}"));
                                continue;
                            }
                        }
                        let v = put(srv, rel, versione, &merged).await?;
                        st.file.insert(rel.clone(), Known { versione: v, hash: hash(&merged) });
                        save_base(srv, rel, &merged);
                    }
                    None => {
                        // This PC's text stays; the server's goes beside it. Next round
                        // this PC's version goes up over the server's.
                        keep_both(rel, &theirs, &from_pc);
                        st.file.insert(rel.clone(), Known { versione, hash: hash(&theirs) });
                        save_base(srv, rel, &theirs);
                    }
                }
            }
            Err(e) if e.status == 413 || e.status == 422 || e.status == 400 => {
                log::line(format!("easymemory: {rel} non inviato: {}", e.text));
            }
            Err(e) => return Err(e),
        }
    }
    // Files synced before and gone here.
    let gone: Vec<(String, i64)> = st.file.iter().filter(|(rel, _)| !here.contains_key(*rel)).map(|(r, k)| (r.clone(), k.versione)).collect();
    if gone.is_empty() {
        return Ok(());
    }
    if here.is_empty() || gone.len() > 5 && gone.len() * 2 > st.file.len() {
        log::line(format!("easymemory: {} file della memoria spariti insieme, non li cancello sul server", gone.len()));
        return Ok(());
    }
    for (rel, base) in gone {
        let path = format!("/personale/file?percorso={}&base={base}", easymemory::query(&rel));
        match easymemory::call(srv, reqwest::Method::DELETE, &path, None, 30).await {
            Ok(_) | Err(ApiError { status: 404, .. }) => {
                st.file.remove(&rel);
                drop_base(srv, &rel);
            }
            // Changed on another PC meanwhile: the next pull brings it back.
            Err(e) if e.status == 409 => {
                st.file.remove(&rel);
                drop_base(srv, &rel);
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// One round: the server's changes first, then this PC's.
pub(crate) async fn sync(srv: &Server) -> Result<(), ApiError> {
    let _one = LOCK.lock().await;
    let mut st = load_state(srv);
    let out = async {
        pull(srv, &mut st).await?;
        push(srv, &mut st).await
    }
    .await;
    save_state(srv, &st);
    out
}

/// Starts the rounds (personal, then shared): on a nudge (a write, a server
/// event) and once a minute.
pub fn spawn() {
    tauri::async_runtime::spawn(async move {
        let mut retry = log::Retry::default();
        loop {
            let _ = tokio::time::timeout(Duration::from_secs(60), NUDGE.notified()).await;
            // A burst of writes is one round.
            tokio::time::sleep(Duration::from_secs(2)).await;
            let Some(srv) = easymemory::connected() else { continue };
            // The personal memory first: a page changed by another PC of mine
            // is then sent on to the shared entry it backs.
            let round = match sync(&srv).await {
                Ok(()) => {
                    let r = crate::easymemory_condivisa::sync(&srv).await;
                    crate::easymemory_catalogo::republish_changed(&srv).await;
                    let s = crate::easymemory_schede::sync(&srv).await;
                    r.and(s)
                }
                Err(e) => Err(e),
            };
            {
                let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
                match &round {
                    Ok(()) => *l = (crate::custom::now(), String::new()),
                    Err(e) => l.1 = e.text.clone(),
                }
            }
            match round {
                Ok(()) => retry.ok("easymemory personale"),
                Err(e) if e.status == 401 => {}
                Err(e) => {
                    let wait = e.body.get("retry_after").and_then(Value::as_u64).map(Duration::from_secs).unwrap_or_else(|| retry.failed("easymemory personale", &e.text));
                    tokio::time::sleep(wait).await;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{merge3, synced};

    #[test]
    fn what_travels() {
        assert!(synced("MEMORIA.md"));
        assert!(synced("pagine/rossi.md"));
        assert!(synced("diario/2026-11.md"));
        assert!(!synced("da-leggere/scan.pdf"));
        assert!(!synced("pagine/../x.md"));
        assert!(!synced("pagine/rossi.md.tmp-12"));
        assert!(!synced("collegamenti.json"));
    }

    #[test]
    fn lines_added_on_both_sides() {
        let base = "# Memoria\n- a\n";
        let mine = "# Memoria\n- a\n- b\n";
        let theirs = "# Memoria\n- a\n- c\n";
        assert_eq!(merge3(base, mine, theirs).as_deref(), Some("# Memoria\n- a\n- c\n- b\n"));
    }

    #[test]
    fn separate_changes() {
        let base = "1\n2\n3\n4\n5\n";
        let mine = "1\nDUE\n3\n4\n5\n";
        let theirs = "1\n2\n3\n4\nCINQUE\n";
        assert_eq!(merge3(base, mine, theirs).as_deref(), Some("1\nDUE\n3\n4\nCINQUE\n"));
    }

    #[test]
    fn archived_on_one_side_added_on_the_other() {
        let base = "h\n- old\n- x\n";
        let mine = "h\n- x\n";
        let theirs = "h\n- old\n- x\n- new\n";
        assert_eq!(merge3(base, mine, theirs).as_deref(), Some("h\n- x\n- new\n"));
    }

    #[test]
    fn same_lines_changed_differently() {
        assert_eq!(merge3("a\nb\n", "a\nB1\n", "a\nB2\n"), None);
    }

    /// Two PCs of one person against a real easymemory (a local copy):
    /// EM_URL=http://127.0.0.1:8091/easymemory/api/v1 EM_TA=<token> EM_TB=<token>
    /// cargo test easymemory_personale::tests::live_two_pcs -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_two_pcs() {
        use crate::easymemory::Server;
        let (Ok(url), Ok(ta), Ok(tb)) = (std::env::var("EM_URL"), std::env::var("EM_TA"), std::env::var("EM_TB")) else {
            eprintln!("EM_URL, EM_TA, EM_TB mancanti");
            return;
        };
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let temp = std::env::temp_dir().join(format!("easymemory-prova-{}", std::process::id()));
        let (da, db) = (temp.join("a"), temp.join("b"));
        let pc = |dir: &std::path::Path| {
            std::env::set_var("APPDATA", dir);
            std::env::set_var("LOCALAPPDATA", dir.join("local"));
        };
        let a = Server { url: url.clone(), token: ta };
        let b = Server { url, token: tb };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let sync = |srv: &Server| rt.block_on(super::sync(srv)).map_err(|e| e.text).unwrap();
        let read = |rel: &str| std::fs::read_to_string(super::local_path(rel)).unwrap_or_default();
        let write = |rel: &str, text: &str| super::write_local(rel, text).unwrap();
        // Names of this run only: the server keeps what earlier runs left.
        let run = std::process::id();
        let notes = format!("pagine/note-{run}.md");
        let rossi = format!("pagine/rossi-{run}.md");
        let (notes, rossi) = (notes.as_str(), rossi.as_str());

        // 1. A has a memory, B none: B gets it.
        pc(&da);
        write(notes, "# Memoria\n- a\n");
        write(rossi, "# Rossi\nCliente.\nMilano.\n");
        sync(&a);
        pc(&db);
        sync(&b);
        assert_eq!(read(notes), "# Memoria\n- a\n");
        assert_eq!(read(rossi), "# Rossi\nCliente.\nMilano.\n");

        // 2. A note added on each PC: both end up with both.
        pc(&da);
        write(notes, "# Memoria\n- a\n- b\n");
        sync(&a);
        pc(&db);
        write(notes, "# Memoria\n- a\n- c\n");
        sync(&b);
        assert_eq!(read(notes), "# Memoria\n- a\n- b\n- c\n");
        pc(&da);
        sync(&a);
        assert_eq!(read(notes), "# Memoria\n- a\n- b\n- c\n");

        // 3. The same line changed differently: B keeps its own, the other beside it.
        write(rossi, "# Rossi\nCliente da A.\nMilano.\n");
        sync(&a);
        pc(&db);
        write(rossi, "# Rossi\nCliente da B.\nMilano.\n");
        sync(&b);
        assert_eq!(read(rossi), "# Rossi\nCliente da B.\nMilano.\n");
        let aside: Vec<String> = super::local_files().into_keys().filter(|k| k.starts_with(&format!("pagine/rossi-{run} (da"))).collect();
        assert_eq!(aside.len(), 1, "{aside:?}");
        assert_eq!(read(&aside[0]), "# Rossi\nCliente da A.\nMilano.\n");
        pc(&da);
        sync(&a);
        assert_eq!(read(rossi), "# Rossi\nCliente da B.\nMilano.\n");
        assert_eq!(read(&aside[0]), "# Rossi\nCliente da A.\nMilano.\n");

        // 4. A page deleted on A goes on B too.
        let _ = std::fs::remove_file(super::local_path(&aside[0]));
        sync(&a);
        pc(&db);
        sync(&b);
        assert!(!super::local_path(&aside[0]).exists());
        assert!(super::local_path(rossi).exists());

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn choosing_between_two_versions() {
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let temp = std::env::temp_dir().join(format!("easymemory-conflitti-{}", std::process::id()));
        std::env::set_var("APPDATA", &temp);
        super::write_local("pagine/rossi.md", "# Rossi\nCliente da B.\n").unwrap();
        super::write_local("pagine/rossi (da casa).md", "# Rossi\nCliente da A.\n").unwrap();
        super::write_local("pagine/verdi (da casa 2).md", "# Verdi\n").unwrap();
        let found = crate::brain::conflicts();
        assert_eq!(found.len(), 2);
        let rossi = found.iter().find(|c| c.original == "pagine/rossi.md").unwrap();
        assert_eq!((rossi.pc.as_str(), rossi.node.as_str(), rossi.original_node.as_str()), ("casa", "p:rossi (da casa)", "p:rossi"));
        assert_eq!(found.iter().find(|c| c.original == "pagine/verdi.md").unwrap().pc, "casa");
        super::resolve("pagine/rossi (da casa).md", "unisci").unwrap();
        assert_eq!(std::fs::read_to_string(super::local_path("pagine/rossi.md")).unwrap(), "# Rossi\nCliente da B.\nCliente da A.\n");
        assert!(!super::local_path("pagine/rossi (da casa).md").exists());
        super::resolve("pagine/verdi (da casa 2).md", "quella").unwrap();
        assert_eq!(std::fs::read_to_string(super::local_path("pagine/verdi.md")).unwrap(), "# Verdi\n");
        assert!(super::resolve("pagine/../x.md", "questa").is_err());
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn first_sync_of_two_pcs() {
        // No base: both files whole are «added», duplicates kept once.
        assert_eq!(merge3("", "- a\n- b\n", "- a\n- c\n").as_deref(), Some("- a\n- c\n- b\n"));
    }
}
