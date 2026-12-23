# Handoff — EasyIsland

_22 dicembre 2026. **1.0.77** in `main` (tag `v1.0.77`): strumenti nuovi di Antigravity tradotti, permessi della chat a 10 minuti (`CHAT_WAIT_SECS`), ricerca dei ticket con gli Zammad nuovi (`found_shape`), campo della risposta secondo il tema (`.on-theme` in `richedit.css`), log precedente conservato. **1.0.76** in `main` (tag `v1.0.76`): Zammad con rispondi a tutti, firma (del gruppo o propria) e testo formattato nelle email (`mailhtml.ts`, `richedit.ts`), ordine dell'elenco e bozze; la chat non perde più la tastiera (`preview.rs` senza focus alle pagine, `dock.ts`, `keys_to_page`). **1.0.75** in `main` (tag `v1.0.75`): la presentazione al motore (`claude_cli.rs`) e i suggerimenti di strumenti (`toolhint.rs`) parlano delle password salvate, riempimento automatico di WebView2 spento nell'Anteprima (`no_autofill`), `preview_login`/`preview_upload` senza «Sempre» né «Per tutto il lavoro». **1.0.74** in `main` (tag `v1.0.74`): le istruzioni MCP (`hook/src/mcp.rs`) e i portali dicono che `preview_login` usa anche le password salvate (sul portatile la chat rispondeva «non ho uno strumento»: vede solo il nome degli strumenti e le istruzioni parlavano solo di Devolutions). **1.0.73** in `main` (tag `v1.0.73`): Anteprima di nuovo visibile (`grid-row`), la chat entra con le password salvate (`preview_login` senza `entry`). **1.0.72** in `main` (tag `v1.0.72`): password salvate e suggerite nell'Anteprima (`logins.rs`), Anteprima più veloce (`settle`, moduli con `fields`), Devolutions con indirizzi ed «Elimina». **1.0.71** in `main` (tag `v1.0.71`): invito ai motori a ogni domanda (`team::invite`), «+ Motore» con un clic. **1.0.70** in `main` (tag `v1.0.70`): più motori nella stessa chat in riquadri, con chiamata autonoma (`team.rs`, `chat-panes.ts`), conversazione che non salta, Anteprima che non si ricarica all'apertura, 126 frasi d'attesa. **1.0.69** in `main` (tag `v1.0.69`): menu del motore della chat a sezioni (caselle, griglia dell'impegno, interruttori), impegno «Automatico» per conversazione (`auto_effort.rs`), tempo sul passo in corso, tema chiaro con `background-clip: text` corretto. **1.0.68** in `main` (tag `v1.0.68`): «Continua sul server» (conversazione della chat sull'agente di easymemory con storia e sessione di Claude Code), foto visibili nei messaggi della chat e mandate al Server, file salvati tutti o niente (`kept.rs`), isola subito nascosta sopra lo schermo intero; dalla 1.0.67 memoria di easymemory come connettore di Claude e ricerca per significato sul server, Chrome del PC che dice subito perché non si collega; dalla 1.0.66 motore «Server» (agente su easymemory, ponte verso il PC, modalità/impegno/modello), riquadro Contesto sull'anello senza costo, conferme e popup dei siti nell'Anteprima; dalla 1.0.65 scheda Zammad come un helpdesk e ticket letti dalla chat; dalla 1.0.63 chat «Libera» con copia della cartella e «⟲ File». Lavoro sul ramo `claude/file-interi` (worktree `EasyIsland_file`), `main` nel worktree `EasyIsland_2`. Server **easymemory** in repo a parte (`WORK/easymemory`, ramo `claude/agente`, contratto `docs/api.md`), pubblicato sulla VPS. **Dock e Top bar accantonate** (ramo `claude/dock`). `claude/modello-integrato` da riprendere per l'LLM interno. Repo pubblico `EdoardoDevelop/easyisland`._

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
- **Rinnovo dell'accesso di Claude Code** (`renew.rs`): parte invisibile, apre `/usage`, si chiude senza processi. Il 23/12 sul portatile l'accesso, valido fino al 7/1, è stato annullato nel secondo del rinnovo: causa più probabile la chiusura forzata a metà di un secondo rinnovo, ora evitata (`refreshing`, `Held`). Non riprodotto: se ricapita, nel log cercare «accesso di Claude Code rinnovato» seguito da HTTP 401. Claude Code 2.1.319, 2.1.329 e 2.1.354 correggono altri casi simili. Dopo, Claude Code può usare una volta il renderer classico.
- **Test instabile** `cc_memory::tests::project_folders_read_as_paths` (10/11): una volta su due nella suite completa fallisce, da solo passa; probabile gara con un altro test sulla lingua o sulle variabili d'ambiente. Da rendere indipendente.
- **Test che scrivono nel Vassoio vero** (29/11): `ingest_copies_and_never_overwrites` ora ha un Vassoio suo (`files::TEST_INBOX`), ma nella suite completa qualcosa cancellava la sua copia (non trovato chi) e altri test lasciano file in `%LOCALAPPDATA%\EasyIsland\inbox` (es. «DDT 1 Rossi (N).html» da `custom.rs`). Da portare tutti su `TEST_INBOX`.
- **Chiave salvata in opencode vince su quella di EasyIsland** (2/11): in Modalità terminale OpenRouter, OpenAI, Gemini e API Anthropic passano da opencode (`opencode::via`, chiave in `OPENROUTER_API_KEY` ecc.), che preferisce la sua (`opencode auth list`). Sintomo: «User not found» solo in `~/.local/share/opencode/log/opencode.log`. Risolto a mano con `opencode auth logout openrouter`. Da fare: far vincere sempre la chiave di EasyIsland (`providers.openrouter.settings.apiKey` in `OPENCODE_CONFIG_CONTENT` non ha funzionato) o dirlo nell'errore.

## Registro
Max 5 voci, la più recente in alto; le vecchie in `docs/archivio/registro.md`.

### 23/12 — Modello sul PC sulla NPU
- Edoardo: il motore interno con Qwen non va bene sul portatile, «se il pc supporta NPU allora possa sfruttarlo». Con una NPU XDNA2 il catalogo offre Qwen 3.5 4B su FastFlowLM: nel caso che si bloccava da 28 a 5,5 s, provato con il codice dell'app sul portatile. `docs/chat.md` → Modello sul PC → NPU.
- Consigliava lo 0.8B: la Radeon integrata con 2 GB riservati passava per dedicata (`own_card`).
- Accesso di Claude perso al rinnovo: EasyIsland non chiude più Claude Code mentre rinnova (Problemi noti).
- Test sul portatile: 714 passati, i 2 soliti falliti. Prima di pubblicare: smoke completo.

### 22/12 — Dalla giornata sul portatile: accessi, `$(…)`, motori, memoria, spegnimento
- Edoardo: «correggi tutti i punti». Niente Consenti per accessi senza password, comandi con `$(…)` di sola lettura senza card in «Automatica», limite di 3 motori detto prima, note di memoria non date per scontate, avviso di Windows allo spegnimento e «Riprendi» all'avvio. Un messaggio chiude l'attesa in corso; avviso quando la chat aspetta un accesso; accesso con utente e password scritti in chat (`chat_login.rs`); i secondi del passo in corso non ripartono cambiando chat (`typeline.ts` `stepStart`); la ricerca trova anche le procedure salvate come abilità o nota (`quick_answer.rs`); in «Automatica» i comandi PowerShell passano tranne un elenco di azioni (`powershell.rs`, non più ciò che non si riconosce); codici come `3CXRestoreCmd` non più presi per password (`redact.rs`). `docs/chat.md` (in fondo), `docs/agenti.md`.
- **Test:** 709 su 711 passati sul portatile via WinRM (i 2 falliti: cartella utente finta, serve un desktop). Prima di pubblicare: smoke completo, spegnimento vero con una chat al lavoro.

### 22/12 — Permessi di Antigravity, attesa delle card, ricerca dei ticket
- Dal log del portatile: in «Automatica» ogni file scritto da Antigravity chiedeva (nomi nuovi `write_file`, `edit_file`, `update_steps`, `manage_task` non tradotti) e le card scadute in 108 s diventavano «Negato». Tradotti; i permessi della chat aspettano 10 minuti. `docs/agenti.md`.
- La ricerca dei ticket (chat, scheda, ricerca dell'isola, «Prepara») non trovava niente sugli Zammad nuovi: risposta in un'altra forma. Provata sullo Zammad vero, in lettura. Log pieno tenuto in `easyisland.prima.log`.
- Edoardo: campo della risposta chiaro o scuro come il tema. `.on-theme` inverte la carta solo a schermo, così restano leggibili anche i colori di una firma incollata; le anteprime di ciò che riceve il cliente restano bianche.

### 21/12 — Zammad: rispondi a tutti, firma e testo formattato nelle email
- Edoardo: rispondere a tutti, firma HTML, caratteri della risposta. Editor con barra del formato (`richedit.ts`), firma del gruppo o propria, dimensione e colore; ordine dell'elenco, bozze che restano, risposta nella stessa conversazione del cliente. `docs/integrazioni.md` → Email di Zammad.
- La scheda diceva «Zammad aggiunge la firma», ma dall'API non succede: finora le email partivano senza.
- Il tipo di carattere no: Zammad toglie i font dai messaggi. Regole di pulizia in `mailhtml.ts`.
### 21/12 — Il campo della chat non perde più la tastiera
- Edoardo: mentre una chat lavora non riesce a scrivere, soprattutto in una nuova. Misurato sull'app vera (`GetGUIThreadInfo`): ogni pagina web aperta dalla chat, anche nella finestra nascosta, si prendeva la tastiera (wry la dà alle pagine nuove): `.focused(false)` in `preview.rs`.
- Aprire o chiudere un pannello spostava il campo nella pagina e gli toglieva il cursore: `dock.ts` `sync` lo rimette dov'era. A fine risposta il campo prende il cursore solo se non si sta scrivendo altrove (`focusIfFree`).
- Tastiera ferma sulla finestra al primo avvio, senza arrivare alla pagina: `keys_to_page` in `island.rs` la ridà.
