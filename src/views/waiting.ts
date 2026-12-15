// What the chat says while it thinks and has no step to show (typeline.ts).
//
// Many, and drawn like cards from a deck that outlives the turn and the app:
// none comes back until all have been seen (15 Dec 2026, Edoardo: three
// phrases in turn were boring). They claim nothing about the work: no files
// read, no searches, only thinking. After a while, the ones for a long wait.

import { N_, t } from "../core/i18n";

const THINK: string[] = [
  N_("Sto pensando…"),
  N_("Raccolgo le idee…"),
  N_("Cerco le parole giuste…"),
  N_("Ci rifletto un attimo…"),
  N_("Metto in ordine i pensieri…"),
  N_("Guardo la cosa da un altro lato…"),
  N_("Unisco i puntini…"),
  N_("Peso i pro e i contro…"),
  N_("Seguo il filo del discorso…"),
  N_("Parto dall'inizio…"),
  N_("Vado al nocciolo…"),
  N_("Separo l'essenziale dal resto…"),
  N_("Rileggo la domanda…"),
  N_("Mi faccio un'idea più chiara…"),
  N_("Scelgo da che parte cominciare…"),
  N_("Faccio due conti…"),
  N_("Immagino come andrebbe a finire…"),
  N_("Cerco la strada più corta…"),
  N_("Cerco la strada più sicura…"),
  N_("Scarto le idee deboli…"),
  N_("Tengo le idee buone…"),
  N_("Metto insieme i pezzi…"),
  N_("Provo a smontare il problema…"),
  N_("Un pezzo alla volta…"),
  N_("Controllo se il ragionamento tiene…"),
  N_("Cerco il punto debole…"),
  N_("Mi chiedo se c'è di meglio…"),
  N_("Preparo la risposta…"),
  N_("Faccio ordine…"),
  N_("Valuto le alternative…"),
  N_("Ragiono ad alta voce, ma piano…"),
  N_("Cerco un esempio che calzi…"),
  N_("Mi metto nei tuoi panni…"),
  N_("Sistemo i dettagli…"),
  N_("Guardo il quadro d'insieme…"),
  N_("Torno un passo indietro…"),
  N_("Faccio un passo avanti…"),
  N_("Cerco il bandolo della matassa…"),
  N_("Sciolgo un nodo…"),
  N_("Traccio una mappa in testa…"),
  N_("Tiro le somme…"),
  N_("Lascio decantare un secondo…"),
  N_("Affino l'idea…"),
  N_("Metto a fuoco…"),
  N_("Cerco la domanda dietro la domanda…"),
  N_("Confronto due strade…"),
  N_("Distinguo il certo dal probabile…"),
  N_("Mi segno i punti importanti…"),
  N_("Scelgo con cura…"),
  N_("Prendo le misure…"),
  N_("Faccio una bozza in testa…"),
  N_("Cancello e riscrivo…"),
  N_("Accorcio il giro di parole…"),
  N_("Verifico di non dimenticare niente…"),
  N_("Cerco un filo logico…"),
  N_("Ordino le priorità…"),
  N_("Ci giro intorno…"),
  N_("Ci sono quasi, credo…"),
  N_("Interessante…"),
  N_("Vediamo un po'…"),
  N_("Dunque…"),
  N_("Allora, ricapitolando…"),
  N_("Mmh, fammi pensare…"),
  N_("Bella domanda…"),
  N_("Aspetta, forse ci sono…"),
  N_("Questa la voglio fare bene…"),
  N_("Accendo la lampadina…"),
  N_("Scaldo i neuroni…"),
  N_("Faccio girare gli ingranaggi…"),
  N_("Consulto la sfera di cristallo…"),
  N_("Metto su il caffè e ci penso…"),
  N_("Gioco a scacchi con il problema…"),
  N_("Pesco un'idea dal cappello…"),
  N_("Rincorro un'idea…"),
  N_("L'idea è scappata, la riprendo…"),
  N_("Conto fino a tre…"),
  N_("Mescolo gli ingredienti…"),
  N_("Lascio lievitare…"),
  N_("Inforno la risposta…"),
  N_("Assaggio e aggiusto di sale…"),
  N_("Lucido le parole…"),
  N_("Pettino le frasi…"),
  N_("Stiro le pieghe…"),
  N_("Incastro l'ultimo pezzo del puzzle…"),
  N_("Cerco gli occhiali per vederci meglio…"),
  N_("Accordo gli strumenti…"),
  N_("Tolgo la polvere a un'idea…"),
  N_("Annaffio un'idea…"),
  N_("Chiedo consiglio alla notte…"),
  N_("Faccio due passi col pensiero…"),
  N_("Apro il cassetto giusto…"),
  N_("Temperino, matita, foglio…"),
  N_("Navigo a vista…"),
  N_("Punto la bussola…"),
  N_("Alzo le vele…"),
  N_("Faccio il detective…"),
  N_("Seguo un indizio…"),
  N_("Interrogo i sospetti…"),
  N_("Rimetto le tessere in fila…"),
  N_("Chiudo un occhio e prendo la mira…"),
  N_("Lancio una monetina, ma non la ascolto…"),
  N_("Do una spolverata alla logica…"),
  N_("Cerco l'ago nel pagliaio…"),
  N_("Trovato il pagliaio, manca l'ago…"),
  N_("Avvito l'ultimo bullone…"),
  N_("Olio gli ingranaggi…"),
];

