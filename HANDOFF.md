# Handoff — EasyIsland

_29 novembre 2026. **1.0.60** in `main` (tag `v1.0.60`): file ai collaboratori via easymemory, clic destro in Esplora file (menu nuovo di Windows 11, pacchetto firmato `CN=EasyIsland`), integrazioni con il logo nella jump list, Launcher che prende di nuovo i clic sulla card del rilascio. Lavoro sul ramo `claude/easymemory` (worktree `EasyIsland_memoria`), `main` nel worktree `EasyIsland_2`. Server **easymemory** in repo a parte (`WORK/easymemory`, ramo `claude/schede-mappa`, contratto `docs/api.md`), pubblicato sulla VPS. **Dock e Top bar accantonate** (ramo `claude/dock`). `claude/modello-integrato` da riprendere per l'LLM interno. Repo pubblico `EdoardoDevelop/easyisland`._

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

### 1/12 — Scheda Ticket (Zammad): collegamento dalla scheda, più spazio ai messaggi
- Non configurato o token rifiutato: «Collega il tuo Zammad» nella scheda (indirizzo e token in Gestione credenziali, prova subito, link alla pagina dei token di Zammad); «Riprova» se non risponde. Anteprima `&vuoto`, `&rifiuta`.
- Testata su una riga senza i conteggi doppi (stanno sulle schede delle viste, escalation in rosso, non assegnati in giallo); largo: viste in elenco.
- Ticket aperto sull'ultimo messaggio, titolo nella barra quando si scorre, casella di scrittura su una riga finché non serve, campo e etichette con il carattere dell'isola.
- 2/12: largo senza ticket aperto, l'elenco riempie la scheda (viste a sinistra, righe su una linea); casetta nella barra del ticket per tornarci (anche clic sulla vista attiva); ora dei messaggi («14:32», «ieri 14:32», «3 dic 14:32») accanto a «3h».

### 1/12 — Devolutions: tutti i tipi di voce, codici OTP, «+ Nuova voce», Impostazioni di RDM che si aggiornano
- Ogni tipo del cloud con nome e icona (OTP, codici di accesso, note sicure, account email, risorse IT, documenti, iDRAC, VMware…), sottotipo letto in `sub` (`INDEX_VERSION` 3), filtri per tipo sopra le voci e parole del tipo nella ricerca.
- OTP: codice del momento da `Get-HubEntryOTP` nel pannello, rinnovato alla scadenza, Copia/Alt+P negli appunti privati; mai alla chat. Note, password email e altri segreti delle voci informative come le password (👁, Copia). `docs/integrazioni.md`.
- Impostazioni → RDM: i pallini rossi si ricontrollano da soli e dopo «Prova»; PowerShell dello Store trovato anche se installato dopo l'avvio.
- «+ Nuova voce» (scheda) e `dvc_new_entry` (chat): OTP da chiave o otpauth://, codice di accesso, nota sicura (solo scheda), account email, Wi-Fi, risorsa IT, RDP/SSH/web con credenziale propria o collegata; riletti e verificati, l'OTP con un codice di prova. Script provato in locale con il modulo vero e il cloud finto; scrittura nel vault non ancora vista. Poi la scheda rifatta: nomi non più coperti dai pulsanti, filtri visibili, tipi a gruppi, modulo largo con Genera, Invio e nome dall'indirizzo. OTP: «Leggi il QR» dagli schermi (EasyIsland tolto dalla foto) o dagli appunti, lettore proprio in `qr.rs`. «Modifica» delle voci esistenti, password comprese (vuota = invariata, rimessa e controllata dallo script); scrittura nel vault non ancora vista. Claude fuori dall'isola: memoria fra gli strumenti MCP (cercata solo quando serve), impara dalle risposte di Claude Code (Stop), voce di EasyIsland anche per la chat di Claude Desktop (`claude_desktop_config.json`).

