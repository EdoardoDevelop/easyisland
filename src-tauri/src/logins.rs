// The user's own logins for the pages of the Anteprima (Edoardo, 17 Dec 2026:
// «dammi la possibilità di salvare e gestire le password da farmi suggerire
// nell'anteprima»), as a browser does: typed once, saved after a yes, offered
// under the field the next time.
//
// - Passwords only in the Windows Credential Manager ("login:<id>"). The list
//   (site, user, name) in logins.bin, sealed for this Windows user (DPAPI).
// - The page's part (PAGE) runs in an isolated world of its own: the page
//   neither sees nor calls it, and the address it reports is the true one. It
//   gets the user names of that site only; a password goes into the page after
//   the user's own click (or Enter) on it, never by itself.
// - The chat signs in with them only through preview_login without an entry
//   (Edoardo, 18 Dec 2026: «la chat non utilizza le password salvate»): the
//   password goes into the page, never to the engine, and the user says
//   Consenti / Nega every time (permits::delicate_tool). While a tool drives
//   the tab (preview.rs `driven`) the list under the field neither shows nor
//   counts. Only what a person typed is offered for saving, so a login
//   written by preview_login never is.
// - Frames of another site and the pages' popups are not covered.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Url};

use crate::i18n::{t, tf};

/// The isolated world of PAGE, and the function it calls EasyIsland with.
const WORLD: &str = "easyisland-logins";
pub const BINDING: &str = "eiLogins";
const MAX_LOGINS: usize = 2000;
/// How long a password waits for the user's answer.
const OFFER_FOR: Duration = Duration::from_secs(300);

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Login {
    pub id: String,
    /// The page's origin: https://host[:port].
    pub site: String,
    pub user: String,
    /// The user's words to tell two of them apart (the same 192.168.1.1 at two customers).
    pub name: String,
    pub used: i64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Book {
    pub logins: Vec<Login>,
    /// Sites the user said «Mai» to.
    pub never: Vec<String>,
}

static BOOK: Mutex<Option<Book>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::settings::config_dir().join("logins.bin")
}

/// The list as saved. Err when it is there but cannot be read: never written over.
fn read() -> Result<Book, String> {
    match std::fs::read(path()) {
        Ok(b) => crate::secrets::dpapi(&b, false)
            .and_then(|j| serde_json::from_slice(&j).ok())
            .ok_or_else(|| t("L'elenco delle password salvate non si legge: non lo tocco.").to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Book::default()),
        Err(e) => Err(e.to_string()),
    }
}

fn with_book<R>(f: impl FnOnce(&mut Book) -> R) -> Result<R, String> {
    let mut g = BOOK.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(read()?);
    }
    Ok(f(g.get_or_insert_with(Book::default)))
}

/// A change to the list, kept only if it reached the disk.
fn change<R>(f: impl FnOnce(&mut Book) -> Result<R, String>) -> Result<R, String> {
    with_book(|b| {
        let mut next = b.clone();
        let out = f(&mut next)?;
        let sealed = serde_json::to_vec(&next).ok().and_then(|j| crate::secrets::dpapi(&j, true)).ok_or_else(|| t("Elenco non cifrato, non salvato.").to_string())?;
        crate::settings::write_atomic(&path(), &sealed).map_err(|e| e.to_string())?;
        *b = next;
        Ok(out)
    })?
}

fn key(id: &str) -> String {
    format!("login:{id}")
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn new_id() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{nanos:x}-{}", N.fetch_add(1, Ordering::Relaxed))
}

/// "https://host[:port]" of what the user wrote or the page says; a bare
/// address of the local network is http (offered on https too, `fits`).
fn origin(text: &str) -> Option<String> {
    let text = text.trim();
    let low = text.to_ascii_lowercase();
    let full = if low.starts_with("http://") || low.starts_with("https://") {
        text.to_string()
    } else if text.is_empty() || low == "null" || text.contains("://") || text.contains(char::is_whitespace) {
        return None;
    } else {
        let bare = Url::parse(&format!("http://{text}")).ok()?;
        let dotless = bare.host_str().is_some_and(|h| !h.contains('.'));
        let ip = bare.host_str().is_some_and(|h| h.parse::<std::net::IpAddr>().is_ok());
        format!("{}://{text}", if ip || dotless { "http" } else { "https" })
    };
    let u = Url::parse(&full).ok()?;
    u.host_str().filter(|h| !h.is_empty())?;
    Some(u.origin().ascii_serialization())
}

