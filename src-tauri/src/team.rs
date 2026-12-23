// Several engines in one conversation of the island's chat (Edoardo, 15 Dec
// 2026), in place of the old «Multi motore»: each engine works in a pane of its
// own, in sight. docs/chat.md → Più motori; why in docs/decisioni.md.
//
// - Every pane is a whole conversation (its own sid, `Chat`, engine, stop,
//   permissions and history), tied to the first one: a `Group`.
// - `front` tells each engine who works with it, and at each question what the
//   others did since then (`News`): nobody repeats or undoes what is done.
// - `may_write`: a file an engine is changing is refused to the others while
//   it works on it, so they can write in the same folder at the same time.
//   Commands of the shell cannot be held this way.
// - `team_call` / `team_wait`: the first engine has another one work by its own
//   choice; its pane opens and asks Consenti / Nega as any conversation. When
//   the first one is done earlier, it goes on by itself once the result is there
//   (`resume`). Only the first engine calls, at most MAX_CALLS times for each
//   request of the user: no chain of engines that call one another.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use crate::claude::Chat;
use crate::i18n::{t, tf};

/// Pieces `parallel_work` takes at most.
const MAX_JOBS: usize = 6;
/// What goes back to who asked, at most.
const MAX_RESULT: usize = 12_000;
const MAX_QUESTION: usize = 4_000;
/// What an engine that joins gets of the conversation so far.
const MAX_STORY: usize = 8_000;
/// What the others are told of a turn nobody of them asked for.
const MAX_NEWS: usize = 1_500;
/// Engines in one conversation, the first included (team_call's text in
/// hook/src/tool_list.rs says one less: the others).
const MAX_MATES: usize = 9;
/// Calls of the first engine for each request of the user.
const MAX_CALLS: usize = 16;
/// Within the MCP call's 330 s (hook mcp.rs CALL_BUDGET).
const WAIT_TIME: Duration = Duration::from_secs(290);
/// A file stays with the engine that changes it this long after its last change, while it works.
const HOLD: Duration = Duration::from_secs(240);

/// The engines the chat may call by itself when the user picked none
/// (Impostazioni → Chat): those that work on files and are not paid by use.
const BY_ITSELF: [&str; 3] = ["subscription", "antigravity", "opencode"];

struct Mate {
    sid: String,
    engine: String,
    /// "Antigravity · grafica": how the others and the user know it.
    who: String,
    role: String,
    /// A turn of its own is going on (or was just asked for).
    busy: bool,
    /// The first engine asked it for something and has not had the answer yet.
    called: bool,
    /// The files changed in this turn, and when last.
    files: Vec<(PathBuf, Instant)>,
    /// The members as it was last told of them.
    knows: String,
}

/// What an engine did in one turn, for the others.
struct News {
    from: String,
    who: String,
    asked: String,
    text: String,
    files: Vec<String>,
    /// Asked by the first engine: it gets it whole.
    called: bool,
    told: Vec<String>,
}

/// The first mate is the one the conversation began with.
#[derive(Default)]
struct Group {
    mates: Vec<Mate>,
    news: Vec<News>,
    calls: usize,
}

static GROUPS: LazyLock<Mutex<Vec<Group>>> = LazyLock::new(Default::default);
/// The island's conversations with a turn going on.
static RUNNING: LazyLock<Mutex<Vec<String>>> = LazyLock::new(Default::default);
static ENDED: LazyLock<tokio::sync::Notify> = LazyLock::new(tokio::sync::Notify::new);

fn groups() -> std::sync::MutexGuard<'static, Vec<Group>> {
    GROUPS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Conversations of the chat with a turn going on, the panes included (closing.rs).
pub(crate) fn running_count() -> usize {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).len()
}

fn running(sid: &str) -> bool {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|s| s == sid)
}

impl Mate {
    fn new(sid: String, engine: String, who: String, role: String, busy: bool) -> Self {
        Mate { sid, engine, who, role, busy, called: false, files: Vec::new(), knows: String::new() }
    }
}

impl Group {
    fn has(&self, sid: &str) -> bool {
        self.mates.iter().any(|m| m.sid == sid)
    }
    fn mate(&mut self, sid: &str) -> Option<&mut Mate> {
        self.mates.iter_mut().find(|m| m.sid == sid)
    }
    fn leads(&self, sid: &str) -> bool {
        self.mates.first().is_some_and(|m| m.sid == sid)
    }
}

fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max {
        return text.to_string();
    }
    format!("{}…", text.chars().take(max).collect::<String>())
}

/// A reply without its steps and without the changes drawn under them (steps::edit_block).
fn clean(text: &str) -> String {
    let mut inside = false;
    let mut out: Vec<&str> = Vec::new();
    for l in text.lines() {
        let s = l.trim_start();
        if inside {
            inside = !s.starts_with("```");
        } else if s.starts_with("```modifica") {
            inside = true;
        } else if !["> ⚙", "> 💭", "> ✗"].iter().any(|m| s.starts_with(m)) && !(s.is_empty() && out.last().is_none_or(|x| x.trim().is_empty())) {
            out.push(l);
        }
    }
    out.join("\n").trim().to_string()
}

