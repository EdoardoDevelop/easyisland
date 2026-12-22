// The Zammad integration: the agent's ticket overviews (assigned to me,
// unassigned and open, escalated) with their counts, and an alert when a new
// unassigned ticket comes in. It runs as a check through widgets.rs.
//
// The address (`zammad-url`, https://helpdesk.cliente.it) and the access token
// (`zammad-token`: Profile → Token di accesso, permission `ticket.agent`) live
// in the Credential Manager, like n8n's, never in settings.json.
//
// The counts come from /api/v1/ticket_overviews, the same list the agent sees
// on the left in Zammad, so it works with or without Elasticsearch. Overviews
// are matched by their `link`, which stays the same whatever the language.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;

use crate::widgets::{client, FieldValue, Widget, WidgetResult};
use crate::i18n::{t, tf};

const MY_ASSIGNED: &str = "my_assigned";
const UNASSIGNED: &str = "all_unassigned";
const ESCALATED: &str = "all_escalated";

/// Last unassigned count per widget: a rise means a new ticket came in. The
/// first check of a session only sets the baseline.
static LAST_UNASSIGNED: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);

/// The base address, without a trailing slash or a pasted `/#…` page.
fn base_url(url: &str) -> String {
    let u = url.trim();
    let u = u.split('#').next().unwrap_or(u);
    u.trim_end_matches('/').to_string()
}

/// (link → count) from the overview list; overviews without a count are skipped.
fn counts(list: &Value) -> HashMap<String, i64> {
    list.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|o| Some((o.get("link")?.as_str()?.to_string(), o.get("count")?.as_i64()?)))
                .collect()
        })
        .unwrap_or_default()
}

/// Titles of the newest tickets in an overview's data (`?view=<link>`), newest first.
fn newest_titles(data: &Value, max: usize) -> Vec<String> {
    titled(data).into_iter().take(max).map(|(_, t)| t).collect()
}

/// The tickets of an overview's data as (id, "#number title — who"), newest first.
fn titled(data: &Value) -> Vec<(i64, String)> {
    let Some(ids) = data.pointer("/index/tickets").and_then(Value::as_array) else { return Vec::new() };
    let tickets = data.pointer("/assets/Ticket");
    let mut list: Vec<(i64, String)> = ids
        .iter()
        .filter_map(|t| {
            let id = t.get("id")?.as_i64()?;
            let ticket = tickets?.get(id.to_string())?;
            let number = ticket.get("number").and_then(Value::as_str).unwrap_or("");
            let title = ticket.get("title").and_then(Value::as_str).unwrap_or(crate::i18n::t("(senza titolo)"));
            let title = if number.is_empty() { title.to_string() } else { format!("#{number} {title}") };
            // Who it is for, after " — ": the company, else the customer (RDM's
            // "Connessioni" on the ticket searches by it, src/views/integrations.ts).
            let who = client_of(data, ticket);
            Some((id, if who.is_empty() { title } else { format!("{title} — {who}") }))
        })
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0));
    list
}

/// The tickets assigned to me at the last check, per widget: the closed ones
/// go to the second brain (brain_watch.rs), the new ones get «Prepara»
/// (moments.rs, `ticket`). The first check of a session only sets the baseline.
static LAST_MINE: Mutex<Option<HashMap<String, Vec<(i64, String)>>>> = Mutex::new(None);

type Titled = Vec<(i64, String)>;