/** Only once the wait is long (`LONG_AFTER`), mixed with the others. */
const LONG: string[] = [
  N_("Ci sto ancora lavorando…"),
  N_("È più intricato del previsto…"),
  N_("Vado a fondo…"),
  N_("Ci vuole ancora un po'…"),
  N_("Non ti ho dimenticato…"),
  N_("Meglio un minuto in più che una risposta a metà…"),
  N_("Scavo ancora un po'…"),
  N_("Sto controllando due volte…"),
  N_("Con calma, ma ci arrivo…"),
  N_("Questa merita tempo…"),
  N_("Sono ancora qui…"),
  N_("Il nodo si sta sciogliendo…"),
  N_("Ancora qualche pensiero…"),
  N_("Ripasso tutto da capo…"),
  N_("Voglio la certezza, non il quasi…"),
  N_("Quasi quasi ci siamo…"),
  N_("Pensieri lunghi, risposta corta…"),
  N_("Un ultimo controllo, poi un altro…"),
  N_("Nel frattempo, un sorso d'acqua?"),
  N_("La strada è lunga, ma è quella giusta…"),
];
const LONG_AFTER = 30_000;

const KEY = "easyisland.waiting";

/** The phrases seen of each deck since it was last shuffled, kept between runs. */
let seen: string[] | null = null;

function read(): string[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(list) ? list.filter((x): x is string => typeof x === "string") : [];
  } catch {
    return [];
  }
}

/** The next waiting phrase; `elapsed`: ms since the turn's line began waiting. */
export function nextPhrase(elapsed: number): string {
  seen ??= read();
  const deck = elapsed > LONG_AFTER && Math.random() < 0.5 ? LONG : THINK;
  let left = deck.filter((p) => !seen!.includes(p));
  if (!left.length) {
    // All seen: again, but not with the ones just shown.
    const recent = seen.filter((p) => deck.includes(p)).slice(-Math.floor(deck.length / 2));
    seen = seen.filter((p) => !deck.includes(p)).concat(recent);
    left = deck.filter((p) => !recent.includes(p));
  }
  const pick = left[Math.floor(Math.random() * left.length)];
  seen.push(pick);
  try {
    localStorage.setItem(KEY, JSON.stringify(seen));
  } catch {
    /* only the memory of this run, then */
  }
  return t(pick);
}