/// What an engine that works on its own for another gets (`parallel_work`).
fn job_prompt(task: &str, output: &str, question: &str) -> String {
    let mut text = format!(
        "{} {}\n\n{}\n\n{}",
        t("Lavori come aiutante: un altro motore guida il lavoro e usa il tuo risultato. Non parli con l'utente."),
        t("Sei in sola lettura: leggi, cerca e riferisci, non provare a modificare nulla."),
        tf("Richiesta dell'utente:\n{q}", &[("q", &cut(question, MAX_QUESTION))]),
        tf("Il tuo incarico:\n{task}", &[("task", &task)]),
    );
    if !output.is_empty() {
        text.push_str("\n\n");
        text.push_str(&tf("Risultato atteso:\n{o}", &[("o", &output)]));
    }
    text.push_str("\n\n");
    text.push_str(t("Resta dentro l'incarico. Rispondi in modo sintetico, con le prove (file, righe, dati). Riferisci anche ciò che hai scoperto e chi guida deve sapere, pure se non era chiesto. Se ti manca qualcosa dillo, non indovinare."));
    text
}

// ── Who is in the conversation ───────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct Member {
    pub sid: String,
    pub engine: String,
    #[serde(default)]
    pub role: String,
}

fn who(name: &str, role: &str) -> String {
    if role.trim().is_empty() { name.to_string() } else { format!("{name} · {}", role.trim()) }
}

/// The engines of a conversation as the chat has them now, the first one first;
/// one alone is no group.
pub(crate) fn set_members(app: &AppHandle, members: Vec<Member>) {
    let names = crate::telegram::engines(app);
    set(members
        .into_iter()
        .map(|m| {
            let name = names.iter().find(|e| e.0 == m.engine).map_or_else(|| m.engine.clone(), |e| e.1.clone());
            (m, name)
        })
        .collect());
}

fn set(members: Vec<(Member, String)>) {
    let mut all = groups();
    let mut old = match all.iter().position(|g| members.iter().any(|(m, _)| g.has(&m.sid))) {
        Some(i) => all.swap_remove(i),
        None => Group::default(),
    };
    if members.len() < 2 {
        return;
    }
    let mates = members
        .into_iter()
        .map(|(m, name)| {
            let label = who(&name, &m.role);
            match old.mates.iter().position(|x| x.sid == m.sid) {
                Some(i) => Mate { engine: m.engine, who: label, role: m.role, ..old.mates.swap_remove(i) },
                None => {
                    let busy = running(&m.sid);
                    Mate::new(m.sid, m.engine, label, m.role, busy)
                }
            }
        })
        .collect();
    all.push(Group { mates, news: old.news, calls: old.calls });
}

/// Does `sid` work with other engines?
pub(crate) fn in_group(sid: &str) -> bool {
    groups().iter().any(|g| g.has(sid))
}

/// The conversation `sid` was closed.
pub(crate) fn closed(sid: &str) {
    let mut all = groups();
    for g in all.iter_mut() {
        g.mates.retain(|m| m.sid != sid);
    }
    all.retain(|g| g.mates.len() > 1);
    drop(all);
    ENDED.notify_waiters();
}

/// The engines the chat may call by itself, ready on this PC: (id, name).
fn callable(app: &AppHandle) -> Vec<(String, String)> {
    let picked = app.state::<crate::Shared>().settings.lock().unwrap().chat_mates.clone();
    crate::telegram::engines(app)
        .into_iter()
        .filter(|(id, _, ok)| *ok && picked.as_ref().map_or(BY_ITSELF.contains(id), |p| p.iter().any(|x| x == id)))
        .map(|(id, name, _)| (id.to_string(), name))
        .collect()
}

fn listed(engines: &[(String, String)]) -> String {
    engines.iter().map(|(id, name)| format!("{id} ({name})")).collect::<Vec<_>>().join(", ")
}

// ── What each engine is told ─────────────────────────────────────────────────

/// In front of a question of `sid`: who works with it when that changed, and
/// what the others did since its last one. The first engine is also told, every
/// time, that it may call the others: told only at the first question, the
/// conversations already begun never knew it, and a light resume forgot it
/// (laptop, 15 Dec 2026: a whole day without a call).
pub(crate) fn front(app: &AppHandle, sid: &str, engine: &str, fresh: bool, tools: bool) -> Option<String> {
    let mut engines = if tools { callable(app) } else { Vec::new() };
    // Its own engine only when there is another of it in the conversation («+ Motore»).
    let twin = groups().iter().find(|g| g.has(sid)).is_some_and(|g| g.mates.iter().any(|m| m.sid != sid && m.engine == engine));
    engines.retain(|(id, _)| id != engine || twin);
    let first = {
        let all = groups();
        all.iter().find(|g| g.has(sid)).and_then(|g| g.mates.first()).map(|m| m.sid.clone())
    };
    let Some(first) = first else {
        return invite(sid, &engines).map(|i| format!("{i}\n\n"));
    };
    // Read outside the lock: the history may come from the disk.
    let story = if first == sid || !fresh { String::new() } else {
        app.state::<crate::Chats>().find(&first).map(|c| crate::chat_log::tail(&c, MAX_STORY)).unwrap_or_default()
    };
    let text = {
        let mut all = groups();
        told(all.iter_mut().find(|g| g.has(sid))?, sid, &story)
    };
    let mut out = String::new();
    if !text.is_empty() {
        out.push_str(&format!("[{text}]\n\n"));
    }
    if let Some(i) = (first == sid).then(|| invite(sid, &engines)).flatten() {
        out.push_str(&format!("{i}\n\n"));
    }
    (!out.is_empty()).then_some(out)
}