/// Tickets that (left, came into) «assigned to me» since the last check of this widget.
fn mine_changes(id: &str, now: Titled) -> (Titled, Titled) {
    let mut guard = LAST_MINE.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    let changes = match map.get(id) {
        Some(before) => (
            before.iter().filter(|(t, _)| !now.iter().any(|(n, _)| n == t)).cloned().collect(),
            now.iter().filter(|(n, _)| !before.iter().any(|(t, _)| t == n)).cloned().collect(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    map.insert(id.to_string(), now);
    changes
}

/// Is «Prepara» on for a ticket newly assigned to me (Impostazioni → Notifiche → Proposte).
fn wants_prepare() -> bool {
    crate::brain_watch::app()
        .and_then(|app| tauri::Manager::try_state::<crate::Shared>(app).map(|s| s.settings.lock().unwrap().moment_tickets))
        .unwrap_or(false)
}

/// A ticket that left my list: if Zammad says it is closed, its last
/// messages go to the second brain (what the problem was, how it was solved).
async fn closed_ticket(c: &reqwest::Client, base: &str, token: &str, id: i64, title: &str) {
    let Ok(ticket) = get_json(c, &format!("{base}/api/v1/tickets/{id}?expand=true"), token).await else { return };
    let state = ticket.get("state").and_then(Value::as_str).unwrap_or_default().to_lowercase();
    if !state.contains("closed") && !state.contains("chius") {
        return;
    }
    let Ok(articles) = get_json(c, &format!("{base}/api/v1/ticket_articles/by_ticket/{id}"), token).await else { return };
    crate::brain_watch::note(crate::brain_watch::Happened {
        kind: "ticket",
        title: tf("Ticket chiuso: {title}", &[("title", &title)]),
        text: ticket_story(&articles),
        link: format!("{base}/#ticket/zoom/{id}"),
    });
}

/// The ticket's messages, oldest first, without HTML: the first (the problem)
/// and the last ones (the solution), at most about 3000 characters.
fn ticket_story(articles: &Value) -> String {
    let list: Vec<String> = articles.as_array().into_iter().flatten()
        .filter_map(|a| {
            let body = a.get("body").and_then(Value::as_str)?;
            let html = a.get("content_type").and_then(Value::as_str).unwrap_or_default().contains("html");
            let text = if html { crate::brain::html_text(body) } else { body.trim().to_string() };
            let from = a.get("from").and_then(Value::as_str).unwrap_or_default();
            let note = if a.get("internal").and_then(Value::as_bool) == Some(true) { format!(" ({})", t("nota interna")) } else { String::new() };
            let text: String = text.chars().take(900).collect();
            (!text.trim().is_empty()).then(|| format!("{from}{note}: {text}"))
        })
        .collect();
    let picked: Vec<&String> = match list.len() {
        0..=4 => list.iter().collect(),
        n => list.first().into_iter().chain(list.get(n - 3..).into_iter().flatten()).collect(),
    };
    let story = picked.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n---\n");
    story.chars().take(3000).collect()
}

fn plural(n: i64, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// Level, summary and fields for the three counts.
fn describe(mine: i64, unassigned: i64, escalated: i64) -> (&'static str, String, Vec<FieldValue>) {
    let fields = vec![
        FieldValue { label: t("Assegnati a me").into(), value: mine.to_string() },
        FieldValue { label: t("Non assegnati").into(), value: unassigned.to_string() },
        FieldValue { label: t("In escalation").into(), value: escalated.to_string() },
    ];
    let mut parts = Vec::new();
    if escalated > 0 {
        parts.push(plural(escalated, t("ticket in escalation"), t("ticket in escalation")));
    }
    if unassigned > 0 {
        parts.push(plural(unassigned, t("non assegnato"), t("non assegnati")));
    }
    parts.push(plural(mine, t("assegnato a te"), t("assegnati a te")));
    let level = if escalated > 0 { "warn" } else { "ok" };
    (level, parts.join(" · "), fields)
}

/// A new unassigned ticket since the last check of this widget.
fn new_ticket_event(id: &str, unassigned: i64) -> Option<i64> {
    let mut guard = LAST_UNASSIGNED.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    let before = map.insert(id.to_string(), unassigned)?;
    (unassigned > before).then_some(unassigned - before)
}

async fn get_json(c: &reqwest::Client, url: &str, token: &str) -> Result<Value, String> {
    let resp = c
        .get(url)
        .header("Authorization", format!("Token token={token}"))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| if e.is_timeout() { t("Zammad non risponde (tempo scaduto)").to_string() } else { tf("Zammad non raggiungibile: {e}", &[("e", &e)]) })?;
    match resp.status().as_u16() {
        200..=299 => resp.json().await.map_err(|_| t("Risposta di Zammad non leggibile").to_string()),
        401 => Err(t("Token non valido o scaduto (401)").into()),
        403 => Err(t("Il token non ha il permesso ticket.agent (403)").into()),
        404 => Err(t("Indirizzo di Zammad non trovato (404)").into()),
        code => Err(format!("Zammad: HTTP {code}")),
    }
}

/// The ticket's organization name, else its customer's name, from the assets.
fn client_of(data: &Value, ticket: &Value) -> String {
    let asset = |kind: &str, key: &str| -> Option<&Value> {
        let id = ticket.get(key)?.as_i64()?;
        data.pointer(&format!("/assets/{kind}/{id}"))
    };
    if let Some(name) = asset("Organization", "organization_id").and_then(|o| o.get("name")?.as_str()) {
        return name.trim().to_string();
    }
    asset("User", "customer_id")
        .map(|u| {
            let f = u.get("firstname").and_then(Value::as_str).unwrap_or("");
            let l = u.get("lastname").and_then(Value::as_str).unwrap_or("");
            format!("{f} {l}").trim().to_string()
        })
        .unwrap_or_default()
}

/// A ticket found from the island's field at the top (src/views/search.ts).
#[derive(serde::Serialize)]
pub struct TicketHit {
    /// "#12345 Titolo — Cliente", as in the card.
    pub title: String,
    pub url: String,
}

/// /api/v1/tickets/search, always as `{tickets: [ids], assets}`.
async fn search_tickets(c: &reqwest::Client, base: &str, token: &str, query: &str, limit: usize) -> Result<Value, String> {
    let url = reqwest::Url::parse_with_params(&format!("{base}/api/v1/tickets/search"), &[("query", query), ("limit", &limit.to_string()), ("full", "true")])
        .map_err(|e| e.to_string())?;
    Ok(found_shape(get_json(c, url.as_str(), token).await?))
}

/// The search answers in three shapes: `{tickets: [ids], assets}` (older
/// Zammad), `{record_ids, assets}` (newer, with full=true) and a plain list of
/// tickets (newer, without). Until 22 Dec 2026 only the first was read, and on
/// a newer Zammad the search found nothing, without an error.
fn found_shape(data: Value) -> Value {
    if let Value::Array(list) = &data {
        let ids: Vec<Value> = list.iter().filter_map(|t| t.get("id").cloned()).collect();
        let assets: serde_json::Map<String, Value> = list.iter().filter_map(|t| Some((t.get("id")?.to_string(), t.clone()))).collect();
        return serde_json::json!({ "tickets": ids, "assets": { "Ticket": assets } });
    }
    match data {
        Value::Object(mut o) if !o.contains_key("tickets") => {
            if let Some(ids) = o.remove("record_ids") {
                o.insert("tickets".into(), ids);
            }
            Value::Object(o)
        }
        other => other,
    }
}

/// The tickets Zammad finds for `query` (number, title, customer…), newest
/// first. /api/v1/tickets/search works without Elasticsearch too, on fewer
/// fields (title and number).
pub async fn search(query: &str, max: usize) -> Result<Vec<TicketHit>, String> {
    let base = base_url(&crate::secrets::get("zammad-url").unwrap_or_default());
    if !base.starts_with("https://") && !base.starts_with("http://") {
        return Ok(Vec::new());
    }
    let Some(token) = crate::secrets::get("zammad-token") else { return Ok(Vec::new()) };
    let Some(c) = client() else { return Ok(Vec::new()) };
    let data = search_tickets(&c, &base, token.trim(), query, max).await?;
    Ok(tickets_found(&data, &base, max))
}

/// The search's answer ({tickets: [ids], assets}) as hits, in Zammad's order.
fn tickets_found(data: &Value, base: &str, max: usize) -> Vec<TicketHit> {
    let Some(ids) = data.get("tickets").and_then(Value::as_array) else { return Vec::new() };
    ids.iter()
        .filter_map(|id| {
            let id = id.as_i64()?;
            let ticket = data.pointer(&format!("/assets/Ticket/{id}"))?;
            let number = ticket.get("number").and_then(Value::as_str).unwrap_or("");
            let title = ticket.get("title").and_then(Value::as_str).unwrap_or(t("(senza titolo)"));
            let mut text = if number.is_empty() { title.to_string() } else { format!("#{number} {title}") };
            let who = client_of(data, ticket);
            if !who.is_empty() {
                text = format!("{text} — {who}");
            }
            Some(TicketHit { title: text, url: format!("{base}/#ticket/zoom/{id}") })
        })
        .take(max)
        .collect()
}

// ── «Prepara» ─────────────────────────────────────────────────────────────────
// A ticket of mine, before answering (asked by Edoardo on 31 October 2026):
// what the memory knows of the customer, how similar tickets were solved, and
// the question for a draft reply. Everything is read here, so any engine of
// the chat can answer; nothing is sent to Zammad.

/// What the chat gets: the context (shown as attached) and the question.
#[derive(serde::Serialize)]
pub struct TicketPrep {
    pub label: String,
    pub context: String,
    pub question: String,
}

/// Words that say nothing about what a ticket is about.
const GENERIC: &[&str] = &[
    "problema", "problemi", "richiesta", "assistenza", "supporto", "urgente", "ticket", "info", "informazioni", "aiuto",
    "della", "delle", "dello", "degli", "nella", "nelle", "sulla", "dalla", "come", "dopo", "prima", "sono", "questo",
    "questa", "quando", "anche", "ancora", "funziona", "riesco", "please", "issue", "request", "help", "with", "from",
];

/// The words of a title to look for similar tickets: the longest 3 that say something.
fn keywords(title: &str) -> Vec<String> {
    let mut words: Vec<String> = title
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| c.is_ascii_digit()) && !GENERIC.contains(&w.as_str()))
        .collect();
    // Stable: equally long words keep the title's order.
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    let mut out: Vec<String> = Vec::new();
    for w in words {
        if !out.contains(&w) && out.len() < 3 {
            out.push(w);
        }
    }
    out
}

/// Ids found by more keywords first, then the newest; never `skip`.
fn rank_similar(found: &[Vec<i64>], skip: i64, max: usize) -> Vec<i64> {
    let mut score: HashMap<i64, usize> = HashMap::new();
    for ids in found {
        for id in ids {
            if *id != skip {
                *score.entry(*id).or_default() += 1;
            }
        }
    }
    let mut list: Vec<(i64, usize)> = score.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    list.into_iter().take(max).map(|(id, _)| id).collect()
}

/// "#number title — who" of an expanded ticket (?expand=true).
fn expanded_title(ticket: &Value) -> String {
    let s = |k: &str| ticket.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let title = if s("title").is_empty() { t("(senza titolo)").to_string() } else { s("title") };
    let head = if s("number").is_empty() { title } else { format!("#{} {title}", s("number")) };
    let who = if !s("organization").is_empty() { s("organization") } else { s("customer") };
    if who.is_empty() || who.contains('@') { head } else { format!("{head} — {who}") }
}

fn closed_state(ticket: &Value) -> bool {
    let state = ticket.get("state").and_then(Value::as_str).unwrap_or_default().to_lowercase();
    state.contains("closed") || state.contains("chius")
}

/// How many messages ticket `id` has, whether it is closed, and "#number
/// title — who": the advice follows it with this (ticket_advice.rs).
pub async fn stamp(id: i64) -> Result<(u64, bool, String), String> {
    let z = Conn::open()?;
    let ticket = get_json(&z.c, &format!("{}/api/v1/tickets/{id}?expand=true", z.base), &z.token).await?;
    let articles = ticket.get("article_count").and_then(Value::as_u64).unwrap_or(0);
    Ok((articles, closed_state(&ticket), expanded_title(&ticket)))
}

/// «Prepara» on ticket `id`.
pub async fn prepare(id: i64) -> Result<TicketPrep, String> {
    let z = Conn::open()?;
    let (c, base, token) = (&z.c, z.base.as_str(), z.token.as_str());

    let ticket = get_json(&c, &format!("{base}/api/v1/tickets/{id}?expand=true"), token).await?;
    let articles = get_json(&c, &format!("{base}/api/v1/ticket_articles/by_ticket/{id}"), token).await.unwrap_or(Value::Null);
    let title = expanded_title(&ticket);
    let mut parts = vec![format!("{title}\n{base}/#ticket/zoom/{id}\n\n{}", ticket_story(&articles))];

    // The customer in the memory: the organization, else the customer's name.
    let who = ["organization", "customer"].iter().filter_map(|k| ticket.get(*k).and_then(Value::as_str)).find_map(crate::brain::page_named);
    if let Some(page) = who.as_deref() {
        if let Some(text) = crate::brain::page_text(page, 2500) {
            parts.push(format!("{}\n{text}", tf("Memoria, pagina «{page}»:", &[("page", &page)])));
        }
    }

    // Similar tickets: Zammad's search on each keyword (title and number
    // without Elasticsearch), the closed ones first, with how they ended.
    let raw_title = ticket.get("title").and_then(Value::as_str).unwrap_or_default();
    let mut found = Vec::new();
    for w in keywords(raw_title) {
        if let Ok(data) = search_tickets(&c, &base, token, &w, 10).await {
            found.push(data.get("tickets").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default());
        }
    }
    let mut similar: Vec<(bool, i64, Value)> = Vec::new();
    for other in rank_similar(&found, id, 6) {
        if let Ok(o) = get_json(&c, &format!("{base}/api/v1/tickets/{other}?expand=true"), token).await {
            similar.push((closed_state(&o), other, o));
        }
    }
    similar.sort_by_key(|(closed, _, _)| !*closed);
    let mut lines = Vec::new();
    for (n, (closed, other, o)) in similar.into_iter().take(3).enumerate() {
        let story = match get_json(&c, &format!("{base}/api/v1/ticket_articles/by_ticket/{other}"), token).await {
            Ok(a) => ticket_story(&a).chars().take(1500).collect::<String>(),
            Err(_) => String::new(),
        };
        let state = if closed { t("chiuso") } else { t("aperto") };
        lines.push(format!("{}. {} ({state}, {base}/#ticket/zoom/{other})\n{story}", n + 1, expanded_title(&o)));
    }
    if !lines.is_empty() {
        parts.push(format!("{}\n{}", t("Ticket simili:"), lines.join("\n\n")));
    }

    // The same customer's other tickets (9 Dec 2026: the same problem came
    // back from one person, and nothing told the chat).
    if let Some(customer) = ticket.get("customer_id").and_then(Value::as_i64) {
        let others: Vec<i64> = customer_tickets(&z, customer).await.into_iter().filter(|o| *o != id).collect();
        let lines = ticket_lines(&z, others, 8).await;
        if !lines.is_empty() {
            parts.push(format!("{}\n{}", t("Altri ticket dello stesso cliente (leggili con ticket_read se servono):"), lines.join("\n")));
        }
    }

    let context: String = parts.join("\n\n").chars().take(12_000).collect();
    let question = match who {
        Some(_) => t("Ho questo ticket da gestire (i dati sono allegati). Dimmi in breve: cosa sappiamo del cliente, come si sono risolti i ticket simili e cosa proverei per primo. Poi scrivi una bozza di risposta al cliente, breve e cordiale, nella sua lingua. Non inviare niente."),
        None => t("Ho questo ticket da gestire (i dati sono allegati). Cerca il cliente nella memoria con memory_search. Dimmi in breve cosa sappiamo di lui, come si sono risolti i ticket simili e cosa proverei per primo. Poi scrivi una bozza di risposta al cliente, breve e cordiale, nella sua lingua. Non inviare niente."),
    };
    Ok(TicketPrep { label: title, context, question: question.to_string() })
}

// ── The card: tickets, their conversation, a reply, owner, state, priority ───
// Asked by Edoardo on 4 November 2026: work a ticket without opening Zammad.
// The lists are the agent's overviews (no Elasticsearch needed); a ticket is
// `?all=true` (raw ids, users, group, the owners allowed per group in
// `form_meta`) plus its articles. Writing: an internal note, or a reply by
// email to the customer (the card asks a second click); state, owner and
// priority are Zammad's selects, saved at once.

/// Address, token and HTTP client, or what to set in the settings.
struct Conn {
    c: reqwest::Client,
    base: String,
    token: String,
}

impl Conn {
    fn open() -> Result<Conn, String> {
        let base = base_url(&crate::secrets::get("zammad-url").unwrap_or_default());
        if !base.starts_with("https://") && !base.starts_with("http://") {
            return Err(t("Scrivi l'indirizzo di Zammad (https://…) in Impostazioni → Integrazioni").into());
        }
        let token = crate::secrets::get("zammad-token").ok_or_else(|| t("Incolla il token di accesso in Impostazioni → Integrazioni → Zammad").to_string())?;
        let c = client().ok_or_else(|| t("HTTP non disponibile").to_string())?;
        Ok(Conn { c, base, token: token.trim().to_string() })
    }

    async fn get(&self, path: &str) -> Result<Value, String> {
        get_json(&self.c, &format!("{}{path}", self.base), &self.token).await
    }

    /// A PUT or POST with a JSON body; Zammad's own message when it refuses.
    async fn send(&self, method: reqwest::Method, path: &str, body: &Value) -> Result<Value, String> {
        let resp = self
            .c
            .request(method, format!("{}{path}", self.base))
            .header("Authorization", format!("Token token={}", self.token))
            .header("Accept", "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| if e.is_timeout() { t("Zammad non risponde (tempo scaduto)").to_string() } else { tf("Zammad non raggiungibile: {e}", &[("e", &e)]) })?;
        let status = resp.status().as_u16();
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            return Ok(v);
        }
        Err(refusal(status, &v))
    }
}

/// Why Zammad refused a change: its `error_human`/`error`, else the status.
fn refusal(status: u16, v: &Value) -> String {
    let msg = ["error_human", "error"].iter().find_map(|k| v.get(*k).and_then(Value::as_str)).unwrap_or_default().trim();
    match status {
        401 => t("Token non valido o scaduto (401)").into(),
        403 if msg.is_empty() => t("Zammad non permette questa modifica a questo utente (403)").into(),
        _ if !msg.is_empty() => tf("Zammad: {e}", &[("e", &msg)]),
        code => format!("Zammad: HTTP {code}"),
    }
}

/// One choice of a select (a state, a priority, an agent).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Opt {
    pub id: i64,
    pub name: String,
    /// A state's kind: new, open, pending, closed (`state_kind`); empty otherwise.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
}

/// States, priorities and who I am, read once every 10 minutes.
#[derive(Clone)]
struct Meta {
    base: String,
    at: std::time::Instant,
    states: Vec<Opt>,
    priorities: Vec<Opt>,
    me: i64,
}

static META: Mutex<Option<Meta>> = Mutex::new(None);

async fn meta(z: &Conn) -> Meta {
    if let Some(m) = META.lock().unwrap().as_ref().filter(|m| m.base == z.base && m.at.elapsed().as_secs() < 600) {
        return m.clone();
    }
    let states = z.get("/api/v1/ticket_states?expand=true").await.map(|v| options(&v, true)).unwrap_or_default();
    let priorities = z.get("/api/v1/ticket_priorities").await.map(|v| options(&v, false)).unwrap_or_default();
    let me = z.get("/api/v1/users/me").await.ok().and_then(|v| v.get("id")?.as_i64()).unwrap_or(0);
    let m = Meta { base: z.base.clone(), at: std::time::Instant::now(), states, priorities, me };
    if !m.states.is_empty() {
        *META.lock().unwrap() = Some(m.clone());
    }
    m
}

/// The active records of a list as options; for states, with their kind.
fn options(list: &Value, states: bool) -> Vec<Opt> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter(|o| o.get("active").and_then(Value::as_bool) != Some(false))
        .filter_map(|o| {
            let name = o.get("name")?.as_str()?.to_string();
            let kind = if states {
                // `state_type` with ?expand=true; the name when it is missing.
                state_kind(o.get("state_type").and_then(Value::as_str).unwrap_or(&name)).to_string()
            } else {
                String::new()
            };
            Some(Opt { id: o.get("id")?.as_i64()?, name, kind })
        })
        .collect()
}

/// Zammad's state type as new, open, pending, closed, or hidden (merged, removed).
fn state_kind(kind: &str) -> &'static str {
    let k = kind.to_lowercase();
    if k.starts_with("pending") || k.contains("attesa") {
        "pending"
    } else if k == "new" || k == "nuovo" {
        "new"
    } else if k.contains("closed") || k.contains("chius") {
        "closed"
    } else if k == "merged" || k == "removed" || k.contains("unit") {
        "hidden"
    } else {
        "open"
    }
}

/// A user of the assets by id: "Nome Cognome", else the email or login.
fn person(data: &Value, id: Option<i64>) -> String {
    let Some(u) = id.and_then(|id| data.pointer(&format!("/assets/User/{id}"))) else { return String::new() };
    user_name(u)
}

fn user_name(u: &Value) -> String {
    let s = |k: &str| u.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let full = format!("{} {}", s("firstname"), s("lastname")).trim().to_string();
    if !full.is_empty() && full != "-" {
        full
    } else if !s("email").is_empty() {
        s("email")
    } else {
        s("login")
    }
}

