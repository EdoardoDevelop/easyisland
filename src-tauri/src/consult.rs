// consult_engines: the same question to several engines of this PC at once,
// each in a conversation of its own; their answers come back together. And
// clean_reply: an engine's reply without its steps (chat_log, memory_learn).
// Taken out of agentchat.rs when Agent Chat left EasyIsland (27 Nov 2026).

use serde_json::Value;
use tauri::AppHandle;

use crate::claude::Chat;
use crate::i18n::{t, tf};

/// The longest reply kept.
const MAX_REPLY: usize = 6000;

fn arg<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or_default().trim()
}

/// An engine's reply without the steps, results and choices around it; None
/// when nothing is left (or it says «NIENTE»).
pub(crate) fn clean_reply(text: &str) -> Option<String> {
    let mut kept: Vec<&str> = Vec::new();
    let mut in_result = false;
    let mut in_choices = false;
    // A step was seen: the next words start the text over.
    let mut step = false;
    for l in text.lines() {
        let s = l.trim_start();
        if in_result {
            in_result = s != "```";
            continue;
        }
        if s == "```esito" || s == "```errore" || s == "```modifica" {
            in_result = true;
            step = true;
            continue;
        }
        if ["> ⚙", "> 💭", "> ✗"].iter().any(|m| s.starts_with(m)) {
            step = true;
            continue;
        }
        // A question's options (claude_cli::REPLY_FORM): the lines, without the block around them.
        if s == "```scelte" || (in_choices && s == "```") {
            in_choices = !in_choices;
            continue;
        }
        if s.is_empty() {
            if kept.last().is_some_and(|p| !p.trim().is_empty()) {
                kept.push(l);
            }
            continue;
        }
        if step {
            kept.clear();
            step = false;
        }
        kept.push(l);
    }
    let clean = kept.join("\n");
    let clean = clean.trim();
    let bare = clean.trim_matches(|c: char| !c.is_alphanumeric()).to_uppercase();
    // «NIENTE — ho già detto…»: still nothing to say.
    let first: String = clean.trim_start_matches(|c: char| !c.is_alphanumeric()).chars().take_while(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
    if clean.is_empty() || bare == "NIENTE" || bare == "NOTHING" || first == "NIENTE" || first == "NOTHING" {
        return None;
    }
    Some(clean.chars().take(MAX_REPLY).collect())
}

/// A turn in a conversation of its own, gone afterwards.
pub(crate) async fn one_turn(app: &AppHandle, engine: &str, prompt: String) -> Result<String, String> {
    let chat = Chat::default();
    let reply = crate::chat_turn(app, &chat, prompt, None, Some(engine.to_string()), None, false, crate::Channel::Helper, &|_| {}).await;
    if engine == "opencode" {
        crate::opencode::forget(chat.cli_session());
    }
    reply.map(|r| r.text)
}

/// consult_engines: the engines asked (or all those ready), at most four.
pub async fn tool_engines(app: &AppHandle, args: &Value) -> Result<String, String> {
    let question = arg(args, "question").to_string();
    if question.is_empty() {
        return Err(t("question: la domanda da fare ai motori, con il contesto che serve.").into());
    }
    let ready: Vec<(String, String)> = crate::telegram::engines(app).into_iter().filter(|(_, _, ok)| *ok).map(|(id, n, _)| (id.to_string(), n)).collect();
    let asked: Vec<String> = args.get("engines").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let mut pick: Vec<(String, String)> = if asked.is_empty() { ready.clone() } else { ready.iter().filter(|(id, _)| asked.contains(id)).cloned().collect() };
    pick.truncate(4);
    if pick.is_empty() {
        let list = ready.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(", ");
        return Err(tf("Nessun motore pronto tra quelli chiesti. Pronti: {list}.", &[("list", &list)]));
    }
    let prompt = tf("{q}\n\n(Altri motori ricevono la stessa domanda: dai il tuo parere indipendente, motivato e breve.)", &[("q", &question)]);
    // Together, inside this turn (not spawned: these turns may call tools again).
    let replies = join_all(pick.iter().map(|(id, _)| one_turn(app, id, prompt.clone())).collect()).await;
    let mut out = Vec::new();
    for ((_, name), reply) in pick.iter().zip(replies) {
        let text = match reply {
            Ok(text) => clean_reply(&text).unwrap_or_else(|| t("(nessuna risposta)").into()),
            Err(e) => tf("(errore: {e})", &[("e", &e)]),
        };
        out.push(format!("## {name}\n{text}"));
    }
    Ok(format!("{}\n\n{}", out.join("\n\n"), t("Confronta le risposte: dove concordano, dove no e cosa consigli, citando chi ha detto cosa.")))
}

/// Every future to the end, polled together; the outputs in the same order.
pub(crate) async fn join_all<F: std::future::Future>(futures: Vec<F>) -> Vec<F::Output> {
    let mut slots: Vec<Option<std::pin::Pin<Box<F>>>> = futures.into_iter().map(|f| Some(Box::pin(f))).collect();
    let mut outs: Vec<Option<F::Output>> = slots.iter().map(|_| None).collect();
    std::future::poll_fn(|cx| {
        let mut pending = false;
        for (slot, out) in slots.iter_mut().zip(outs.iter_mut()) {
            if let Some(f) = slot {
                match f.as_mut().poll(cx) {
                    std::task::Poll::Ready(v) => {
                        *out = Some(v);
                        *slot = None;
                    }
                    std::task::Poll::Pending => pending = true,
                }
            }
        }
        if pending {
            std::task::Poll::Pending
        } else {
            std::task::Poll::Ready(())
        }
    })
    .await;
    outs.into_iter().flatten().collect()
}
