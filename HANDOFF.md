# Handoff — EasyIsland

_14 dicembre 2026. **1.0.68** in `main` (tag `v1.0.68`): «Continua sul server» (conversazione della chat sull'agente di easymemory con storia e sessione di Claude Code), foto visibili nei messaggi della chat e mandate al Server, file salvati tutti o niente (`kept.rs`), isola subito nascosta sopra lo schermo intero; dalla 1.0.67 memoria di easymemory come connettore di Claude e ricerca per significato sul server, Chrome del PC che dice subito perché non si collega; dalla 1.0.66 motore «Server» (agente su easymemory, ponte verso il PC, modalità/impegno/modello), riquadro Contesto sull'anello senza costo, conferme e popup dei siti nell'Anteprima; dalla 1.0.65 scheda Zammad come un helpdesk e ticket letti dalla chat; dalla 1.0.63 chat «Libera» con copia della cartella e «⟲ File». Lavoro sul ramo `claude/file-interi` (worktree `EasyIsland_file`), `main` nel worktree `EasyIsland_2`. Server **easymemory** in repo a parte (`WORK/easymemory`, ramo `claude/agente`, contratto `docs/api.md`), pubblicato sulla VPS. **Dock e Top bar accantonate** (ramo `claude/dock`). `claude/modello-integrato` da riprendere per l'LLM interno. Repo pubblico `EdoardoDevelop/easyisland`._

Solo lo stato attuale; il funzionamento sta in `docs/` (indice in `CLAUDE.md`). Le prove dal vivo le fa Edoardo usando l'app e segnala solo ciò che non va: qui non si elencano.

## Da fare
- [ ] **Agente personale** (priorità alta): memoria per cliente e proattività (`docs/idee.md` → Agente personale).
- [ ] **Modello sul PC:** prima domanda in Modalità terminale a ~4.000 token sulla 840M, obiettivo 2.500 (note della memoria davanti; `docs/chat.md` → Modello sul PC).
- [ ] **Smistatore,** tappa 3 (`docs/idee.md`).
- [ ] **Casella «Cerca» nel pannello di easymemory** (30/11): memoria condivisa, schede e catalogo, utile dal telefono. Potion c'è già sul server (`significato.rs`, usato da `memoria_cerca`): manca la pagina.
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

### 13/12 — Continua sul server
- Edoardo: una sessione cominciata in EasyIsland si continua su easymemory. Menu del motore → «☁ Continua sul server»: conversazione importata sull'agente (messaggi nel pannello, storia, per Claude Code anche la sessione `.jsonl` ripresa con `--resume`), copia con il motore Server nella cronologia, «Apri nel pannello». Le conversazioni del Server riaperte dalla cronologia ora continuano sul server. Serve easymemory aggiornato (`/agente/conversazioni/importa`). `docs/chat.md` → Server come motore.
### 13/12 — File salvati tutti o niente, schermo intero a eventi, misura dei consumi
- `kept.rs`: un solo punto per scrivere i file di stato (temporaneo, `sync_all`, rinomina) e leggere i JSON mettendo da parte come `.bad` quelli illeggibili e senza mai sovrascrivere quelli tenuti aperti da un altro programma. `docs/architettura.md` → Robustezza.
- Isola sopra lo schermo intero: controllo subito al cambio della finestra davanti o a una riduzione (hook di `context.rs`), il giro di 2 s resta come rete. `scripts/consumi.ps1`: memoria e CPU per scenario in `docs/consumi.md` (prima prova, 1.0.67 con la chat aperta: ~1,36 GB di working set privato, CPU ~1,2 %). `docs/sviluppo.md`.
### 11/12 — Foto nella chat (easymemory e isola)
- Edoardo: «darmi la possibilità di mettere le foto nella chat», nella chat dell'agente di easymemory. Lì (ramo `claude/agente`): 📎, incolla, trascina, fino a 6, rimpicciolite nel browser, tenute nel database cifrato (`agente_foto`), scritte dal contenitore in `foto/` della conversazione e indicate al motore; il motore «Server» di EasyIsland le manda anche lui (`server_agent.rs`). Nell'isola: Le foto allegate (📎, Ctrl+V, trascinate) ora si vedono come foto nel messaggio inviato, griglia o una grande; clic = Anteprima. Restano riaprendo la conversazione: percorsi in `chat_log::Line.files`, immagine 480 px da `chat_picture` (`thumbs::picture`). Doc in `docs/chat.md` (Allegati) e guida 08.
### 11/12 — easymemory: Potion e connettore per Claude; Chrome del PC
- Edoardo: un collaboratore senza EasyIsland usa easymemory da Claude; la ricerca sul server anche per significato. In easymemory (ramo `claude/agente`, sulla VPS): `significato.rs` (il modello di `meaning_local.rs` portato in Rust, file copiati da questo PC in `dati/significato/`) in `memoria_cerca`; `connettore.rs`, server MCP `/easymemory/mcp` con OAuth 2.1 e consenso con l'accesso personale, gettone come collegamento «Claude»; nginx gira `/.well-known/oauth-` a easymemory. Dettagli nel README di easymemory.
- Chrome del PC (portatile): se la pagina di approvazione dell'estensione 0.7.0 si chiude, l'errore arriva subito con il motivo invece di aspettare 2 minuti (`chrome.rs`, `docs/chat.md`).
### 11/12 — Riquadro Contesto nella chat
- Edoardo: come il riquadro Contesto di Claude Desktop. Clic sull'anello → uso sulla soglia di compattazione, barra e voci (messaggi, strumenti, MCP, prompt, skill, memoria), «Compatta ora». Claude Code risponde a `get_context_usage` sul canale di controllo, senza token; OpenRouter, Ollama, LM Studio e Modello sul PC: stima dell'ultima richiesta. Tolto il costo accanto all'anello. `docs/chat.md`, guida 08 e 11.
### 10/12 — Motore «Server» (agente su easymemory)
- Edoardo: le funzioni che non richiedono Windows anche sul server, ognuno con il proprio account. In easymemory (ramo `claude/agente`, sulla VPS) contenitore `agente` con Claude Code, Codex e Antigravity, memoria personale intera via MCP, compiti pianificati, Telegram con il bot di ognuno, servizi web e avvisi (tappa 2), pagina Agente nel pannello. Qui il motore `server` (`server_agent.rs`, `docs/chat.md`, guida 09). Tappa 3: ponte server → PC (`easymemory_ponte.rs`, Consenti/Nega sempre) e comandi sul server con il sì della persona; nel contenitore un utente per persona.
- Modalità (Manuale, Accetta modifiche, Piano con «Procedi», Automatica), impegno e modello anche per il «Server», nel menu della chat e nel pannello; motore del server scelto nel menu (`motore:modello`). Dettagli in `docs/chat.md` → Server come motore.