/// An overview of the agent (left in Zammad) with its count.
#[derive(serde::Serialize)]
pub struct OverviewTab {
    pub link: String,
    pub name: String,
    pub count: i64,
}

/// A ticket in a list of the card.
#[derive(Debug, serde::Serialize)]
pub struct TicketRow {
    pub id: i64,
    pub number: String,
    pub title: String,
    /// The company, else the customer.
    pub who: String,
    pub customer: String,
    pub group: String,
    pub state: String,
    pub kind: String,
    pub priority: String,
    pub priority_id: i64,
    /// Empty when nobody has it (owner 1 in Zammad).
    pub owner: String,
    pub owner_id: i64,
    pub created: String,
    pub updated: String,
    /// When the SLA runs out (empty = none); the card says «In ritardo» once past, for new and open tickets.
    pub escalation_at: String,
    pub articles: i64,
    pub url: String,
}

#[derive(serde::Serialize)]
pub struct TicketList {
    pub overviews: Vec<OverviewTab>,
    pub view: String,
    pub tickets: Vec<TicketRow>,
    pub me: i64,
}

fn name_of(list: &[Opt], id: i64) -> String {
    list.iter().find(|o| o.id == id).map(|o| o.name.clone()).unwrap_or_default()
}

/// The tickets of an overview (`index.tickets`) or of a search (`tickets`), in Zammad's order.
fn rows(data: &Value, base: &str, states: &[Opt], priorities: &[Opt]) -> Vec<TicketRow> {
    let Some(ids) = data.pointer("/index/tickets").or_else(|| data.get("tickets")).and_then(Value::as_array) else { return Vec::new() };
    ids.iter()
        .filter_map(|x| {
            let id = x.get("id").and_then(Value::as_i64).or_else(|| x.as_i64())?;
            let tk = data.pointer(&format!("/assets/Ticket/{id}"))?;
            let n = |k: &str| tk.get(k).and_then(Value::as_i64).unwrap_or(0);
            let s = |k: &str| tk.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let state = states.iter().find(|o| o.id == n("state_id"));
            let owner_id = n("owner_id");
            Some(TicketRow {
                id,
                number: s("number"),
                title: if s("title").is_empty() { t("(senza titolo)").to_string() } else { s("title") },
                who: client_of(data, tk),
                customer: person(data, tk.get("customer_id").and_then(Value::as_i64)),
                group: data.pointer(&format!("/assets/Group/{}/name", n("group_id"))).and_then(Value::as_str).unwrap_or_default().to_string(),
                state: state.map(|o| o.name.clone()).unwrap_or_default(),
                kind: state.map(|o| o.kind.clone()).unwrap_or_else(|| "open".into()),
                priority: name_of(priorities, n("priority_id")),
                priority_id: n("priority_id"),
                owner: if owner_id > 1 { person(data, Some(owner_id)) } else { String::new() },
                owner_id,
                created: s("created_at"),
                updated: s("updated_at"),
                escalation_at: s("escalation_at"),
                articles: n("article_count"),
                url: format!("{base}/#ticket/zoom/{id}"),
            })
        })
        .collect()
}

/// The overviews with their counts, and the tickets of `view` (else «assigned to me», else the first).
pub async fn tickets(view: Option<String>) -> Result<TicketList, String> {
    let z = Conn::open()?;
    let list = z.get("/api/v1/ticket_overviews").await?;
    let overviews: Vec<OverviewTab> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|o| Some(OverviewTab {
            link: o.get("link")?.as_str()?.to_string(),
            name: o.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
            count: o.get("count").and_then(Value::as_i64).unwrap_or(0),
        }))
        .collect();
    if overviews.is_empty() {
        return Err(t("Nessuna vista dei ticket: l'utente del token è un agente?").into());
    }
    let has = |l: &str| overviews.iter().any(|o| o.link == l);
    let view = match view {
        Some(v) if has(&v) => v,
        _ if has(MY_ASSIGNED) => MY_ASSIGNED.to_string(),
        _ => overviews[0].link.clone(),
    };
    let m = meta(&z).await;
    let url = reqwest::Url::parse_with_params(&format!("{}/api/v1/ticket_overviews", z.base), &[("view", view.as_str())]).map_err(|e| e.to_string())?;
    let data = get_json(&z.c, url.as_str(), &z.token).await?;
    Ok(TicketList { tickets: rows(&data, &z.base, &m.states, &m.priorities), overviews, view, me: m.me })
}

/// The card's search: number, title and (with Elasticsearch) text, customer, company. At most 50.
pub async fn find(query: &str) -> Result<Vec<TicketRow>, String> {
    let q: String = query.trim().chars().take(120).collect();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let z = Conn::open()?;
    let m = meta(&z).await;
    let data = search_tickets(&z.c, &z.base, &z.token, &q, 50).await?;
    Ok(rows(&data, &z.base, &m.states, &m.priorities))
}

/// A file of a message. `inline`: an image shown inside the text (a
/// `[[img:ID]]` line of `text`), not listed again under it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Attachment {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub mime: String,
    pub inline: bool,
}

/// A message of the ticket.
#[derive(Debug, serde::Serialize)]
pub struct Article {
    pub id: i64,
    pub from: String,
    pub to: String,
    pub cc: String,
    /// Every file, images in the text included (`inline`).
    pub attachments: Vec<Attachment>,
    /// Customer, Agent or System.
    pub sender: String,
    /// email, note, phone, web…
    pub kind: String,
    pub internal: bool,
    pub at: String,
    pub subject: String,
    pub text: String,
    pub files: Vec<String>,
    /// Minutes accounted with this message (Zammad's time_unit).
    pub time_unit: Option<f64>,
}

#[derive(serde::Serialize)]
pub struct TicketDetail {
    pub id: i64,
    pub number: String,
    pub title: String,
    pub url: String,
    pub customer: String,
    pub customer_id: i64,
    pub customer_email: String,
    pub customer_phone: String,
    pub org: String,
    /// Zammad's tags of the ticket.
    pub tags: Vec<String>,
    pub group: String,
    pub group_id: i64,
    /// The groups it can move to (`form_meta`, else every group).
    pub groups: Vec<Opt>,
    /// new, open, pending, closed, hidden.
    pub kind: String,
    /// When the SLA runs out (empty = none).
    pub escalation_at: String,
    /// Minutes accounted in all.
    pub time_unit: f64,
    pub state_id: i64,
    pub priority_id: i64,
    pub owner_id: i64,
    pub created: String,
    pub updated: String,
    pub pending: String,
    pub states: Vec<Opt>,
    pub priorities: Vec<Opt>,
    pub owners: Vec<Opt>,
    pub articles: Vec<Article>,
    pub me: i64,
    /// Where a reply by email goes: the customer's last address, else theirs.
    pub reply_to: String,
    /// «Rispondi a tutti»: the other addresses of the customer's last email.
    pub reply_all: Vec<String>,
    /// The Message-ID of the customer's last email.
    pub in_reply_to: String,
}

/// The articles (by_ticket?expand=true) as the card's messages, oldest first.
fn articles(list: &Value) -> Vec<Article> {
    let mut out: Vec<Article> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
            let body = s("body");
            let raw_files: Vec<Value> = a.get("attachments").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut attachments: Vec<Attachment> = raw_files.iter().filter_map(attachment_of).collect();
            let text = if s("content_type").contains("html") {
                crate::brain::html_text(&images_as_marks(&body, &raw_files, &mut attachments))
            } else {
                body
            };
            let files = attachments.iter().filter(|f| !f.inline).map(|f| f.name.clone()).collect();
            Some(Article {
                id: a.get("id")?.as_i64()?,
                from: s("from"),
                to: s("to"),
                cc: s("cc"),
                attachments,
                sender: s("sender"),
                kind: s("type"),
                internal: a.get("internal").and_then(Value::as_bool) == Some(true),
                at: s("created_at"),
                subject: s("subject"),
                text: text.chars().take(20_000).collect(),
                files,
                time_unit: number(a.get("time_unit")).filter(|t| *t > 0.0),
            })
        })
        .collect();
    out.sort_by_key(|a| a.id);
    out
}

/// One file of an article as Zammad lists it.
fn attachment_of(f: &Value) -> Option<Attachment> {
    let pref = |k: &str| f.pointer(&format!("/preferences/{k}")).and_then(Value::as_str).unwrap_or_default().to_string();
    let mime = [pref("Content-Type"), pref("Mime-Type")].into_iter().find(|m| !m.is_empty()).unwrap_or_default();
    Some(Attachment {
        id: f.get("id")?.as_i64()?,
        name: f.get("filename").and_then(Value::as_str).unwrap_or("file").to_string(),
        size: f.get("size").and_then(|s| s.as_i64().or_else(|| s.as_str()?.parse().ok())).unwrap_or(0),
        mime: mime.split(';').next().unwrap_or_default().trim().to_lowercase(),
        inline: false,
    })
}

/// The `src` of an `<img …>` tag (lower-cased tag in `low`, original in `tag`).
fn img_src(tag: &str) -> String {
    let low = tag.to_lowercase();
    let Some(at) = low.find("src=") else { return String::new() };
    let rest = tag.get(at + 4..).unwrap_or_default();
    let (quote, rest) = match rest.chars().next() {
        Some(q @ ('"' | '\'')) => (Some(q), rest.get(1..).unwrap_or_default()),
        _ => (None, rest),
    };
    let end = match quote {
        Some(q) => rest.find(q),
        None => rest.find(|c: char| c.is_whitespace() || c == '>'),
    }
    .unwrap_or(rest.len());
    rest.get(..end).unwrap_or_default().trim().replace("&amp;", "&")
}

/// The article's HTML with each image replaced by a line `[[img:ID]]` (its
/// attachment, marked inline) or «[immagine]» when it is not one of its files
/// (a remote image is never loaded: it would tell the sender the mail was read).
fn images_as_marks(html: &str, raw_files: &[Value], files: &mut [Attachment]) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let low = rest.to_lowercase();
        let Some(start) = low.find("<img") else { break };
        let end = low.get(start..).and_then(|s| s.find('>')).map(|e| start + e + 1).unwrap_or(rest.len());
        out.push_str(rest.get(..start).unwrap_or_default());
        let src = img_src(rest.get(start..end).unwrap_or_default());
        let id = if let Some(cid) = src.strip_prefix("cid:") {
            raw_files.iter().find_map(|f| {
                let c = f.pointer("/preferences/Content-ID").and_then(Value::as_str)?.trim().trim_matches(['<', '>']);
                (c == cid.trim()).then(|| f.get("id")?.as_i64()).flatten()
            })
        } else if src.contains("/ticket_attachment/") {
            src.split('?').next().unwrap_or_default().rsplit('/').next().and_then(|s| s.parse::<i64>().ok())
        } else {
            None
        };
        match id.and_then(|id| files.iter_mut().find(|f| f.id == id)) {
            Some(f) => {
                f.inline = true;
                out.push_str(&format!("<br>[[img:{}]]<br>", f.id));
            }
            None => out.push_str(&format!("<br>{}<br>", t("[immagine]"))),
        }
        rest = rest.get(end..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// A file of an article, read with the token: (mime, bytes). At most MAX_FILE.
async fn attachment_bytes(ticket: i64, article: i64, id: i64) -> Result<(String, Vec<u8>), String> {
    const MAX_FILE: usize = 25 * 1024 * 1024;
    let z = Conn::open()?;
    let resp = z
        .c
        .get(format!("{}/api/v1/ticket_attachment/{ticket}/{article}/{id}", z.base))
        .header("Authorization", format!("Token token={}", z.token))
        .send()
        .await
        .map_err(|e| tf("Zammad non raggiungibile: {e}", &[("e", &e)]))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(tf("Zammad ha risposto {s}", &[("s", &status.to_string())]));
    }
    let mime = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default()
        .split(';').next().unwrap_or_default().trim().to_lowercase();
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FILE {
        return Err(t("File troppo grande: aprilo in Zammad").into());
    }
    Ok((mime, bytes.to_vec()))
}

/// An image of a message, to show it in the card: a data: address.
pub async fn image(ticket: i64, article: i64, id: i64) -> Result<String, String> {
    let (mime, bytes) = attachment_bytes(ticket, article, id).await?;
    // Only raster images: an SVG can carry scripts.
    if !["image/png", "image/jpeg", "image/jpg", "image/gif", "image/webp", "image/bmp"].contains(&mime.as_str()) {
        return Err(t("Non è un'immagine").into());
    }
    Ok(format!("data:{mime};base64,{}", crate::claude::base64_for(&bytes)))
}