/// A login saved for `saved` is offered on `page`: the same address, with or
/// without "www.", and from http to https (never the other way round, nor to
/// another name of the same domain).
fn fits(saved: &str, page: &str) -> bool {
    if saved == page {
        return true;
    }
    let (Ok(a), Ok(b)) = (Url::parse(saved), Url::parse(page)) else { return false };
    let bare = |u: &Url| u.host_str().unwrap_or_default().trim_start_matches("www.").to_string();
    if bare(&a).is_empty() || bare(&a) != bare(&b) {
        return false;
    }
    match (a.scheme(), b.scheme()) {
        (x, y) if x == y => a.port() == b.port(),
        ("http", "https") => a.port().is_none() && b.port().is_none(),
        _ => false,
    }
}

/// The page's address in words: without https://.
fn shown(site: &str) -> String {
    site.strip_prefix("https://").unwrap_or(site).to_string()
}

// ── Impostazioni ─────────────────────────────────────────────────────────────

pub fn list() -> Result<Book, String> {
    with_book(|b| b.clone())
}

/// A login added (`id` empty) or changed; `password` empty = unchanged.
pub fn save(id: &str, site: &str, user: &str, name: &str, password: &str) -> Result<(), String> {
    let site = origin(site).ok_or_else(|| t("Indirizzo del sito non valido.").to_string())?;
    let cut = |s: &str| s.trim().chars().take(200).collect::<String>();
    let (user, name) = (cut(user), cut(name));
    if id.is_empty() {
        if password.is_empty() {
            return Err(t("Manca la password.").into());
        }
        let id = new_id();
        crate::secrets::set(&key(&id), password)?;
        let kept = change(|b| {
            if b.logins.len() >= MAX_LOGINS {
                return Err(t("Troppe password salvate.").into());
            }
            b.logins.push(Login { id: id.clone(), site: site.clone(), user, name, used: 0 });
            Ok(())
        });
        if kept.is_err() {
            let _ = crate::secrets::clear(&key(&id));
        }
        kept?;
    } else {
        if !with_book(|b| b.logins.iter().any(|l| l.id == id))? {
            return Err(t("Questa password non c'è più.").into());
        }
        if !password.is_empty() {
            crate::secrets::set(&key(id), password)?;
        }
        change(|b| {
            let l = b.logins.iter_mut().find(|l| l.id == id).ok_or_else(|| t("Questa password non c'è più.").to_string())?;
            l.site = site.clone();
            l.user = user;
            l.name = name;
            Ok(())
        })?;
    }
    crate::log::line(format!("anteprima: password salvata per {}", shown(&site)));
    Ok(())
}

pub fn delete(id: &str) -> Result<(), String> {
    // The password first: an entry without one can be deleted again, the other way round it would stay forever.
    if !with_book(|b| b.logins.iter().any(|l| l.id == id))? {
        return Ok(());
    }
    crate::secrets::clear(&key(id))?;
    change(|b| {
        b.logins.retain(|l| l.id != id);
        Ok(())
    })
}

/// Takes a site out of «Mai».
pub fn forgive(site: &str) -> Result<(), String> {
    change(|b| {
        b.never.retain(|s| s != site);
        Ok(())
    })
}

/// The password on the private clipboard, emptied after 30 s (dvc.rs).
pub async fn copy(id: &str) -> Result<(), String> {
    if !with_book(|b| b.logins.iter().any(|l| l.id == id))? {
        return Err(t("Questa password non c'è più.").into());
    }
    let password = crate::secrets::get(&key(id)).ok_or_else(|| t("La password non è più in Gestione credenziali di Windows.").to_string())?;
    crate::dvc::copy_private(password).await
}

// ── For the chat (preview_login without an entry) ────────────────────────────

/// The saved login for the page at `url`, as the vault's would be: the
/// password goes into the page and nowhere else. `want` = a user or a name,
/// when the site has more than one.
pub(crate) fn for_page(url: &str, want: &str) -> Result<crate::dvc::WebLogin, String> {
    let l = saved_for(url, want)?;
    let password = crate::secrets::get(&key(&l.id)).ok_or_else(|| t("La password non è più in Gestione credenziali di Windows.").to_string())?;
    Ok(crate::dvc::WebLogin { name: label(&l), url: l.site.clone(), user: l.user.clone(), password })
}