### 1/12 — Anteprima per conversazione, programmi per immagine, Chrome dell'utente
- Ogni conversazione ha le sue schede, come in Claude Desktop: cambiando conversazione l'Anteprima mostra le sue; un turno in una conversazione non in vista apre le pagine dietro, senza toccare quella a schermo; chiusa la conversazione, chiuse le schede. Gli strumenti sanno la conversazione da `EASYISLAND_CONV` (Claude Code, Antigravity) o dal turno (motori interni). `docs/chat.md`.
- Chrome dell'utente con l'estensione di Microsoft (`chrome.rs`): EasyIsland fa da relay WebSocket locale, `preview_open` con `browser: "chrome"` e poi gli stessi strumenti `preview_*`; spento di serie, Impostazioni → Chat → Strumenti e lavoro → Chrome del PC. Provato con un'estensione finta (`cargo test chrome`). `docs/chat.md`.
- «Per tutto il lavoro» sulla card della chat: il resto della domanda passa senza conferme, anche delicate (eccetto password di Devolutions); finisce con la risposta. CLAUDE.md, `docs/chat.md`.
- Provati dal vivo qui: Anteprima per conversazione (anche con la chat al lavoro in un'altra), `desktop_screenshot` + `desktop_type` per x,y sul Blocco note dietro l'isola, Chrome dalla chat dell'isola. Corretti: «Automatica» faceva passare `desktop_type` (e gli altri strumenti delicati) senza card, e una card aperta perdeva contro il canale di controllo di Claude Code; foto delle schede di Chrome dietro; codice dell'estensione copiato con il nome della variabile; Chrome che restava davanti dopo il collegamento; suggerimenti della pagina di un'altra conversazione.
- Programmi di Windows per immagine (`winview.rs`): `desktop_screenshot` fotografa una finestra anche coperta con il testo letto e le posizioni; `desktop_click`/`desktop_type` per x,y mandano messaggi alla finestra, senza mouse né tastiera dell'utente. Provato con una finestra fuori schermo (`cargo test winview -- --ignored`). `docs/chat.md`.

### 30/11 — La chat vede le integrazioni nell'Anteprima; Anteprima più leggera
- Strumento `custom_view`: la pagina di un'integrazione nell'Anteprima con le schede vere (`custom_view.rs`, `relayPage` in custom.ts); eliminazioni e script passano dalla card nell'isola, mai da un clic nell'Anteprima. Dettagli in `docs/integrazioni.md`.
- Anteprima (idee da un browser WebView2 leggero, valutato e non adottato: nessun controllo per la chat): Ctrl+L/T/W/Tab anche dentro la pagina, schede nascoste da 5 minuti in pausa (`TrySuspend`), svegliate da sole; la foto di una scheda dietro ora arriva (prima mai). Provato qui dal vivo, con la chat. `docs/chat.md`.

### 30/11 — Controllo della memoria che non scendeva e tre ritocchi
- «Va bene così» per le segnalazioni del controllo (`controllo-va-bene.md`, `memory_check_ok`): prima i falsi allarmi restavano per sempre e il numero non scendeva.
- Pagine delle integrazioni (app e pannello di easymemory): il frame cresce anche se la pagina scorre in un suo contenitore, non cresce più all'infinito con le pagine alte quanto la finestra, una sola barra di scorrimento; nel pannello la pagina riceve ponte e stile dell'app. Righe «dal vivo» della Panoramica su una riga; pulsanti «Condividi la nota» sotto le risposte tagliati con il testo intero nel suggerimento; il numero «da sistemare» apre il controllo quando non ci sono note sole.
- Pagina dell'integrazione vuota e scura tornando da «Modulo» a «Pagina» (il frame riusato non ascoltava più l'isola): ora se ne crea uno nuovo; altezza ricontrollata dopo ogni invio e al ridimensionamento, misurata sul contenuto (il frame ora scende: niente fascia vuota in fondo), fino a 40.000 px (Sizing ~6.400 px era tagliato a 4.000 con due barre); nel pannello la pagina scorre. Vassoio: la nota di chi manda il file è sotto il nome, non solo nel suggerimento.
- Dalla giornata del portatile: `memory_search` segna le righe «(già in archivio)» e `memory_forget` su quelle non è più un errore (il controllo della memoria aveva fallito sei volte su note già archiviate); il log scrive ogni riga in una sola scrittura (due thread mischiavano le righe).
