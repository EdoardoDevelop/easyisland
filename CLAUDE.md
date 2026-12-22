# EasyIsland (Windows) — guida per gli agenti AI

App Windows 10/11: una finestra di Windows (Launcher, di serie) o un'isola in alto con un personaggio animato mostra le sessioni di Claude Code e altri agenti, la chat con vari motori e le integrazioni; permette di approvare, rispondere, rilasciare file. TypeScript senza framework (Canvas 2D) in `src/`, Rust/Tauri 2 in `src-tauri/`, relay degli hook in `hook/`.

**Lingua: italiano** per interfaccia, errori per l'utente, documentazione, commit. Identificatori e commenti nel codice in inglese.

**i18n:** ogni testo visibile passa da `t("testo italiano")` (TS `src/core/i18n.ts`; Rust `crate::i18n::t` / `tf("… {nome} …", &[("nome", &x)])`), inglese in `src/i18n/en.json` con chiave = italiano. `npm run build` si ferma se ne manca uno (`npm run check:i18n -- --todo`).

## Dove leggere (solo ciò che serve)
- `HANDOFF.md`: stato, da fare, problemi. Leggilo a inizio lavoro.
- `docs/architettura.md`: cartelle, interfaccia, personaggi, layout, suoni, impostazioni, robustezza.
- `docs/chat.md`: motori, opencode, MCP, agente sul PC, Compiti, Abilità, memoria, documenti Word, Excel e PDF.
- `docs/agenti.md`: hook e relay, Claude Code, Codex/Cursor/Copilot/Antigravity, opencode agente, scheda Agenti.
- `docs/integrazioni.md`: integrazioni, widget, 3CX, consumo, profili, azioni rapide, automazioni, integrazioni personali.
- `docs/strumenti.md`: file rilasciati, Vassoio, appunti, musica, contesto ⚡, ZIP, cattura, calcolatrice.
- `docs/sviluppo.md`: build, test, anteprime, installazione qui, rilascio.
- `docs/anteprima-browser.md`: query string di `npm run dev`.
- `docs/decisioni.md`: decisioni ed esclusioni; controllalo prima di proporre una funzione.
- `docs/scenari.md`: scenari d'uso e buchi trovati, proposte da scegliere.
- `docs/idee.md`: progetti non fatti. `docs/prove-dal-vivo.md`: cosa provare con i servizi veri.
- `docs/guida/` (+ `en/`): guida utente, una pagina per argomento → `site/guida/` con `node scripts/guida.mjs`. Se cambia una funzione visibile, aggiorna la pagina e rigenera.
- `README.md` (EN, principale), `README.it.md`, `site/index.html` (EN), `site/it/index.html`, `docs/en/`, `CONTRIBUTING.en.md`: aggiornali insieme a ciò che descrivono.
- `docs/archivio/`: storia vecchia ("HANDOFF 6.6, point …" nei commenti). **Non leggerla** se non serve.

## Build
```
npm install
npm run tauri dev   # sviluppo
npm run build       # typecheck + front end (anche Linux/macOS)
npm run pack        # installer NSIS in release/
```
Rust solo su Windows (MSVC). Test: `cargo test --workspace` in `src-tauri/`.