fn label(l: &Login) -> String {
    if l.name.is_empty() { l.user.clone() } else { format!("{} ({})", l.user, l.name) }
}

/// Which saved login `for_page` would use, its password not read: also asked
/// before the card, so nobody clicks Consenti for a sign-in that cannot be.
pub(crate) fn saved_for(url: &str, want: &str) -> Result<Login, String> {
    let site = origin(url).ok_or_else(|| t("La scheda non è una pagina web.").to_string())?;
    let all: Vec<Login> = with_book(|b| b.logins.iter().filter(|l| fits(&l.site, &site)).cloned().collect())?;
    let want = want.trim().to_lowercase();
    let picked: Vec<&Login> = if want.is_empty() { all.iter().collect() } else { all.iter().filter(|l| l.user.to_lowercase() == want || l.name.to_lowercase() == want).collect() };
    match picked.as_slice() {
        [one] => Ok((*one).clone()),
        [] if all.is_empty() => {
            Err(tf("Nessuna password salvata per {s} nell'Anteprima: usa user e password se l'utente li ha scritti in questa chat, entry con una voce di Devolutions, oppure chiedi all'utente di entrare lui. Per le prossime volte la può aggiungere in Impostazioni → Chat → Strumenti e lavoro.", &[("s", &shown(&site))]))
        }
        [] => Err(tf("Nessun accesso «{w}» per {s}. Salvati: {list}. Rifai con user.", &[("w", &want), ("s", &shown(&site)), ("list", &all.iter().map(label).collect::<Vec<_>>().join("; "))])),
        many => Err(tf("Più accessi salvati per {s}: {list}. Rifai con user (l'utente o il nome); se non sai quale, chiedilo all'utente.", &[("s", &shown(&site)), ("list", &many.iter().map(|l| label(l)).collect::<Vec<_>>().join("; "))])),
    }
}

/// After a sign-in with a saved login: its last use. Nothing to tell the chat.
pub(crate) fn mark_used(url: &str, name: &str) -> String {
    if let Some(site) = origin(url) {
        let _ = change(|b| {
            for l in b.logins.iter_mut().filter(|l| fits(&l.site, &site)) {
                let label = if l.name.is_empty() { l.user.clone() } else { format!("{} ({})", l.user, l.name) };
                if label == name {
                    l.used = now();
                }
            }
            Ok(())
        });
    }
    String::new()
}

// ── The question over the page ───────────────────────────────────────────────

/// A password typed and gone through, waiting for the user's answer. In memory only.
struct Pending {
    seq: u64,
    site: String,
    user: String,
    password: String,
    /// The saved login of the same user with another password.
    known: Option<String>,
}

/// What the Anteprima's page shows of it.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub site: String,
    pub user: String,
    /// Saved already, with another password.
    pub known: bool,
}

static OFFERS: Mutex<Vec<(u32, Pending)>> = Mutex::new(Vec::new());
/// The last password sent by each tab: an older one stops being followed.
static LAST: Mutex<Option<HashMap<u32, u64>>> = Mutex::new(None);
/// The user typed on a first page, for the password asked on the next.
static USERS: Mutex<Vec<(u32, String, String, Instant)>> = Mutex::new(Vec::new());

fn offers() -> std::sync::MutexGuard<'static, Vec<(u32, Pending)>> {
    OFFERS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn offer_of(tab: u32) -> Option<Offer> {
    offers().iter().find(|(t, _)| *t == tab).map(|(_, p)| Offer { site: shown(&p.site), user: p.user.clone(), known: p.known.is_some() })
}

/// The tab closed: what it was asking goes.
pub fn forget(tab: u32) {
    offers().retain(|(t, _)| *t != tab);
    USERS.lock().unwrap_or_else(|e| e.into_inner()).retain(|(t, ..)| *t != tab);
    if let Some(m) = LAST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(&tab);
    }
}

/// The user's answer: "save", "update", "apart", "never" or anything else = no.
pub fn answer(app: &AppHandle, tab: u32, choice: &str) -> Result<(), String> {
    let Some((tab, p)) = ({
        let mut all = offers();
        all.iter().position(|(t, _)| *t == tab).map(|i| all.remove(i))
    }) else {
        return Ok(());
    };
    let done = match (choice, &p.known) {
        ("update", Some(id)) => {
            let old = with_book(|b| b.logins.iter().find(|l| l.id == *id).cloned())?;
            match old {
                Some(l) => save(&l.id, &l.site, &l.user, &l.name, &p.password),
                None => save("", &p.site, &p.user, "", &p.password),
            }
        }
        ("save" | "update" | "apart", _) => save("", &p.site, &p.user, "", &p.password),
        ("never", _) => change(|b| {
            if !b.never.contains(&p.site) {
                b.never.push(p.site.clone());
            }
            Ok(())
        }),
        _ => Ok(()),
    };
    if done.is_err() {
        // Not saved: the question stays, to try again.
        offers().push((tab, p));
    }
    crate::preview::offers_changed(app);
    done
}

