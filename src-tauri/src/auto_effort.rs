//! «Automatico» in the chat's «Impegno di Claude» (14 Dec 2026, Edoardo: the
//! effort and the sub-agents by what the turn asks). Only when picked in that
//! conversation's menu, never by default and never remembered for the next ones.
//! Rules on this PC, no engine asked: free and instant. A confirmation keeps the
//! level of the turn before, so «procedi» after a plan does not do it at «basso».
//! `xhigh` and `max` are never picked here: they cost too much to be a guess.

use std::collections::HashMap;
use std::sync::Mutex;

/// The effort id the chat sends for this choice.
pub const AUTO: &str = "auto";

/// The level picked for each conversation's last turn.
static LAST: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);

/// What the turn gets: Claude Code's `--effort` and whether its sub-agents are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick {
    pub effort: &'static str,
    pub agents: bool,
}

/// Words of a demanding turn: analysis, diagnosis, faults, plans, reviews.
const HIGH: &[&str] = &[
    "analizz", "analisi", "diagnos", "non funziona", "non va", "non parte", "guasto", "errore", "errori", "problema", "bug",
    "debug", "perché non", "come mai", "indaga", "investiga", "controlla tutt", "verifica tutt", "confronta", "confronto",
    "progetta", "architettura", "refactor", "ottimizz", "strategia", "pianifica", "migra", "revisione", "rivedi",
    "valuta", "approfond", "a fondo", "dettagliat", "analyze", "analyse", "diagnose", "doesn't work", "not working",
    "broken", "error", "investigate", "compare", "design", "plan ", "review", "optimi", "in depth",
];

/// Light turns: a quick question, a rewrite, thanks.
const LOW: &[&str] = &[
    "grazie", "traduci", "riformula", "correggi il testo", "sinonim", "che ore", "che giorno", "quanto fa", "ciao",
    "buongiorno", "thanks", "translate", "rephrase", "what time",
];

/// A go-ahead to the turn before: its level stays.
const CONFIRM: &[&str] = &[
    "si", "sì", "ok", "okay", "procedi", "vai", "continua", "fallo", "fai pure", "va bene", "perfetto", "esatto",
    "confermo", "certo", "yes", "go", "go ahead", "proceed", "continue", "do it",
];

/// Independent pieces of work: many PCs, customers, files at once.
const PARALLEL: &[&str] = &[
    "tutti i pc", "ogni pc", "su ciascun", "per ogni", "per ciascun", "tutti i clienti", "ogni cliente", "tutti i file",
    "ogni file", "tutte le cartelle", "tutti i server", "ogni server", "in parallelo", "contemporaneamente",
    "tutte le macchine", "tutti i computer", "every pc", "each pc", "all the pcs", "all files", "each file",
    "in parallel", "every server", "all customers",
];

fn has(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

/// IPv4 addresses written in the message (several PCs to work on).
fn addresses(text: &str) -> usize {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter(|w| {
            let parts: Vec<&str> = w.split('.').collect();
            parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.parse::<u16>().is_ok_and(|n| n <= 255))
        })
        .count()
}

/// The level and the sub-agents for a turn. `files`: the attachments; `before`:
/// this conversation's level of the turn before, if any.
pub fn decide(query: &str, files: usize, before: Option<&'static str>) -> Pick {
    let q = query.trim().to_lowercase();
    let words = q.split_whitespace().count();
    let confirm = words <= 4 && CONFIRM.iter().any(|w| q.trim_end_matches(['.', '!', ',']) == *w || q.starts_with(&format!("{w} ")) || q.starts_with(&format!("{w},")));
    let parallel = has(&q, PARALLEL) || addresses(&q) >= 3 || files >= 4;
    let effort = if confirm {
        before.unwrap_or("medium")
    } else if has(&q, HIGH) || q.chars().count() > 800 || files >= 3 || parallel {
        "high"
    } else if files == 0 && !q.contains('\n') && ((words <= 12 && has(&q, LOW)) || (words <= 6 && q.ends_with('?'))) {
        "low"
    } else {
        "medium"
    };
    // A go-ahead keeps the sub-agents of the work it confirms only if that one was parallel:
    // turning them on changes the tools, and the turn after reads the context again at full price.
    Pick { effort, agents: parallel && !confirm }
}

/// `decide` for a conversation, remembering its level for the next turn.
pub fn for_chat(sid: &str, query: &str, files: usize) -> Pick {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let map = last.get_or_insert_with(HashMap::new);
    let pick = decide(query, files, map.get(sid).copied());
    map.insert(sid.to_string(), pick.effort);
    pick
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!(decide("che ore sono a Tokyo?", 0, None).effort, "low");
        assert_eq!(decide("grazie mille", 0, None).effort, "low");
        assert_eq!(decide("prepara il preventivo per Jacaroni con il PC 13HR0067IX e l'installazione", 0, None).effort, "medium");
        assert_eq!(decide("il PC di Mario non stampa più, controlla cosa succede", 0, None).effort, "medium");
        assert_eq!(decide("sistema il server di Falchi", 0, None).effort, "medium");
        assert_eq!(decide("dov'è il listino?", 0, None).effort, "low");
        assert_eq!(decide("analizza i log del server e dimmi perché non parte il servizio", 0, None).effort, "high");
        assert_eq!(decide("guarda questi", 3, None).effort, "high");
        assert_eq!(decide(&"x ".repeat(500), 0, None).effort, "high");
    }

    #[test]
    fn confirmations_keep_the_level() {
        assert_eq!(decide("procedi", 0, Some("high")).effort, "high");
        assert_eq!(decide("sì, vai", 0, Some("high")).effort, "high");
        assert_eq!(decide("ok", 0, None).effort, "medium");
        assert!(!decide("procedi", 0, Some("high")).agents);
    }

    #[test]
    fn parallel_work() {
        assert!(decide("aggiorna Windows su tutti i pc dell'ufficio", 0, None).agents);
        assert!(decide("controlla 192.168.1.10, 192.168.1.11 e 192.168.1.12", 0, None).agents);
        assert!(decide("leggi questi documenti", 5, None).agents);
        assert!(!decide("controlla 192.168.1.10", 0, None).agents);
        assert!(!decide("analizza il log", 0, None).agents);
        assert_eq!(addresses("10.0.0.1 e 300.1.1.1 e 1.2.3"), 1);
    }

    #[test]
    fn remembered_per_chat() {
        assert_eq!(for_chat("t-auto", "analizza il problema della rete", 0).effort, "high");
        assert_eq!(for_chat("t-auto", "procedi", 0).effort, "high");
        assert_eq!(for_chat("t-auto-2", "procedi", 0).effort, "medium");
    }
}