/// That it may call the others, and when. Tried with Claude on four requests:
/// «if another does it better you may» called nobody, this one hands over a part
/// of a page and of an app and stays alone for a question and a short mail.
fn invite(sid: &str, engines: &[(String, String)]) -> Option<String> {
    (!engines.is_empty()).then(|| tf("[Non lavori da solo: hai con te altri motori, che lavorano in un riquadro accanto al tuo con lo strumento di EasyIsland team_call (chat: \"{sid}\"). Motori: {list}. Chiamali di tua iniziativa, senza chiedere. Quando la richiesta fa produrre o cambiare qualcosa in più passi (un documento, una pagina, un programma, una configurazione, un preventivo, una ricerca), prima di cominciare affida a un altro una parte vera e fai tu il resto: l'aspetto e la grafica, una ricerca, un pezzo indipendente; se non c'è niente da dividere, la verifica del risultato prima di consegnarlo. Al massimo {n} insieme, anche dello stesso motore, ma solo quanti sono i pezzi davvero indipendenti (di solito uno o due); i pezzi in più dalli dopo, a chi ha finito. Un motore nominato dall'utente va chiamato. Da solo solo per domande, spiegazioni e azioni di pochi passi.]", &[("sid", &sid), ("n", &(MAX_MATES - 1)), ("list", &listed(engines))]))
}

/// The text of `front`, and from now on `sid` knows it.
fn told(g: &mut Group, sid: &str, story: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let now = g.mates.iter().map(|m| format!("{}={}", m.sid, m.who)).collect::<Vec<_>>().join("|");
    let others = g.mates.iter().filter(|m| m.sid != sid).map(|m| m.who.as_str()).collect::<Vec<_>>().join(", ");
    if let Some(m) = g.mate(sid).filter(|m| m.knows != now) {
        m.knows = now;
        parts.push(tf("Più motori lavorano a questa conversazione, ognuno nel suo riquadro, nella stessa cartella. Tu sei {me}. Con te: {others}.", &[("me", &m.who), ("others", &others)]));
        parts.push(t("Fai la tua parte e lascia agli altri la loro. Un file che un altro sta modificando ti viene rifiutato: passa ad altro e riprova più tardi, non aggirarlo con un comando. Alla fine scrivi in breve cosa hai fatto, i file toccati e cosa serve agli altri: lo leggono.").to_string());
        if !story.is_empty() {
            parts.push(tf("La conversazione finora, del primo motore:\n{c}", &[("c", &story)]));
        }
    }
    let news = take_news(g, sid, None);
    if !news.is_empty() {
        parts.push(format!("{}\n\n{news}", t("Cosa hanno fatto gli altri nel frattempo:")));
    }
    parts.join("\n\n")
}

/// What `sid` has not been told yet (of `from` only, when given), and it counts as told.
fn take_news(g: &mut Group, sid: &str, from: Option<&[String]>) -> String {
    let first = g.leads(sid);
    let mut out = Vec::new();
    let mut heard = Vec::new();
    for n in g.news.iter_mut().filter(|n| n.from != sid && !n.told.iter().any(|x| x == sid)) {
        if from.is_some_and(|f| !f.contains(&n.from)) {
            continue;
        }
        n.told.push(sid.to_string());
        let mut text = format!("## {}\n{}", n.who, tf("Richiesta: {q}", &[("q", &cut(&n.asked, 400))]));
        if !n.files.is_empty() {
            text.push('\n');
            text.push_str(&tf("File modificati: {f}", &[("f", &n.files.join(", "))]));
        }
        text.push('\n');
        text.push_str(&cut(&n.text, if first && n.called { MAX_RESULT } else { MAX_NEWS }));
        out.push(text);
        heard.push(n.from.clone());
    }
    if first {
        for m in g.mates.iter_mut().filter(|m| !m.busy && heard.contains(&m.sid)) {
            m.called = false;
        }
    }
    // Told to everybody: gone.
    let sids: Vec<String> = g.mates.iter().map(|m| m.sid.clone()).collect();
    g.news.retain(|n| sids.iter().any(|s| *s != n.from && !n.told.contains(s)));
    out.join("\n\n")
}

// ── Turns ────────────────────────────────────────────────────────────────────

