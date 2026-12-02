// An integration's own page in the Anteprima window, with its real data
// (Edoardo, 30 Nov 2026: the chat sees and uses the integrations it changes
// or uses, as the user does in the island).
//
// The Anteprima's tab opens http://eipage.localhost/__vista/<id>: a small
// page of EasyIsland (`view_response`) holding the integration's page in the
// same sandboxed frame as the island's card, with the same bridge
// (custom_page_bridge.js). The page's requests reach that wrapper and go on
// with `fetch` to /__op/<id> (`op_response`): Rust passes them to the island
// (event `custom-page-relay`), which answers them as its card does
// (src/views/custom.ts `relayPage`), and the answer comes back here
// (`relay_done`, lib.rs `custom_page_relay_done`).
//
// Guards: every request carries the key of that integration (random, kept in
// memory for this run, written only in the wrapper's page); another site in
// the Anteprima cannot read it, and the page inside the frame cannot fetch
// eipage (its CSP allows only https). Deleting a record and running a script
// still wait for the user's click in the island (the card opens in its own
// window): the chat clicking in the Anteprima never confirms them.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

use crate::i18n::{t, tf};

const VIEW_PREFIX: &str = "/__vista/";
const OP_PREFIX: &str = "/__op/";
pub const ORIGIN: &str = "http://eipage.localhost";
/// The most a request may carry (a file the page saves travels as bytes).
const MAX_BODY: usize = 64 * 1024 * 1024;
/// How long a request waits for the island: an action may wait for a click.
const WAIT: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// The key of each integration opened in the Anteprima, for this run.
static KEYS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
/// Requests passed to the island, waiting for its answer.
type Waiting = HashMap<String, tokio::sync::oneshot::Sender<Result<Value, String>>>;
static WAITING: Mutex<Option<Waiting>> = Mutex::new(None);
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// 128 random bits: the hasher's keys come from the system's random source.
fn random_hex() -> String {
    use std::hash::BuildHasher;
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let a = std::collections::hash_map::RandomState::new().hash_one(n);
    let b = std::collections::hash_map::RandomState::new().hash_one(n ^ 0x9e37_79b9_7f4a_7c15);
    format!("{a:016x}{b:016x}")
}

fn key_of(id: &str) -> String {
    let mut keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
    keys.get_or_insert_with(HashMap::new).entry(id.to_string()).or_insert_with(random_hex).clone()
}

/// The address of an integration in the Anteprima.
pub fn url(id: &str) -> String {
    format!("{ORIGIN}{VIEW_PREFIX}{id}")
}

pub fn is_view(path: &str) -> bool {
    path.starts_with(VIEW_PREFIX)
}

pub fn is_op(path: &str) -> bool {
    path.starts_with(OP_PREFIX)
}

fn id_after(path: &str, prefix: &str) -> String {
    path.strip_prefix(prefix).unwrap_or_default().split(['/', '?', '#']).next().unwrap_or_default().to_string()
}

/// A short mark of a text: the wrapper reloads the frame when the page changes.
fn mark(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:x}")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn js_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()).replace('<', "\\u003c")
}

/// What the wrapper may do: its own script and style, requests to EasyIsland
/// only, the integration's page in a frame, never inside another page.
const VIEW_CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
connect-src http://eipage.localhost; frame-src http://eipage.localhost; img-src data:; \
form-action 'none'; base-uri 'none'; frame-ancestors 'none'";

/// /__vista/<id>: the wrapper with the page's frame and the relay.
pub fn view_response(path: &str) -> tauri::http::Response<Vec<u8>> {
    let id = id_after(path, VIEW_PREFIX);
    let builder = tauri::http::Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .header("Content-Security-Policy", VIEW_CSP)
        .header("Cache-Control", "no-store")
        .header("X-Frame-Options", "DENY")
        .header("X-Content-Type-Options", "nosniff");
    let found = if crate::custom::valid_id(&id) { crate::custom::get(&id) } else { None };
    let Some(c) = found.filter(|c| !c.page.trim().is_empty()) else {
        let text = html_escape(&t("Questa integrazione non c'è o non ha una pagina sua."));
        let body = format!("<!doctype html><meta charset=\"utf-8\"><title>EasyIsland</title><p style=\"font:14px 'Segoe UI',sans-serif;padding:24px\">{text}</p>");
        return builder.status(404).body(body.into_bytes()).unwrap_or_default();
    };
    let page = VIEW_PAGE
        .replace("__TITLE__", &html_escape(&format!("{} — EasyIsland", c.name)))
        .replace("__NAME__", &html_escape(&c.name))
        .replace("__SRC__", &format!("/{}?v={}", c.id, mark(&c.page)))
        .replace("__KEY__", &js_string(&key_of(&c.id)))
        .replace("__ID__", &js_string(&c.id))
        .replace("__FAILED__", &js_string(&t("EasyIsland non risponde.")));
    builder.status(200).body(page.into_bytes()).unwrap_or_default()
}