// ── The page ─────────────────────────────────────────────────────────────────

/// Hooks a tab's new browser: the binding in the isolated world, then PAGE in
/// every document (now too, if one is already there).
pub fn install(core: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2) {
    crate::preview::cdp(core, "Page.enable", &json!({}), |_| {});
    crate::preview::cdp(core, "Runtime.addBinding", &json!({ "name": BINDING, "executionContextName": WORLD }), |_| {});
    crate::preview::cdp(core, "Page.addScriptToEvaluateOnNewDocument", &json!({ "source": PAGE, "worldName": WORLD, "runImmediately": true }), |_| {});
}

fn on(app: &AppHandle) -> bool {
    use tauri::Manager;
    app.try_state::<crate::Shared>().is_some_and(|s| s.settings.lock().unwrap_or_else(|e| e.into_inner()).preview_passwords)
}

/// `Runtime.bindingCalled` of a tab (the main thread: the work goes elsewhere).
pub fn event(tab: u32, raw: &str) {
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return };
    if v.get("name").and_then(Value::as_str) != Some(BINDING) {
        return;
    }
    let Some(ctx) = v.get("executionContextId").and_then(Value::as_i64) else { return };
    let Some(m) = v.get("payload").and_then(Value::as_str).and_then(|p| serde_json::from_str::<Value>(p).ok()) else { return };
    let Some(app) = crate::preview::app().filter(|a| on(a)) else { return };
    let s = |k: &str| m.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let Some(site) = origin(&s("origin")) else { return };
    match s("t").as_str() {
        "ask" if !crate::preview::driven(tab) => {
            tauri::async_runtime::spawn(async move { suggest(&app, tab, ctx, &site).await });
        }
        "pick" if !crate::preview::driven(tab) => {
            let id = s("id");
            tauri::async_runtime::spawn(async move { pick(&app, tab, ctx, &site, &id).await });
        }
        "user" => {
            let mut all = USERS.lock().unwrap_or_else(|e| e.into_inner());
            all.retain(|(t, _, _, at)| *t != tab && at.elapsed() < OFFER_FOR);
            all.push((tab, site, s("user").chars().take(200).collect(), Instant::now()));
        }
        "typed" => {
            let (mut user, password) = (s("user").trim().chars().take(200).collect::<String>(), s("password"));
            if password.is_empty() {
                return;
            }
            if user.is_empty() {
                user = USERS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(t, o, _, at)| *t == tab && *o == site && at.elapsed() < OFFER_FOR).map(|(_, _, u, _)| u.clone()).unwrap_or_default();
            }
            tauri::async_runtime::spawn(async move { follow(&app, tab, ctx, site, user, password).await });
        }
        _ => {}
    }
}

/// The saved logins of the page's site under the field, the last used first.
async fn suggest(app: &AppHandle, tab: u32, ctx: i64, site: &str) {
    let mut found: Vec<Login> = with_book(|b| b.logins.iter().filter(|l| fits(&l.site, site)).cloned().collect()).unwrap_or_default();
    if found.is_empty() {
        return;
    }
    found.sort_by_key(|l| std::cmp::Reverse(l.used));
    let rows: Vec<Value> = found.iter().take(30).map(|l| json!({ "id": l.id, "user": if l.user.is_empty() { t("senza utente").to_string() } else { l.user.clone() }, "name": l.name })).collect();
    let _ = crate::preview::eval_in(app, tab, ctx, &format!("globalThis.__eiLogins && __eiLogins.show({}, {})", json!(rows), json!(t("Password salvate in EasyIsland")))).await;
}