/// «Scarica» on a file: a copy in Downloads, shown selected in Explorer (never run).
pub async fn save_attachment(ticket: i64, article: i64, id: i64, name: &str) -> Result<String, String> {
    let (_, bytes) = attachment_bytes(ticket, article, id).await?;
    let dir = crate::downloads::downloads_dir().ok_or_else(|| t("Cartella Download non trovata.").to_string())?;
    let path = std::path::Path::new(name);
    let ext = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    // safe_name gives the name without its extension.
    let ext: String = ext.chars().filter(|c| c.is_ascii_alphanumeric()).take(10).collect();
    let stem = crate::custom::safe_name(name, &ext);
    let stem = if stem.trim().is_empty() { format!("allegato-{id}") } else { stem };
    let dot = if ext.is_empty() { String::new() } else { format!(".{ext}") };
    let first = dir.join(format!("{stem}{dot}"));
    let to = if first.exists() {
        (2..1000).map(|n| dir.join(format!("{stem} ({n}){dot}"))).find(|p| !p.exists()).unwrap_or(first)
    } else {
        first
    };
    std::fs::write(&to, &bytes).map_err(|e| tf("Salvataggio non riuscito: {e}", &[("e", &e.to_string())]))?;
    let _ = crate::reveal_in_explorer(&to);
    Ok(to.to_string_lossy().into_owned())
}

/// The address of a reply by email: the customer's last message (reply-to, else from).
fn reply_address(list: &[Article], raw: &Value) -> String {
    let from_raw = |id: i64, k: &str| -> String {
        raw.as_array().into_iter().flatten()
            .find(|a| a.get("id").and_then(Value::as_i64) == Some(id))
            .and_then(|a| a.get(k)?.as_str())
            .unwrap_or_default().trim().to_string()
    };
    list.iter()
        .rev()
        .filter(|a| a.sender == "Customer" && !a.internal)
        .map(|a| {
            let r = from_raw(a.id, "reply_to");
            if r.is_empty() { a.from.clone() } else { r }
        })
        .find(|x| x.contains('@'))
        .unwrap_or_default()
}

/// The bare addresses in a list like `Anna <anna@x.it>, b@y.it`, lower case.
fn emails_in(list: &str) -> Vec<String> {
    list.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | ',' | ';' | '"' | '\'' | '(' | ')'))
        .filter(|w| w.split_once('@').is_some_and(|(who, host)| !who.is_empty() && host.contains('.') && !host.contains('@')))
        .map(str::to_lowercase)
        .collect()
}

/// «Rispondi a tutti»: who else was in the customer's last email, without the
/// address the reply goes to, our mailboxes and what we wrote from.
fn others_in_mail(list: &[Article], to: &str, own: &[String]) -> Vec<String> {
    let Some(last) = list.iter().rev().find(|a| a.sender == "Customer" && !a.internal && a.kind == "email") else { return Vec::new() };
    let mut skip = emails_in(to);
    skip.extend(own.iter().cloned());
    for a in list.iter().filter(|a| a.sender == "Agent") {
        skip.extend(emails_in(&a.from));
    }
    let mut out: Vec<String> = Vec::new();
    for x in [&last.from, &last.to, &last.cc].into_iter().flat_map(|l| emails_in(l)) {
        if !skip.contains(&x) && !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// The Message-ID of the customer's last email: the reply stays in the same thread of their mail program.
fn last_message_id(raw: &Value) -> String {
    raw.as_array()
        .into_iter()
        .flatten()
        .filter(|a| a.get("sender").and_then(Value::as_str) == Some("Customer") && a.get("internal").and_then(Value::as_bool) != Some(true))
        .filter_map(|a| Some((a.get("id")?.as_i64()?, a.get("message_id")?.as_str()?.trim())))
        .filter(|(_, m)| !m.is_empty())
        .max_by_key(|(id, _)| *id)
        .map(|(_, m)| m.to_string())
        .unwrap_or_default()
}

/// The agents who can own a ticket of `group`: Zammad's `form_meta` of `?all=true`.
fn owners_allowed(all: &Value, group: i64) -> Vec<i64> {
    all.pointer(&format!("/form_meta/dependencies/group_id/{group}/owner_id"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_i64().or_else(|| x.as_str()?.parse().ok()))
        .filter(|id| *id > 1)
        .collect()
}

/// The states this ticket can take: `form_meta`'s filter, else every visible one.
fn states_allowed(all: &Value, states: &[Opt], current: i64) -> Vec<Opt> {
    let filter: Vec<i64> = all
        .pointer("/form_meta/filter/state_id")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_i64().or_else(|| x.as_str()?.parse().ok()))
        .collect();
    states
        .iter()
        .filter(|o| o.id == current || if filter.is_empty() { o.kind != "hidden" } else { filter.contains(&o.id) })
        .cloned()
        .collect()
}

pub async fn ticket(id: i64) -> Result<TicketDetail, String> {
    let z = Conn::open()?;
    let all = z.get(&format!("/api/v1/tickets/{id}?all=true")).await?;
    let tk = all.pointer(&format!("/assets/Ticket/{id}")).cloned().ok_or_else(|| t("Ticket non trovato").to_string())?;
    let n = |k: &str| tk.get(k).and_then(Value::as_i64).unwrap_or(0);
    let s = |k: &str| tk.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let m = meta(&z).await;
    let raw = z.get(&format!("/api/v1/ticket_articles/by_ticket/{id}?expand=true")).await.unwrap_or(Value::Null);
    let list = articles(&raw);

    // Who can own it: the group's agents, else every active agent, with me and the owner there.
    let group = n("group_id");
    let mut owner_ids = owners_allowed(&all, group);
    let mut owners: Vec<Opt> = owner_ids.iter().map(|uid| Opt { id: *uid, name: person(&all, Some(*uid)), kind: String::new() }).collect();
    if owners.is_empty() || owners.iter().any(|o| o.name.is_empty()) {
        let url = reqwest::Url::parse_with_params(&format!("{}/api/v1/users/search", z.base), &[("query", "*"), ("limit", "200"), ("role_ids[]", "2")]).map_err(|e| e.to_string())?;
        if let Ok(found) = get_json(&z.c, url.as_str(), &z.token).await {
            let agents: Vec<Opt> = found.as_array().into_iter().flatten()
                .filter(|u| u.get("active").and_then(Value::as_bool) != Some(false))
                .filter_map(|u| Some(Opt { id: u.get("id")?.as_i64()?, name: user_name(u), kind: String::new() }))
                .filter(|o| o.id > 1)
                .collect();
            if owner_ids.is_empty() {
                owners = agents;
            } else {
                for o in owners.iter_mut().filter(|o| o.name.is_empty()) {
                    o.name = name_of(&agents, o.id);
                }
            }
        }
    }
    owner_ids = owners.iter().map(|o| o.id).collect();
    for uid in [n("owner_id"), m.me] {
        if uid > 1 && !owner_ids.contains(&uid) {
            let name = person(&all, Some(uid));
            owners.push(Opt { id: uid, name: if name.is_empty() { format!("#{uid}") } else { name }, kind: String::new() });
        }
    }
    for o in owners.iter_mut().filter(|o| o.name.is_empty()) {
        o.name = format!("#{}", o.id);
    }
    owners.sort_by_key(|o| o.name.to_lowercase());
    owners.insert(0, Opt { id: 1, name: t("— nessuno —").into(), kind: String::new() });

    let customer_id = tk.get("customer_id").and_then(Value::as_i64);
    let mut reply_to = reply_address(&list, &raw);
    if reply_to.is_empty() {
        reply_to = customer_id
            .and_then(|c| all.pointer(&format!("/assets/User/{c}/email"))?.as_str().map(str::to_string))
            .unwrap_or_default();
    }
    // Only the address: a name in front («Anna <anna@…>») is not one to write to.
    if let Some(first) = emails_in(&reply_to).into_iter().next() {
        reply_to = first;
    }
    let own: Vec<String> = z.get("/api/v1/email_addresses").await.ok()
        .and_then(|v| Some(v.as_array()?.iter().filter_map(|a| a.get("email")?.as_str()).flat_map(emails_in).collect()))
        .unwrap_or_default();
    let reply_all = others_in_mail(&list, &reply_to, &own);
    let org = tk.get("organization_id").and_then(Value::as_i64)
        .and_then(|o| all.pointer(&format!("/assets/Organization/{o}/name"))?.as_str().map(str::to_string))
        .unwrap_or_default();
    let group_name = all.pointer(&format!("/assets/Group/{group}/name")).and_then(Value::as_str).unwrap_or_default().to_string();
    let mut groups = groups_allowed(&all);
    if groups.is_empty() || groups.iter().any(|g| g.name.is_empty()) {
        let known = groups_list(&z).await;
        if groups.is_empty() {
            groups = known;
        } else {
            for g in groups.iter_mut().filter(|g| g.name.is_empty()) {
                g.name = name_of(&known, g.id);
            }
            groups.retain(|g| !g.name.is_empty());
        }
    }
    if group > 0 && !groups.iter().any(|g| g.id == group) {
        groups.push(Opt { id: group, name: if group_name.is_empty() { format!("#{group}") } else { group_name.clone() }, kind: String::new() });
    }
    groups.sort_by_key(|g| g.name.to_lowercase());
    let kind = m.states.iter().find(|o| o.id == n("state_id")).map(|o| o.kind.clone()).unwrap_or_else(|| "open".into());
    let user_field = |k: &str| customer_id
        .and_then(|c| all.pointer(&format!("/assets/User/{c}/{k}"))?.as_str().map(|x| x.trim().to_string()))
        .unwrap_or_default();
    let phone = [user_field("phone"), user_field("mobile")].into_iter().find(|p| !p.is_empty()).unwrap_or_default();
    let tags: Vec<String> = z.get(&format!("/api/v1/tags?object=Ticket&o_id={id}")).await.ok()
        .and_then(|v| v.get("tags").and_then(Value::as_array).cloned())
        .unwrap_or_default().iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
    Ok(TicketDetail {
        id,
        number: s("number"),
        title: if s("title").is_empty() { t("(senza titolo)").to_string() } else { s("title") },
        url: format!("{}/#ticket/zoom/{id}", z.base),
        customer: person(&all, customer_id),
        customer_id: customer_id.unwrap_or(0),
        customer_email: user_field("email"),
        customer_phone: phone,
        org,
        tags,
        group: group_name,
        group_id: group,
        groups,
        kind,
        escalation_at: s("escalation_at"),
        time_unit: number(tk.get("time_unit")).unwrap_or(0.0),
        state_id: n("state_id"),
        priority_id: n("priority_id"),
        owner_id: n("owner_id"),
        created: s("created_at"),
        updated: s("updated_at"),
        pending: s("pending_time"),
        states: states_allowed(&all, &m.states, n("state_id")),
        priorities: m.priorities.clone(),
        owners,
        articles: list,
        me: m.me,
        reply_to,
        reply_all,
        in_reply_to: last_message_id(&raw),
    })
}

/// A number Zammad gives as a number or as a string ("15").
fn number(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())
}

/// The groups a ticket can move to: the keys of `form_meta`'s group dependencies, named from the assets.
fn groups_allowed(all: &Value) -> Vec<Opt> {
    all.pointer("/form_meta/dependencies/group_id")
        .and_then(Value::as_object)
        .map(|o| o.keys().filter_map(|k| k.parse::<i64>().ok()).filter(|g| *g > 0).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|g| Opt {
            id: g,
            name: all.pointer(&format!("/assets/Group/{g}/name")).and_then(Value::as_str).unwrap_or_default().to_string(),
            kind: String::new(),
        })
        .collect()
}

async fn groups_list(z: &Conn) -> Vec<Opt> {
    z.get("/api/v1/groups").await.map(|v| options(&v, false)).unwrap_or_default()
}

/// What «Salva» (and «Prendilo tu», «Chiudi», the title) change, all in one PUT:
/// Zammad checks them together (a pending state with its date).
#[derive(Debug, Default, serde::Deserialize)]
pub struct TicketPatch {
    pub title: Option<String>,
    pub state_id: Option<i64>,
    pub priority_id: Option<i64>,
    pub owner_id: Option<i64>,
    pub group_id: Option<i64>,
    /// For pending states: until when (ISO time).
    pub pending: Option<String>,
}

fn patch_body(p: &TicketPatch) -> Result<serde_json::Map<String, Value>, String> {
    let mut body = serde_json::Map::new();
    if let Some(title) = p.title.as_deref().map(str::trim) {
        if title.is_empty() || title.chars().count() > 250 {
            return Err(t("Titolo del ticket non valido").into());
        }
        body.insert("title".into(), title.into());
    }
    for (k, v) in [("state_id", p.state_id), ("priority_id", p.priority_id), ("owner_id", p.owner_id), ("group_id", p.group_id)] {
        if let Some(v) = v {
            if v <= 0 {
                return Err(t("Valore non valido").into());
            }
            body.insert(k.into(), v.into());
        }
    }
    if let Some(when) = p.pending.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
        body.insert("pending_time".into(), when.into());
    }
    Ok(body)
}