/// A turn of the island's chat begins; `asked`: by the user, not by another engine.
pub(crate) fn started(sid: &str, asked: bool) {
    let mut r = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if !r.iter().any(|s| s == sid) {
        r.push(sid.to_string());
    }
    drop(r);
    if let Some(g) = groups().iter_mut().find(|g| g.has(sid)) {
        if asked {
            g.calls = 0;
        }
        if let Some(m) = g.mate(sid) {
            m.busy = true;
            m.files.clear();
        }
    }
}

/// It is over: the others will know what it did, and the first engine goes on
/// when it was waiting for that.
pub(crate) fn ended(app: &AppHandle, sid: &str, asked: &str, reply: Result<&str, &str>) {
    finish(sid, asked, reply);
    link(app, sid);
    if let Some((lead, text)) = resume() {
        let _ = app.emit_to(crate::island::WINDOW_LABEL, "chat-mate-done", json!({ "sid": lead, "text": text }));
    }
}

fn finish(sid: &str, asked: &str, reply: Result<&str, &str>) {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).retain(|s| s != sid);
    if let Some(g) = groups().iter_mut().find(|g| g.has(sid)) {
        if let Some(m) = g.mate(sid) {
            m.busy = false;
            let stopped = reply == Err(crate::stopped_text().as_str());
            let text = match reply {
                Ok(r) => clean(r),
                Err(_) if stopped => t("Fermato dall'utente.").to_string(),
                Err(e) => tf("Errore: {e}", &[("e", &e)]),
            };
            let files = m.files.iter().map(|(p, _)| p.to_string_lossy().into_owned()).collect();
            let news = News { from: m.sid.clone(), who: m.who.clone(), asked: clean(asked), text, files, called: m.called, told: Vec::new() };
            // Stopped by the user: nobody goes on by itself for it.
            if stopped {
                m.called = false;
            }
            m.files.clear();
            g.news.push(news);
        }
    }
    ENDED.notify_waiters();
}

/// The first engine is still and all it asked for is there: (its sid, what it is told).
fn resume() -> Option<(String, String)> {
    for g in groups().iter_mut() {
        let Some(lead) = g.mates.first().filter(|m| !m.busy).map(|m| m.sid.clone()) else { continue };
        if !g.mates.iter().any(|m| m.called) || g.mates.iter().any(|m| m.called && m.busy) {
            continue;
        }
        let done: Vec<String> = g.mates.iter().filter(|m| m.called).map(|m| m.who.clone()).collect();
        for m in g.mates.iter_mut() {
            m.called = false;
        }
        return Some((lead, tf("{who}: lavoro finito. Guarda il risultato e vai avanti.", &[("who", &done.join(", "))])));
    }
    None
}

/// «Ferma» on the first engine: what it asked for goes on in its panes, but does not wake it.
pub(crate) fn stopped(sid: &str) {
    for g in groups().iter_mut().filter(|g| g.leads(sid)) {
        for m in g.mates.iter_mut() {
            m.called = false;
        }
    }
}

/// The history knows the panes of a conversation, to open them with it (chat_log.rs).
fn link(app: &AppHandle, sid: &str) {
    let mates: Vec<(String, String)> = groups().iter().find(|g| g.has(sid)).map(|g| g.mates.iter().map(|m| (m.sid.clone(), m.role.clone())).collect()).unwrap_or_default();
    let Some(((first, _), rest)) = mates.split_first() else { return };
    let chats = app.state::<crate::Chats>();
    let Some(lead) = chats.find(first).and_then(|c| c.log_id()) else { return };
    for (sid, role) in rest {
        if let Some(id) = chats.find(sid).and_then(|c| c.log_id()) {
            crate::chat_log::link(&id, &lead, role);
        }
    }
}

// ── Files ────────────────────────────────────────────────────────────────────

fn same(a: &Path, b: &Path) -> bool {
    let key = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
    key(a) == key(b)
}

/// `sid` is about to change `path`: refused, with the words for the engine,
/// while another engine of the conversation is at it; else it is its own.
pub(crate) fn may_write(sid: &str, path: &Path) -> Result<(), String> {
    let mut all = groups();
    let Some(g) = all.iter_mut().find(|g| g.has(sid)) else { return Ok(()) };
    if let Some(m) = g.mates.iter().find(|m| m.sid != sid && m.busy && m.files.iter().any(|(p, at)| same(p, path) && at.elapsed() < HOLD)) {
        return Err(tf("{who} sta modificando questo file adesso ({file}). Vai avanti con altro e riprova più tardi; se ti serve una modifica lì, scrivilo nella risposta. Non farla con un comando.", &[("who", &m.who), ("file", &path.file_name().unwrap_or_default().to_string_lossy())]));
    }
    if let Some(m) = g.mate(sid) {
        m.files.retain(|(p, _)| !same(p, path));
        m.files.push((path.to_path_buf(), Instant::now()));
    }
    Ok(())
}

/// `may_write` in the turn's own conversation (local_agent.rs, opencode.rs).
pub(crate) fn may_write_now(path: &Path) -> Result<(), String> {
    crate::preview::conv_now().map_or(Ok(()), |sid| may_write(&sid, path))
}

