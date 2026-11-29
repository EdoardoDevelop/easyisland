// The records of a personal integration shared with the group (Custom.shared,
// a switch in Impostazioni; Edoardo, 28 Nov 2026). Contract: easymemory
// `docs/api.md`, «Schede delle integrazioni condivise»; the space is the
// integration's id, so the same integration installed from the catalogue on
// a collaborator's PC lands in the same space.
//
//   * The records stay in `<id>.schede.json`: the island, the page and the
//     chat keep working without network; the round (easymemory_personale's
//     loop) sends what changed and takes what came.
//   * Per record the last version agreed with the server and its values (the
//     base) live in local_dir/easymemory/schede/<server>/<id>.json. Changed
//     here = values different from the base.
//   * Both sides changed: merged field by field against the base. The same
//     field changed differently: the record keeps mine, is marked «da
//     sistemare» (`Record.clash`) and is not sent until the user picks (or
//     saves the record).
//   * A deletion goes for everyone (the island asks first); the server keeps
//     the values among the versions. Deleted there but changed here: it
//     comes back with the changes.
//   * Not shared: files of «file» fields (they stay on the PC), keys.
//   * Counters: a record made after sharing asks the server its number, the
//     same sequence for the group; offline it keeps its own and is renumbered
//     at the next round only if someone took that number meanwhile.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tauri::Emitter;

use crate::custom::{self, Clash, ClashField, Custom, Record};
use crate::easymemory::{self, ApiError, Server};
use crate::i18n::tf;
use crate::log;

/// Records per request of the first sharing (the server takes 500).
const BATCH: usize = 200;

/// The last round of each shared integration: when it went well, and what went wrong.
static ROUNDS: Mutex<BTreeMap<String, (String, String)>> = Mutex::new(BTreeMap::new());

fn round_done(id: &str, error: &str) {
    let mut r = ROUNDS.lock().unwrap_or_else(|e| e.into_inner());
    let at = if error.is_empty() { custom::now() } else { r.get(id).map(|x| x.0.clone()).unwrap_or_default() };
    r.insert(id.to_string(), (at, error.to_string()));
}

/// What the island and Impostazioni show of a shared integration.
#[derive(Clone, Default, Serialize)]
pub struct Status {
    pub shared: bool,
    pub linked: bool,
    /// Last round that went well ("2026-11-28 13:50"), "" = not yet.
    pub at: String,
    pub error: String,
    /// Records changed here not yet on the server (deletions included).
    pub pending: usize,
    pub clashes: usize,
    pub records: usize,
}

pub fn status(id: &str) -> Status {
    let Some(c) = custom::get(id).filter(|c| c.id == id) else { return Status::default() };
    let all = custom::records(&c.id);
    let srv = easymemory::link_server();
    let (at, error) = ROUNDS.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned().unwrap_or_default();
    let pending = match (&srv, c.shared) {
        (Some(srv), true) => {
            let sp = load(srv, &c.id);
            let here: std::collections::HashSet<&str> = all.iter().map(|r| r.id.as_str()).collect();
            all.iter().filter(|r| r.clash.is_none() && sp.known.get(&r.id).is_none_or(|k| k.base != shared_values(&c, &r.values))).count()
                + sp.known.keys().filter(|k| !here.contains(k.as_str())).count()
        }
        _ => 0,
    };
    Status {
        shared: c.shared,
        linked: srv.is_some(),
        at,
        error,
        pending,
        clashes: all.iter().filter(|r| r.clash.is_some()).count(),
        records: all.len(),
    }
}

fn need() -> Result<Server, String> {
    easymemory::connected().ok_or_else(|| crate::i18n::t("easymemory non è raggiungibile: riprova quando questo PC è collegato.").to_string())
}

/// The versions the server keeps of a record, newest first.
pub async fn versions(id: &str, record: &str) -> Result<Vec<Value>, String> {
    let srv = need()?;
    let v = easymemory::call(&srv, reqwest::Method::GET, &format!("/schede/{id}/{}/versioni", easymemory::query(record)), None, 30).await.map_err(|e| e.text)?;
    Ok(v.as_array().cloned().unwrap_or_default().into_iter().map(|x| json!({
        "versione": x.get("versione"),
        "values": x.get("valori"),
        "by": name_of(&x, "da"),
        "at": x.get("quando").and_then(Value::as_str).map(local_time).unwrap_or_default(),
        "removed": x.get("tolta"),
    })).collect())
}