pub async fn save(id: i64, patch: TicketPatch) -> Result<TicketDetail, String> {
    let body = patch_body(&patch)?;
    if !body.is_empty() {
        let z = Conn::open()?;
        z.send(reqwest::Method::PUT, &format!("/api/v1/tickets/{id}"), &Value::Object(body)).await?;
    }
    ticket(id).await
}

/// Plain text as the HTML of an article: escaped, lines kept.
fn text_html(text: &str) -> String {
    text.trim()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace("\r\n", "\n")
        .replace('\n', "<br>")
}

/// Addresses separated by commas or semicolons, each with an @ and no spaces (empty is fine).
fn valid_addresses(list: &str) -> bool {
    list.split([',', ';'])
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .all(|a| a.contains('@') && !a.contains(char::is_whitespace) && a.len() <= 254)
}

/// A file attached in the card: name, type, content in base64.
#[derive(Debug, serde::Deserialize)]
pub struct NewFile {
    pub name: String,
    #[serde(default)]
    pub mime: String,
    pub data: String,
}

/// At most for the files of one message, before base64.
const MAX_UPLOAD: usize = 20 * 1024 * 1024;

fn files_json(files: &[NewFile]) -> Result<Vec<Value>, String> {
    let mut total = 0usize;
    let mut out = Vec::new();
    for f in files.iter().take(20) {
        let name: String = f.name.trim().chars().filter(|c| !c.is_control() && !matches!(c, '/' | '\\')).take(200).collect();
        if name.is_empty() {
            return Err(t("Allegato senza nome").into());
        }
        let bytes = crate::backup::base64_decode(f.data.trim()).ok_or_else(|| tf("Allegato «{n}» non leggibile", &[("n", &name)]))?;
        total += bytes.len();
        if total > MAX_UPLOAD {
            return Err(t("Allegati troppo grandi: al massimo 20 MB per messaggio").into());
        }
        let mime = if f.mime.trim().is_empty() || f.mime.len() > 120 { "application/octet-stream".to_string() } else { f.mime.trim().to_string() };
        out.push(serde_json::json!({ "filename": name, "data": crate::claude::base64_for(&bytes), "mime-type": mime }));
    }
    Ok(out)
}

/// A message of the card: an internal note, an email to the customer (the card asks first), a phone call.
#[derive(Debug, serde::Deserialize)]
pub struct NewArticle {
    /// note, email or phone.
    pub kind: String,
    pub text: String,
    /// The message with its formatting (mailhtml.ts, only what Zammad keeps); empty = `text`.
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub cc: String,
    #[serde(default)]
    pub subject: String,
    /// The Message-ID the email answers.
    #[serde(default)]
    pub in_reply_to: String,
    /// Minutes to account in the ticket.
    pub time_unit: Option<f64>,
    #[serde(default)]
    pub files: Vec<NewFile>,
}

/// At most for a message with its images (data: addresses).
const MAX_HTML: usize = 12 * 1024 * 1024;

/// The body of a message: the formatted one, else the text.
fn body_of(text: &str, html: &str) -> Result<String, String> {
    if text.trim().chars().count() > 50_000 || html.len() > MAX_HTML {
        return Err(t("Messaggio troppo lungo").into());
    }
    Ok(if html.trim().is_empty() { text_html(text) } else { html.trim().to_string() })
}

fn article_body(id: i64, b: &NewArticle) -> Result<Value, String> {
    if b.text.trim().is_empty() && b.html.trim().is_empty() && b.files.is_empty() {
        return Err(t("Scrivi il messaggio").into());
    }
    let mut article = serde_json::json!({
        "ticket_id": id,
        "body": body_of(&b.text, &b.html)?,
        "content_type": "text/html",
        "type": "note",
        "internal": true,
        "sender": "Agent",
    });
    match b.kind.as_str() {
        "note" => {}
        "email" => {
            let to = b.to.trim();
            if to.is_empty() {
                return Err(t("Manca l'indirizzo del cliente: scrivilo nel campo «A»").into());
            }
            if !valid_addresses(to) || !valid_addresses(&b.cc) {
                return Err(t("Indirizzo email non valido").into());
            }
            article["type"] = "email".into();
            article["internal"] = false.into();
            article["to"] = to.into();
            if !b.cc.trim().is_empty() {
                article["cc"] = b.cc.trim().into();
            }
            article["subject"] = b.subject.trim().chars().take(250).collect::<String>().into();
            let reply = b.in_reply_to.trim();
            if !reply.is_empty() && reply.len() <= 1000 && !reply.contains(char::is_control) {
                article["in_reply_to"] = reply.into();
            }
        }
        "phone" => {
            article["type"] = "phone".into();
            article["internal"] = false.into();
        }
        _ => return Err(t("Tipo di messaggio non valido").into()),
    }
    if let Some(min) = b.time_unit {
        if !(0.0..=10_000.0).contains(&min) {
            return Err(t("Tempo non valido").into());
        }
        if min > 0.0 {
            article["time_unit"] = Value::String(min.to_string());
        }
    }
    let files = files_json(&b.files)?;
    if !files.is_empty() {
        article["attachments"] = files.into();
    }
    Ok(article)
}

/// The signatures an email of the card can end with.
#[derive(Debug, Default, serde::Serialize)]
pub struct Signatures {
    /// The group's one in Zammad, its fields filled in (empty = none).
    pub zammad: String,
    pub zammad_id: i64,
    /// The user's own, written in the settings.
    pub mine: String,
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// `#{user.firstname}` and the like from `data`, as Zammad's page does; what is not there is «-».
fn fill_fields(html: &str, data: &Value) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("#{") {
        out.push_str(before);
        let Some((name, next)) = after.split_once('}') else {
            out.push_str("#{");
            rest = after;
            continue;
        };
        let found = name.trim().split('.').try_fold(data, |v, k| v.get(k.trim()));
        let value = match found {
            Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
            Some(Value::Number(n)) => n.to_string(),
            _ => "-".to_string(),
        };
        out.push_str(&escape_html(&value));
        rest = next;
    }
    out.push_str(rest);
    out
}

/// The ticket as Zammad's fields name it: `ticket.customer.firstname`, `ticket.group.name`…
fn ticket_fields(all: &Value, id: i64) -> Value {
    let Some(mut tk) = all.pointer(&format!("/assets/Ticket/{id}")).cloned() else { return Value::Null };
    for (field, asset) in [("customer", "User"), ("owner", "User"), ("group", "Group"), ("organization", "Organization")] {
        let linked = tk.get(format!("{field}_id")).and_then(Value::as_i64).and_then(|i| all.pointer(&format!("/assets/{asset}/{i}"))).cloned();
        if let (Some(v), Some(o)) = (linked, tk.as_object_mut()) {
            o.insert(field.into(), v);
        }
    }
    tk
}

fn own_signature_path() -> std::path::PathBuf {
    crate::settings::config_dir().join("zammad-firma.html")
}

/// The user's own signature (empty = none written).
pub fn own_signature() -> String {
    std::fs::read_to_string(own_signature_path()).unwrap_or_default()
}

/// Saved as the settings page cleaned it, pictures inside.
pub fn save_own_signature(html: &str) -> Result<(), String> {
    if html.len() > 2 * 1024 * 1024 {
        return Err(t("Firma troppo grande: usa immagini più piccole (al massimo 2 MB in tutto)").into());
    }
    crate::settings::write_atomic(&own_signature_path(), html.trim().as_bytes())
        .map_err(|e| tf("Salvataggio non riuscito: {e}", &[("e", &e.to_string())]))
}

/// The signatures for a ticket (0 = a new one) of `group`. Zammad's page adds
/// the group's by itself, its API does not: the card has to.
pub async fn signatures(ticket: i64, group: i64) -> Result<Signatures, String> {
    let z = Conn::open()?;
    let me = z.get("/api/v1/users/me?expand=true").await?;
    let mut out = Signatures { mine: own_signature(), ..Default::default() };
    if group > 0 {
        let g = z.get(&format!("/api/v1/groups/{group}")).await?;
        if let Some(id) = g.get("signature_id").and_then(Value::as_i64) {
            let s = z.get(&format!("/api/v1/signatures/{id}")).await?;
            if s.get("active").and_then(Value::as_bool) != Some(false) {
                out.zammad = s.get("body").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                out.zammad_id = id;
            }
        }
    }
    let mut data = serde_json::json!({ "user": me });
    if ticket > 0 && [&out.zammad, &out.mine].iter().any(|h| h.contains("ticket.")) {
        let all = z.get(&format!("/api/v1/tickets/{ticket}?all=true")).await?;
        data["ticket"] = ticket_fields(&all, ticket);
    }
    out.zammad = fill_fields(&out.zammad, &data);
    out.mine = fill_fields(&out.mine, &data);
    Ok(out)
}

pub async fn article(id: i64, b: NewArticle) -> Result<TicketDetail, String> {
    let body = article_body(id, &b)?;
    let z = Conn::open()?;
    z.send(reqwest::Method::POST, "/api/v1/ticket_articles", &body).await?;
    ticket(id).await
}

/// A tag added or removed; the ticket's tags as Zammad has them after.
pub async fn tag(id: i64, tag: &str, remove: bool) -> Result<Vec<String>, String> {
    let tag = tag.trim();
    if tag.is_empty() || tag.chars().count() > 100 {
        return Err(t("Tag non valido").into());
    }
    let z = Conn::open()?;
    let body = serde_json::json!({ "object": "Ticket", "o_id": id, "item": tag });
    let method = if remove { reqwest::Method::DELETE } else { reqwest::Method::POST };
    z.send(method, if remove { "/api/v1/tags/remove" } else { "/api/v1/tags/add" }, &body).await?;
    let v = z.get(&format!("/api/v1/tags?object=Ticket&o_id={id}")).await?;
    Ok(v.get("tags").and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect())
}

/// «Unisci…»: this ticket into the one with that number; the id of where it went.
pub async fn merge(id: i64, into: &str) -> Result<Option<i64>, String> {
    let target = into.trim().trim_start_matches('#').trim();
    if target.is_empty() || target.len() > 30 || !target.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(t("Scrivi il numero del ticket in cui unirlo").into());
    }
    let z = Conn::open()?;
    let v = z.send(reqwest::Method::PUT, &format!("/api/v1/ticket_merge/{id}/{target}"), &serde_json::json!({})).await?;
    Ok(v.pointer("/target_ticket/id").and_then(Value::as_i64))
}

/// A line of the ticket's history.
#[derive(Debug, serde::Serialize)]
pub struct HistoryLine {
    pub at: String,
    pub who: String,
    pub what: String,
}

fn attribute_label(a: &str) -> String {
    match a {
        "state" | "state_id" => t("stato").into(),
        "priority" | "priority_id" => t("priorità").into(),
        "owner" | "owner_id" => t("responsabile").into(),
        "group" | "group_id" => t("gruppo").into(),
        "title" => t("titolo").into(),
        "pending_time" => t("in attesa fino al").into(),
        "customer" | "customer_id" => t("cliente").into(),
        "organization" | "organization_id" => t("organizzazione").into(),
        other => other.to_string(),
    }
}

/// Zammad's history in words, newest first; notifications left out.
fn history_lines(v: &Value) -> Vec<HistoryLine> {
    let s = |h: &Value, k: &str| h.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let mut out: Vec<HistoryLine> = v
        .get("history")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|h| {
            let (kind, object, attr) = (s(h, "type"), s(h, "object"), s(h, "attribute"));
            let (from, to) = (s(h, "value_from"), s(h, "value_to"));
            let either = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { a.to_string() };
            let what = match (kind.as_str(), object.as_str()) {
                ("created", "Ticket") => t("ha creato il ticket").to_string(),
                ("created", "Ticket::Article") => t("ha aggiunto un messaggio").to_string(),
                ("email", _) => tf("email a {to}", &[("to", &to)]),
                ("added", _) if attr == "tag" => tf("ha aggiunto il tag «{t}»", &[("t", &either(&to, &from))]),
                ("removed", _) if attr == "tag" => tf("ha tolto il tag «{t}»", &[("t", &either(&from, &to))]),
                ("updated", "Ticket") if !attr.is_empty() => {
                    if from.is_empty() {
                        format!("{}: {to}", attribute_label(&attr))
                    } else {
                        format!("{}: {from} → {to}", attribute_label(&attr))
                    }
                }
                ("merged_into", _) => tf("unito nel ticket {to}", &[("to", &to)]),
                ("received_merge", _) => tf("ha ricevuto il ticket {from}", &[("from", &from)]),
                _ => return None,
            };
            let who = person(v, h.get("created_by_id").and_then(Value::as_i64));
            Some(HistoryLine { at: s(h, "created_at"), who, what })
        })
        .collect();
    out.reverse();
    out
}