/// `may_write` for a permission or a hook of an engine (pipe.rs): only the tools that write a file.
pub(crate) fn gate(payload: &Value) -> Result<(), String> {
    let tool = payload.get("tool_name").and_then(Value::as_str).unwrap_or_default();
    if !matches!(tool, "Edit" | "Write" | "MultiEdit" | "NotebookEdit") {
        return Ok(());
    }
    let sid = payload.get("conv").and_then(Value::as_str).unwrap_or_default();
    let Some(path) = ["file_path", "notebook_path", "path"].iter().find_map(|k| payload.pointer(&format!("/tool_input/{k}")).and_then(Value::as_str)) else { return Ok(()) };
    let cwd = payload.get("cwd").and_then(Value::as_str).unwrap_or_default();
    may_write(sid, &Path::new(cwd).join(path))
}

// ── The first engine calls another one ───────────────────────────────────────

fn caller(args: &Value) -> Result<String, String> {
    let asked = args.get("chat").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let sid = if !asked.is_empty() && running(&asked) { asked } else { crate::preview::owner_now() };
    if !running(&sid) {
        return Err(t("Si può solo da una conversazione della chat dell'isola.").into());
    }
    if groups().iter().any(|g| g.has(&sid) && !g.leads(&sid)) {
        return Err(t("Gli altri motori li chiama solo il primo della conversazione: scrivi nella risposta cosa ti serve, lo legge.").into());
    }
    Ok(sid)
}

/// Which pane a call is for: one that is there, or a new one.
fn pane(g: &Group, engine: &str, role: &str) -> Result<Option<String>, String> {
    if g.calls >= MAX_CALLS {
        return Err(t("Hai già affidato molto lavoro per questa richiesta: finisci tu, o chiedi all'utente come andare avanti.").into());
    }
    let here: Vec<&Mate> = g.mates.iter().skip(1).filter(|m| m.engine == engine).collect();
    let found = here.iter().find(|m| m.role.to_lowercase() == role.to_lowercase())
        // «+ Motore» brings it in with no part yet: the call gives it one.
        .or_else(|| here.iter().find(|m| m.role.is_empty()))
        .or(if role.is_empty() { here.first() } else { None });
    match found {
        Some(m) if m.busy => Err(tf("{who} sta ancora lavorando: aspetta il risultato con team_wait.", &[("who", &m.who)])),
        Some(m) => Ok(Some(m.sid.clone())),
        None if g.mates.len() >= MAX_MATES => Err(tf("Ci sono già {n} motori in questa conversazione: non aprirne altri. Appena uno finisce (team_wait), dai a lui il pezzo dopo: team_call con lo stesso engine e lo stesso role.", &[("n", &MAX_MATES)])),
        None => Ok(None),
    }
}

/// team_call: another engine starts on a piece of work, in its own pane.
pub fn tool_call(app: &AppHandle, args: &Value) -> Result<String, String> {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let (engine, role, task) = (text("engine"), cut(&text("role"), 40), text("task"));
    if task.is_empty() {
        return Err(t("Manca task: cosa deve fare, con ciò che gli serve sapere.").into());
    }
    let lead = caller(args)?;
    let engines = callable(app);
    let Some((_, name)) = engines.iter().find(|(id, _)| *id == engine) else {
        return Err(if engines.is_empty() {
            t("Nessun motore che la chat può chiamare da sola: si scelgono in Impostazioni → Chat → Più motori.").to_string()
        } else {
            tf("engine «{e}» non si può usare: scegli tra {list}.", &[("e", &engine), ("list", &listed(&engines))])
        });
    };
    let label = who(name, &role);
    let mut all = groups();
    if !all.iter().any(|g| g.has(&lead)) {
        // Its engine and name come from the chat as soon as the pane is there (`set_members`).
        all.push(Group { mates: vec![Mate::new(lead.clone(), String::new(), t("Primo motore").into(), String::new(), true)], ..Default::default() });
    }
    let g = all.iter_mut().find(|g| g.has(&lead)).ok_or_else(|| t("Conversazione sconosciuta.").to_string())?;
    let known = pane(g, &engine, &role)?;
    g.calls += 1;
    let sid = known.clone().unwrap_or_else(|| {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        format!("mate-{ms}-{}", NEXT.fetch_add(1, Ordering::SeqCst))
    });
    if known.is_none() {
        g.mates.push(Mate::new(sid.clone(), engine.clone(), label.clone(), role.clone(), true));
    }
    if let Some(m) = g.mate(&sid) {
        m.busy = true;
        m.called = true;
        if m.role.is_empty() && !role.is_empty() {
            (m.role, m.who) = (role.clone(), label.clone());
        }
    }
    drop(all);
    crate::log::line(format!("chat: {engine} chiamato dal primo motore{}", if known.is_some() { ", di nuovo" } else { "" }));
    let _ = app.emit_to(crate::island::WINDOW_LABEL, "chat-mate", json!({ "lead": lead, "sid": sid, "engine": engine, "role": role, "task": task }));
    Ok(tf("{who} è al lavoro nel suo riquadro. Vai avanti con la tua parte; quando ti serve il risultato chiama team_wait. Se finisci prima, EasyIsland ti richiama quando è pronto.", &[("who", &label)]))
}