/// The user chose one: into the page's fields, not sent.
async fn pick(app: &AppHandle, tab: u32, ctx: i64, site: &str, id: &str) {
    let Ok(Some(l)) = with_book(|b| b.logins.iter().find(|l| l.id == id && fits(&l.site, site)).cloned()) else { return };
    let Some(password) = crate::secrets::get(&key(&l.id)) else {
        crate::log::line(format!("anteprima: la password di {} non è più in Gestione credenziali", shown(&l.site)));
        let _ = crate::preview::eval_in(app, tab, ctx, &format!("globalThis.__eiLogins && __eiLogins.say({})", json!(t("La password non è più in Gestione credenziali di Windows.")))).await;
        return;
    };
    let done = crate::preview::eval_in(app, tab, ctx, &format!("globalThis.__eiLogins && __eiLogins.fill({}, {})", json!(l.user), json!(password))).await;
    drop(password);
    if done.is_ok() {
        let _ = change(|b| {
            if let Some(l) = b.logins.iter_mut().find(|l| l.id == id) {
                l.used = now();
            }
            Ok(())
        });
    }
}

/// A password the user typed and sent: asked about only once the login went
/// through (its field is gone and the page asks for no other), never for a wrong one.
async fn follow(app: &AppHandle, tab: u32, ctx: i64, site: String, user: String, password: String) {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    LAST.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(tab, seq);
    let last = || LAST.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&tab).copied()) == Some(seq);
    let mut gone = 0;
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(800)).await;
        if !last() {
            return;
        }
        match crate::preview::loading(app, tab) {
            None => return,
            Some(true) => {
                gone = 0;
                continue;
            }
            Some(false) => {}
        }
        let here = crate::preview::eval_in(app, tab, ctx, "!!(globalThis.__eiLogins && __eiLogins.still())").await.is_ok_and(|v| v == Value::Bool(true));
        gone = if here || crate::preview::asks_login(app, tab).await { 0 } else { gone + 1 };
        // Twice in a row: a page on its way to «wrong password» is empty for a moment.
        if gone == 2 {
            break;
        }
    }
    if gone < 2 || !last() {
        return;
    }
    let Ok((never, same)) = with_book(|b| (b.never.contains(&site), b.logins.iter().filter(|l| fits(&l.site, &site) && l.user.eq_ignore_ascii_case(&user)).cloned().collect::<Vec<_>>())) else { return };
    if never || same.iter().any(|l| crate::secrets::get(&key(&l.id)).as_deref() == Some(password.as_str())) {
        return;
    }
    {
        let mut all = offers();
        all.retain(|(t, _)| *t != tab);
        all.push((tab, Pending { seq, site, user, password, known: same.first().map(|l| l.id.clone()) }));
    }
    crate::preview::offers_changed(app);
    tokio::time::sleep(OFFER_FOR).await;
    let before = offers().len();
    offers().retain(|(_, p)| p.seq != seq);
    if offers().len() != before {
        crate::preview::offers_changed(app);
    }
}

