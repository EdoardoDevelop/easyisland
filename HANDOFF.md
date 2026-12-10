# Handoff — EasyIsland

_9 dicembre 2026. **1.0.65** in `main` (tag `v1.0.65`): scheda Zammad come un helpdesk, ticket letti dalla chat, messaggi «non ancora letto» durante i comandi; dalla 1.0.64 installer che sposta la DLL del menu di Esplora file in uso; dalla 1.0.63 chat «Libera» con copia della cartella e «⟲ File» anche per i comandi, costo e tempo della conversazione, contesto alleggerito dal motore interno, scorciatoie zitte nei giochi, README/guida/sito per il Launcher. Lavoro sul ramo `claude/easymemory` (worktree `EasyIsland_memoria`), `main` nel worktree `EasyIsland_2`. Server **easymemory** in repo a parte (`WORK/easymemory`, ramo `claude/schede-mappa`, contratto `docs/api.md`), pubblicato sulla VPS. **Dock e Top bar accantonate** (ramo `claude/dock`). `claude/modello-integrato` da riprendere per l'LLM interno. Repo pubblico `EdoardoDevelop/easyisland`._

Solo lo stato attuale; il funzionamento sta in `docs/` (indice in `CLAUDE.md`). Le prove dal vivo le fa Edoardo usando l'app e segnala solo ciò che non va: qui non si elencano.