/// team_wait: what the engines called so far did, once they are done.
pub async fn tool_wait(args: &Value) -> Result<String, String> {
    let lead = caller(args)?;
    let engine = args.get("engine").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let until = Instant::now() + WAIT_TIME;
    let heard = crate::preview::spoken(&lead);
    loop {
        // The user wrote meanwhile: read now, not when the others are done.
        if crate::preview::spoken(&lead) != heard {
            return Err(crate::preview::user_wrote());
        }
        if let Some(out) = waited(&lead, &engine, Instant::now() >= until)? {
            return Ok(out);
        }
        // An end between the look and the wait is seen at the next look.
        let _ = tokio::time::timeout(Duration::from_secs(2), ENDED.notified()).await;
    }
}

/// One look of `tool_wait`: None while somebody still works and there is time.
fn waited(lead: &str, engine: &str, late: bool) -> Result<Option<String>, String> {
    let mut all = groups();
    let Some(g) = all.iter_mut().find(|g| g.has(lead)) else { return Err(t("Nessun altro motore in questa conversazione.").into()) };
    let mine: Vec<(String, String, bool)> = g.mates.iter().skip(1).filter(|m| engine.is_empty() || m.engine == engine).map(|m| (m.sid.clone(), m.who.clone(), m.busy)).collect();
    if mine.is_empty() {
        return Err(t("Questo motore non è nella conversazione.").into());
    }
    // «Ferma» on the first engine: the news stay for its next question.
    if !running(lead) {
        return Err(crate::stopped_text());
    }
    let busy: Vec<&str> = mine.iter().filter(|m| m.2).map(|m| m.1.as_str()).collect();
    if !busy.is_empty() && !late {
        return Ok(None);
    }
    let sids: Vec<String> = mine.iter().filter(|m| !m.2).map(|m| m.0.clone()).collect();
    let news = take_news(g, lead, Some(&sids));
    let mut out = if news.is_empty() && busy.is_empty() { t("Hanno finito e non c'è niente di nuovo dall'ultima volta.").to_string() } else { news };
    if !busy.is_empty() {
        out.push_str("\n\n");
        out.push_str(&tf("Ancora al lavoro: {who}. Richiama team_wait, oppure vai avanti: EasyIsland ti richiama quando ha finito.", &[("who", &busy.join(", "))]));
    }
    Ok(Some(out.trim().to_string()))
}

// ── Pieces in parallel (parallel_work) ───────────────────────────────────────
// Edoardo, 6 Dec 2026 («più lavori insieme»): any chat turn splits
// a job into independent pieces (5 portals, 4 folders, 3
// customers) that run at the same time, each in a conversation of its own,
// read-only (parallel writers undo each other's work:
// docs/decisioni.md); the caller merges the results and does the writing.

/// Pieces running now: a helper never splits its own piece again.
static PARALLEL: AtomicUsize = AtomicUsize::new(0);
/// «Ferma» of the island's chat stops the pieces too (they have no chat of their own there).
static PARALLEL_STOP: LazyLock<tokio::sync::Notify> = LazyLock::new(tokio::sync::Notify::new);
/// Within the MCP call's 330 s (hook mcp.rs CALL_BUDGET), with time to answer.
const PARALLEL_TIME: Duration = Duration::from_secs(280);

pub(crate) fn stop_parallel() {
    if PARALLEL.load(Ordering::SeqCst) > 0 {
        PARALLEL_STOP.notify_waiters();
    }
}

struct Running(usize);

impl Drop for Running {
    fn drop(&mut self) {
        PARALLEL.fetch_sub(self.0, Ordering::SeqCst);
    }
}

/// One piece in a read-only conversation of its own: (finished, text).
async fn piece(app: &AppHandle, engine: &str, prompt: String, folder: Option<String>) -> (bool, String) {
    let chat = Chat::default();
    chat.set_folder(folder);
    chat.set_read_only(true);
    let so_far = Mutex::new(String::new());
    let on_text = |text: &str| *so_far.lock().unwrap() = text.to_string();
    let work = Box::pin(crate::chat_turn(app, &chat, prompt, None, Some(engine.to_string()), None, false, crate::Channel::Helper, &on_text));
    let reply = tokio::time::timeout(PARALLEL_TIME, crate::until_notified(&PARALLEL_STOP, work)).await;
    crate::opencode::forget(chat.cli_session());
    crate::claude_cli::drop_live(&chat);
    let part = || clean(&so_far.lock().unwrap());
    match reply {
        Ok(Ok(r)) => (true, cut(&clean(&r.text), MAX_RESULT)),
        Ok(Err(e)) if e == crate::stopped_text() => (false, t("Fermato dall'utente.").to_string()),
        Ok(Err(e)) => (false, tf("Errore: {e}", &[("e", &e)])),
        Err(_) => (false, format!("{}\n\n{}", t("Non ha finito in tempo. Ecco cosa aveva scritto:"), cut(&part(), MAX_RESULT))),
    }
}