/// The wrapper: the frame grows with its page (as in the island's card, up
/// to 40,000 px) and this page scrolls; theme from the island; records and
/// the page read again when they change elsewhere (checked every 2 s while
/// the tab is in sight).
const VIEW_PAGE: &str = r#"<!doctype html>
<html lang="it"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>__TITLE__</title>
<style>html,body{margin:0;background:#fff;color:#111}body{padding:12px 14px 20px}iframe{display:block;width:100%;height:100vh;border:0}</style>
</head><body>
<iframe id="ei-page" title="__NAME__" sandbox="allow-scripts allow-forms" allow="camera; microphone; geolocation; display-capture; clipboard-read; clipboard-write; fullscreen" referrerpolicy="no-referrer" src="__SRC__"></iframe>
<script>
(() => {
  const KEY = __KEY__, ID = __ID__, FAILED = __FAILED__, MAX = 40000;
  const frame = document.getElementById("ei-page");
  const call = async (op, args) => {
    const r = await fetch("/__op/" + encodeURIComponent(ID), {
      method: "POST",
      headers: { "content-type": "application/json", "x-ei-key": KEY },
      body: JSON.stringify({ op, args: args || {} }),
    });
    let j = null;
    try { j = await r.json(); } catch (e) { throw new Error(FAILED); }
    if (!j || !j.ok) throw new Error((j && j.error) || FAILED);
    return j.value;
  };
  const send = (event, value) => { if (frame.contentWindow) frame.contentWindow.postMessage({ ei: 1, event, value }, "*"); };
  const theme = async () => {
    try {
      const th = await call("__theme", {});
      const v = (th && th.vars) || {};
      document.documentElement.style.background = v.card || "";
      document.documentElement.style.colorScheme = th.scheme === "light" ? "light" : "dark";
      document.body.style.background = v.card || "";
      send("theme", th);
    } catch (e) { /* the page keeps its own look */ }
  };
  addEventListener("message", async (e) => {
    if (e.source !== frame.contentWindow) return;
    const m = e.data;
    if (!m || m.ei !== 1 || typeof m.op !== "string") return;
    if (m.op === "ready") { theme(); return; }
    if (m.op === "focus") return;
    if (m.op === "height") {
      frame.style.height = Math.min(MAX, Math.max(40, Number(m.args) || 0)) + "px";
      return;
    }
    const reply = (x) => { if (frame.contentWindow) frame.contentWindow.postMessage(Object.assign({ ei: 1, id: m.id }, x), "*"); };
    try {
      const value = await call(m.op, m.args && typeof m.args === "object" ? m.args : {});
      reply({ ok: true, value });
      if (m.op === "save" || m.op === "remove" || m.op === "kv" || m.op === "action") send("records", null);
    } catch (err) {
      reply({ ok: false, error: String((err && err.message) || err).replace(/^Error:\s*/, "") });
    }
  });
  let rev = null;
  const tick = async () => {
    if (document.visibilityState !== "visible") return;
    try {
      const r = await call("__rev", {});
      if (rev && r.page !== rev.page) { location.reload(); return; }
      if (rev && r.records !== rev.records) send("records", null);
      rev = r;
    } catch (e) { /* tried again in 2 s */ }
  };
  setInterval(tick, 2000);
  tick();
})();
</script>
</body></html>"#;

fn json_response(status: u16, body: Value) -> tauri::http::Response<Vec<u8>> {
    tauri::http::Response::builder()
        .status(status)
        .header("Content-Type", "application/json; charset=utf-8")
        .header("Cache-Control", "no-store")
        .header("X-Content-Type-Options", "nosniff")
        .body(body.to_string().into_bytes())
        .unwrap_or_default()
}

fn refused(status: u16, error: &str) -> tauri::http::Response<Vec<u8>> {
    json_response(status, json!({ "ok": false, "error": error }))
}

/// When the records file was last written (ms), 0 without one.
fn records_mark(id: &str) -> u64 {
    std::fs::metadata(crate::custom::records_file(id))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Whether a request may act for integration `id`: its key, from EasyIsland's own pages.
fn allowed(req: &tauri::http::Request<Vec<u8>>, id: &str) -> bool {
    let header = |name: &str| req.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    let origin = header("origin");
    if !origin.is_empty() && origin != ORIGIN {
        return false;
    }
    let given = header("x-ei-key");
    let known = KEYS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|k| k.get(id).cloned());
    match known {
        // Same length, every byte compared: no early way out.
        Some(k) if k.len() == given.len() => k.bytes().zip(given.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0,
        _ => false,
    }
}

/// /__op/<id>: a request of the page, answered by the island.
pub async fn op_response(app: &AppHandle, req: tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let id = id_after(req.uri().path(), OP_PREFIX);
    if req.method() != tauri::http::Method::POST {
        return refused(405, "POST");
    }
    if !crate::custom::valid_id(&id) || !allowed(&req, &id) {
        return refused(403, &t("Richiesta non consentita."));
    }
    if req.body().len() > MAX_BODY {
        return refused(413, &t("Richiesta troppo grande."));
    }
    let Ok(msg) = serde_json::from_slice::<Value>(req.body()) else {
        return refused(400, &t("Richiesta non valida."));
    };
    let op = msg.get("op").and_then(Value::as_str).unwrap_or_default().to_string();
    let args = msg.get("args").cloned().filter(Value::is_object).unwrap_or_else(|| json!({}));
    if op.is_empty() || op.len() > 40 {
        return refused(400, &t("Richiesta non valida."));
    }
    let Some(c) = crate::custom::get(&id) else {
        return refused(404, &t("Integrazione non trovata."));
    };
    // What changed, without the island: the wrapper's check every 2 s.
    if op == "__rev" {
        return json_response(200, json!({ "ok": true, "value": { "records": records_mark(&id), "page": mark(&c.page) } }));
    }
    match relay(app, &id, &op, args).await {
        Ok(value) => json_response(200, json!({ "ok": true, "value": value })),
        Err(error) => json_response(200, json!({ "ok": false, "error": error })),
    }
}

/// A request passed to the island, and its answer.
async fn relay(app: &AppHandle, id: &str, op: &str, args: Value) -> Result<Value, String> {
    let req = format!("v{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let (tx, rx) = tokio::sync::oneshot::channel();
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(req.clone(), tx);
    let sent = app.emit_to(crate::island::WINDOW_LABEL, "custom-page-relay", json!({ "req": req, "id": id, "op": op, "args": args }));
    let got = if sent.is_ok() { tokio::time::timeout(WAIT, rx).await.ok().and_then(Result::ok) } else { None };
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(|m| m.remove(&req));
    got.unwrap_or_else(|| Err(t("L'isola non ha risposto: riprova.").into()))
}

/// The island's answer (lib.rs `custom_page_relay_done`).
pub fn relay_done(req: &str, ok: bool, value: Value, error: String) {
    let tx = WAITING.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|m| m.remove(req));
    if let Some(tx) = tx {
        let _ = tx.send(if ok { Ok(value) } else { Err(error) });
    }
}

/// `custom_view`: the integration's page in the Anteprima, with its data.
pub fn tool_view(app: &AppHandle, args: &Value) -> Result<String, String> {
    let id = args.get("id").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let c = crate::custom::get(&id).ok_or(t("Integrazione non trovata."))?;
    if c.page.trim().is_empty() {
        return Err(tf(
            "«{name}» non ha una pagina sua: per vedere il documento usa custom_preview, per le schede custom_records.",
            &[("name", &c.name)],
        ));
    }
    let tab = crate::preview::open(app, &url(&c.id), crate::preview::Place::Reuse, false, true)?;
    crate::log::line(format!("anteprima: integrazione {} aperta (scheda {tab})", c.id));
    Ok(tf(
        "«{name}» è aperta nell'Anteprima con i dati veri (scheda {tab}). Guardala con preview_screenshot o preview_snapshot, cerca gli errori con preview_console; preview_click e preview_type la usano come l'utente: le schede si salvano davvero, mentre eliminazioni e script aspettano il clic dell'utente nell'isola. Si aggiorna da sola quando cambiano le schede o la pagina.",
        &[("name", &c.name), ("tab", &tab.to_string())],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_marks() {
        assert_eq!(id_after("/__vista/clienti-ddt", VIEW_PREFIX), "clienti-ddt");
        assert_eq!(id_after("/__op/ddt?x=1", OP_PREFIX), "ddt");
        assert_eq!(id_after("/__op/", OP_PREFIX), "");
        assert!(is_view("/__vista/a") && !is_view("/a") && is_op("/__op/a"));
        assert_ne!(mark("a"), mark("b"));
        assert_eq!(js_string("</script>"), "\"\\u003c/script>\"");
        assert_eq!(html_escape("<a \"b\">&"), "&lt;a &quot;b&quot;&gt;&amp;");
    }

    #[test]
    fn keys_are_random_and_kept() {
        let a = key_of("prova-chiave-a");
        assert_eq!(a.len(), 32);
        assert_eq!(key_of("prova-chiave-a"), a);
        assert_ne!(key_of("prova-chiave-b"), a);
    }

    #[test]
    fn a_request_needs_the_key_and_our_origin() {
        let key = key_of("prova-origine");
        let req = |origin: &str, k: &str| {
            let mut b = tauri::http::Request::builder().method("POST").uri("http://eipage.localhost/__op/prova-origine").header("x-ei-key", k);
            if !origin.is_empty() {
                b = b.header("origin", origin);
            }
            b.body(Vec::new()).unwrap()
        };
        assert!(allowed(&req(ORIGIN, &key), "prova-origine"));
        assert!(allowed(&req("", &key), "prova-origine"));
        assert!(!allowed(&req("https://esempio.com", &key), "prova-origine"));
        assert!(!allowed(&req(ORIGIN, "sbagliata"), "prova-origine"));
        assert!(!allowed(&req(ORIGIN, &key), "un-altra"));
    }
}