/// Records deleted for everyone and not here: to get back with a click.
pub async fn removed(id: &str) -> Result<Vec<Value>, String> {
    let srv = need()?;
    let v = easymemory::call(&srv, reqwest::Method::GET, &format!("/schede/{id}?dopo=0"), None, 60).await.map_err(|e| e.text)?;
    let here: std::collections::HashSet<String> = custom::records(id).into_iter().map(|r| r.id).collect();
    let mut out: Vec<Value> = v.get("schede").and_then(Value::as_array).cloned().unwrap_or_default().into_iter()
        .filter(|s| s.get("tolta").and_then(Value::as_bool) == Some(true))
        .filter(|s| s.get("id").and_then(Value::as_str).is_some_and(|x| !here.contains(x)))
        .map(|s| json!({
            "id": s.get("id"),
            "values": s.get("valori"),
            "by": name_of(&s, "ultimo"),
            "at": s.get("aggiornata").and_then(Value::as_str).map(local_time).unwrap_or_default(),
        }))
        .collect();
    out.sort_by(|a, b| b["at"].as_str().cmp(&a["at"].as_str()));
    out.truncate(200);
    Ok(out)
}

/// Before switching sharing on: what the group already has in that space.
pub async fn check(id: &str) -> Result<Value, String> {
    let srv = need()?;
    let v = easymemory::call(&srv, reqwest::Method::GET, &format!("/schede/{id}?dopo=0"), None, 60).await.map_err(|e| e.text)?;
    let live: Vec<Value> = v.get("schede").and_then(Value::as_array).cloned().unwrap_or_default().into_iter()
        .filter(|s| s.get("tolta").and_then(Value::as_bool) != Some(true)).collect();
    let mut people: Vec<String> = live.iter().map(|s| name_of(s, "autore")).filter(|n| !n.is_empty()).collect();
    people.sort();
    people.dedup();
    Ok(json!({ "count": live.len(), "people": people }))
}