pub async fn history(id: i64) -> Result<Vec<HistoryLine>, String> {
    let z = Conn::open()?;
    let v = z.get(&format!("/api/v1/ticket_history/{id}")).await?;
    Ok(history_lines(&v))
}

/// A ready answer of Zammad (Gestione → Moduli di testo), as plain text.
#[derive(Debug, serde::Serialize)]
pub struct TextModule {
    pub id: i64,
    pub name: String,
    pub keywords: String,
    pub text: String,
    /// As written in Zammad, with its formatting (the card cleans it).
    pub html: String,
}

fn text_modules_of(v: &Value) -> Vec<TextModule> {
    let s = |m: &Value, k: &str| m.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let mut list: Vec<TextModule> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m.get("active").and_then(Value::as_bool) != Some(false))
        .filter_map(|m| Some(TextModule {
            id: m.get("id")?.as_i64()?,
            name: s(m, "name"),
            keywords: s(m, "keywords"),
            text: crate::brain::html_text(&s(m, "content")),
            html: s(m, "content"),
        }))
        .collect();
    list.sort_by_key(|m| m.name.to_lowercase());
    list
}

pub async fn text_modules() -> Result<Vec<TextModule>, String> {
    let z = Conn::open()?;
    Ok(text_modules_of(&z.get("/api/v1/text_modules").await.unwrap_or(Value::Null)))
}

/// What «Nuovo ticket» offers: groups and priorities.
#[derive(serde::Serialize)]
pub struct NewTicketForm {
    pub groups: Vec<Opt>,
    pub priorities: Vec<Opt>,
}

pub async fn form() -> Result<NewTicketForm, String> {
    let z = Conn::open()?;
    let m = meta(&z).await;
    let mut groups = groups_list(&z).await;
    groups.sort_by_key(|g| g.name.to_lowercase());
    Ok(NewTicketForm { groups, priorities: m.priorities })
}

#[derive(Debug, serde::Deserialize)]
pub struct NewTicket {
    pub title: String,
    pub group_id: i64,
    pub customer_id: i64,
    /// phone (a call received), email (to the customer) or note (internal).
    pub kind: String,
    pub text: String,
    /// For an email: the text with the user's characters and signature.
    #[serde(default)]
    pub html: String,
    pub priority_id: Option<i64>,
    #[serde(default)]
    pub assign_me: bool,
    #[serde(default)]
    pub files: Vec<NewFile>,
}

#[derive(serde::Serialize)]
pub struct Created {
    pub id: i64,
    pub number: String,
}

pub async fn create(b: NewTicket) -> Result<Created, String> {
    let title = b.title.trim();
    if title.is_empty() || title.chars().count() > 250 {
        return Err(t("Scrivi il titolo del ticket").into());
    }
    if b.group_id <= 0 || b.customer_id <= 0 {
        return Err(t("Scegli il gruppo e il cliente").into());
    }
    let text = b.text.trim();
    if text.is_empty() {
        return Err(t("Scrivi il primo messaggio").into());
    }
    let html = body_of(text, if b.kind == "email" { &b.html } else { "" })?;
    let z = Conn::open()?;
    let mut article = serde_json::json!({ "subject": title, "body": html, "content_type": "text/html" });
    match b.kind.as_str() {
        "phone" => {
            article["type"] = "phone".into();
            article["sender"] = "Customer".into();
            article["internal"] = false.into();
        }
        "email" => {
            let c = z.get(&format!("/api/v1/users/{}", b.customer_id)).await?;
            let email = c.get("email").and_then(Value::as_str).unwrap_or_default().trim().to_string();
            if !email.contains('@') {
                return Err(t("Il cliente non ha un indirizzo email: scegli «Telefonata» o «Nota interna»").into());
            }
            article["type"] = "email".into();
            article["sender"] = "Agent".into();
            article["internal"] = false.into();
            article["to"] = email.into();
        }
        "note" => {
            article["type"] = "note".into();
            article["sender"] = "Agent".into();
            article["internal"] = true.into();
        }
        _ => return Err(t("Tipo di messaggio non valido").into()),
    }
    let files = files_json(&b.files)?;
    if !files.is_empty() {
        article["attachments"] = files.into();
    }
    let mut body = serde_json::json!({ "title": title, "group_id": b.group_id, "customer_id": b.customer_id, "article": article });
    if let Some(p) = b.priority_id.filter(|p| *p > 0) {
        body["priority_id"] = p.into();
    }
    if b.assign_me {
        let me = meta(&z).await.me;
        if me > 1 {
            body["owner_id"] = me.into();
        }
    }
    let v = z.send(reqwest::Method::POST, "/api/v1/tickets", &body).await?;
    let id = v.get("id").and_then(Value::as_i64).ok_or_else(|| t("Zammad non ha restituito il ticket creato").to_string())?;
    Ok(Created { id, number: v.get("number").and_then(Value::as_str).unwrap_or_default().to_string() })
}

/// A customer of Zammad to open a ticket for.
#[derive(Debug, serde::Serialize)]
pub struct Contact {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub org_name: String,
}

fn contact_of(v: &Value) -> Option<Contact> {
    Some(Contact {
        id: v.get("id")?.as_i64()?,
        name: user_name(v),
        email: v.get("email").and_then(Value::as_str).unwrap_or_default().to_string(),
        org_name: v.get("organization").and_then(Value::as_str).unwrap_or_default().to_string(),
    })
}