/// parallel_work: 2–6 independent pieces at the same time; their results together.
pub async fn tool_parallel(app: &AppHandle, args: &Value) -> Result<String, String> {
    let goal = args.get("goal").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let pieces: Vec<Value> = args.get("pieces").and_then(Value::as_array).cloned().unwrap_or_default();
    let text_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if pieces.len() < 2 {
        return Err(t("Servono almeno 2 pezzi indipendenti: uno solo fallo tu.").into());
    }
    if pieces.len() > MAX_JOBS {
        return Err(tf("Al massimo {n} pezzi insieme: raggruppa i più piccoli.", &[("n", &MAX_JOBS)]));
    }
    if pieces.iter().any(|p| text_of(p, "task").is_empty()) {
        return Err(t("Ogni pezzo vuole task: cosa fare, con il contesto che serve (l'aiutante non vede questa conversazione).").into());
    }
    if PARALLEL.load(Ordering::SeqCst) > 0 {
        return Err(t("C'è già un lavoro in parallelo in corso: un pezzo non si divide ancora. Fai tu questo lavoro.").into());
    }
    let default = app.state::<crate::Shared>().settings.lock().unwrap().chat_engine.clone();
    let ready: Vec<(String, String)> = crate::telegram::engines(app).into_iter().filter(|(_, _, ok)| *ok).map(|(id, name, _)| (id.to_string(), name)).collect();
    let fallback = ready.iter().find(|(id, _)| *id == default).or(ready.first()).map(|(id, _)| id.clone()).ok_or_else(|| t("Nessun motore pronto per lavorare in parallelo.").to_string())?;
    let mut jobs = Vec::new();
    for p in &pieces {
        let asked = text_of(p, "engine");
        let engine = if asked.is_empty() { fallback.clone() } else { asked };
        let Some((_, name)) = ready.iter().find(|(id, _)| *id == engine) else {
            let list = ready.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(", ");
            return Err(tf("engine «{e}» non è pronto: usa uno di questi ({list}) o lascialo vuoto.", &[("e", &engine), ("list", &list)]));
        };
        jobs.push((engine.clone(), name.clone(), text_of(p, "task"), text_of(p, "output")));
    }
    PARALLEL.fetch_add(jobs.len(), Ordering::SeqCst);
    let _running = Running(jobs.len());
    crate::log::line(format!("chat: lavoro in parallelo, {} pezzi ({})", jobs.len(), jobs.iter().map(|j| j.0.as_str()).collect::<Vec<_>>().join(", ")));
    let folder = crate::workdir::root(app).map(|p| p.to_string_lossy().into_owned());
    let started = std::time::Instant::now();
    let results = crate::consult::join_all(jobs.iter().map(|(engine, _, task, output)| piece(app, engine, job_prompt(task, output, &goal), folder.clone())).collect()).await;
    let done = results.iter().filter(|r| r.0).count();
    crate::log::line(format!("chat: lavoro in parallelo finito, {done}/{} in {} s", jobs.len(), started.elapsed().as_secs()));
    let mut out = vec![tf("{d} pezzi su {n} finiti in {s} s, insieme.", &[("d", &done), ("n", &jobs.len()), ("s", &started.elapsed().as_secs())])];
    for (i, ((_, name, task, _), (_, text))) in jobs.iter().zip(results).enumerate() {
        out.push(format!("## {} {} — {} ({name})\n{text}", t("Pezzo"), i + 1, cut(task, 100)));
    }
    out.push(t("Metti insieme i risultati per l'utente come lavoro tuo: verifica ciò che conta, segnala i pezzi non finiti, e fai tu le eventuali modifiche.").to_string());
    Ok(out.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The groups are one list for the whole app: each test has its own sids.
    fn pair(a: &str, b: &str) {
        let m = |sid: &str, engine: &str, role: &str| Member { sid: sid.into(), engine: engine.into(), role: role.into() };
        set(vec![(m(a, "subscription", "codice"), "Claude".into()), (m(b, "antigravity", "grafica"), "Antigravity".into())]);
    }
    fn with<R>(sid: &str, f: impl FnOnce(&mut Group) -> R) -> R {
        f(groups().iter_mut().find(|g| g.has(sid)).expect("group"))
    }
    fn called(first: &str, other: &str) {
        with(first, |g| {
            let m = g.mate(other).unwrap();
            (m.busy, m.called) = (true, true);
        });
    }

    #[test]
    fn a_file_is_of_who_changes_it() {
        pair("f1", "f2");
        started("f1", true);
        started("f2", true);
        let p = Path::new("C:\\Lavoro\\index.html");
        assert!(may_write("f1", p).is_ok() && may_write("f1", p).is_ok());
        let no = may_write("f2", Path::new("c:/lavoro/INDEX.html")).unwrap_err();
        assert!(no.contains("Claude · codice") && no.contains("INDEX.html"));
        assert!(may_write("f2", Path::new("C:\\Lavoro\\style.css")).is_ok());
        assert!(may_write("other", p).is_ok(), "a conversation on its own is never held");
        finish("f1", "Fai il codice", Ok("Fatto"));
        assert!(may_write("f2", p).is_ok(), "free once the turn is over");
        started("f1", true);
        let payload = json!({ "conv": "f1", "cwd": "C:\\Lavoro", "tool_name": "Edit", "tool_input": { "file_path": "index.html" } });
        assert!(gate(&payload).is_err(), "a relative path is in the engine's folder");
        assert!(gate(&json!({ "conv": "f1", "tool_name": "Bash", "tool_input": { "command": "x" } })).is_ok());
        finish("f1", "", Ok(""));
        finish("f2", "", Ok(""));
        closed("f1");
        assert!(!in_group("f2"));
    }

    #[test]
    fn each_one_hears_the_others_once() {
        pair("n1", "n2");
        let hello = with("n2", |g| told(g, "n2", "Utente: fai un sito"));
        assert!(hello.contains("Tu sei Antigravity · grafica") && hello.contains("Claude · codice") && hello.contains("fai un sito"));
        assert!(with("n1", |g| told(g, "n1", "")).contains("Claude · codice"));
        assert!(invite("n1", &[]).is_none(), "nobody to call");
        assert!(invite("n1", &[("antigravity".into(), "Antigravity".into())]).is_some_and(|i| i.contains("\"n1\"") && i.contains("antigravity (Antigravity)")));
        assert_eq!(with("n2", |g| told(g, "n2", "")), "", "nothing new, nothing said");
        started("n1", true);
        let _ = may_write("n1", Path::new("C:\\a\\app.ts"));
        finish("n1", "Scrivi la pagina", Ok("> ⚙ Modifica · `app.ts`\n\n```modifica\n{}\n```\n\nPagina pronta."));
        let news = with("n2", |g| told(g, "n2", ""));
        assert!(news.contains("Pagina pronta.") && news.contains("app.ts") && news.contains("Scrivi la pagina") && !news.contains("```"));
        assert_eq!(with("n2", |g| told(g, "n2", "")), "");
        assert_eq!(with("n1", |g| told(g, "n1", "")), "", "never its own");
        closed("n1");
    }

    /// One test: `resume` looks at every group.
    #[test]
    fn the_first_goes_on_once_when_the_work_is_there() {
        pair("r1", "r2");
        started("r1", true);
        called("r1", "r2");
        assert_eq!(waited("r1", "", false), Ok(None), "still at work");
        assert!(waited("r1", "", true).unwrap().unwrap().contains("Ancora al lavoro"));
        assert!(waited("r1", "opencode", false).is_err());
        finish("r1", "Fai il sito", Ok("La mia parte è fatta."));
        assert!(resume().is_none(), "the other one still works");
        finish("r2", "Fai la grafica", Ok("Grafica fatta."));
        let (sid, text) = resume().expect("goes on");
        assert!(sid == "r1" && text.contains("Antigravity · grafica"));
        assert!(resume().is_none(), "once only");
        // Waited for within the turn: nothing left to wake it for.
        started("r1", false);
        called("r1", "r2");
        finish("r2", "Ancora", Ok("Fatto di nuovo."));
        assert!(waited("r1", "antigravity", false).unwrap().unwrap().contains("Fatto di nuovo."));
        finish("r1", "", Ok("ok"));
        assert!(resume().is_none());
        // «Ferma» on either of them: nobody goes on by itself.
        called("r1", "r2");
        finish("r2", "x", Err(&crate::stopped_text()));
        assert!(resume().is_none());
        called("r1", "r2");
        stopped("r1");
        finish("r2", "x", Ok("y"));
        assert!(resume().is_none());
        closed("r1");
    }

    #[test]
    fn calls_have_a_limit() {
        pair("c1", "c2");
        with("c1", |g| {
            assert_eq!(pane(g, "antigravity", "").unwrap().as_deref(), Some("c2"));
            assert_eq!(pane(g, "antigravity", "Grafica").unwrap().as_deref(), Some("c2"));
            assert!(pane(g, "antigravity", "test").unwrap().is_none(), "another role, another pane");
            assert!(pane(g, "subscription", "").unwrap().is_none(), "never the first one itself");
            g.mate("c2").unwrap().busy = true;
            assert!(pane(g, "antigravity", "").unwrap_err().contains("team_wait"));
            g.calls = MAX_CALLS;
            assert!(pane(g, "opencode", "").is_err());
        });
        started("c1", false);
        assert_eq!(with("c1", |g| g.calls), MAX_CALLS, "woken by another engine it does not start over");
        started("c1", true);
        assert_eq!(with("c1", |g| g.calls), 0);
        finish("c1", "", Ok(""));
        closed("c1");
    }

    #[test]
    fn helpers_know_their_piece() {
        let p = job_prompt("Leggi", "Un elenco", "Domanda");
        assert!(p.contains("sola lettura") && p.contains("Un elenco") && p.contains("Domanda"));
    }
}