## Da fare
- [ ] **Agente personale** (priorità alta): memoria per cliente e proattività (`docs/idee.md` → Agente personale).
- [ ] **Modello sul PC:** prima domanda in Modalità terminale a ~4.000 token sulla 840M, obiettivo 2.500 (note della memoria davanti; `docs/chat.md` → Modello sul PC).
- [ ] **Smistatore,** tappa 3 (`docs/idee.md`).
- [ ] **Ricerca per significato nel pannello di easymemory** (30/11): casella «Cerca» in alto che interroga memoria condivisa, schede e catalogo, utile dal telefono. Potion portato da `meaning_local.rs` (Rust, senza librerie), modello copiato da questo PC in `dati/` (niente rete dal server, fuori dall'immagine Docker); indicizzare solo ciò che è condiviso.
- [ ] **Notizie:** riassunti del motore e argomenti cambiati dalla chat (`docs/idee.md` → Notizie).
- [ ] **Widget della barra:** Wi-Fi, Bluetooth, temperature (`docs/idee.md`).
- [ ] **opencode:** card per `question` anche nella chat, controllo di Ollama/LM Studio nel menu dei motori (`docs/idee.md`).
- [ ] **Riduci animazioni** (`docs/architettura.md` → Accessibilità): personaggi, apertura dell'isola, Ezzy, luccichio e transizioni CSS non lo rispettano.
- [ ] **Guida:** link delle Impostazioni nella lingua dell'app.
- [ ] **Pulizia strutturale** (27/10):
  - immagini della guida rotte su GitHub (`../media/` da `docs/guida/` punta a `docs/media`): percorso vero verso `site/media/`, corretto da `guida.mjs`; niente symlink;
  - `island.rs` `on_foreground_change` crea un thread a ogni cambio di finestra: basta un contatore che faccia uscire i vecchi;
  - test front end con `node --test`, prima `expr.ts`, `markdown.ts`, `calc.ts`;
  - testi inglesi «inutilizzati» di `check:i18n` (516): alcuni sono composti al momento, guardarli uno per uno.
- [ ] **Da decidere con Edoardo:** firma dell'installer (SmartScreen), inglese lingua principale dell'app (solo predefinita delle installazioni nuove o anche chiavi), tag `windows-latest`, nota a mano con freccia, integrazioni eseguite sulla VPS (`docs/idee.md`).

## Problemi noti
- **Sopra la barra:** cliccando la barra o aprendo Start il personaggio va dietro; torna davanti al cambio di finestra. Verificare con Start aperto.
- **Limiti del piano da Anthropic:** `/api/oauth/usage` non è documentato; se smette, il log scrive «limiti del piano da Anthropic: HTTP …» e restano i numeri della status line.
- **Rinnovo dell'accesso di Claude Code** (`renew.rs`): parte invisibile, apre `/usage`, si chiude senza processi; il rinnovo di un accesso scaduto va visto alla prossima scadenza. Dopo, Claude Code può usare una volta il renderer classico.
- **Test instabile** `cc_memory::tests::project_folders_read_as_paths` (10/11): una volta su due nella suite completa fallisce, da solo passa; probabile gara con un altro test sulla lingua o sulle variabili d'ambiente. Da rendere indipendente.
- **Test che scrivono nel Vassoio vero** (29/11): `ingest_copies_and_never_overwrites` ora ha un Vassoio suo (`files::TEST_INBOX`), ma nella suite completa qualcosa cancellava la sua copia (non trovato chi) e altri test lasciano file in `%LOCALAPPDATA%\EasyIsland\inbox` (es. «DDT 1 Rossi (N).html» da `custom.rs`). Da portare tutti su `TEST_INBOX`.
- **Chiave salvata in opencode vince su quella di EasyIsland** (2/11): in Modalità terminale OpenRouter, OpenAI, Gemini e API Anthropic passano da opencode (`opencode::via`, chiave in `OPENROUTER_API_KEY` ecc.), che preferisce la sua (`opencode auth list`). Sintomo: «User not found» solo in `~/.local/share/opencode/log/opencode.log`. Risolto a mano con `opencode auth logout openrouter`. Da fare: far vincere sempre la chiave di EasyIsland (`providers.openrouter.settings.apiKey` in `OPENCODE_CONFIG_CONTENT` non ha funzionato) o dirlo nell'errore.

## Registro
Max 5 voci, la più recente in alto; le vecchie in `docs/archivio/registro.md`.

### 10/12 — Motore «Server» (agente su easymemory)
- Edoardo: le funzioni che non richiedono Windows anche sul server, ognuno con il proprio account. In easymemory (ramo `claude/agente`, sulla VPS) contenitore `agente` con Claude Code, Codex e Antigravity, memoria personale intera via MCP, compiti pianificati, Telegram con il bot di ognuno, servizi web e avvisi (tappa 2), pagina Agente nel pannello. Qui il motore `server` (`server_agent.rs`, `docs/chat.md`, guida 09). Tappa 3: ponte server → PC (`easymemory_ponte.rs`, Consenti/Nega sempre) e comandi sul server con il sì della persona; nel contenitore un utente per persona.
- Modalità (Manuale, Accetta modifiche, Piano con «Procedi», Automatica), impegno e modello anche per il «Server», nel menu della chat e nel pannello; motore del server scelto nel menu (`motore:modello`). Dettagli in `docs/chat.md` → Server come motore.
### 10/12 — Popup e conferme dei siti nell'Anteprima
- Dalle chat del portatile (iDRAC): `window.open` senza misura diventava una scheda e la pagina riceveva `null`; la conferma «Are you sure…?» andava in una card dell'isola che aspettava dietro la chat e scadeva in Annulla. Ora `OPEN_AS_WINDOW` (tutti i riquadri) dà una misura e apre una finestra vera; conferme in una finestra di Windows sopra l'Anteprima (`site_box`, Annulla predefinito); domande con la chat aperta sopra il suo campo. Build di prova sul portatile, non ancora provata sull'iDRAC. `docs/chat.md`, guida 10.
### 9/12 — Scheda Zammad come un helpdesk
- Rifatta a due pagine (Edoardo: «quasi inadoperabile»): elenco con ricerca e viste a sinistra, ticket con conversazione, risposta (nota, email con A/Cc/Oggetto e conferma, telefonata, risposte pronte, allegati, minuti) e colonna con stato, priorità, gruppo, responsabile, cliente, tag, simili, cronologia, unisci; «Nuovo ticket» con cliente cercato o creato. Nuovi comandi in `zammad.rs`, tolti `zammad_set` e `zammad_reply`. Non provata contro un Zammad vero. `docs/integrazioni.md`, guida 18.
### 9/12 — Ticket di Zammad nella chat
- Dalle chat del portatile: la chat non vedeva i ticket chiusi del cliente (solo `list_status`, poi Zammad nell'Anteprima che chiede l'accesso). Ora `ticket_search` (per cliente: tutti i suoi ticket; o ricerca) e `ticket_read` in sola lettura; «Prepara»/«Consiglio IA» allegano anche gli altri ticket dello stesso cliente. Installer: la DLL del menu di Esplora file in uso si sposta (1.0.64).
- Messaggio scritto mentre gira un comando lungo: riga «non ancora letto» con «Ferma e rispondi»; Ferma rimanda subito i messaggi non letti invece di perderli (`steer_waiting`, `takeBackUnread`).
### 9/12 — Chat «Libera», costo della conversazione, contesto gestito dal modello
- «Libera» (`libera.rs`) dopo Automatica: comandi e file nella cartella senza card; copia della cartella prima del primo comando di ogni domanda (`checkpoints::before_command`), «⟲ File» rimette anche ciò che hanno fatto i comandi; chiedono sempre pubblicare, inviare, sistema, fuori dalla cartella. Claude Code in `default` con decisione in `control_answer`/`allowed_now`. Accanto all'anello costo e tempo della conversazione; `forget_context` nel terminale interno. Nuova regola in CLAUDE.md: annullare dopo, non chiedere prima. Non provato con un motore vero. `docs/chat.md`, guida 01 e 11.