/// Customers by name, email or company (at most 15).
pub async fn contacts(query: &str) -> Result<Vec<Contact>, String> {
    let q: String = query.trim().chars().take(100).collect();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let z = Conn::open()?;
    let url = reqwest::Url::parse_with_params(&format!("{}/api/v1/users/search", z.base), &[("query", q.as_str()), ("limit", "15"), ("expand", "true")]).map_err(|e| e.to_string())?;
    let v = get_json(&z.c, url.as_str(), &z.token).await?;
    Ok(v.as_array().into_iter().flatten().filter(|u| u.get("active").and_then(Value::as_bool) != Some(false)).filter_map(contact_of).collect())
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct NewCustomer {
    #[serde(default)]
    pub firstname: String,
    #[serde(default)]
    pub lastname: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    /// The name of a company that already exists in Zammad.
    #[serde(default)]
    pub organization: String,
}

pub async fn create_customer(b: NewCustomer) -> Result<Contact, String> {
    let (first, last, email) = (b.firstname.trim(), b.lastname.trim(), b.email.trim());
    if first.is_empty() && last.is_empty() {
        return Err(t("Scrivi il nome del cliente").into());
    }
    if !email.is_empty() && !valid_addresses(email) {
        return Err(t("Email non valida").into());
    }
    let mut body = serde_json::json!({ "firstname": first, "lastname": last, "roles": ["Customer"] });
    if !email.is_empty() {
        body["email"] = email.into();
    }
    if !b.phone.trim().is_empty() {
        body["phone"] = b.phone.trim().into();
    }
    if !b.organization.trim().is_empty() {
        body["organization"] = b.organization.trim().into();
    }
    let z = Conn::open()?;
    let v = z.send(reqwest::Method::POST, "/api/v1/users", &body).await?;
    let mut c = contact_of(&v).ok_or_else(|| t("Zammad non ha restituito il cliente creato").to_string())?;
    if c.org_name.is_empty() {
        c.org_name = b.organization.trim().to_string();
    }
    Ok(c)
}

pub async fn probe(w: &Widget) -> WidgetResult {
    let base = base_url(&crate::secrets::get("zammad-url").unwrap_or_default());
    if !base.starts_with("https://") && !base.starts_with("http://") {
        return WidgetResult::new(&w.id, "error", t("Scrivi l'indirizzo di Zammad (https://…) in Impostazioni → Integrazioni"));
    }
    let Some(token) = crate::secrets::get("zammad-token") else {
        return WidgetResult::new(&w.id, "error", t("Incolla il token di accesso in Impostazioni → Integrazioni → Zammad"));
    };
    let Some(c) = client() else { return WidgetResult::new(&w.id, "error", t("HTTP non disponibile")) };

    let list = match get_json(&c, &format!("{base}/api/v1/ticket_overviews"), token.trim()).await {
        Ok(v) => v,
        Err(e) => return WidgetResult::new(&w.id, "error", e),
    };
    let n = counts(&list);
    if n.is_empty() {
        return WidgetResult::new(&w.id, "error", t("Nessuna vista dei ticket: l'utente del token è un agente?"));
    }
    let get = |k: &str| n.get(k).copied().unwrap_or(0);
    let (mine, unassigned, escalated) = (get(MY_ASSIGNED), get(UNASSIGNED), get(ESCALATED));
    let (level, summary, mut fields) = describe(mine, unassigned, escalated);

    // The newest unassigned tickets by title: one more call, only when there are any.
    let mut titles = Vec::new();
    if unassigned > 0 {
        if let Ok(data) = get_json(&c, &format!("{base}/api/v1/ticket_overviews?view={UNASSIGNED}"), token.trim()).await {
            titles = newest_titles(&data, 3);
        }
    }
    for t in &titles {
        fields.push(FieldValue { label: crate::i18n::t("Da assegnare").into(), value: t.clone() });
    }

    // My tickets, to notice the ones closed and the new ones: one more call,
    // only with the second brain or «Prepara» on.
    let (closed_on, prepare_on) = (crate::brain_watch::wants("ticket"), wants_prepare());
    if closed_on || prepare_on {
        if let Ok(data) = get_json(&c, &format!("{base}/api/v1/ticket_overviews?view={MY_ASSIGNED}"), token.trim()).await {
            let (gone, arrived) = mine_changes(&w.id, titled(&data));
            if closed_on {
                for (id, title) in gone {
                    closed_ticket(&c, &base, token.trim(), id, &title).await;
                }
            }
            if prepare_on {
                if let Some(app) = crate::brain_watch::app() {
                    for (id, title) in arrived.into_iter().take(3) {
                        crate::moments::emit(app, serde_json::json!({ "kind": "ticket", "id": id, "title": title, "url": format!("{base}/#ticket/zoom/{id}") }));
                    }
                }
            }
        }
    }

    let mut r = WidgetResult::new(&w.id, level, summary);
    r.fields = fields;
    if let Some(more) = new_ticket_event(&w.id, unassigned) {
        r.event = Some(match (more, titles.first()) {
            (1, Some(title)) => tf("Nuovo ticket: {title}", &[("title", &title)]),

            (1, None) => t("Nuovo ticket da assegnare").to_string(),
            (k, _) => tf("{k} nuovi ticket da assegnare", &[("k", &k)]),
        });
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn my_tickets_that_go_and_come() {
        let w = "test-gone";
        assert_eq!(mine_changes(w, vec![(1, "a".into()), (2, "b".into())]), (vec![], vec![]));
        assert_eq!(mine_changes(w, vec![(2, "b".into()), (3, "c".into())]), (vec![(1, "a".to_string())], vec![(3, "c".to_string())]));
        assert_eq!(mine_changes(w, vec![(2, "b".into()), (3, "c".into())]), (vec![], vec![]));
    }

    #[test]
    fn similar_tickets_by_the_words_that_matter() {
        assert_eq!(keywords("Problema stampante HP ufficio 2 — non stampa"), vec!["stampante", "ufficio", "stampa"]);
        assert!(keywords("Richiesta assistenza urgente").is_empty());
        assert_eq!(rank_similar(&[vec![5, 9, 1], vec![9, 4], vec![1, 7]], 7, 3), vec![9, 1, 5]);
        let o = json!({"number": "10007", "title": "VPN", "organization": "Rossi Srl", "state": "closed"});
        assert_eq!(expanded_title(&o), "#10007 VPN — Rossi Srl");
        assert!(closed_state(&o));
        assert_eq!(expanded_title(&json!({"title": "VPN", "customer": "a@b.it"})), "VPN");
    }

    #[test]
    fn a_ticket_story_keeps_the_problem_and_the_solution() {
        let a = |n: usize| json!({ "from": format!("U{n}"), "body": format!("<p>messaggio {n}</p>"), "content_type": "text/html", "internal": n == 6 });
        let story = ticket_story(&json!([a(1), a(2), a(3), a(4), a(5), a(6)]));
        assert!(story.starts_with("U1: messaggio 1"));
        assert!(!story.contains("messaggio 2") && !story.contains("messaggio 3"));
        assert!(story.contains("U6 (nota interna): messaggio 6"));
        assert!(ticket_story(&json!([])).is_empty());
    }

    #[test]
    fn search_answer_becomes_hits() {
        let data = json!({
            "tickets": [7, 3, 99],
            "assets": {
                "Ticket": {
                    "7": {"number": "10007", "title": "Stampante ferma", "organization_id": 1},
                    "3": {"number": "10003", "title": "VPN", "customer_id": 5}
                },
                "Organization": {"1": {"name": "Rossi Srl"}},
                "User": {"5": {"firstname": "Anna", "lastname": "Bianchi"}}
            }
        });
        let hits = tickets_found(&data, "https://help.x.it", 5);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "#10007 Stampante ferma — Rossi Srl");
        assert_eq!(hits[0].url, "https://help.x.it/#ticket/zoom/7");
        assert_eq!(hits[1].title, "#10003 VPN — Anna Bianchi");
        assert!(tickets_found(&json!({}), "https://x", 5).is_empty());
        // A newer Zammad: `record_ids`, or a plain list.
        let full = found_shape(json!({ "record_ids": [7], "assets": { "Ticket": { "7": { "id": 7, "number": "10007", "title": "VPN" } } }, "total_count": 1 }));
        assert_eq!(tickets_found(&full, "https://x", 5)[0].title, "#10007 VPN");
        let list = found_shape(json!([{ "id": 7, "number": "10007", "title": "VPN" }]));
        assert_eq!(tickets_found(&list, "https://x", 5)[0].url, "https://x/#ticket/zoom/7");
        assert_eq!(found_shape(data.clone()), data);
    }

    #[test]
    fn card_rows_in_zammads_order() {
        let states = options(&json!([
            {"id": 1, "name": "nuovo", "state_type": "new"},
            {"id": 2, "name": "aperto", "state_type": "open"},
            {"id": 3, "name": "in attesa", "state_type": "pending reminder"},
            {"id": 4, "name": "chiuso", "state_type": "closed"},
            {"id": 5, "name": "unito", "state_type": "merged"},
            {"id": 9, "name": "vecchio", "active": false}
        ]), true);
        assert_eq!(states.iter().map(|o| o.kind.as_str()).collect::<Vec<_>>(), vec!["new", "open", "pending", "closed", "hidden"]);
        let prios = options(&json!([{"id": 2, "name": "2 normale"}]), false);
        let data = json!({
            "index": {"tickets": [{"id": 12}, {"id": 7}]},
            "assets": {
                "Ticket": {
                    "7": {"number": "31007", "title": "Stampante", "state_id": 3, "priority_id": 2, "owner_id": 4, "customer_id": 8, "article_count": 5, "updated_at": "2026-11-04T08:00:00Z"},
                    "12": {"number": "31012", "title": "", "state_id": 1, "owner_id": 1, "organization_id": 6}
                },
                "User": {"4": {"firstname": "Edoardo", "lastname": "R"}, "8": {"firstname": "Anna", "lastname": "Bianchi"}},
                "Organization": {"6": {"name": "Rossi Srl"}}
            }
        });
        let r = rows(&data, "https://h.it", &states, &prios);
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].id, r[0].title.as_str(), r[0].who.as_str(), r[0].kind.as_str(), r[0].owner.as_str()), (12, "(senza titolo)", "Rossi Srl", "new", ""));
        assert_eq!((r[1].owner.as_str(), r[1].state.as_str(), r[1].priority.as_str(), r[1].articles), ("Edoardo R", "in attesa", "2 normale", 5));
        assert_eq!(r[1].url, "https://h.it/#ticket/zoom/7");
    }

    #[test]
    fn conversation_owners_and_states() {
        let raw = json!([
            {"id": 30, "from": "Agente", "sender": "Agent", "type": "note", "internal": true, "body": "provo io", "content_type": "text/plain"},
            {"id": 21, "from": "Anna <anna@rossi.it>", "reply_to": "help@rossi.it", "sender": "Customer", "type": "email", "body": "<p>Non stampa</p><p>grazie</p>", "content_type": "text/html", "attachments": [{"id": 5, "filename": "foto.jpg"}]}
        ]);
        let list = articles(&raw);
        assert_eq!(list.iter().map(|a| a.id).collect::<Vec<_>>(), vec![21, 30]);
        assert_eq!(list[0].text, "Non stampa\ngrazie");
        assert_eq!(list[0].files, vec!["foto.jpg"]);
        assert!(list[1].internal);
        assert_eq!(reply_address(&list, &raw), "help@rossi.it");

        let all = json!({"form_meta": {
            "dependencies": {"group_id": {"3": {"owner_id": [1, 4, "7"]}}},
            "filter": {"state_id": [2, 4]}
        }});
        assert_eq!(owners_allowed(&all, 3), vec![4, 7]);
        assert!(owners_allowed(&all, 9).is_empty());
        let st = vec![
            Opt { id: 1, name: "nuovo".into(), kind: "new".into() },
            Opt { id: 2, name: "aperto".into(), kind: "open".into() },
            Opt { id: 4, name: "chiuso".into(), kind: "closed".into() },
            Opt { id: 5, name: "unito".into(), kind: "hidden".into() },
        ];
        assert_eq!(states_allowed(&all, &st, 1).iter().map(|o| o.id).collect::<Vec<_>>(), vec![1, 2, 4]);
        assert_eq!(states_allowed(&json!({}), &st, 2).iter().map(|o| o.id).collect::<Vec<_>>(), vec![1, 2, 4]);
    }

    #[test]
    fn images_become_lines_of_their_files() {
        let files = vec![
            json!({"id": 7, "filename": "screen.png", "size": "1200", "preferences": {"Content-Type": "image/png", "Content-ID": "<img1@x>"}}),
            json!({"id": 8, "filename": "log.txt", "size": 10, "preferences": {"Mime-Type": "text/plain"}}),
            json!({"id": 9, "filename": "foto.jpg", "size": 5, "preferences": {"Content-Type": "image/jpeg"}}),
        ];
        let mut atts: Vec<super::Attachment> = files.iter().filter_map(super::attachment_of).collect();
        let html = r#"<p>Ecco</p><IMG SRC="cid:img1@x" alt=x><img src='/api/v1/ticket_attachment/1/2/9?view=inline'><img src="https://tracker.example/p.gif">fine"#;
        let text = crate::brain::html_text(&super::images_as_marks(html, &files, &mut atts));
        assert_eq!(text, "Ecco
[[img:7]]
[[img:9]]
[immagine]
fine");
        assert!(atts[0].inline && !atts[1].inline && atts[2].inline);
        assert_eq!((atts[0].size, atts[0].mime.as_str(), atts[1].mime.as_str()), (1200, "image/png", "text/plain"));
    }

    #[test]
    fn messages_of_every_kind() {
        let note = |kind: &str| NewArticle { kind: kind.into(), text: "ciao".into(), html: String::new(), to: String::new(), cc: String::new(), subject: String::new(), in_reply_to: String::new(), time_unit: Some(15.0), files: vec![] };
        let a = article_body(7, &note("note")).unwrap();
        assert_eq!((a["type"].as_str(), a["internal"].as_bool(), a["time_unit"].as_str()), (Some("note"), Some(true), Some("15")));
        let p = article_body(7, &note("phone")).unwrap();
        assert_eq!((p["type"].as_str(), p["internal"].as_bool()), (Some("phone"), Some(false)));
        assert!(article_body(7, &note("email")).is_err(), "an email without «A» is refused");
        let mut e = note("email");
        e.to = "anna@rossi.it".into();
        e.cc = "b@x.it; c@y.it".into();
        e.subject = "VPN".into();
        let e = article_body(7, &e).unwrap();
        assert_eq!((e["to"].as_str(), e["cc"].as_str(), e["subject"].as_str()), (Some("anna@rossi.it"), Some("b@x.it; c@y.it"), Some("VPN")));
        assert!(article_body(7, &NewArticle { cc: "non va".into(), to: "a@b.it".into(), ..note("email") }).is_err());
        assert!(article_body(7, &note("sms")).is_err());
        let f = files_json(&[NewFile { name: "../x.txt".into(), mime: String::new(), data: "Y2lhbw==".into() }]).unwrap();
        assert_eq!((f[0]["filename"].as_str(), f[0]["mime-type"].as_str(), f[0]["data"].as_str()), (Some("..x.txt"), Some("application/octet-stream"), Some("Y2lhbw==")));
        assert!(files_json(&[NewFile { name: "a".into(), mime: String::new(), data: "%%%".into() }]).is_err());
        assert!(valid_addresses("") && valid_addresses("a@b.it, c@d.it") && !valid_addresses("non è un indirizzo"));
    }

    #[test]
    fn a_reply_to_everyone_leaves_us_out() {
        let art = |id: i64, sender: &str, from: &str, to: &str, cc: &str| json!({ "id": id, "sender": sender, "type": "email", "from": from, "to": to, "cc": cc, "message_id": format!("<{id}@x>") });
        let raw = json!([
            art(1, "Customer", "Anna <Anna@Rossi.it>", "help@noi.it", "vecchio@rossi.it"),
            art(2, "Agent", "Edo via Help <altro@noi.it>", "anna@rossi.it", ""),
            art(3, "Customer", "\"Bianchi, Anna\" <anna@rossi.it>", "help@noi.it, Capo <capo@rossi.it>", "b@y.it; altro@noi.it, CAPO@rossi.it"),
        ]);
        let list = articles(&raw);
        assert_eq!(emails_in(&reply_address(&list, &raw)), vec!["anna@rossi.it"]);
        assert_eq!(others_in_mail(&list, "anna@rossi.it", &["help@noi.it".into()]), vec!["capo@rossi.it", "b@y.it"]);
        assert_eq!(last_message_id(&raw), "<3@x>");
        assert!(others_in_mail(&[], "a@b.it", &[]).is_empty());
        assert!(emails_in("senza indirizzo, @x, a@b").is_empty());
    }

    #[test]
    fn signature_fields_and_formatted_bodies() {
        let all = json!({ "assets": { "Ticket": { "7": { "number": "31007", "customer_id": 8 } }, "User": { "8": { "firstname": "Anna" } } } });
        let data = json!({ "user": { "firstname": "Edo <b>", "phone": "" }, "ticket": ticket_fields(&all, 7) });
        assert_eq!(fill_fields("<b>#{user.firstname}</b> #{user.phone} #{ticket.customer.firstname} #{ticket.number} #{config.x} #{", &data),
            "<b>Edo &lt;b&gt;</b> - Anna 31007 - #{");
        assert_eq!(body_of("a\nb", " ").unwrap(), "a<br>b");
        assert_eq!(body_of("a", "<b>a</b>").unwrap(), "<b>a</b>");
        assert!(body_of("", &"x".repeat(MAX_HTML + 1)).is_err());
        let mail = NewArticle { kind: "email".into(), text: String::new(), html: "<b>x</b>".into(), to: "a@b.it".into(), cc: String::new(), subject: String::new(), in_reply_to: "<3@x>".into(), time_unit: None, files: vec![] };
        let b = article_body(7, &mail).unwrap();
        assert_eq!((b["body"].as_str(), b["in_reply_to"].as_str()), (Some("<b>x</b>"), Some("<3@x>")));
        assert!(article_body(7, &NewArticle { kind: "note".into(), ..mail }).unwrap().get("in_reply_to").is_none());
    }

    #[test]
    fn patch_history_modules_and_groups() {
        let b = patch_body(&TicketPatch { title: Some(" VPN ".into()), state_id: Some(3), pending: Some("2026-12-10T08:00:00Z".into()), ..Default::default() }).unwrap();
        assert_eq!((b["title"].as_str(), b["state_id"].as_i64(), b["pending_time"].as_str()), (Some("VPN"), Some(3), Some("2026-12-10T08:00:00Z")));
        assert!(patch_body(&TicketPatch { title: Some("  ".into()), ..Default::default() }).is_err());
        assert!(patch_body(&TicketPatch { owner_id: Some(0), ..Default::default() }).is_err());

        let v = json!({ "history": [
            { "type": "created", "object": "Ticket", "created_by_id": 5, "created_at": "1" },
            { "type": "updated", "object": "Ticket", "attribute": "state", "value_from": "new", "value_to": "open", "created_by_id": 5, "created_at": "2" },
            { "type": "added", "object": "Ticket", "attribute": "tag", "value_to": "vip", "created_by_id": 5, "created_at": "3" },
            { "type": "notification", "object": "Ticket", "created_at": "4" }
        ], "assets": { "User": { "5": { "firstname": "Edo", "lastname": "M" } } } });
        let h = history_lines(&v);
        assert_eq!(h.iter().map(|l| l.what.as_str()).collect::<Vec<_>>(), vec!["ha aggiunto il tag «vip»", "stato: new → open", "ha creato il ticket"]);
        assert_eq!(h[0].who, "Edo M");

        let m = text_modules_of(&json!([
            { "id": 2, "name": "saluti", "keywords": "ciao", "content": "<p>Buongiorno</p>" },
            { "id": 1, "name": "Attesa", "content": "x", "active": false }
        ]));
        assert_eq!((m.len(), m[0].text.as_str()), (1, "Buongiorno"));

        let all = json!({ "form_meta": { "dependencies": { "group_id": { "1": {}, "4": {}, "": {} } } }, "assets": { "Group": { "1": { "name": "Assistenza" } } } });
        let mut g = groups_allowed(&all);
        g.sort_by_key(|o| o.id);
        assert_eq!(g.iter().map(|o| (o.id, o.name.as_str())).collect::<Vec<_>>(), vec![(1, "Assistenza"), (4, "")]);
        assert_eq!(number(Some(&json!("15"))), Some(15.0));
        assert_eq!(number(Some(&json!(2.5))), Some(2.5));
    }

    #[test]
    fn search_rows_like_overview_rows() {
        let data = json!({
            "tickets": [9],
            "assets": { "Ticket": { "9": { "number": "31009", "title": "Rete", "state_id": 2, "customer_id": 8, "group_id": 1, "escalation_at": "2020-01-01T00:00:00Z" } },
                        "User": { "8": { "firstname": "Anna", "lastname": "Bianchi" } }, "Group": { "1": { "name": "Assistenza" } } }
        });
        let st = vec![Opt { id: 2, name: "aperto".into(), kind: "open".into() }];
        let r = rows(&data, "https://h.it", &st, &[]);
        assert_eq!((r[0].customer.as_str(), r[0].who.as_str(), r[0].group.as_str(), r[0].escalation_at.as_str()), ("Anna Bianchi", "Anna Bianchi", "Assistenza", "2020-01-01T00:00:00Z"));
    }

    #[test]
    fn writing_and_refusals() {
        assert_eq!(text_html(" Ciao <Anna> & co\nriga 2 "), "Ciao &lt;Anna&gt; &amp; co<br>riga 2");
        assert_eq!(refusal(422, &json!({"error_human": "Manca la data"})), "Zammad: Manca la data");
        assert_eq!(refusal(500, &Value::Null), "Zammad: HTTP 500");
    }

    #[test]
    fn base_url_is_cleaned() {
        assert_eq!(base_url(" https://help.cliente.it/#ticket/view/my_assigned "), "https://help.cliente.it");
        assert_eq!(base_url("https://help.cliente.it/"), "https://help.cliente.it");
    }

    #[test]
    fn counts_by_link() {
        let list = json!([
            {"name": "I miei ticket assegnati", "link": "my_assigned", "count": 4},
            {"name": "Non assegnati e aperti", "link": "all_unassigned", "count": 2},
            {"name": "Senza conteggio", "link": "x"}
        ]);
        let n = counts(&list);
        assert_eq!(n.get("my_assigned"), Some(&4));
        assert_eq!(n.get("all_unassigned"), Some(&2));
        assert!(!n.contains_key("x"));
    }

    #[test]
    fn titles_newest_first() {
        let data = json!({
            "index": {"tickets": [{"id": 7}, {"id": 12}, {"id": 9}], "count": 3},
            "assets": {"Ticket": {
                "7": {"number": "31007", "title": "Stampante"},
                "12": {"number": "31012", "title": "VPN giù"},
                "9": {"title": "Senza numero"}
            }}
        });
        assert_eq!(newest_titles(&data, 2), vec!["#31012 VPN giù", "Senza numero"]);
        let with_client = serde_json::json!({
            "index": { "tickets": [{ "id": 3 }, { "id": 4 }] },
            "assets": {
                "Ticket": {
                    "3": { "number": "1", "title": "Stampante", "organization_id": 5 },
                    "4": { "number": "2", "title": "Mail", "customer_id": 8 }
                },
                "Organization": { "5": { "name": "Rossi Srl" } },
                "User": { "8": { "firstname": "Anna", "lastname": "Bianchi" } }
            }
        });
        assert_eq!(newest_titles(&with_client, 5), vec!["#2 Mail — Anna Bianchi", "#1 Stampante — Rossi Srl"]);
    }

    #[test]
    fn summary_and_level() {
        let (level, summary, _) = describe(3, 0, 0);
        assert_eq!((level, summary.as_str()), ("ok", "3 assegnati a te"));
        let (level, summary, _) = describe(1, 2, 1);
        assert_eq!(level, "warn");
        assert_eq!(summary, "1 ticket in escalation · 2 non assegnati · 1 assegnato a te");
    }

    #[test]
    fn only_a_rise_is_new() {
        assert_eq!(new_ticket_event("t1", 2), None); // baseline
        assert_eq!(new_ticket_event("t1", 2), None);
        assert_eq!(new_ticket_event("t1", 3), Some(1));
        assert_eq!(new_ticket_event("t1", 1), None);
    }
}