/// In every document of a tab, in the isolated world: finds the login fields,
/// draws the list under them (closed shadow, above any dialog), fills them in
/// and tells what the user typed when they send it.
const PAGE: &str = r##"(() => {
  if (globalThis.__eiLogins || !/^https?:$/.test(location.protocol)) return;
  const send = (m) => { try { eiLogins(JSON.stringify(Object.assign(m, { origin: location.origin }))); } catch (e) {} };
  const shown = (e) => !!e && e.isConnected && e.getClientRects().length > 0 && !e.disabled && !e.readOnly && e.checkVisibility({ visibilityProperty: true });
  const typed = new WeakSet(), secret = new WeakSet();
  const isInput = (e) => e instanceof HTMLInputElement;
  // A password shown with the «eye» is a text field: still a password.
  const isPass = (e) => isInput(e) && (e.type === "password" || secret.has(e));
  const auto = (e) => (e.getAttribute("autocomplete") || "").toLowerCase();
  const isText = (e) => isInput(e) && /^(text|email|tel)$/.test(e.type) && !secret.has(e);
  const named = (e) => /user|login|log-in|utente|account|e-?mail|username/i.test([e.name, e.id, auto(e), e.placeholder, e.getAttribute("aria-label")].join(" "));
  const inputs = (box) => Array.from(box.querySelectorAll("input")).filter(shown);
  /** The login around a field: its form, else the nearest box with a password in it. */
  const around = (el) => {
    let box = el.form;
    if (!box) for (box = el.parentElement; box && !Array.from(box.querySelectorAll("input")).some((e) => isPass(e) && shown(e)); box = box.parentElement);
    box = box || el.getRootNode();
    const all = inputs(box), pass = all.filter(isPass), texts = all.filter(isText);
    const before = pass[0] ? texts.filter((e) => e.compareDocumentPosition(pass[0]) & Node.DOCUMENT_POSITION_FOLLOWING) : texts;
    const user = before.find((e) => auto(e).includes("username")) || before.filter(named).pop() || (pass[0] ? before[before.length - 1] : null) || null;
    return { box, pass, texts, user };
  };
  /** The field is one to offer a login for. */
  const wanted = (el) => {
    if (!isInput(el) || !shown(el)) return false;
    if (isPass(el)) return !auto(el).includes("new-password");
    if (!isText(el)) return false;
    const a = around(el);
    if (a.pass.length) return a.user === el && !a.pass.every((p) => auto(p).includes("new-password"));
    // The user alone on a first page.
    return auto(el).includes("username") || (a.user === el && a.texts.length <= 2 && /user|login|log-in|utente|account|sign-?in|accedi/i.test([el.name, el.id, el.placeholder, location.pathname].join(" ")));
  };

  let field = null, host = null, rows = [], at = -1, since = 0;
  const close = () => { if (host) host.remove(); host = null; rows = []; at = -1; };
  const place = () => {
    if (!host) return;
    if (!shown(field)) return close();
    const r = field.getBoundingClientRect(), h = host.offsetHeight, w = Math.max(r.width, 240);
    const below = r.bottom + 4 + h <= innerHeight || r.top - 4 - h < 0;
    host.style.setProperty("width", Math.min(w, innerWidth - 8) + "px", "important");
    host.style.setProperty("left", Math.max(4, Math.min(r.left, innerWidth - w - 4)) + "px", "important");
    host.style.setProperty("top", (below ? r.bottom + 4 : r.top - 4 - h) + "px", "important");
  };
  const light = () => { rows.forEach((b, i) => b.classList.toggle("on", i === at)); if (rows[at]) rows[at].scrollIntoView({ block: "nearest" }); };
  // The page must not hide the list and have it clicked blind.
  const seen = () => { for (let e = host; e; e = e.parentElement) if (parseFloat(getComputedStyle(e).opacity) < 0.9) return false; return performance.now() - since > 250; };
  const draw = (title) => {
    close();
    host = document.createElement("div");
    for (const [k, v] of [["all", "initial"], ["position", "fixed"], ["margin", "0"], ["inset", "auto"], ["padding", "0"], ["border", "0"], ["background", "transparent"], ["overflow", "visible"], ["z-index", "2147483647"], ["display", "block"]]) host.style.setProperty(k, v, "important");
    const root = host.attachShadow({ mode: "closed" });
    const css = new CSSStyleSheet();
    css.replaceSync(`.box{font:13px/1.35 "Segoe UI Variable Text","Segoe UI",system-ui,sans-serif;color:#fff;background:#2b2b2b;border:1px solid rgba(255,255,255,.14);border-radius:10px;box-shadow:0 10px 30px rgba(0,0,0,.4);padding:4px;max-height:260px;overflow:auto;box-sizing:border-box}
.t{color:#b5b5b5;font-size:11px;padding:4px 9px 5px}
button{all:unset;display:block;box-sizing:border-box;width:100%;padding:6px 9px;border-radius:7px;cursor:pointer;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
button:hover,button.on{background:rgba(255,255,255,.1)}
small{color:#b5b5b5;font-size:11.5px;margin-left:8px}
@media (prefers-color-scheme:light){.box{color:#1b1b1b;background:#fff;border-color:rgba(0,0,0,.14);box-shadow:0 10px 30px rgba(0,0,0,.18)}.t,small{color:#5f5f5f}button:hover,button.on{background:rgba(0,0,0,.06)}}`);
    root.adoptedStyleSheets = [css];
    const box = document.createElement("div");
    box.className = "box";
    const head = document.createElement("div");
    head.className = "t";
    head.textContent = title;
    box.append(head);
    root.append(box);
    // The field keeps the keyboard.
    box.addEventListener("mousedown", (e) => e.preventDefault());
    (field.closest("dialog[open],[popover]") || document.documentElement).append(host);
    try { host.popover = "manual"; host.showPopover(); } catch (e) {}
    since = performance.now();
    return box;
  };
  const choose = (id) => { if (seen()) { send({ t: "pick", id }); close(); } };

  globalThis.__eiLogins = {
    show(list, title) {
      if (!shown(field) || field.getRootNode().activeElement !== field) return;
      const box = draw(title);
      for (const l of list) {
        const b = document.createElement("button");
        b.textContent = l.user;
        if (l.name) { const s = document.createElement("small"); s.textContent = l.name; b.append(s); }
        b.addEventListener("click", (e) => { if (e.isTrusted) choose(l.id); });
        b.dataset.id = l.id;
        rows.push(b);
        box.append(b);
      }
      place();
    },
    say(text) { if (shown(field)) { draw(text); place(); } },
    fill(user, pass) {
      if (!field || !field.isConnected) return false;
      const a = around(field);
      const set = (el, v) => {
        el.focus();
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(el, v);
        typed.delete(el);
        el.dispatchEvent(new Event("input", { bubbles: true, composed: true }));
        el.dispatchEvent(new Event("change", { bubbles: true }));
      };
      quiet = performance.now();
      const u = isPass(field) ? a.user : field;
      const p = isPass(field) ? field : a.pass.find((e) => !auto(e).includes("new-password"));
      if (u && user) set(u, user);
      if (p) set(p, pass);
      close();
      return true;
    },
    /** The password sent is still there, in front of the user. */
    still() { return shown(sent); },
  };

  let quiet = -1e9, sent = null, alive = () => document.hasFocus() && performance.now() - quiet > 600;
  const ask = (el) => { if (!wanted(el)) return; field = el; send({ t: "ask" }); };
  const target = (e) => e.composedPath()[0];
  const on = (type, f) => addEventListener(type, f, true);
  on("focusin", (e) => { const el = target(e); if (el !== field) close(); if (alive()) ask(el); });
  on("click", (e) => {
    if (!e.isTrusted) return;
    const el = target(e);
    if (isInput(el) && !host && alive()) ask(el);
    const b = el instanceof Element && el.closest("button,[role=button],input[type=submit],input[type=button],input[type=image]");
    if (b && !/annulla|cancel|dimenticat|forgot|mostra|show|visib/i.test([b.innerText, b.value, b.title, b.getAttribute("aria-label")].join(" "))) grab(b);
  });
  on("focusout", () => setTimeout(() => { if (host && field && field.getRootNode().activeElement !== field) close(); }, 150));
  on("pointerdown", (e) => { if (host && target(e) !== field && e.composedPath().indexOf(host) < 0) close(); });
  on("scroll", () => place());
  on("resize", () => place());
  on("input", (e) => {
    const el = target(e);
    if (!e.isTrusted || !isInput(el)) return;
    if (el.type === "password") secret.add(el);
    if (isPass(el)) typed.add(el);
    if (host) close();
  });
  on("keydown", (e) => {
    if (!e.isTrusted) return;
    const el = target(e);
    if (host && rows.length) {
      const stop = () => { e.preventDefault(); e.stopImmediatePropagation(); };
      if (e.key === "ArrowDown" || e.key === "ArrowUp") { stop(); at = (at + (e.key === "ArrowDown" ? 1 : at < 0 ? 0 : -1) + rows.length) % rows.length; return light(); }
      if (e.key === "Enter" && at >= 0) { stop(); return choose(rows[at].dataset.id); }
      if (e.key === "Escape") { stop(); return close(); }
    } else if (e.key === "ArrowDown" && isInput(el)) ask(el);
    if (e.key === "Enter" && isInput(el)) grab(el);
  });
  on("change", (e) => {
    const el = target(e);
    if (e.isTrusted && isText(el) && el.value && wanted(el) && !around(el).pass.length) send({ t: "user", user: el.value });
  });
  on("submit", (e) => { const f = target(e); if (f instanceof HTMLFormElement) grab(inputs(f).find(isPass)); });
  /** What the user typed in the login `el` is part of, as it is sent. */
  function grab(el) {
    if (!el) return;
    const form = isInput(el) ? el : null;
    let a = form ? around(form) : null;
    if (!a) {
      let box = el.closest("form") || el.parentElement;
      for (let i = 0; box && i < 8 && !inputs(box).some(isPass); i++) box = box.parentElement;
      const p = box && inputs(box).find(isPass);
      if (!p) return;
      a = around(p);
    }
    const full = a.pass.filter((p) => p.value);
    // A change of password: the new one, written twice.
    const n = full.length, p = n > 1 && full[n - 1].value === full[n - 2].value ? full[n - 1] : full[0];
    if (!p || !typed.has(p) || p.value.length > 500) return;
    sent = p;
    send({ t: "typed", user: a.user ? a.user.value : "", password: p.value });
  }
  if (document.activeElement && document.hasFocus()) ask(document.activeElement);
})()"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_as_the_user_writes_them() {
        assert_eq!(origin("example.com").as_deref(), Some("https://example.com"));
        assert_eq!(origin("https://Example.com/login?x=1").as_deref(), Some("https://example.com"));
        assert_eq!(origin("192.168.1.1:8443/ui").as_deref(), Some("http://192.168.1.1:8443"));
        assert_eq!(origin("https://nas.lan:5001").as_deref(), Some("https://nas.lan:5001"));
        assert_eq!(origin("nas").as_deref(), Some("http://nas"));
        for bad in ["", "  ", "ftp://a.it", "a b", "null", "javascript:alert(1)"] {
            assert!(origin(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn offered_only_on_their_site() {
        assert!(fits("https://a.it", "https://a.it"));
        assert!(fits("https://www.a.it", "https://a.it"));
        assert!(fits("http://192.168.1.1", "https://192.168.1.1"));
        assert!(!fits("https://a.it", "http://a.it"));
        assert!(!fits("https://a.it", "https://b2b.a.it"));
        assert!(!fits("https://a.it", "https://a.it.evil.com"));
        assert!(!fits("https://a.it", "https://a.it:8443"));
        assert!(!fits("http://192.168.1.1", "http://192.168.1.2"));
        assert!(!fits("http://192.168.1.1:8080", "https://192.168.1.1"));
    }

    /// The real Credential Manager and a list of its own:
    /// APPDATA=<empty folder> cargo test -p easyisland saved_for_real -- --ignored
    #[test]
    #[ignore]
    fn saved_for_real() {
        assert!(!path().exists(), "APPDATA must be an empty folder: {}", path().display());
        save("", "192.168.1.1", "admin", "Studio Rossi", "Prova-123!").unwrap();
        save("", "example.com/login", "mario", "", "Prova-456!").unwrap();
        let all = list().unwrap().logins;
        assert_eq!(all.len(), 2);
        assert_eq!(crate::secrets::get(&key(&all[0].id)).as_deref(), Some("Prova-123!"));
        // On disk: sealed, and without passwords even once opened.
        let disk = std::fs::read(path()).unwrap();
        assert!(!String::from_utf8_lossy(&disk).contains("admin"));
        let open = String::from_utf8(crate::secrets::dpapi(&disk, false).unwrap()).unwrap();
        assert!(open.contains("admin") && !open.contains("Prova-"));
        // Changed without a password: the old one stays; read again from the disk.
        save(&all[0].id, "192.168.1.1", "root", "Farmacia", "").unwrap();
        *BOOK.lock().unwrap() = None;
        assert_eq!(list().unwrap().logins[0].user, "root");
        assert_eq!(crate::secrets::get(&key(&all[0].id)).as_deref(), Some("Prova-123!"));
        // The chat's preview_login: only the page's site, one at a time.
        save("", "192.168.1.1", "admin", "Studio Rossi", "Prova-000!").unwrap();
        assert!(for_page("https://192.168.1.1/login", "").err().unwrap().contains("Più accessi"));
        assert_eq!(for_page("https://192.168.1.1/login", "farmacia").unwrap().password, "Prova-123!");
        assert_eq!(for_page("https://192.168.1.1/", "Studio Rossi").unwrap().user, "admin");
        assert!(for_page("https://192.168.1.2/", "").err().unwrap().contains("Nessuna password"));
        assert_eq!(for_page("https://example.com/x", "").unwrap().password, "Prova-456!");
        let extra = list().unwrap().logins.into_iter().find(|l| l.user == "admin").unwrap();
        delete(&extra.id).unwrap();
        assert!(save("", "a b", "x", "", "y").is_err() && save("", "a.it", "x", "", "").is_err());
        for l in &all {
            delete(&l.id).unwrap();
            assert!(crate::secrets::get(&key(&l.id)).is_none());
        }
        assert!(list().unwrap().logins.is_empty());
        // A list that cannot be read is never written over.
        std::fs::write(path(), b"rotto").unwrap();
        *BOOK.lock().unwrap() = None;
        assert!(save("", "a.it", "x", "", "Prova-789!").is_err());
        assert_eq!(std::fs::read(path()).unwrap(), b"rotto");
        let _ = std::fs::remove_file(path());
    }
}