## Regole
- **Documentazione:** a fine lavoro aggiorna `HANDOFF.md` (stato, Da fare, Problemi noti, voce di 2–4 righe in cima al Registro, max 5 voci; le vecchie in `docs/archivio/registro.md`) e il file di `docs/` dell'area cambiata. Scrivi dove stanno le cose, perché e i vincoli, non il codice. Stile asciutto.
- Nessuna nuova dipendenza se non inevitabile. Personaggi, icone, suoni disegnati/sintetizzati nel codice: niente Rive, Lottie, immagini, audio.
- Segreti solo in Gestione credenziali di Windows, mai su disco, UI o git; il front end chiede solo se una chiave esiste.
- Nessuna telemetria. Rete solo verso servizi configurati dall'utente, controllo aggiornamenti GitHub (`updates.rs`, disattivabile) e, dopo un clic, il modello della ricerca per significato da Hugging Face (`meaning_local.rs`, impronta verificata). Aggiornamenti solo dopo un clic, firma verificata; chiave privata mai nel repo.
- Mai bloccare un agente: se l'app non risponde entro il timeout, l'hook esce con 0.
- Mai sovrascrivere `%USERPROFILE%\.claude\settings.json` né le configurazioni degli altri agenti: backup datato, unione, diff, scrittura dopo conferma.
- **Approvazioni: annullare dopo, non chiedere prima** (Edoardo, 9/12/2026: «le regole sulle approvazioni stanno diventando un limite»). Per le funzioni nuove: senza card ciò che si può annullare o rivedere (copia prima, Annulla o «⟲ File» dopo, «Cosa ho fatto»); la card resta solo per ciò che non torna indietro o tocca altre persone: pagare o acquistare, inviare a nome dell'utente, pubblicare, eliminare fuori dalla cartella di lavoro o dati nei servizi, password e chiavi, impostazioni del sistema. Non aggiungere card per prudenza generica.
- Mai inviare email o approvare permessi senza clic esplicito. Eccezioni di Edoardo: «Automatica» di Telegram (chiede comunque per le cancellazioni); «Automatica» della chat in Modalità terminale accesa di serie (12/11/2026; spenta = «Manuale»; le azioni delicate chiedono comunque); «Libera» della chat in Modalità terminale (9/12/2026, `libera.rs`): comandi e file nella cartella senza card, con la copia della cartella prima del primo comando di ogni domanda e «⟲ File» per tornare indietro; chiedono sempre pubblicare, inviare, sistema, installazioni per tutto il PC, codice nascosto o scaricato, eliminare o spostare fuori dalla cartella, posti delle chiavi, file fuori dalla cartella, strumenti `delicate_tool`; cartella troppo grande per la copia = regole di «Automatica».
  - Gli strumenti di `agent.rs` non eseguono comandi arbitrari, non inviano email, non eliminano; eccezioni: `notion_delete_row` (cestino di Notion dopo il sì in chat), `quick_action_delete` (Consenti/Nega) e `remote_run` (solo sul PC di «Accesso remoto», Consenti/Nega per comando, password solo in memoria).
  - Integrazioni personali (`custom.rs`): descrizioni e azioni da elenco fisso. Unica azione con codice `script` (Edoardo, 7/11/2026): comandi mostrati e clic su «Esegui» a ogni pressione, valori della scheda solo in un JSON (`EASYISLAND_SCHEDA`), mai nel testo, mai da `custom_call`.
  - Devolutions Cloud (`dvc.rs`): password solo negli appunti privati (svuotati dopo 30 s), mai a schermo, nel log o ai motori; dalla chat la password si chiede solo nella finestra di Windows (CredUI); scritture solo dopo anteprima e clic (o Consenti), rilette e verificate; eliminare una voce solo dalla scheda, con anteprima e conferma (Edoardo, 16/12/2026), mai dai motori.
  - `memory_note` e la memoria dopo la risposta (`memory_learn.rs`) scrivono senza chiedere solo nella memoria della chat (`memory.rs`, .md visibili all'utente).
  - Programmi di Windows (`winapps.rs`, Edoardo 21/11/2026): lettura libera (mai finestre di accesso e password); `desktop_click`/`desktop_type` senza mouse né tastiera, Consenti/Nega in «Manuale» con «Sempre» = quel programma, senza card in «Automatica» (Edoardo 6/12/2026, `claude_cli::ACT_IN_AUTO`); mai terminali, impostazioni di sistema, «Esegui», password, controlli che inviano, eliminano, pagano o acquistano. Eccezione (Edoardo 6/12/2026): `desktop_drag` (trascinare dentro una finestra) senza card, mai in sola lettura né Piano né dalle pagine delle integrazioni; lo stesso per `desktop_scroll` (rotella). Mouse e tastiera veri (`realinput.rs`, Edoardo 6/12/2026: «più potente»): `real_mouse` su clic, trascinamenti, rotella, `real_keys` su `desktop_type` (anche Ctrl/Alt/Shift), sempre per il trascinamento tra due finestre (`to_window`, anche file da Esplora file): aspetta una pausa dell'utente, finestra davanti, ogni punto su quella finestra in vista, poi cursore e finestra rimessi; mai tasto Windows, Ctrl+Invio, Alt+S, Alt+F4, Shift+Canc, in Esplora file Canc e Ctrl+D; mai sul cestino.
  - `pc_check` (`pccheck.rs`): solo controlli fissi in lettura, aree da elenco, host in variabile d'ambiente; mai comandi del motore.
  - Comandi e modifiche ai file solo dalla «Modalità terminale» (strumenti di Claude Code/opencode, Consenti/Nega nell'isola) e dalla Modalità terminale interna del Modello sul PC, di OpenRouter, Ollama e LM Studio (`local_agent.rs`, 15/11/2026: comandi e file eseguiti da EasyIsland dopo Consenti/Nega). Senza card, deciso da Edoardo il 16/11/2026: letture e ricerche dentro la cartella (mai nei posti delle chiavi, `secret_place`, né oltre collegamenti) e i comandi di `opencode::read_only` (un comando, una riga, niente `(){}`, redirezioni, `git` che scrive); in sola lettura e Piano solo questi. In «Libera» vale la regola sopra.
  - «▶ Esegui» dei comandi senza motore (`commands.rs`): anche Invio con il campo vuoto sotto quella risposta (Edoardo, 16/11/2026); mai da solo.
    - Anteprima (12/11/2026): «Sempre» su clic e tasti vale per quel sito e quella conversazione (`permits::SITE_TOOLS`); mai clic su carrello, acquisti, ordini, pagamenti (`preview.rs` FIND `guard`); `preview_login` scrive la password di Devolutions solo nella pagina del sito della voce, chiede sempre. Nessun portale nel codice: ricette nei dati dell'utente (`portals.rs`). Le password salvate dall'utente (`logins.rs`, 17–18/12/2026) vanno nella pagina dopo un suo clic sull'elenco, o con `preview_login` senza `entry` dopo Consenti/Nega ogni volta; mai il testo della password ai motori. Quelle che l'utente scrive in chat (`chat_login.rs`, Edoardo, 22/12/2026): solo se scritte da lui in quella conversazione, solo nel modulo di accesso del sito aperto, senza card (card solo per un secondo sito mai nominato da lui o chat in sola lettura), mascherate ovunque.
    - Come Claude Desktop (8/11/2026): «Sempre» cliccato su una card di Claude Code vale per tutta la sessione (`permits::SESSION_RULES`, solo quella regola), e le modalità «Accetta modifiche» e «Piano» si scelgono a mano per la conversazione. Il «Terminale» della chat (`terminal.rs`) esegue solo ciò che scrive l'utente, mai i motori.
  - «Per tutto il lavoro» sulla card della chat (Edoardo, 1/12/2026: «devo dare modo di far automatizzare i processi»): le richieste successive di quella domanda passano senza card, anche delicate, finché la chat non ha risposto (`permits.rs` JOBS); mai `preview_login` e `dvc_*`, e restano i divieti dentro gli strumenti (acquisti, invii ed eliminazioni nei programmi, password).
  - Senza clic passano solo le azioni reversibili consentite per sempre o per compito (`permits.rs`, `REVERSIBLE` in `hook/src/tool_list.rs`), registrate in «Cosa ho fatto» con Annulla: mai aggiungere lì strumenti che inviano, eliminano, aprono o eseguono.
- Isola ritirata: nessun frame di animazione, CPU ~0 %.
- Versione uguale in `package.json`, `Cargo.toml`, `src-tauri/tauri.conf.json` (la CI controlla sui tag).
- Mai cambiare `identifier` in `tauri.conf.json` (sposta dati e credenziali).
- Servizio a istanza singola = **integrazione**, mai widget.
- **Stabilità:** prima di un rilascio e dopo modifiche a hook, viste, integrazioni: `npm run smoke` con `npm run dev` acceso deve dire «nessun errore» (~2,5 min; durante il lavoro `npm run smoke:rapido` o `node scripts/smoke.mjs <scene>`). In Rust niente `[a..b]` o indici su dati esterni (usa `get`): un panic in release chiude l'app (`docs/architettura.md` → Robustezza).
- Modifiche visive coerenti con l'aspetto attuale (`screenshots/`, `dev/scenes.ts`).