// ── The chat (agent.rs): tickets searched and read, never written ────────────
// On the laptop (9 Dec 2026) the chat could not see a customer's earlier,
// closed tickets: it only had list_status (the open counts) and tried the
// Zammad page in the preview, which asks for a login. These two read through
// EasyIsland's own token; writing stays in the Ticket card.

/// All of a customer's tickets: the list Zammad keeps for the customer's
/// sidebar (no Elasticsearch needed), else the search on customer_id.
async fn customer_tickets(z: &Conn, customer: i64) -> Vec<i64> {
    let ids = |v: &Value, k: &str| -> Vec<i64> { v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default() };
    if let Ok(v) = z.get(&format!("/api/v1/ticket_customer?customer_id={customer}")).await {
        let all: Vec<i64> = ids(&v, "ticket_ids_open").into_iter().chain(ids(&v, "ticket_ids_closed")).collect();
        if !all.is_empty() {
            return all;
        }
    }
    let query = format!("customer_id:{customer}");
    search_tickets(&z.c, &z.base, &z.token, &query, 50).await.map(|v| ids(&v, "tickets")).unwrap_or_default()
}

/// One line per ticket for the engine: number, title, who, state, day, id, link.
fn ticket_line(base: &str, id: i64, ticket: &Value) -> String {
    let s = |k: &str| ticket.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let day = s("created_at").get(..10).unwrap_or_default().to_string();
    format!("{} · {} · {} {day} · id {id} · {base}/#ticket/zoom/{id}", expanded_title(ticket), s("state"), t("aperto il"))
}

/// The lines of these tickets, newest first, at most `max`.
async fn ticket_lines(z: &Conn, mut ids: Vec<i64>, max: usize) -> Vec<String> {
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids.dedup();
    let mut out = Vec::new();
    for id in ids.into_iter().take(max) {
        if let Ok(ticket) = z.get(&format!("/api/v1/tickets/{id}?expand=true")).await {
            out.push(ticket_line(&z.base, id, &ticket));
        }
    }
    out
}

/// ticket_search: a person's or organization's tickets (`customer`: name,
/// email or company), or Zammad's search (`query`).
pub async fn tool_search(args: &Value) -> Result<String, String> {
    let z = Conn::open()?;
    let text = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let (customer, query) = (text("customer"), text("query"));
    let max = args.get("max").and_then(Value::as_u64).unwrap_or(15).clamp(1, 30) as usize;
    if !customer.is_empty() {
        let url = reqwest::Url::parse_with_params(&format!("{}/api/v1/users/search", z.base), &[("query", customer.as_str()), ("limit", "5")]).map_err(|e| e.to_string())?;
        let users = get_json(&z.c, url.as_str(), &z.token).await?;
        let users: Vec<&Value> = users.as_array().into_iter().flatten().take(4).collect();
        let mut blocks = Vec::new();
        for u in users {
            let Some(id) = u.get("id").and_then(Value::as_i64) else { continue };
            let email = u.get("email").and_then(Value::as_str).unwrap_or_default();
            let lines = ticket_lines(&z, customer_tickets(&z, id).await, max).await;
            let head = format!("{} <{email}>", user_name(u));
            blocks.push(if lines.is_empty() { format!("{head}: {}", t("nessun ticket")) } else { format!("{head}:\n{}", lines.join("\n")) });
        }
        if blocks.is_empty() {
            return Ok(tf("Nessun utente di Zammad per «{q}»: prova con l'email, il cognome o l'azienda.", &[("q", &customer)]));
        }
        return Ok(blocks.join("\n\n"));
    }
    if query.is_empty() {
        return Err(t("Manca customer o query.").into());
    }
    // The number as people write it, «#715628».
    let data = search_tickets(&z.c, &z.base, &z.token, query.trim_start_matches('#'), 30).await?;
    let ids: Vec<i64> = data.get("tickets").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    let lines = ticket_lines(&z, ids, max).await;
    Ok(if lines.is_empty() {
        tf("Nessun ticket per «{q}». Senza Elasticsearch Zammad cerca solo nel titolo e nel numero: per i ticket di una persona usa customer.", &[("q", &query)])
    } else {
        lines.join("\n")
    })
}

/// ticket_read: a ticket with all its messages, oldest first (`id` from the
/// link …/#ticket/zoom/ID, or `number`).
pub async fn tool_read(args: &Value) -> Result<String, String> {
    let z = Conn::open()?;
    let mut id = args.get("id").and_then(|v| v.as_i64().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0);
    let number = args.get("number").map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).unwrap_or_default();
    let number = number.trim().trim_start_matches('#').to_string();
    if id <= 0 && !number.is_empty() {
        let data = search_tickets(&z.c, &z.base, &z.token, &number, 10).await?;
        id = data.get("tickets").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_i64)
            .find(|i| data.pointer(&format!("/assets/Ticket/{i}/number")).and_then(Value::as_str) == Some(number.as_str()))
            .unwrap_or(0);
    }
    if id <= 0 && !number.is_empty() {
        return Err(tf("Nessun ticket con il numero {n}: controllalo, o cercalo con ticket_search.", &[("n", &number)]));
    }
    if id <= 0 {
        return Err(t("Manca id (dal link …/#ticket/zoom/ID) o number del ticket.").into());
    }
    let ticket = z.get(&format!("/api/v1/tickets/{id}?expand=true")).await?;
    let articles = z.get(&format!("/api/v1/ticket_articles/by_ticket/{id}")).await.unwrap_or(Value::Null);
    let messages: Vec<String> = articles.as_array().into_iter().flatten()
        .filter_map(|a| {
            let body = a.get("body").and_then(Value::as_str)?;
            let html = a.get("content_type").and_then(Value::as_str).unwrap_or_default().contains("html");
            let text = if html { crate::brain::html_text(body) } else { body.trim().to_string() };
            let from = a.get("from").and_then(Value::as_str).unwrap_or_default();
            let when = a.get("created_at").and_then(Value::as_str).and_then(|s| s.get(..16)).unwrap_or_default().replace('T', " ");
            let note = if a.get("internal").and_then(Value::as_bool) == Some(true) { format!(" ({})", t("nota interna")) } else { String::new() };
            let text: String = text.chars().take(2500).collect();
            (!text.trim().is_empty()).then(|| format!("{when} {from}{note}:\n{text}"))
        })
        .collect();
    let story: String = messages.join("\n---\n").chars().take(14_000).collect();
    Ok(format!("{}\n\n{story}", ticket_line(&z.base, id, &ticket)))
}

#[cfg(test)]
mod live {
    use super::*;
    use serde_json::json;

    /// The user's own Zammad, read only: a ticket found by its number from the
    /// chat's tools and from the card's search. `cargo test --lib zammad::live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_real_ticket_by_number() {
        tauri::async_runtime::block_on(async {
            let z = Conn::open().unwrap();
            let some = z.get("/api/v1/tickets?per_page=1&page=1").await.unwrap();
            let number = some.pointer("/0/number").and_then(Value::as_str).unwrap().to_string();
            assert!(tool_read(&json!({ "number": number })).await.unwrap().contains(&number));
            assert!(tool_search(&json!({ "query": format!("#{number}") })).await.unwrap().contains(&number));
            assert!(search(&number, 5).await.unwrap().iter().any(|h| h.title.contains(&number)));
            let data = search_tickets(&z.c, &z.base, &z.token, &number, 50).await.unwrap();
            assert!(!rows(&data, &z.base, &[], &[]).is_empty());
            println!("{}", tool_read(&json!({ "number": "1" })).await.unwrap_err());
        });
    }
}