/// A record put back (a deleted one, or an older version): here, then to everyone.
pub fn restore(app: &tauri::AppHandle, id: &str, record: &str, values: Map<String, Value>) -> Result<(), String> {
    if !custom::valid_record_id(record) {
        return Err(crate::i18n::t("Scheda non trovata.").into());
    }
    let c = custom::get(id).filter(|c| c.id == id && c.shared).ok_or(crate::i18n::t("Integrazione non trovata."))?;
    let _lock = custom::RECORDS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = custom::records(&c.id);
    let me = easymemory::person_name();
    let now = custom::now();
    match all.iter_mut().find(|r| r.id == record) {
        Some(r) => {
            // The files of «file» fields are this PC's: they stay.
            let mut values = values;
            for f in c.fields.iter().filter(|f| f.kind == "file") {
                if let Some(v) = r.values.get(&f.id) {
                    values.insert(f.id.clone(), v.clone());
                }
            }
            r.values = values;
            r.updated = now;
            r.editor = me;
            r.clash = None;
        }
        None => all.push(Record { id: record.to_string(), created: now.clone(), updated: now, values, author: me.clone(), editor: me, clash: None }),
    }
    custom::write_records(&c.id, &all)?;
    let _ = app.emit("custom-records", json!({ "id": c.id }));
    crate::easymemory_personale::nudge();
    Ok(())
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Known {
    versione: i64,
    base: Map<String, Value>,
}

#[derive(Default, Serialize, Deserialize)]
struct Space {
    #[serde(default)]
    rev: i64,
    /// When sharing started on this PC: records made after it ask the server their number.
    #[serde(default)]
    started: String,
    #[serde(default)]
    known: BTreeMap<String, Known>,
}

fn state_file(srv: &Server, id: &str) -> PathBuf {
    let tag: String = crate::msgraph::sha256(srv.url.as_bytes()).iter().map(|b| format!("{b:02x}")).take(6).collect();
    crate::settings::local_dir().join("easymemory").join("schede").join(tag).join(format!("{id}.json"))
}

fn load(srv: &Server, id: &str) -> Space {
    std::fs::read(state_file(srv, id)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn store(srv: &Server, id: &str, sp: &Space) {
    let file = state_file(srv, id);
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let bytes = serde_json::to_vec(sp).unwrap_or_default();
    if crate::settings::write_atomic(&file, &bytes).is_err() {
        log::line("easymemory: stato delle schede condivise non salvato");
    }
}

/// After `azzera` or a new link: everything read again (the bases stay, so nothing is resent for nothing).
pub(crate) fn reset(srv: &Server) {
    for c in custom::list().into_iter().filter(|c| c.shared) {
        let mut sp = load(srv, &c.id);
        sp.rev = 0;
        store(srv, &c.id, &sp);
    }
}

/// The values that travel: all but the files of «file» fields.
fn shared_values(c: &Custom, values: &Map<String, Value>) -> Map<String, Value> {
    let files: Vec<&str> = c.fields.iter().filter(|f| f.kind == "file").map(|f| f.id.as_str()).collect();
    values.iter().filter(|(k, _)| !files.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Mine and theirs against the base, field by field: the merged values and
/// the fields changed differently on both sides (kept as mine).
pub(crate) fn merge(base: &Map<String, Value>, mine: &Map<String, Value>, theirs: &Map<String, Value>) -> (Map<String, Value>, Vec<String>) {
    let mut keys: Vec<&String> = mine.keys().chain(theirs.keys()).chain(base.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut out = Map::new();
    let mut clashes = Vec::new();
    for k in keys {
        let (b, m, t) = (base.get(k), mine.get(k), theirs.get(k));
        let pick = if m == t || t == b {
            m
        } else if m == b {
            t
        } else {
            clashes.push(k.clone());
            m
        };
        if let Some(v) = pick {
            out.insert(k.clone(), v.clone());
        }
    }
    (out, clashes)
}

fn name_of(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.get("nome")).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(x) => x.to_string(),
    }
}

/// Records that came from the server, onto the local ones. Returns how many
/// were marked «da sistemare».
fn take(c: &Custom, sp: &mut Space, came: &[Value]) -> Result<usize, String> {
    let _lock = custom::RECORDS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = custom::records(&c.id);
    let mut touched = false;
    let mut clashed = 0;
    for r in came {
        let Some(id) = r.get("id").and_then(Value::as_str).filter(|x| custom::valid_record_id(x)) else { continue };
        let versione = r.get("versione").and_then(Value::as_i64).unwrap_or(0);
        let removed = r.get("tolta").and_then(Value::as_bool).unwrap_or(false);
        let theirs = r.get("valori").and_then(Value::as_object).cloned().unwrap_or_default();
        let known = sp.known.get(id).cloned();
        // Our own write coming back, or older than what we have.
        if known.as_ref().is_some_and(|k| k.versione >= versione) {
            continue;
        }
        let base = known.as_ref().map(|k| k.base.clone()).unwrap_or_default();
        let editor = name_of(r, "ultimo");
        let at = r.get("aggiornata").and_then(Value::as_str).map(local_time).unwrap_or_default();
        match all.iter().position(|x| x.id == id) {
            None if removed => {
                sp.known.remove(id);
            }
            None => {
                if known.is_some() {
                    // Deleted here while someone changed it: it comes back.
                    easymemory::tell(&tf("«{name}»: una scheda che avevi eliminato è stata cambiata da {who} ed è tornata.", &[("name", &c.name), ("who", &editor)]));
                }
                all.push(Record {
                    id: id.to_string(),
                    created: r.get("creata").and_then(Value::as_str).map(local_time).unwrap_or_else(|| at.clone()),
                    updated: at,
                    values: theirs.clone(),
                    author: name_of(r, "autore"),
                    editor,
                    clash: None,
                });
                sp.known.insert(id.to_string(), Known { versione, base: theirs });
                touched = true;
            }
            Some(i) => {
                let mine_all = all[i].values.clone();
                let mine = shared_values(c, &mine_all);
                if removed {
                    if mine == base {
                        all.remove(i);
                        sp.known.remove(id);
                        touched = true;
                    } else {
                        // Changed here since: it goes back with the changes (next send, on this version).
                        sp.known.insert(id.to_string(), Known { versione, base: Map::new() });
                    }
                    continue;
                }
                let (merged, fields) = if mine == base { (theirs.clone(), Vec::new()) } else { merge(&base, &mine, &theirs) };
                let rec = &mut all[i];
                let mut values = merged;
                // The files stay this PC's.
                for (k, v) in mine_all.iter().filter(|(k, _)| !mine.contains_key(*k)) {
                    values.insert(k.clone(), v.clone());
                }
                rec.values = values;
                rec.updated = at;
                rec.editor = editor.clone();
                if rec.author.is_empty() {
                    rec.author = name_of(r, "autore");
                }
                if !fields.is_empty() {
                    clashed += 1;
                    rec.clash = Some(Clash {
                        by: editor.clone(),
                        fields: fields
                            .iter()
                            .map(|k| ClashField {
                                field: k.clone(),
                                label: c.fields.iter().find(|f| &f.id == k).map(|f| f.label.clone()).unwrap_or_else(|| k.clone()),
                                mine: mine.get(k).cloned().unwrap_or(Value::Null),
                                theirs: theirs.get(k).cloned().unwrap_or(Value::Null),
                            })
                            .collect(),
                    });
                }
                sp.known.insert(id.to_string(), Known { versione, base: theirs });
                touched = true;
            }
        }
    }
    if touched {
        custom::write_records(&c.id, &all)?;
        if let Some(app) = easymemory::app() {
            let _ = app.emit("custom-records", json!({ "id": c.id }));
        }
    }
    Ok(clashed)
}

/// "2026-11-28T10:15:00Z" from the server → the records' "2026-11-28 11:15" (local time).
fn local_time(at: &str) -> String {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
    let plain = at.chars().take(16).collect::<String>().replace('T', " ");
    let n = |a: usize, b: usize| at.get(a..b).and_then(|x| x.parse::<u16>().ok());
    let (Some(y), Some(mo), Some(d), Some(h), Some(mi)) = (n(0, 4), n(5, 7), n(8, 10), n(11, 13), n(14, 16)) else { return plain };
    if !at.ends_with('Z') {
        return plain;
    }
    let utc = SYSTEMTIME { wYear: y, wMonth: mo, wDay: d, wDayOfWeek: 0, wHour: h, wMinute: mi, wSecond: 0, wMilliseconds: 0 };
    let mut l = SYSTEMTIME::default();
    if unsafe { SystemTimeToTzSpecificLocalTime(None, &utc, &mut l) }.is_err() {
        return plain;
    }
    format!("{:04}-{:02}-{:02} {:02}:{:02}", l.wYear, l.wMonth, l.wDay, l.wHour, l.wMinute)
}

/// A counter's value split: "DDT-2026-014" → ("DDT-2026-", 14, 3 digits).
fn counter_parts(v: &str) -> Option<(String, i64, usize)> {
    let digits: String = v.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
    let n = digits.parse().ok()?;
    Some((v.get(..v.len() - digits.len())?.to_string(), n, digits.len()))
}

/// New records made after sharing started: their number from the server.
async fn number_new(srv: &Server, c: &Custom, sp: &Space) -> Result<(), ApiError> {
    let counters: Vec<&str> = c.fields.iter().filter(|f| f.kind == "counter").map(|f| f.id.as_str()).collect();
    if counters.is_empty() || sp.started.is_empty() {
        return Ok(());
    }
    let all = custom::records(&c.id);
    let fresh: Vec<&Record> = all.iter().filter(|r| !sp.known.contains_key(&r.id) && r.created >= sp.started).collect();
    let mut renumbered: Vec<(String, String, String)> = Vec::new();
    for r in fresh.iter().take(50) {
        for f in &counters {
            let Some((prefix, n, width)) = r.values.get(*f).and_then(Value::as_str).and_then(counter_parts) else { continue };
            // Someone else's record already has this number: never below their highest.
            let top = all
                .iter()
                .filter(|o| sp.known.contains_key(&o.id))
                .filter_map(|o| o.values.get(*f).and_then(Value::as_str).and_then(counter_parts))
                .filter(|(p, _, _)| *p == prefix)
                .map(|(_, n, _)| n)
                .max()
                .unwrap_or(0);
            let body = json!({ "campo": f, "prefisso": prefix, "almeno": n.max(top + 1) });
            let got = easymemory::call(srv, reqwest::Method::POST, &format!("/schede/{}/contatore", c.id), Some(&body), 20).await?;
            let given = got.get("valore").and_then(Value::as_i64).unwrap_or(n);
            if given != n {
                renumbered.push((r.id.clone(), f.to_string(), format!("{prefix}{given:0width$}")));
            }
        }
    }
    if renumbered.is_empty() {
        return Ok(());
    }
    let _lock = custom::RECORDS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = custom::records(&c.id);
    for (id, f, v) in &renumbered {
        if let Some(r) = all.iter_mut().find(|r| &r.id == id) {
            let old = text_of(r.values.get(f));
            r.values.insert(f.clone(), json!(v));
            easymemory::tell(&tf("«{name}»: il numero {old} era già stato preso da un collaboratore, la scheda ora è {new}.", &[("name", &c.name), ("old", &old), ("new", v)]));
        }
    }
    custom::write_records(&c.id, &all).map_err(|e| ApiError { status: 0, text: e, body: Value::Null })?;
    if let Some(app) = easymemory::app() {
        let _ = app.emit("custom-records", json!({ "id": c.id }));
    }
    Ok(())
}

/// What changed here goes to the server; what changed there meanwhile comes back merged.
async fn send(srv: &Server, c: &Custom, sp: &mut Space) -> Result<bool, ApiError> {
    number_new(srv, c, sp).await?;
    let all = custom::records(&c.id);
    let mut out: Vec<Value> = Vec::new();
    for r in &all {
        if r.clash.is_some() {
            continue;
        }
        let values = shared_values(c, &r.values);
        let known = sp.known.get(&r.id);
        if known.is_some_and(|k| k.base == values) {
            continue;
        }
        out.push(json!({ "id": r.id, "base": known.map(|k| k.versione).unwrap_or(0), "valori": values, "creata": r.created }));
    }
    let mut again = false;
    for chunk in out.chunks(BATCH) {
        let got = easymemory::call(srv, reqwest::Method::POST, &format!("/schede/{}/insieme", c.id), Some(&json!({ "schede": chunk })), 120).await?;
        let mut came = Vec::new();
        for (sent, e) in chunk.iter().zip(got.get("esiti").and_then(Value::as_array).cloned().unwrap_or_default()) {
            let id = sent["id"].as_str().unwrap_or_default().to_string();
            if let Some(v) = e.get("versione").and_then(Value::as_i64) {
                sp.known.insert(id, Known { versione: v, base: sent["valori"].as_object().cloned().unwrap_or_default() });
            } else if let Some(a) = e.get("attuale").filter(|a| a.is_object()) {
                came.push(a.clone());
                again = true;
            } else if let Some(err) = e.get("errore").and_then(Value::as_str) {
                log::line(format!("easymemory: scheda {id} di {} non inviata: {err}", c.id));
            }
        }
        if !came.is_empty() {
            take(c, sp, &came).map_err(|e| ApiError { status: 0, text: e, body: Value::Null })?;
        }
        store(srv, &c.id, sp);
    }
    // Deleted here: for everyone. Never when the file looks emptied at once.
    let here: std::collections::HashSet<&str> = all.iter().map(|r| r.id.as_str()).collect();
    let gone: Vec<(String, i64)> = sp.known.iter().filter(|(id, _)| !here.contains(id.as_str())).map(|(id, k)| (id.clone(), k.versione)).collect();
    if !gone.is_empty() && all.is_empty() && gone.len() > 3 {
        log::line(format!("easymemory: {} senza schede, eliminazioni non inviate", c.id));
        return Ok(again);
    }
    for (id, versione) in gone {
        match easymemory::call(srv, reqwest::Method::DELETE, &format!("/schede/{}/{id}?base={versione}", c.id), None, 20).await {
            Ok(_) => {
                sp.known.remove(&id);
            }
            Err(e) if e.status == 404 => {
                sp.known.remove(&id);
            }
            Err(e) if e.status == 409 => {
                if let Some(a) = e.body.get("attuale").filter(|a| a.is_object()) {
                    take(c, sp, std::slice::from_ref(a)).map_err(|e| ApiError { status: 0, text: e, body: Value::Null })?;
                }
            }
            Err(e) => return Err(e),
        }
    }
    store(srv, &c.id, sp);
    Ok(again)
}

async fn sync_one(srv: &Server, c: &Custom) -> Result<(), ApiError> {
    let mut sp = load(srv, &c.id);
    if sp.started.is_empty() {
        sp.started = custom::now();
    }
    let v = easymemory::call(srv, reqwest::Method::GET, &format!("/schede/{}?dopo={}", c.id, sp.rev), None, 60).await?;
    let came = v.get("schede").and_then(Value::as_array).cloned().unwrap_or_default();
    let clashed = take(c, &mut sp, &came).map_err(|e| ApiError { status: 0, text: e, body: Value::Null })?;
    sp.rev = v.get("rev").and_then(Value::as_i64).unwrap_or(sp.rev);
    store(srv, &c.id, &sp);
    if clashed > 0 {
        easymemory::tell(&tf("«{name}»: {n} schede cambiate anche da un collaboratore, da sistemare.", &[("name", &c.name), ("n", &clashed.to_string())]));
    }
    if send(srv, c, &mut sp).await? {
        crate::easymemory_personale::nudge();
    }
    Ok(())
}

/// A round over every shared integration.
pub(crate) async fn sync(srv: &Server) -> Result<(), ApiError> {
    for c in custom::list().into_iter().filter(|c| c.shared) {
        if let Err(e) = sync_one(srv, &c).await {
            round_done(&c.id, &e.text);
            return Err(e);
        }
        round_done(&c.id, "");
    }
    Ok(())
}

/// Is this space one of ours (an event of the server)?
pub(crate) fn ours(space: &str) -> bool {
    custom::get(space).is_some_and(|c| c.shared && c.id == space)
}

#[cfg(test)]
mod tests {
    use super::{counter_parts, merge};
    use serde_json::{json, Map, Value};

    fn m(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn fields_merged_one_by_one() {
        let base = m(json!({ "cliente": "Rossi", "qta": 1, "note": "" }));
        let mine = m(json!({ "cliente": "Rossi", "qta": 2, "note": "" }));
        let theirs = m(json!({ "cliente": "Rossi Srl", "qta": 1, "note": "", "nuovo": "x" }));
        let (out, clashes) = merge(&base, &mine, &theirs);
        assert_eq!(Value::Object(out), json!({ "cliente": "Rossi Srl", "qta": 2, "note": "", "nuovo": "x" }));
        assert!(clashes.is_empty());
    }

    #[test]
    fn same_field_changed_differently() {
        let base = m(json!({ "qta": 1 }));
        let (out, clashes) = merge(&base, &m(json!({ "qta": 2 })), &m(json!({ "qta": 3 })));
        assert_eq!(Value::Object(out), json!({ "qta": 2 }));
        assert_eq!(clashes, vec!["qta".to_string()]);
        // Same change on both sides: no clash.
        let (_, clashes) = merge(&base, &m(json!({ "qta": 5 })), &m(json!({ "qta": 5 })));
        assert!(clashes.is_empty());
    }

    /// Two people against a real easymemory (a local copy):
    /// EM_URL=http://127.0.0.1:8091/easymemory/api/v1 EM_TA=<token> EM_TB=<token of another person>
    /// cargo test easymemory_schede::tests::live_two_people -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_two_people() {
        use crate::custom::{self, Custom, Field, Record};
        use crate::easymemory::Server;
        let (Ok(url), Ok(ta), Ok(tb)) = (std::env::var("EM_URL"), std::env::var("EM_TA"), std::env::var("EM_TB")) else {
            eprintln!("EM_URL, EM_TA, EM_TB mancanti");
            return;
        };
        let _lock = crate::memory::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let temp = std::env::temp_dir().join(format!("easymemory-schede-{}", std::process::id()));
        let (da, db) = (temp.join("a"), temp.join("b"));
        let pc = |dir: &std::path::Path| {
            std::env::set_var("APPDATA", dir);
            std::env::set_var("LOCALAPPDATA", dir.join("local"));
        };
        let id = format!("ddt-{}", std::process::id());
        let def = Custom {
            id: id.clone(),
            name: "DDT".into(),
            shared: true,
            fields: vec![
                Field { id: "cliente".into(), label: "Cliente".into(), kind: "text".into(), ..Default::default() },
                Field { id: "qta".into(), label: "Quantità".into(), kind: "number".into(), ..Default::default() },
                Field { id: "numero".into(), label: "Numero".into(), kind: "counter".into(), prefix: "D-".into(), digits: 3, ..Default::default() },
                Field { id: "allegato".into(), label: "Allegato".into(), kind: "file".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let install = || {
            std::fs::create_dir_all(custom::dir()).unwrap();
            std::fs::write(custom::dir().join(format!("{id}.json")), serde_json::to_vec(&def).unwrap()).unwrap();
            assert!(custom::get(&id).is_some_and(|c| c.shared), "description refused");
        };
        let rec = |rid: &str, v: Value| Record { id: rid.into(), created: custom::now(), updated: custom::now(), values: v.as_object().cloned().unwrap(), ..Default::default() };
        let all = || custom::records(&id);
        let one = |rid: &str| all().into_iter().find(|r| r.id == rid);
        let put = |r: Record| {
            let mut a = all();
            a.retain(|x| x.id != r.id);
            a.push(r);
            custom::write_records(&id, &a).unwrap();
        };
        let a = Server { url: url.clone(), token: ta };
        let b = Server { url, token: tb };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let sync = |srv: &Server| rt.block_on(super::sync(srv)).map_err(|e| e.text).unwrap();

        // 1. A has two records (one with a file): B gets them, without the file.
        pc(&da);
        install();
        put(rec("r1", json!({ "cliente": "Rossi", "qta": 1, "numero": "D-001", "allegato": "C:\\\\doc.pdf" })));
        put(rec("r2", json!({ "cliente": "Verdi", "qta": 5, "numero": "D-002" })));
        sync(&a);
        sync(&a);
        pc(&db);
        install();
        sync(&b);
        assert_eq!(all().len(), 2);
        assert_eq!(one("r1").unwrap().values.get("cliente"), Some(&json!("Rossi")));
        assert_eq!(one("r1").unwrap().values.get("allegato"), None, "files stay on their PC");
        assert_eq!(one("r1").unwrap().values.get("numero"), Some(&json!("D-001")), "numbers kept");
        assert_eq!(one("r1").unwrap().author, "Edoardo");

        // 2. Different fields changed on each side: both kept.
        let mut r = one("r1").unwrap();
        r.values.insert("cliente".into(), json!("Rossi Srl"));
        put(r);
        sync(&b);
        pc(&da);
        let mut r = one("r1").unwrap();
        r.values.insert("qta".into(), json!(3));
        put(r);
        sync(&a);
        let r = one("r1").unwrap();
        assert_eq!((r.values.get("cliente"), r.values.get("qta")), (Some(&json!("Rossi Srl")), Some(&json!(3))));
        assert_eq!(r.values.get("allegato"), Some(&json!("C:\\\\doc.pdf")), "the file stays here");
        assert!(r.clash.is_none());
        pc(&db);
        sync(&b);
        assert_eq!(one("r1").unwrap().values.get("qta"), Some(&json!(3)));

        // 3. The same field changed differently: «da sistemare» on the second, then sorted out.
        let mut r = one("r2").unwrap();
        r.values.insert("qta".into(), json!(6));
        put(r);
        sync(&b);
        pc(&da);
        let mut r = one("r2").unwrap();
        r.values.insert("qta".into(), json!(7));
        put(r);
        sync(&a);
        let r = one("r2").unwrap();
        let clash = r.clash.clone().expect("da sistemare");
        assert_eq!((clash.fields[0].mine.clone(), clash.fields[0].theirs.clone()), (json!(7), json!(6)));
        let mut r = r;
        r.values.insert("qta".into(), json!(6));
        r.clash = None;
        put(r);
        sync(&a);
        pc(&db);
        sync(&b);
        assert_eq!(one("r2").unwrap().values.get("qta"), Some(&json!(6)));

        // 4. Deleted on B: gone on A too.
        let mut left = all();
        left.retain(|x| x.id != "r1");
        custom::write_records(&id, &left).unwrap();
        sync(&b);
        pc(&da);
        sync(&a);
        assert!(one("r1").is_none());

        // 5. The same number made on both PCs offline: the second is renumbered.
        put(rec("r3", json!({ "cliente": "Neri", "numero": "D-003" })));
        pc(&db);
        put(rec("r4", json!({ "cliente": "Bianchi", "numero": "D-003" })));
        pc(&da);
        sync(&a);
        pc(&db);
        sync(&b);
        assert_eq!(one("r4").unwrap().values.get("numero"), Some(&json!("D-004")));
        assert_eq!(one("r3").unwrap().values.get("numero"), Some(&json!("D-003")));
        pc(&da);
        sync(&a);
        assert_eq!(one("r4").unwrap().values.get("numero"), Some(&json!("D-004")));

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn counters_split() {
        assert_eq!(counter_parts("DDT-2026-014"), Some(("DDT-2026-".into(), 14, 3)));
        assert_eq!(counter_parts("7"), Some((String::new(), 7, 1)));
        assert_eq!(counter_parts("senza"), None);
    }
}
