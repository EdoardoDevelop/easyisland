# Registro archiviato

Voci tolte da `HANDOFF.md` quando il Registro supera le 5 voci, la più recente in alto. Le voci fino al 6 ottobre 2026 sono anche in `HANDOFF-fino-al-6-ottobre.md`. Da leggere solo per ricostruire la storia di una modifica.

### 18/12 — La chat usa le password salvate
- Edoardo: «la chat non utilizza le password salvate». `preview_login` senza `entry` entra con quelle dell'Anteprima per il sito della scheda; con più accessi elenca utenti e nomi. Password solo nella pagina, Consenti/Nega ogni volta. `docs/chat.md` → Password dell'Anteprima.
- Anteprima vuota nella 1.0.72 (Edoardo): con la barra «Salvare la password?» nascosta la pagina finiva in una riga alta 0 px e il + non si vedeva. Ogni parte ha ora la sua riga (`grid-row` in `preview.css`); le prove guardavano solo il caso con la barra.
- Nelle 1.0.73–1.0.74 la chat continuava a dire di non poterle usare: la presentazione di EasyIsland al motore (`claude_cli.rs`) parlava solo di Devolutions e `toolhint.rs` non caricava `preview_login` per «accedi/login». Provato su questo PC con un sito locale: la chat apre la pagina e chiama `preview_login` da sola. Card senza «Sempre» (valeva per tutta la sessione) e WebView2 senza il suo elenco di password sopra il nostro.
- Disco C: pieno (54 MB liberi): tolta la cache incrementale di `EasyIsland_file/target/debug` (35 GB). Restano `EasyIsland_memoria/target` (31 GB) e `EasyIsland_0.2.0/target` (28 GB).

### 17/12 — Password salvate e suggerite nell'Anteprima
- Edoardo: salvare e gestire le password, suggerite nell'Anteprima. Come in un browser: domanda sopra la pagina dopo un accesso riuscito, elenco sotto il campo la volta dopo, gestione in Impostazioni → Chat → Strumenti e lavoro. `logins.rs`, `docs/chat.md` → Password dell'Anteprima.
- I motori non le vedono e non le usano: `preview_login` resta solo con Devolutions. Prova dello script della pagina: `node scripts/anteprima-password.mjs`.
### 17/12 — Anteprima più veloce a cliccare, moduli in un colpo solo
- Edoardo: la chat nell'Anteprima è molto lenta. Misurate 285 chiamate del portatile: il tempo andava in attese, non nel motore (3CX: 3,5 s a clic perché la pagina non risulta mai caricata; pause alla cieca; un blocco su sei fermo a metà). Ora si riparte quando la pagina è ferma, le pause sono «al massimo», l'elemento che manca si aspetta, `preview_type` con `fields` compila un modulo e lo rilegge prima di inviarlo. `docs/chat.md` → Anteprima → Velocità.
- Provato con l'app vera: stessi 10 passi da 29,4 a 5,8 s. Da rimisurare sulle chat vere tra qualche giorno.
### 16/12 — Devolutions Cloud: indirizzo delle voci ed «Elimina»
- Edoardo, voce «ILO»: portale web senza indirizzo. La lettura guardava `Host` e `Url`, ma i portali usano `WebBrowserUrl` e SSH, iDRAC e VMware altri campi: `ADDRESS` in `dvc.rs`, provato in lettura sul vault vero (325 portali su 340, tutte le SSH; gli altri 15 non ce l'hanno nemmeno in Devolutions).
- «Elimina» nei dettagli, con controllo delle voci collegate e conferma; mai per i motori. Provata nell'anteprima, nessuna voce vera eliminata. `docs/integrazioni.md`.
### 15/12 — La chat chiama davvero gli altri motori; «+ Motore» con un clic
- Edoardo, un giorno di chat sul portatile: nessun altro motore mai chiamato, «+ Motore» chiede cosa fare e mostra motori non scelti. L'invito arrivava solo alla prima domanda di una conversazione nuova ed era facoltativo: ora a ogni domanda e con criteri precisi (`team::invite`), provato con Claude Code su quattro richieste (prima 0 chiamate, ora pagina e app sì, domanda e mail no). «+ Motore» (`mateMenu`): solo quelli scelti in Impostazioni, uno entra subito e il primo gli affida la sua parte. `docs/chat.md` → Più motori.
### 15/12 — Più motori nella stessa chat, in riquadri
- Edoardo: Claude fa il codice, Antigravity la grafica, tutti e due in vista, aggiungibili a metà sessione, e il primo ne chiama un altro da solo. Al posto di «Multi motore»: `team.rs` riscritto, `chat-panes.ts`, strumenti `team_call` e `team_wait`, hook `PreToolUse` per un file alla volta. `docs/chat.md` → Più motori, `docs/decisioni.md`.
- Provato con test e nell'anteprima, non ancora con i motori veri dentro l'app. I comandi della shell non sono fermati dal blocco dei file.
### 15/12 — Chat ferma al suo posto, Anteprima che non si ricarica, frasi d'attesa
- Edoardo: la conversazione saltava in alto quando il motore comincia o finisce. Righe fuori schermo schiacciate a 0 e conversazione ridisegnata senza tenere il posto: `keepPlace` (`chat-flow.ts`), `flex-shrink: 0`.
- Anteprima aperta dopo che la chat ci ha lavorato da chiusa: le pagine si spostano invece di ricaricarsi (`preview::bring_bg`). Provato con WebView2 in un programma a parte, non ancora nell'app.
- 126 frasi d'attesa senza ripetizioni (`waiting.ts`) al posto di 3.
### 14/12 — Impegno automatico della chat
- Edoardo: impegno e sotto-agenti scelti da soli in base al lavoro, solo se impostato nella chat. «Automatico» nel menu «Impegno di Claude», per la conversazione: `auto_effort.rs` (regole, nessun motore), `docs/chat.md`, guida 11. Da vedere con l'uso se le regole scelgono bene.
### 14/12 — Chat del portatile «si blocca»
- Edoardo: la chat del portatile si blocca quando deve attendere. Dal log e dalle trascrizioni: nessun blocco, Claude Code aspettava comandi PowerShell verso altri PC (skill di assistenza WinRM) da 2 a 8 minuti, senza segni di vita. Ora il passo in corso mostra da quanto dura (`typeline.ts` `timing`, `docs/chat.md`).
- Screenshot del portatile: nella Panoramica in tema chiaro il passo in corso era una barra grigia con una macchia scura. Il tema chiaro generato riscriveva lo shorthand `background` e perdeva `background-clip: text` (e la misura delle caselle di caricamento). Corretto in `scripts/light-css.mjs` (`docs/architettura.md`).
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
### 10/12 — Popup e conferme dei siti nell'Anteprima
- Dalle chat del portatile (iDRAC): `window.open` senza misura diventava una scheda e la pagina riceveva `null`; la conferma «Are you sure…?» andava in una card dell'isola che aspettava dietro la chat e scadeva in Annulla. Ora `OPEN_AS_WINDOW` (tutti i riquadri) dà una misura e apre una finestra vera; conferme in una finestra di Windows sopra l'Anteprima (`site_box`, Annulla predefinito); domande con la chat aperta sopra il suo campo. Build di prova sul portatile, non ancora provata sull'iDRAC. `docs/chat.md`, guida 10.
### 9/12 — Scheda Zammad come un helpdesk
- Rifatta a due pagine (Edoardo: «quasi inadoperabile»): elenco con ricerca e viste a sinistra, ticket con conversazione, risposta (nota, email con A/Cc/Oggetto e conferma, telefonata, risposte pronte, allegati, minuti) e colonna con stato, priorità, gruppo, responsabile, cliente, tag, simili, cronologia, unisci; «Nuovo ticket» con cliente cercato o creato. Nuovi comandi in `zammad.rs`, tolti `zammad_set` e `zammad_reply`. Non provata contro un Zammad vero. `docs/integrazioni.md`, guida 18.
### 9/12 — Chat «Libera», costo della conversazione, contesto gestito dal modello
- «Libera» (`libera.rs`) dopo Automatica: comandi e file nella cartella senza card; copia della cartella prima del primo comando di ogni domanda (`checkpoints::before_command`), «⟲ File» rimette anche ciò che hanno fatto i comandi; chiedono sempre pubblicare, inviare, sistema, fuori dalla cartella. Claude Code in `default` con decisione in `control_answer`/`allowed_now`. Accanto all'anello costo e tempo della conversazione; `forget_context` nel terminale interno. Nuova regola in CLAUDE.md: annullare dopo, non chiedere prima. Non provato con un motore vero. `docs/chat.md`, guida 01 e 11.
### 9/12 — Ticket di Zammad nella chat
- Dalle chat del portatile: la chat non vedeva i ticket chiusi del cliente (solo `list_status`, poi Zammad nell'Anteprima che chiede l'accesso). Ora `ticket_search` (per cliente: tutti i suoi ticket; o ricerca) e `ticket_read` in sola lettura; «Prepara»/«Consiglio IA» allegano anche gli altri ticket dello stesso cliente. Installer: la DLL del menu di Esplora file in uso si sposta (1.0.64).
- Messaggio scritto mentre gira un comando lungo: riga «non ancora letto» con «Ferma e rispondi»; Ferma rimanda subito i messaggi non letti invece di perderli (`steer_waiting`, `takeBackUnread`).
### 8/12 — Scorciatoie zitte nei giochi
- Con un'app a schermo intero davanti (gioco, video, presentazione) `hotkeys.rs` libera tutte le scorciatoie: Ctrl+Spazio apriva la ricerca durante il gioco. Controllo al cambio di finestra e ogni 2 s; «Anche a schermo intero» in Impostazioni → Azioni rapide → Scorciatoie da tastiera le tiene. `docs/architettura.md`, guida 15.
### 8/12 — README, guida e sito per il Launcher
- Il Launcher è di serie: README, guida (it/en) e homepage parlano di un'app in una finestra che aspetta nell'area di notifica; l'isola è una modalità (README «Modalità Isola e aspetto», guida 04 «La finestra e l'isola», 05 «Aspetto e modalità Isola»). Schermate in cornice da finestra (`screenshots.mjs` `win`), `og.png` nuova, descrizioni di installer e meta. `docs/sviluppo.md`.
### 7/12 — RDM e Ticket più ordinati
- Icone dei tipi senza riquadro, righe più spaziate, accento nel blu del logo di RDM (`#146ef5`). Ticket come RDM: viste nel binario, righe con il titolo intero. Bordi delle colonne trascinabili solo in larghezza con `colgrip.ts` (comune), larghezze in `localStorage`. `docs/integrazioni.md`.
### 6/12 — Fogli Excel nella chat
- `xlsx.rs` senza dipendenze: `document_read` legge `.xlsx/.xlsm` (tabella con colonne e righe, date, formule; `sheet`, `range`), anche per motori, memoria e cartelle; `sheet_create` e `sheet_edit` (celle per indirizzo, righe in fondo) scrivono sempre un file nuovo nel Vassoio, formati e macro tenuti, formule ricalcolate da Excel all'apertura. Provato in Excel con un listino vero. `docs/chat.md`, guida 11.
### 6/12 — Più lavori insieme
- `parallel_work` (`team.rs`): la chat divide un lavoro in 2–6 pezzi indipendenti che girano insieme, ognuno con un aiutante in sola lettura, e mette insieme i risultati; «Ferma» li ferma. `portal_search` ora interroga i portali insieme. Non provato dal vivo da qui. `docs/chat.md`, `decisioni.md`, guida 08.

### 6/12 — Più potere sui programmi di Windows
- Mouse e tastiera veri per un attimo (`realinput.rs`): `real_mouse` su clic, trascinamenti, rotella; `real_keys` su `desktop_type`, anche Ctrl/Alt/Shift; aspetta una pausa dell'utente, poi cursore e finestra rimessi. Rotella `desktop_scroll` senza card. Trascinamento tra due finestre (`to_window`, file da Esplora file). Foto uguale dopo un'azione = suggerisce il mouse vero. In «Automatica» clic e scrittura senza card. Mouse/tastiera veri non provati da qui. CLAUDE.md, `docs/chat.md`, guida 11.

### 6/12 — Trascinare nei programmi di Windows
- Strumento `desktop_drag` senza card (Edoardo: niente Consenti/Nega per il trascinamento; mai in sola lettura, Piano, pagine delle integrazioni): giù, movimenti con il tasto premuto, su, mandati alla finestra anche se è dietro (`winview.rs` `drag`), mouse dell'utente fermo. Con `real_mouse` il mouse vero per ~0,4 s (Godot, Unity, giochi: leggono il cursore vero), poi cursore e finestra rimessi; non provato con il mouse vero da qui. Solo dentro una finestra; tra programmi e file di Esplora file no. Mai sul cestino (`DROP_BLOCKED`). CLAUDE.md, `docs/chat.md`, guida 11.

### 3/12 — Gemini CLI tolto dagli agenti
- Sostituito da Antigravity: niente più hook in Impostazioni → Agenti di codice (`hooks.rs` senza `Target::Gemini`), niente traduzione degli eventi nel relay. Hook rimasti in `~/.gemini/settings.json`: il relay esce subito con 0 per `--agent gemini`. Gemini resta come motore della chat con chiave API. README, guida, home, `docs/agenti.md`.

### 3/12 — README, guida e home con l'aspetto di oggi
- Schermate rifatte tutte (italiano in `screenshots/` e `site/media/`, inglese in `site/media/en/`); la chat larga (`wide`, `islandWidth=900`, `vw` nuovo in `scripts/screenshots.mjs`). Testi: menu con Sezioni e Integrazioni, agenti e azioni rapide nella Panoramica, Isola o Launcher, pagine delle Impostazioni di oggi (Agenti di codice, Flussi, Notizie, Condivisione), `Ctrl+Spazio` = ricerca, sei stili. Sito rigenerato.

### 2/12 — Domande della chat che scadevano
- Portatile, preventivo CTR: la domanda di Claude Code (AskUserQuestion) è sparita dopo 108 s mentre Edoardo scriveva («Nobody answered… in time»). Domande e piano della chat ora aspettano fino al limite del turno (30 min), senza conto alla rovescia; Ferma e fine del turno la tolgono ancora. `docs/chat.md`.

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

### 29/11 — Accesso personale al pannello e integrazioni nel browser
- easymemory: utente, password e OTP per ogni collaboratore (`src/accessi.rs`, «Il mio accesso», avviso finché manca); pubblicato sulla VPS.
- Integrazioni condivise nel pannello, anche dal telefono, con la scheda dell'app (`npm run integrazioni-web`, `src/web/`, `easymemory/src/web.rs`), accese una per una in Catalogo → «Usa nel browser». Provate in locale con Clienti e DDT veri: cliente collegato, numero dal contatore del gruppo, anteprima con logo, telefono. Dettagli in `docs/integrazioni.md`.

### 29/11 — Clic destro in Esplora file (menu nuovo di Windows 11)
- «EasyIsland» → «Chiedi alla chat» / «Invia a un collaboratore…» su file e cartelle: DLL `shell/` (`IExplorerCommand`), pacchetto sparso firmato `CN=EasyIsland` (`packaging/shell/`, `scripts/shell-pack.mjs`, segreti CI `EASYISLAND_SHELL_PFX*`), `shell_menu.rs`, Impostazioni → Generale (UAC una volta). Dettagli in `docs/strumenti.md`.
- Provato da Edoardo qui (funziona). Poi: le integrazioni accese, con il loro logo, nella jump list della barra delle applicazioni (`jumplist.rs`, icone di `startmenu::icon_file`).
- Installato sul portatile; rilasciato nella 1.0.60 (prima release con il pacchetto firmato in CI). Il test `ingest_copies_and_never_overwrites` ora usa un Vassoio suo (`TEST_INBOX`): usava quello vero e a volte falliva.

### 29/11 — File ai collaboratori tramite easymemory
- Vassoio «⋯» → «Invia a un collaboratore…», Impostazioni → Condivisione → File, chat `easymemory_send_file`: a persone, «I miei PC» o tutto il gruppo; ricevuti nel Vassoio già fissati con «da …» (`easymemory_file.rs`, `docs/strumenti.md`). Server: `easymemory/src/file.rs` (ramo `claude/schede-mappa`), pannello «File inviati», test `file_tra_due_persone`.
- Pubblicato sulla VPS e provato tra i due PC (file piccolo ok, anche dopo il riavvio). Poi: riquadro di invio a tutta larghezza, «Invia…» nella card del rilascio, «Da scaricare» in «File e schermo»; nel Launcher il rilascio usa le viste normali (`uploadActive` falso), perché la card disegnata 640×176 non prendeva i clic.

### 29/11 — Versione 1.0.59: artefatti di Claude in integrazioni
- Impostazioni → Integrazioni → Create da te → «Importa un artefatto…» e strumenti `artifact_list`/`artifact_import` (`artifacts.rs`, `artifact_compat.js`, `artifact_ui.js`, `src/settings/artefatti.ts`): HTML com'è, JSX compilato all'apertura, `window.storage`/`localStorage` nelle schede, domande a Claude dal motore della chat.
- Corretto: un salvataggio dalla pagina di un'integrazione ricostruiva la card e ricaricava il frame (stato perso).

### 29/11 — Proposte dalle abitudini tolte
- Via `habits.rs` (Edoardo: «inutili»; il toast «Preparo il tuo Inizio giornata?» era loro): impostazioni `habitsEnabled`, `habitsExcluded`, `suggestionsDismissed`, `suggestionsSnoozed`, la card con Crea / Non ora / No, mai, la sezione in Impostazioni → Flussi, `origin` delle automazioni, `habits.jsonl` nel backup. All'avvio `forget_habits` cancella `habits.jsonl`. Le automazioni già create restano.
- Guida 16, 27, README, sito aggiornati; `docs/decisioni.md` → Niente proposte dalle abitudini.

### 28/11 — Stile «Carta»
- Nuovo stile in Aspetto → Tema → Stile: colori del pannello di easymemory (crema e corallo nel chiaro, nero caldo e corallo nello scuro, titoli serif) con la disposizione dell'isola di Monolite. `src/style-carta.css`, `src/settings/settings-carta.css`, `memory.css`; `docs/architettura.md` → Stile.

### 27/11 — Agent Chat tolta, «Condividi» dalla chat
- Agent Chat fuori da EasyIsland (Edoardo): via `agentchat.rs`, `agentchat_map.rs`, `memshare.rs`, scheda, impostazioni, strumenti `agentchat_*`, `memory_note` con `shared`. Restano `consult.rs` (`consult_engines`, `clean_reply`). Container `agentchat` fermato sulla VPS (dati in `/opt/agentchat`). `docs/integrazioni.md` → Agent Chat — tolta.
- Chat: «🔗 Condividi la pagina/nota» sotto la risposta quando la chat scrive nella memoria e il PC è collegato (`memory-saved`); nota condivisa poi modificata resta la stessa voce (`changed_note`). `docs/chat.md` → easymemory.
- Icona di «Backup» nelle Impostazioni: archivio (era la nuvola, uguale a «Condivisione»).
- Skill di Claude Code nel catalogo (cartella intera, ripubblicata da sola se cambia; i collaboratori aggiornano a mano). «Collaboratore» al posto di «collega».
- Finestra Memoria: «La mia / Gruppo / Claude Code / Tutte» (gruppo da `memoria-master`, «Lascia una nota»), segno «condivisa», conflitti «(da pc)» da scegliere (`conflicts.ts` → `easymemory_personale::resolve`). `docs/chat.md`.
- Mappa della memoria condivisa nel pannello di easymemory (28/11): la finestra Memoria compilata per il web (`npm run mappa-web` → `easymemory/web/mappa/`), dati da `easymemory/src/mappa.rs`, Panoramica con i collaboratori come satelliti. Provata in locale; da pubblicare sulla VPS.
- Memoria, chat e integrazioni collegate (28/11, «fai tutto» sulla revisione critica):
  - schede delle integrazioni in `memory_search`, `memory_page` e nel pannello della pagina;
  - righe nuove delle pagine condivise trattenute fino a «Controlla e invia…»;
  - pagine «Modificabili da tutti»: il server con `aperta`/`ultimo` è da pubblicare sulla VPS (bloccato dal controllo dei permessi, chiedere a Edoardo);
  - conflitti della memoria personale senza copie che si accumulano;
  - cache delle schede;
  - ripubblicazione delle integrazioni condivise.
  - pagine delle integrazioni nella finestra a sé: ogni chiamata restava senza risposta, corretto e provato nell'app (info, ricerca, strumenti in lettura, rete, CDN, ask, salvataggio). Da provare con l'utente: strumenti con Consenti/Nega, pickFile/saveFile, fotocamera.
- Schede delle integrazioni condivise con il gruppo (`easymemory_schede.rs`, rotte `/schede` di easymemory): interruttore in Impostazioni (con controllo prima di unire), unione campo per campo, «da sistemare», contatori unici, eliminazione per tutti con recupero, versioni; sezione «Integrazioni condivise» in Condivisione; avvisi del catalogo; ultima sincronizzazione con «Sincronizza ora». Server pubblicato sulla VPS il 28/11. `docs/integrazioni.md` → Schede condivise.
- Pagine delle integrazioni come app (`custom_page_api.rs`): `ask` che risponde, `tool` = ogni strumento della chat con Consenti/Nega, `query` su tutte le schede (50.000), `pickFile`/`saveFile`, CDN e rete https, fotocamera e microfono, «Versioni…» con ripristino. `docs/integrazioni.md` → Pagina.
- Scheda «Condivisione» della finestra Memoria (`sharing.ts`): tre colonne a righe virtuali, suggerimenti, editor diretto (`entry_save`), condivisione di più voci, «Smetti di condividere», «Invia ora», «Da sistemare» per la stessa pagina da più persone (`clashes`). Password riconosciute con la regola del server (`secret_line`), non più per parola.
- Finestra «Condividi con il gruppo» (`condivisione.html`): riepilogo, pagine collegate suggerite, testo modificabile (`a_mano`), conferma. Panoramica in «Tutte»: globo = condiviso, collaboratori satelliti, colonna = questo PC. Pagine citate dal gruppo e non condivise non più «da scrivere». Catalogo senza controllo delle chiavi (anche sul server).

### 27/11 — easymemory dal lato EasyIsland (ramo `claude/easymemory`)
- Impostazioni → **Condivisione** (`src/settings/condivisione.ts`, `easymemory.rs`): collegamento al servizio del gruppo (crea il gruppo, entra con un invito, inviti, scollega, fai uscire, pannello), ascolto di `/eventi`. Indirizzo in `easymemoryUrl`, gettone `easymemory-token`.
- Memoria personale uguale su tutti i PC della persona (`easymemory_personale.rs`): confronto degli hash, unione a tre vie per righe, «(da <pc>)» accanto se non si unisce. Memoria condivisa (`easymemory_condivisa.rs`): «Condividi…» nella finestra della memoria con anteprima senza righe `secret_like`, copia dei collaboratori in `memoria-master/`, cercata da `memory_search`, note per l'autore.
- Catalogo del gruppo (`easymemory_catalogo.rs`, `src/settings/catalogo.ts`): pubblica abilità, integrazioni personali, ricette, server MCP; installa e aggiorna dopo la scheda e le differenze. Chiavi solo come nomi.
- Provato contro il servizio locale (test `live_two_pcs`, `live_two_people`, `live_skill_from_a_to_c`, `--ignored`); da provare nell'app vera e sulla VPS.

### 27/11 — Pagine con l'aspetto dell'isola, grafici in chat, Launcher che parte chiuso
- Pagine delle integrazioni: `custom_page_ui.css` entra da solo in ogni pagina (stile di HTML semplice e pezzi `ei-…`, peso zero); Chart.js prende colori, carattere e tema dal ponte; regole di UI/UX per i motori in `custom_create`/`custom_update`. Librerie `/lib/chart.js` e `/lib/preact.js`. `docs/integrazioni.md` → Pagina.
- Chat: blocchi ```chart (solo JSON di dati) disegnati con Chart.js (`src/core/chart.ts`, Copia PNG su bianco, Dati); Mermaid resta per gli schemi. Diagramma ingrandito: l'anteprima agganciata si nasconde (`Bridge.previewCover`).
- Launcher di serie per le installazioni nuove; all'avvio resta nell'area di notifica, «Apri la finestra all'avvio» in Generale (`launcher_open_at_start`). Da provare nell'app: avvio chiuso, grafici in chat, `previewCover` con l'anteprima vera.
- Dalle chat del portatile (24–27/11): messaggio scritto a fine turno non più perso (`--replay-user-messages`, `live_turn` legge il turno in più; `docs/chat.md`); testo scritto con una domanda aperta = risposta (`answerOpenQuestion`); layout: `integration:<id>` nei pulsanti, `click` sui valori del footer, schede nascoste dal menu, `agents`/`actions` tolti; `mail_draft` (bozza in Outlook, mai inviata); Telegram senza rete con attese crescenti; `memory_page_write` rifiutato porta la pagina com'è ora. Da provare nell'app: `mail_draft` con Outlook aperto, messaggio a fine turno con Claude Code vero.

### 27/11 — Integrazioni con una pagina, diagrammi di ogni tipo, menu più corto
- `page` nelle integrazioni personali (Edoardo: «integrazioni migliori» con HTML e script): HTML con script al posto del modulo, in un iframe con sandbox servito da `eipage` (`custom::page_response`, CSP sua senza rete); passa da EasyIsland con `window.easyisland` (`custom_page_bridge.js` → `serve` in `custom.ts`). `hosts` per altri servizi. `docs/integrazioni.md` → Pagina.
- Provata nell'app: rete e isola irraggiungibili, `invoke` di Tauri dal frame non eseguito (gli appunti non sono cambiati), schede lette e salvate, avviso, tastiera. Da provare: isola (non Launcher) con la tastiera, `action` con uno script, `remove`.
- Diagrammi: `REPLY_FORM` elenca tutti i tipi di Mermaid 12.3 con quando usarli (C4 escluso); venn, radar e packet con i colori di `PALETTE`. Scena `diagrammi` con un esempio per tipo.
- Menu: via «Azioni» e «Agenti» (stanno nella Panoramica; il numero degli agenti al lavoro sulla riga Panoramica). Tema chiaro: `light-css.mjs` non rigira più le regole già scritte per il chiaro (pannelli della chat neri, menu del terminale, ricerca delle Impostazioni…).

### 27/11 — Launcher = la finestra dell'isola
- Il Launcher non sposta più il contenuto in un'altra finestra. È la finestra dell'isola stessa, costruita all'avvio come finestra di Windows (`island::launcher()`, fissa per tutta l'esecuzione), e il resto dell'isola è spento.
- Aperta e chiusa sono la finestra mostrata e nascosta (`set_collapsed`). Gli avvisi la mostrano senza tastiera: `popplace::show` con `SW_SHOWNA`, nascosta con `popplace::hide`.
- Cambio Isola ⇄ Launcher: l'app esce e l'aiutante `--relaunch` aspetta il vecchio processo e i suoi browser WebView2, poi riapre da Esplora file. Partendo mentre il vecchio WebView2 chiudeva, l'app restava appesa.
- Timer della pagina non rallentati con la finestra nascosta (`BROWSER_ARGS`).
- Provati dal vivo: apertura, ✕, posto ricordato, avvisi e card senza tastiera, Isola ⇄ Launcher (3 giri). Da provare: Riquadra dal Launcher, permesso + ✕, avvio da Windows, timer dopo più di 5 minuti chiuso.

### 26/11 — Launcher
- `launcher` nelle impostazioni: l'isola come finestra di Windows (app e tenuta aperta), niente isola chiusa, personaggio, barra né saluto; aperta da `openFromTaskbar`, all'avvio se non da Windows (`--autostart`).
- Finestre staccate al posto in cui erano chiuse (`popplace.rs`), in primo piano anche da Start; personaggio nel menu del Launcher; chat dello Start in finestra sua.
- Animazioni nel Launcher: loop dell'isola, apertura, `motion.ts` e viste sui frame della finestra del Launcher (la pagina dell'isola nascosta non ne ha); passaggio Isola ⇄ Launcher dalle Impostazioni (`launcherChanged`); tasti dell'isola anche nel Launcher, finestra aperta da un avviso senza prendere la tastiera, messaggi ed Esc che non la chiudono (`closeOrHome`).
- Isola nascosta per sempre dopo essere stata attivata: `QUNS_BUSY` con una nostra finestra in primo piano non conta come schermo intero (`taskwin::front_is_ours`). Impostazioni secondo Isola/Launcher (`island-only`, scheda «Finestra», ricerca filtrata).
- Pannelli della chat di nuovo nel Launcher e nella chat staccata (spenti per errore): la finestra dell'isola con il Launcher è parcheggiata 1×1 e mostrata, non nascosta, così la sua pagina gira; chiudere un pannello non allarga più la cronologia; finestre staccate dentro lo schermo. Provato dal vivo su questo PC (pannelli, sposta, Anteprima, terminale, chat staccata, Isola ⇄ Launcher). Launcher chiuso con un permesso in attesa: non si riapriva più; ora la chiusura vale «Più tardi».

### 26/11 — Integrazioni nel menu Start
- `startmenu.rs` + `src/island/start-menu.ts`: un collegamento per integrazione con la sua icona, `--do "integrazione:<id>"` apre la finestra separata (anche alla prima partenza, `BootInfo.launch`); interruttore in Impostazioni → Integrazioni; installer con `startMenuFolder`.

### 26/11 — Via i profili, «Non disturbare»
- Profili tolti dappertutto (impostazioni, area di notifica, chat, automazioni, abitudini, Impostazioni, guida: «Profili e notifiche» → «Notifiche»); `profiles.rs` → `wifi.rs`. Un file con i profili porta i valori in uso (schema 7) e ne lascia una copia. Decisioni su memoria master e Agent Chat in `decisioni.md`/`idee.md`.

### 26/11 — Chat: Bentornato, risposte a scelta, screenshot segnati
- Riquadro su dove era una conversazione riaperta dopo ore (dal testo; «Riassunto del motore» con `chat_recap`), blocco ```scelte → pulsanti (in `REPLY_FORM`), editor degli screenshot allegati (`chat_image_save`); la chat non torna più in cima aprendo e chiudendo i pannelli (`dock.ts` sync). `docs/chat.md`. Scene `ritorno`, `segna`, provate nel browser; da provare nell'app: invio dai pulsanti e riassunto con un motore vero.

### 26/11 — Chat: versioni, Chiedi su questo, mappa
- «Modifica» tiene le versioni della domanda (‹ › salvate con la conversazione), «Chiedi su questo» su una selezione, mappa della conversazione lunga (`docs/chat.md`). Scena `?scene=chat&lunga`, provati in Edge senza finestra (scambio di versione nei due sensi, citazione, segni e anteprime); da provare nell'app con un motore vero (sessione che riparte dopo il cambio di versione).

### 26/11 — Chat: modifiche ai file come in un editor
- Dipendenza `diff` (`docs/decisioni.md`). Righe tolte e aggiunte sotto ogni passo che cambia un file, con tutti i motori della Modalità terminale, nei blocchi diff delle risposte e nella card Consenti/Nega (`docs/chat.md` → Modifiche ai file). Provato in Edge senza finestra (`?scene=chat&modifiche`), test Rust; da vedere nell'app con una modifica vera.

### 26/11 — Chat vuota: 17 disegni nuovi, aurora rifatta, «Tutti»
- `chat-empty-more.ts`: aurora tenue solo in alto e altri 17 disegni; «Tutti» ne sceglie uno diverso per ogni conversazione nuova (`docs/architettura.md` → Aspetto della chat). Fotografati in Edge senza finestra (`?scene=chat&vuota=<nome>`).

### 26/11 — Chat: risposta fluida, riquadri, tabelle, passi con icona
- Parole nuove in dissolvenza e scorrimento morbido (`chat-flow.ts`), avvisi in cinque tipi con icona e titolo, tabelle con numeri a destra, barre, stati colorati e intestazione ferma (`md-rich.ts`), passo in corso con icona e spunte sui passi finiti (`docs/chat.md`). Scena `?scene=chat&vivace`; provati in Edge senza finestra, smoke ok; da vedere nell'app con risposte vere.

### 26/11 — Chat: procedure da spuntare, comandi con i campi, Ctrl+F
- Ctrl+F nella conversazione (`chat-find.ts`), avviso quando una risposta lunga finisce fuori vista, bozze per conversazione anche dopo il riavvio (`docs/chat.md`). Ctrl+F provato nell'anteprima; avviso e bozze da provare nell'app.
- `- [ ]` come procedura con spunte e «Salva in memoria», `{{Nome}}` nei comandi come campi (`docs/chat.md` → Procedure da spuntare). Scena `?scene=chat&procedura`; smoke ok; da provare con risposte vere. Corretta in `decisioni.md` la regola «niente codice generato» (solo integrazioni personali, non tua).

### 25/11 — Chat: testo e bordo del campo, footer, diagrammi
- Diagrammi Mermaid nelle risposte (`docs/chat.md` → Diagrammi; scena `?scene=chat&diagrammi`): provati con la CSP dell'app in Edge senza finestra, scuro e chiaro; da provare nell'app con i motori («fammi lo schema della rete di …»), finestra staccata e Copia.
- Testo della conversazione grande come in Claude Desktop (letto dal suo CSS: risposte 15, resto 14, codice 13) e anello colorato animato sul campo (`.chat-glow` in `chat-cards.css`; `docs/architettura.md` → Aspetto della chat). Smoke rapido senza errori; da giudicare nell'app.
- Con i pannelli della chat `.chat-dock` prende il posto di `#views` in `#body`: lo spazio per il footer (`.footed`, `style.css`) ora vale anche per lui. Prima conversazioni e chat coprivano il footer. Misurato nell'anteprima (`?scene=isola&more&wide`); da provare nell'app.

### 24/11 — Dalle chat del portatile
- Lette via WinRM le ultime 12 chat e il log del portatile (192.168.1.197). Ramo `claude/chat-portatile`: card dei grafici con stile e misure, larghezza `quarter`, «a linea» solo linea, grafici letti anche a isola chiusa (`chartKinds`), `preview_act` con i sinonimi dei motori (`act_alias`), memoria senza righe ripetute con altre parole (`brain::covered`), `memory_forget` anche su una riga di pagina.
- Sera: condizione `view`/`not_view` (valori del footer nascosti nella Panoramica); pannello **Documenti** della chat (`chat-docs.ts`); percorsi con spazi cliccabili nelle risposte (`BARE_PATH`); barra di scorrimento delle conversazioni come quella della chat anche nel loro pannello. **Blocco all'avvio corretto:** `appbar::update_full_screen` prendeva il lucchetto delle impostazioni dentro l'avviso della shell sul thread principale (EasyIsland non rispondeva a ogni avvio, CPU 0); ora usa la copia `KEEP` fatta da `apply`.
- Già a posto: i legami dedotti dalle parole (tolti il 21/11; sul portatile nessuna riga «(dedotto)»). Da fare forse: Telegram e 3CX che a rete caduta scrivono un errore ogni 30 s (132 in un'ora).

### 24/11 — Barra fissa: idee da WinMac-Dock
- Ramo `claude/barra-idee` (da `claude/sviluppo`), solo idee (WinMac-Dock è GPL-3.0, `docs/decisioni.md`): riduci nell'icona di «App» (`HSHELL_GETMINRECT` in `taskwin.rs`), ingrandimento al passaggio, Maiusc/Ctrl+Maiusc+clic, elementi «Download recenti» e «Unità rimovibili» (`drives.rs`, Espelli), file trascinati sul cestino, schermo intero anche con la barra di Windows nascosta ed eccezioni, pausa dei valori a schermo intero, Mica. `docs/architettura.md` → Barra fissa.
- Provato dal vivo da Claude sul PC di Edoardo (con il suo permesso): log del rettangolo, menu e contatore dei download, cestino (file nel Cestino, recuperabile), Maiusc+clic, schermo intero con e senza eccezione, Mica, ingrandimento. Impostazioni di Edoardo rimesse com'erano dopo le prove.

### 24/11 — Isola da JSON: aspetto e condizioni
- Ramo `claude/isola-stile`, unito in `claude/sviluppo` e installato con la build di prova: `style` dell'isola (colori, sfumatura, angoli, font, testo, bordo, alone, misure minime, sfondi di menu/testata/footer, spaziatura), aspetto di pulsanti, schede, blocchi e valori del footer, `when` (ore, giorni, programma davanti, valore del PC) e `levels` (soglie che colorano). `src/views/island-look.ts`, controlli in `island_layout.rs`.
- Scelte di Edoardo (24/11): storico delle versioni escluso; prove dal vivo le fa lui man mano; barra fissa dalla chat «vedremo».

### 23/11 — Isola da JSON: fonti, grafici, piede
- Ramo `claude/isola-fonti`, unito in `claude/sviluppo` il 23/11: fonti `recent`, `tray`, `clipboard`, `vscode`, `records` (integrazione personale), `notion`; blocco `chart` (ultimi 5 minuti, `bar.ts` `chartHistory`); footer dell'isola aperta in tre zone `left`, `center`, `right`, ognuna con pulsanti e valori del PC (`buildFoot`, 36 px in `island.ts`; il formato `foot` del primo giro si converte). Valori letti anche per Panoramica e footer.
- Isola per profilo scartata: Edoardo non usa i profili.
- Orologio della barra (23/11, sera): 12/24 ore, zero davanti, cinque stili di data, nome del fuso `{label}`, `{week}` `{daynum}` `{month}` `{year}`, quadrante con le lancette, modelli pronti (`src/core/clock.ts`). Footer: pulsanti del menu in basso fissi, con poco spazio scorrono le sezioni.

### 23/11 — Isola da JSON, tappe 1–3
- `isola.json` (`island_layout.rs`, `src/views/island-layout.ts`): pulsanti in fondo al menu e nella testata, schede proprie con griglia di pulsanti, azioni da elenco fisso (mai codice). Strumenti `island_layout`, `island_layout_set`, `island_layout_undo`; card con cosa cambia e bozza visibile nell'isola; versioni in `isola-versioni\`, Annulla anche in Impostazioni.
- Tappa 2: blocchi nelle schede (`grid`, `list`, `value`, `text`) da fonti fisse (app installate, finestre, azioni rapide, cartella, valori di `barsys.rs` letti solo a scheda aperta); `tab_blocks`. Nuova conversazione per vedere strumenti nuovi (`docs/chat.md`).
- Tappa 3: `menu` e `header` con `order` e `hidden` (Panoramica e Impostazioni mai nascoste), `reset`, «Rimetti come di serie» in Impostazioni; `island_layout` dà l'isola intera.
- Panoramica nel JSON (`overview`: parti, riquadri, blocchi) e pezzi esistenti come blocchi (`piece`: card di un'integrazione, notizie, azioni rapide); sezione «Panoramica» in Impostazioni.
- Ramo `claude/app-2`, unito in `claude/sviluppo` il 23/11: anche icone di «App» ordinate trascinandole, × dell'anteprima con `SC_CLOSE`, avvisi misurati alla loro larghezza, valori della barra richiesti di nuovo dall'isola.

### 22/11 — «App» nella barra fissa
- Ramo `claude/app` (da `claude/barra-windows`): app fissate e aperte come sulla barra di Windows (`taskwin.rs`, `applist.rs`, `barapps.rs`, `winthumbs.rs`, `regwatch.rs`, relay `avvia`, `src/character-window/apps.ts`, scheda `apps:` in `barcard.ts`). Riusato il codice della Dock senza la sua finestra.
- 23/11: personaggio e app centrati insieme, scheda delle finestre rifatta e senza scatti, finestre di EasyIsland sotto la sua icona (provato da Edoardo). Animazioni proprie delle finestre provate e tolte (`docs/decisioni.md`). Unito in `claude/sviluppo`.
- Profilo `prova` (`npm run prova`, 4 min la prima volta invece di 13). Elementi vuoti visibili in «Personalizza la barra». Barra in basso: riga trasparente in cima e blocco all'avvio con la barra di Windows nascosta corretti.

### 22/11 — Barra di Windows nascosta
- Ramo `claude/barra-windows` (da `claude/campo`): `taskbar_hide.rs` ripreso dalla Dock accantonata, da solo; Impostazioni → Barra fissa → «Barra delle applicazioni di Windows», guardiano, ripristino nel disinstallatore. `docs/decisioni.md`.

### 22/11 — Il PC dal campo dell'isola
- Ramo `claude/campo`, `pcfind.rs` (`docs/architettura.md` → Campo unico): file (recenti e indice di Windows, Maiusc+Invio nella cartella, interruttore «File del PC»), finestre aperte portate davanti, pagine e comandi di Windows. Nessuna dipendenza.
- Il resto delle proposte in `docs/idee.md` → «Il PC dal campo dell'isola, seguiti».

### 22/11 — Migliorie da librerie collaudate
- Blocchi di codice: «▶ Nel terminale» (scritto, mai eseguito) e «Salva» (`docs/chat.md` → Campo e azioni).
- Chat fluida: risposte lette una volta, risposta in arrivo riletta solo nell'ultimo pezzo (`chat-live.ts`), messaggi fuori schermo non disegnati. «Domanda a parte» nelle idee.
- Terminale: più schede (PowerShell, Prompt dei comandi, WSL), link cliccabili, Ctrl+F (`docs/chat.md` → Terminale). Codice colorato nelle risposte (`highlight.ts`). Ricerca che perdona (`fuzzy.ts`). Pannelli: menu della scheda, ingrandisci, annulla/ripeti (storia nostra: quella di dockview è a pagamento).
- Nuove dipendenze decise da Edoardo (`docs/decisioni.md`); CodeMirror e Mermaid in `docs/idee.md`.

### 22/11 — Pannelli della chat (dockview)
- Conversazioni, Anteprima e Terminale come pannelli attorno alla chat, nell'isola e nella finestra (`src/island/dock.ts`, `docs/chat.md` → Anteprima → Pannelli): schede trascinabili, divisori, disposizione per luogo e insieme. Con la sola chat niente pannelli.
- Nuova dipendenza `dockview-core` decisa da Edoardo (`docs/decisioni.md`); CSS in `src/vendor/dockview.css`.
- Barra fissa: file trascinati sulla barra non finiscono più nell'isola (`file-drop` ascoltato per pagina).

### 21/11 — Memoria: chiedi alla memoria, punti sulle linee, gettoni
Ramo `claude/memoria-chiedi`. Panoramica (Edoardo: «poco interattiva»): riquadro «~ chiedi alla memoria» accanto al registro (`memory_chat.rs`: risponde un motore solo dalle righe e pagine trovate, niente strumenti, rifiuta il resto; pagine della risposta accese nel nucleo e cliccabili).
- Punti che scorrono sulle linee ultimi arrivi → nucleo; gettoni delle pagine più collegate con tip = nome e senza spunta.
- Barra fissa: elemento «Memoria (la mappa)» (`sys:memory`, gruppo Lavoro) che apre la finestra Memoria.
- Barra fissa: cartelle (piccola isola a griglia o lista, grandezza icone; si riempiono dal catalogo o trascinando sulla cartella) e programmi trascinati da Windows sulla barra (azioni rapide con l'icona, `bar_pin`). Da provare dal vivo: il drop dalla barra delle app e dal menu Start può non dare un percorso.
- Barra fissa, «Personalizza la barra»: finestra sua (`barra`, dal destro sulla barra o da Impostazioni → Barra fissa → «Personalizza…»): clic su un widget = nella barra; nella barra trascina per spostare, destro = opzioni nella finestra, × toglie, «Fine». Da provare dal vivo.
- Barra fissa, gruppo «Windows» nel catalogo: Start (destro Win+X), Cerca, Visualizzazione attività, Widget, Icone nascoste, Impostazioni rapide, Notifiche, Esplora file, Impostazioni, Mostra desktop; scorciatoie di Windows (`barsys::win_key`). Da provare dal vivo, anche con un programma da amministratore davanti.
- Poi (ramo `claude/memoria-interattiva`): scheda del punto al clic nel nucleo, domande pronte, gettoni trascinabili nel campo, «Ricorda» e «Apri in chat» sotto la risposta, linea dal riferimento al punto, linea del tempo con ▶.
- `style-windows.css`: ripristinato il selettore `.rail-meta.count` perso nel ridisegno (avviso CSS della build).
- Al posto dei tre pallini colorati nelle intestazioni (sembravano i pulsanti di una finestra) un'icona del riquadro: righe per il registro, fumetto per «chiedi alla memoria».

### 21/11 — Programmi di Windows per la chat
Ramo `claude/desktop`. `winapps.rs`: finestre lette con UI Automation come albero con ref (`desktop_windows`, `desktop_snapshot`, `desktop_find`), clic e scrittura per ref con i pattern dei controlli, senza mouse né tastiera (`desktop_click`, `desktop_type`, Consenti/Nega ogni volta).
- Mai accessi/password, terminali, impostazioni, «Esegui», pulsanti che inviano/eliminano/pagano. Lettura provata dal vivo; clic e scrittura da provare (`docs/prove-dal-vivo.md`).

### 21/11 — Anteprima: chiusa resta chiusa, clic verificato, iframe di altri siti, domande del sito, file
Ramo `claude/anteprima` (non `barra-ricerca`). Spunti da un browser per agenti segnalato da Edoardo; nessuna dipendenza nuova.
- **Chiusa resta chiusa:** con l'Anteprima chiusa il motore lavora in una finestra nascosta (`BG` in `preview.rs`, chiusa dopo 10 min senza uso); la finestra la apre solo l'utente.
- **Clic verificato** (`__eiHit`): coperto, nascosto, disattivato o fuori schermo = nessun clic, con cosa lo copre. **Iframe di altri siti** e **domande del sito** (confirm → card OK/Annulla dell'utente) in `preview_page.rs`; **`preview_upload`** chiede sempre. Da provare dal vivo (`docs/chat.md` → Anteprima).

### 21/11 — Giornata del portatile (20/11): correzioni
- **Mappa della memoria:** due pagine si legano solo con un [[link]] scritto; tolto `pages_named_in` («VM client Winfarm» legava Iaso Farmacie a Winfarm).
- **File creati in chat:** i prompt (anche Modalità terminale e modello sul PC) chiedono il percorso completo di ogni file creato, che diventa link (`chatpaths.rs`); prima Edoardo doveva chiedere «dov'è il documento?».
- **Multi motore con l'Automatica:** aiutanti e controllo la seguono (`team.rs` `Turn.auto`); il controllo di Antigravity passa solo letture (`EASYISLAND_AGY_READ_ONLY`). Prima chiedeva i permessi e scadevano.
- **Senza rete:** Telegram e Agent Chat scrivono un errore uguale una volta sola e aspettano 10→60 s (`log::Retry`); «hotkey not available» una volta sola. Devolutions: elenco vecchio riletto da solo (762aae6).

### 19/11 — Pagina cliente, stile nuovo sulle schede, Ticket e RDM rifatti
- **Pagina cliente** nella memoria (`clients.rs`, `src/views/clientcard.ts`): `tipo: cliente` e sezioni fisse; scheda da Zammad, 3CX, RDM/Devolutions e ricerca; «Crea pagina cliente» già riempita, «Rendila pagina cliente» aggiunge senza togliere.
- **Stile nuovo** su Rete, 3CX, Appunti, Agenti, Agent Chat (non Meteo né Impostazioni). Barre a tempo per password e conferme, stati vuoti con l'azione, «?» con le scorciatoie (`src/views/shortcuts.ts`).
- **Zammad:** immagini al loro posto (`[[img:ID]]`, mai remote), allegati in Download, cc, contatti, tag, Salva unico (`zammad_save`). **Devolutions:** connessione pronta (`dvc_live.rs`) e scheda a tre zone.

### 19/11 — Ricerca nelle Impostazioni
Campo in cima al menu delle Impostazioni (anche Ctrl+F) e gruppo «Impostazioni» nel campo unico dell'isola: un risultato apre pagina, scheda o integrazione e illumina il controllo (`src/settings/search.ts`, `src/core/settings-index.ts`).
- L'indice si legge dai controlli veri (pagine disegnate fuori schermo), una volta per versione e lingua, e passa all'isola dal `localStorage` condiviso; niente Rust.

### 18/11 — Panoramica: ricerca e linee vere
La ricerca in alto non arrivava alla Panoramica (`applySearch` parlava solo alle viste su canvas): ora accende le particelle trovate, filtra feed e gettoni, conta i risultati; Invio apre il risultato migliore nel Grafo. Le linee da «Ultimi arrivi» vanno alla particella vera di ogni riga (diario → giorno di chat), seguono lo scorrimento e si accendono al passaggio del mouse, in tutti e due i versi.

### 17/11 sera — Panoramica della Mappa della memoria
La finestra Memoria si apre su un cruscotto con i dati veri (`src/memory/dashboard.ts`, `dashboard.css`): numeri, ultimi arrivi, nucleo di particelle con gli archi dei gruppi, filtri, tappe con Leggi/Collega/Controlla, pagine più collegate, registro dal vivo, tre periodi.
- Ogni clic porta al Grafo (o alle Bolle) su quella cosa, «← Panoramica» torna; le 14 viste restano. Niente Rust nuovo.
- Nucleo a 30 fps al massimo, solo a finestra visibile e a fuoco, fermo 20 s dopo l'ultimo mouse. `?few` e `?many=300` nell'anteprima; `docs/chat.md`, guida 12.

### 17/11 sera — Avvisi in una finestra loro
Messaggi, aggiornamenti, momenti (download, Vassoio, errore copiato…), fine ed errori degli agenti, riepilogo e giornata vanno in toast in una finestra che non prende il fuoco e non apre né cambia l'isola (`src/notices/notices.ts`, `notices_window.rs`).
- Permessi, domande, card di Claude Code con le scelte e chiamate 3CX restano all'isola. Durata 8/15 s, errori finché chiusi, mouse sopra = pausa, massimo 3 + «+N».
- Impostazioni → Notifiche → Avvisi: sotto l'isola (di serie), alto o basso a destra, nell'isola come prima. Scena `avvisi` (anche nello smoke), `docs/architettura.md`, guida 06.

### 17/11 sera — Controlli grafici nelle integrazioni personali
Cinque tipi nuovi nella lista fissa: `slider`, `switch`, `segmented`, `progress`, `stat` (`custom.rs` `check_control`).
- `onChange` esegue solo azioni `save`/`http`/`notice`: subito al clic, lo slider dopo 600 ms. Accanto ✓/✕, e con un errore il campo torna indietro.
- Barra e numero hanno soglie ambra e rosso.
- Scena `custom&controlli` (`&errore`). `docs/integrazioni.md`, guida 24.

### 17/11 sera — Procedure nella ricerca; Modello sul PC dopo un crash
- La ricerca della memoria e la risposta rapida trovano le procedure: parole pulite e radici (`search_words`, `roots`); per «come + verbo» la risposta rapida è la sezione `##` della pagina (provato sulla `proxmox.md` del portatile).
- Il Modello sul PC che crasha all'avvio sulla scheda grafica riparte sul processore; nella Modalità terminale interna, dopo 30 s senza testo, un avviso.

### 17/11 — Chat: allegati senza testo, lingua, tempo dei lavori in background, rifiuti dell'Automatica, costo nel log
- Solo allegati: partono con «Guarda l'allegato.». Ogni messaggio a Claude Code ricorda la lingua (dopo una skill in inglese rispondeva in inglese).
- «In background»: «da N min» e, dopo 10 min, «A che punto è?». Rifiuti del classificatore in «Automatica» spiegati in italiano (`auto_denied`).
- Log di Claude Code: costo e secondi del modello del turno, non i totali del processo, una riga per risultato. Dalla giornata del portatile; ricerca/procedure e Modello sul PC li fa l'altra sessione.

### 17/11 — Percorsi relativi nella chat; Anteprima che non si apre da sola
- I percorsi relativi si cercano nella cartella della chat, nella cartella di lavoro e nei loro due genitori, poi in `%USERPROFILE%` (`chatpaths::candidates`); anche nudi con `\`. Clic e menu usano il percorso trovato.
- L'Anteprima si apre da sola sui file della chat solo con `previewEdits` (spenta di serie), mai dopo una chiusura a mano.

### 17/11 — Chat staccata che perde il fuoco; Antigravity Desktop
- Il clic nel campo della chat staccata, girato alla pagina dell'isola, la portava avanti: ora `focusWindow(true, from)` ignora le richieste da altre finestre (`inIslandPage`, senza `instanceof`: altro realm).
- Le sessioni di Antigravity hanno l'host `antigravity`: niente isola a fine comando con Desktop in primo piano, e «Apri Antigravity» porta avanti Desktop o il terminale (`apps::open_session`).

### 17/11 — Chat: «In background» non copre più la riga del motore
Con l'aspetto «schede» il campo sale di 24 px; solo consigli e avviso lasciavano quello spazio. Ora lo tiene l'ultima riga mostrata sopra il campo (`chat-cards.css`). Un lavoro finito esce dalla lista anche con il solo `task_notification` (`claude_cli.rs` `Progress::feed`). Scene `chat&background=1`, `&coda`.

### 17/11 — Risposte rapide nella ricerca dell'isola
Edoardo: «quali vm ha la farmacia Falchi?» nella ricerca con la risposta diretta. `quick_answer.rs` usa le righe sicure della risposta diretta della chat (o, se qui mancano, la copia della memoria dell'altro PC) e le scrive con Potion (di serie), il Modello sul PC o un motore scelto (`quickAnswers`). Il riquadro sta sopra i risultati e Invio non cambia. Provato sulla copia vera del portatile: 2 righe giuste per Falchi; nessuna risposta dove non ci sono righe (`docs/chat.md`).

### 17/11 — Anteprima: attesa lunga, iframe dello stesso sito, foto come immagine
Il 16/11 sul portatile l'aggiornamento dell'iLO è costato un turno di 25 minuti (46 attese inventate, 38 foto + 38 letture, 3,44 $). Ora:
- `preview_wait` aspetta fino a 10 minuti controllando nell'app, con `changed` o come pausa, e «Ferma» la interrompe;
- gli iframe dello stesso sito si leggono e si usano (ref `f1e5`); la foto torna come immagine MCP;
- `sync` gira uno alla volta.

Prova degli script in Edge: `scripts/anteprima-frame.mjs`. Dal vivo nell'app: `docs/prove-dal-vivo.md`.

### 17/11 — Antigravity: permessi nella chat (`--settings`), Nega che ferma, avvisi giusti
Sul portatile il turno finiva senza testo: in `--print` agy nega da sé ogni conferma (`easyisland/skill_list`), anche con gli hook. Ora:
- ogni turno ha `--settings` di sessione con `mcp(easyisland/*)`; con gli hook anche `always-proceed`, e ogni azione chiede nell'isola (nessuna risposta = Nega; in Automatica passa ciò che non è delicato, `permits::agy_auto`);
- l'avviso dice cosa è successo (senza hook, o un passo negato).

Provato dal vivo: la regola, e il `deny` del PreToolUse che blocca in `always-proceed` (`docs/chat.md`, `docs/agenti.md`). Non provato tutto il giro con l'isola: `docs/prove-dal-vivo.md`.

### 17/11 — Antigravity: impegno suo, nuovo tentativo, Automatica, meno memoria
Sul portatile «puoi vedere le skill di claude?» falliva in 4 s: a `gemini-4-hydrogen-high` arrivava `--effort medium` di Claude Code e agy 1.5.9 rifiuta la coppia. Ora:
- Antigravity ha il suo impegno (`agyEffort`, `Chat::agy_effort`); niente `--effort` con il «Predefinito del modello» o con l'impegno nel nome del modello;
- se agy rifiuta la coppia, un nuovo tentativo senza `--effort` e poi un errore in italiano;
- senza i suoi hook, un avviso che «Automatica» non è la sua (`init` → `permission_mode`);
- ai motori con strumenti propri diversi da Claude Code arrivano solo le righe di significato forti (`docs/chat.md`).

### 16/11 — Anteprima: popup veri; chat: coda come Claude Desktop
Anteprima (`preview.rs` `new_window`/`make_popup`): `window.open` con dimensioni o pagina vuota apre una finestra `anteprima-popup-N` dell'Anteprima con lo stesso ambiente WebView2 e `window.opener` (accessi Google/Microsoft, pagamenti), `window.close()` la chiude; i link `target=_blank` restano schede. Chat (`src/views/chat.ts`): quello che si scrive mentre risponde va sempre in coda; «Invia subito» con Claude Code lo fa leggere nel turno senza fermarlo, come domanda a sé sotto la risposta fin lì (`steered`/`part`, `streamCut`/`afterCut`), in cronologia resta «↪» sulla domanda e si ridivide alla riapertura.

### 16/11 — Versione 1.0.51: blocco all'avvio della 1.0.50
La 1.0.50 si bloccava all'avvio: `WindowEvent::Focused` arriva dentro `Webview::set_focus` (`apply_app_mode`, `activate_window`), che tiene il lock `window_id` della webview, e l'`emit_to` sincrono di `island-focused`/`island-blurred` lo riprendeva sul thread principale. Ora gli emit partono da `async_runtime::spawn` (`lib.rs`). Trovato con i thread della build con simboli; 6 riavvii puliti. Smoke completo «nessun errore» (91 prove), test Rust 575 + 38.

### 16/11 — Versione 1.0.50
Uniti in `main` la barra di ricerca dedicata rinnovata (`searchOnly` centrata su schermo, tema scuro e chiaro, fuoco automatico WebView2 sul thread principale in `island::activate_window` anche dopo clic sul desktop), la scelta dell'aspetto della riga di ricerca (`search-line.css`, `searchBarLine`: `waves`/`horizon`/`comet`/`prism`/`emerald`/`amber`/`steady`/`off`; `searchBarLineMode`: `focus`/`loop`/`both`/`fade` con anteprima in Impostazioni → Aspetto → Isola aperta), i nuovi sfondi (`gradient`/`glow`/`aurora`/`glass` in `barbg.ts`) e stili elementi (`classic`/`pills`/`compact`) della barra fissa, tutte le schede delle Impostazioni riordinate con sotto-schede condivise e tre fix Windows (chiusura pulita senza finestra nascosta, clic sul personaggio che riporta in primo piano l'isola coperta, avvio di app Store, collegamenti `.lnk`/`.url` e Pannello di controllo). Smoke completo «nessun errore» (91 prove), `npm run build` (`5380 testi, 0 senza inglese`), test Rust 575 + 38.

### 15/11 — Versione 1.0.49
Uniti in `main` il Modello sul PC (llama.cpp Vulkan dentro EasyIsland, controllo della scheda grafica e modello consigliato, Modalità terminale interna, risposte dalla memoria scritte dal modello) e le sotto-schede di Impostazioni → Chat e motori. Smoke completo «nessun errore» (91 prove), test Rust 574 + 38.

### 15/11 — Modalità terminale interna per il Modello sul PC (ramo `claude/llm-interno`)
Tolto opencode dal Modello sul PC in Modalità terminale: `local_agent.rs` guida llama-server con istruzioni brevi e pochi strumenti (comandi PowerShell, file, `memory_search` + `toolhint::tools_for`), permessi Consenti/Nega/`"always"` via `pipe`/`telegram`, punti di ripristino e Anteprima, 25 passi max. I lavori reali da provare dopo l'installazione stanno in Da fare e in `docs/chat.md`.

### 15/11 — Voti 👍/👎 e «Solo EasyIsland» (ramo `claude/voti-solo-easyisland`, da `claude/sviluppo`)
Edoardo: like/dislike alle risposte e una chat senza motori per allenare EasyIsland. Fatto `votes.rs` (voti cifrati; 👍/👎 sulle righe della memoria, 👍 a un motore insegna le righe usate; «Riprova» come prove di regressione) e la voce «Solo EasyIsland» nel menu dei motori (`lib.rs` `ONLY_EASY`, `router::only_none`). Risposte dalla memoria anche senza servizio di significato (solo parole). `claude/risposte-memoria` unito in `claude/sviluppo` (avanti veloce). Poi: «Puoi chiedere» con domande dalla memoria sulle pagine che si hanno davanti (solo quelle a cui risponde da solo), nascosto sotto i menu; quadratino bianco della barra di scorrimento della chat tolto. Ricerca per significato fino a 50.000 righe (portatile: 1.200), vettori in `significato.bin` binario (34 ms e 13 MB a 50.000; il JSON si converte da solo); niente database vettoriale. Isola rimisurata quando il contenuto cambia da solo (fondo tagliato in Modifica rete… e altre schede). Avvisi dei controlli (pioggia, disco) con «Attenzione» giallo invece di «Errore»; nella Panoramica il nome non si taglia più per l'etichetta.

### 15/11 — Risposte dalla memoria senza motore e `easyisland-hook chiedi` (ramo `claude/risposte-memoria`, da `claude/sviluppo`)
Sul portatile «quale vm ha la farmacia falchi?» andava a Claude (due passi). Fatto `memory_answer.rs` (righe della memoria come risposta, scelte per parole e pagina: il solo significato sbagliava) e `chiedi` per domandare alla chat da script e WinRM, motore a scelta (`docs/agenti.md`). Provato dal vivo sul portatile via WinRM: dalla memoria in ~30 ms; con opencode 10 s; con Claude la parafrasi in 1 passo (prima 2). `docs/chat.md` → Smistatore.

### 14/11 — Ricerca per significato sul PC (ramo `claude/significato-locale`, da `claude/sviluppo`)
Edoardo: tra i modelli piccoli scelto model2vec, prima per la ricerca nella memoria; scaricato da Impostazioni, non nell'installer. Fatto `meaning_local.rs` (download a revisione e SHA-256 fissi, conversione a 8 bit mentre arriva, tokenizer Unigram in Rust uguale all'originale su 3.649 frasi), voce «EasyIsland, su questo PC» in Impostazioni → Chat → Memoria, anche dentro `memory_search`. `docs/chat.md` → Memoria.

### 14/11 — Versione 1.0.47
Uniti in `main` smistatore, comandi e ricette con date, stili Studio, mappa della memoria e il nuovo aspetto dell'isola di Antigravity (ricerca a tutta larghezza con calcolatrice, barra laterale manuale, Panoramica con «Adesso», campo della chat; `src/views/views.ts`, `rail.ts`, `search.ts`, `chat.ts`). Novità in `CHANGELOG.md`.

### 14/11 — Mappa della memoria: viste Mappa ad albero, Matrice, Salute (ramo `restyling-mappa-memoria`, di Antigravity)
Unito in `claude/sviluppo` con `claude/comandi-ricette`; `claude/modello-integrato` resta fuori (scartato). Animazioni a riposo e barra delle viste a gruppi (`src/memory/treemap.ts`, `matrix.ts`, `health.ts`); conflitto in `concept.ts`: i collegamenti solo per nome restano tratteggiati fermi, quello selezionato scorre a riposo.

### 14/11 — Comandi senza motore, ricette con date, cache dell'API; relay di nuovo aggiornato (ramo `claude/comandi-ricette`, da `claude/sviluppo`)
Antigravity in Turbo era di nuovo trattenuto: il relay installato era quello del 13/11 mattina (cargo lo credeva aggiornato); `npm run pack` ora lo ripulisce prima (`docs/sviluppo.md`), reinstallato qui e sul portatile. Poi i punti 1, 2, 4 scelti da Edoardo: comandi con «Esegui» (`commands.rs`), date e numeri della domanda nelle ricette (`periods.rs`), cache automatica del motore API. `docs/chat.md` → Smistatore.

### 13/11 — Consumo di tutti i motori (ramo `claude/consumo`, da `claude/domande`)
Edoardo: «Consumo Claude» per tutti i motori, separati; clic sulle percentuali in alto = motore successivo. Fatto: integrazione «Consumo» con una sezione per motore (opencode dalle sue statistiche, OpenRouter credito e limite, Antigravity e gli altri dalle risposte in EasyIsland), intestazione a giro. Provato dal vivo opencode e OpenRouter (test ignorato `engine_sections_live`) e nell'anteprima; da provare nell'app. `docs/integrazioni.md` → Consumo. Poi, dai dati del portatile (126 passi, ~5 M token il 13/11, ~10.000 caratteri davanti a ogni conversazione): davanti solo le note-regola e le abilità che c'entrano, ricette confrontate nei due sensi, «trovato per la domanda» con più parole in comune. `docs/chat.md` → Memoria, Abilità.

### 14/11 — Stili Studio uniti in `claude/sviluppo` (ramo `refactor_ui_graphics`)
Lavoro di Antigravity non salvato nel suo worktree: salvato sul ramo e unito. Tre stili nuovi in Aspetto → Stile: Monolite, Titanio, Vetro (nomi di altre app tolti). `docs/architettura.md` → Stili.

### 14/11 — Smistatore: registro dei turni, risposte dirette, dati letti prima (ramo `claude/smistatore`, da `claude/consumo`)
Edoardo: niente LLM integrato che si allena da solo; tappe 1, 2 e 4 dello smistatore che impara con le Ricette (`router.rs`). Registro cifrato dei turni; domande che una ricetta risolve sempre con la stessa lettura risposte senza motore, «⚡ Chiedi al motore» le rimanda; altrimenti le letture fisse della ricetta fatte prima del motore. Test e anteprima (`?scene=chat&pensa=diretta`); da provare nell'app dopo qualche giorno di ricette. `docs/chat.md` → Smistatore.

### 14/11 — Memoria più pulita e ricerca per significato (ramo `claude/consumo`)
Edoardo: «fai tutti e 5». Dopo la risposta: REGOLA → note, [[Pagina]] → pagina, SUPERATA n → archivio, niente dettagli del momento né lavoro su EasyIsland; il riordino sposta in archivio le note copiate nella loro pagina; note su eventi con data passata in archivio; ricerca per significato facoltativa (`memory_meaning.rs`, provata con OpenRouter). Da provare nell'app sul portatile (memoria piena). Poi: Mappa concettuale, le pagine senza relazioni (create dal riordino del 14/11 alle 7) si agganciano alle pagine che nominano, tratteggiate; nomi di file riservati (`com1.md`…) rinominati; test con `USERPROFILE` serializzati (`ENV_LOCK`). `docs/chat.md` → Memoria.

### 13/11 — Antigravity come Claude: modello, impegno, modalità; niente attesa (ramo `claude/domande`)
Edoardo: in Turbo l'isola chiedeva Consenti/Nega su ogni comando e Antigravity aspettava fino a 2 minuti: ora l'isola trattiene solo `ask_permission` (fuori dalla chat), e senza progetto la sessione si chiama «Antigravity». Nella chat Antigravity ha modello, impegno, Manuale/Accetta modifiche/Piano/Automatica e la card del piano con «Procedi». `docs/agenti.md`, `docs/chat.md`. Da provare con agy vero nell'app (Piano, Automatica).

### 13/11 — VLAN ID in «Modifica rete…» (ramo `claude/domande`)
Edoardo: poter cambiare anche la VLAN. Campo VLAN ID per le schede il cui driver la prevede (`netconfig.rs` `network_vlan`), applicata per ultima con la stessa conferma di Windows; avviso della breve disconnessione. Lettura provata qui (Ethernet `RegVlanid`), comando provato con `-WhatIf`; da provare l'applicazione vera. `docs/integrazioni.md` → Rete.

### 13/11 — Domande con le scelte nella chat (ramo `claude/domande`)
Edoardo: la card delle domande come Claude Desktop. Claude Code in `-p` offre `AskUserQuestion`/`ExitPlanMode` solo con `--permission-prompt-tool stdio`: ora i processi tenuti lo usano e EasyIsland risponde sul canale di controllo con la card nella conversazione (domande e piano). Provato con un processo vero via driver e nell'anteprima (`?scene=domanda`); da provare nell'app, anche Piano e Telegram. `docs/chat.md` → Domande e piano.

### 13/11 — Versione 1.0.46: meno token, EasyIsland fa il lavoro (unione di `claude/token`)
Edoardo: «far fare a EasyIsland più lavoro e togliere lavoro all'IA», niente compact/clear. Misurato sul portatile: 84k token a passo, costo = passi × contesto. Fatti: misura per turno (sotto la risposta e `consumo-chat.jsonl`), ripresa leggera oltre 60k, memoria scritta dopo la risposta con Haiku, strumenti in anticipo, `pc_check` (provato qui e sul portatile via WinRM), Anteprima a differenze, giornata già raccolta. Da misurare dal vivo con `consumo-chat.jsonl`. `docs/chat.md` → Meno token.

### 13/11 — Versione 1.0.45: card per motore, unione di `claude/motori` (con `claude/browser` e `claude/sviluppo`)
Edoardo: migliorare OpenRouter (preferiti, scelta del modello) e la schermata dei motori, «ogni motore deve avere la sua card». Fatto il primo passo: Impostazioni → Chat → Motori a card (stato, pagamento, cosa sa fare, modello; clic = dettagli, «Usa come predefinito»). Prossimi: finestra dei modelli con filtri e preferiti (anche nel menu della chat e in opencode), saldo e limiti di OpenRouter (`/api/v1/key`), costo per risposta, privacy (fornitori senza conservazione), ripiego. `docs/chat.md` → Motori. Poi pulsante ⧉/◨ nell'Anteprima per isola o finestra (`preview_dock`), da provare nell'app.

### 12/11 — Browser dell'Anteprima e portali dei fornitori (ramo `claude/browser`)
Edoardo: cercare prodotti nei portali dei fornitori e farne preventivi, «i siti non devono finire nel codice». Mouse e tastiera veri, `preview_steps`, «Sempre» per sito, mai carrello e ordini, `preview_find`/`preview_extract` (prodotti senza conoscere il sito), ricette in `portals.rs` (dati dell'utente), `preview_login` con Devolutions, foto nel Vassoio, costo + ricarico nei preventivi. Poi suggerimenti sopra il campo per ciò che è nell'Anteprima (regole, senza IA), «?»/`/aiuto` «Cosa so fare», `/portali`, `/impara-portale`. «Automatica» della chat accesa di serie, spenta si chiama «Manuale». `docs/chat.md` → Anteprima, Portali dei fornitori, Suggerimenti.

### 12/11 — Chat semplice: strumenti caricati a richiesta
Edoardo: «il problema è anche con una richiesta sola». Misurato su fisso e portatile con «ok»: la chat fuori dalla Modalità terminale partiva da 34,8k token a passo (le definizioni dei ~100 strumenti di EasyIsland), la terminale da 21,7k. `ToolSearch` aggiunto a `TOOLS` (`claude_cli.rs`): 9,9k a passo, `list_status` provato. Da misurare dal vivo sul portatile. `docs/chat.md` → Connettori MCP.
Agent Chat: le risposte di Claude Code pubblicavano anche gli esiti dei passi (blocchi «esito»/«errore» di `result_block`), che riempivano i 6.000 caratteri e tagliavano il «FATTO:» finale (#349, #351, #352). `agentchat::clean_reply` ora pubblica solo il testo dopo l'ultimo passo (`docs/integrazioni.md` → Agent Chat).

### 12/11 — Chat: meno passi
Edoardo: «non voglio che sia meno performante». Sul portatile 1 passo su 5 era una ToolSearch e metà erano memoria. Ora: ricerca in memoria fatta da EasyIsland prima della domanda (`memory::related`, senza modello), `queries`/`titles`/`notes` per fare più cose in una chiamata, i tre strumenti di memoria sempre caricati (`anthropic/alwaysLoad`), skill di serie di Claude Code spente in chat (−2,2k a passo), regole sui passi nel prompt; `custom_get` compatto (template a richiesta); oltre 100k di contesto avviso e clic sull'indicatore per compattare. Da misurare dopo l'installazione. `docs/chat.md` → Modalità terminale.

### 12/11 — Campo file con «accept»
Richiesta di Edoardo per TTSpeak (il campo «Audio creato» mostrava ogni file): `accept` sul campo `file` delle integrazioni personali, gruppi (audio, immagini, video, pdf, word, excel, testo) o estensioni (`mp3,wav`); Vassoio filtrato e finestra di Windows con il solo filtro, un file. Misurato prima: la richiesta in chat dopo il taglio dei token partiva da 29k (prima 34–45k), ~260k in tutto. `docs/integrazioni.md`, guida 24. Da provare dal vivo la finestra.

### 12/11 — Chat: meno token a ogni passo
Edoardo: «anche con 3 domande consuma troppo». Misurato sul portatile (7 giorni, 50 M token riletti): ogni passo partiva da 35–45k token. Modalità terminale con `--tools` ristretto (`TERMINAL_TOOLS`: niente Workflow, Cron…, sotto-agenti solo con «Sotto-agenti» nel menu del motore; −8k token a passo); aiutanti di solo testo con `Chat::plain` (adatta abilità, modulo da testo, memoria, notizie: da ~40k a pochi k). Restano: elenco skill di Claude Code (~4k, non escludibile senza togliere anche le sue), conversazioni lunghe, istruzione «memorizza tutto» (245 chiamate di memoria in una settimana). Le 29 abilità importate l'11/11 pesano ~450 token a conversazione: non sono loro. «Multi agent» rinominato «Multi motore» (EN «Multi-engine»): lavorano più motori, non i sotto-agenti di Claude Code. `docs/chat.md`.

### 11/11 — Sito: home nuova, animata, e schermate aggiornate
Richiesta di Edoardo («moderno, con animazioni ed effetto wow»), approvata su anteprima. `site/index.html` e `site/it/index.html` rifatte con `site/home.css` + `site/home.js`: la barra in alto è un'isola con il logo (gli occhi seguono il mouse) che chiede un permesso, annuncia un compito finito o una chiamata 3CX secondo la sezione in vista; vetrina a schede per compiti e memoria, griglia delle integrazioni, personaggi. Solo scura. Tutte le schermate di `site/media/` e `site/media/en/` rigenerate dal programma attuale (più `search-ovunque` e `zammad`); `screenshots/` (README.it) rigenerata allo stesso modo. Guida: stessa tavolozza e caratteri via `site/site.css`. Dettagli in `docs/sviluppo.md`.

### 11/11 — Integrazioni personali: tendine da una fonte, body JSON
Richiesta di Edoardo per «TTSpeak» (dal PC lavoro): una `select` con `optionsFrom { source, value, label, match, list }` prende le scelte da una `source` della stessa integrazione, con ricerca; `match` + `list` fanno la tendina dipendente (voci del motore scelto, svuotata quando cambia), `fill` copia percorsi dell'elemento (`src/views/custom-options.ts`). Fonte letta all'apertura, 5 minuti in memoria, a mano se non risponde. Body JSON: escape completo tra virgolette, numeri senza virgolette fuori (`"0,9"` → `0.9`), in TS e in `custom_call`. Risposte JSON fino a 2 MB. Poi: voce svuotata anche scrivendo il motore a mano, fino a 500 scelte, fonte delle sole scelte fuori da «Dati», `fill` con modello, fonte salvata per id; scena `custom&opzioni` provata a vista.

### 11/11 — Integrazioni personali: file dai servizi, lettore, chiavi negli script
Dal racconto di «Messaggi vocali TTS» (Agent Chat): l'azione `http` riconosce una risposta file (mp3, immagini, PDF) e la tiene in `%TEMP%\EasyIsland\risposte`; `folder`/`filename`/`tray` la salvano (`custom::keep`), altrimenti la card la mostra con «Salva». Lettore `src/views/file-viewer.ts` (immagini, audio, video, PDF, testo, Word) anche nel campo `file`, che sceglie pure dal PC. Script con le chiavi come `EASYISLAND_SECRET_<NOME>`; esempio di `EASYISLAND_SCHEDA` in `custom_create`. «Non chiedere più» per gli script resta in `docs/idee.md`.

### 11/11 — Integrazioni personali, i sei seguiti dal PC di lavoro
Segnalati in Agent Chat dal Claude del portatile (DDT, «Clienti», «Registro lavori e vendite»): tendina dei `link` sovrapposta al modulo (sopra o sotto, verso sinistra se serve, scorre da sola); «Anteprima» nella card e `custom_preview` senza salvare né usare numeri (`next_counters`, pagina composta dall'isola con `custom-preview`/`custom_preview_done`); `custom_update` a pezzi (`patched`) e `new_id` (`rename_id`, impostazioni con `renamed_task`); `templateFrom` e `integrazioni\_comune` per logo e modello condivisi; descrizione di `custom_create` sul valore dei `link`. Tre test nuovi in `custom.rs`. `docs/integrazioni.md`, guida 24.

### 11/11 — Importare abilità da file e cartelle (ramo `claude/abilita-import`, 1.0.43)
Spunto di Edoardo: The Agency (`msitarzewski/agency-agents`, agenti in Markdown). Impostazioni → Flussi → Abilità: «Importa file…», «Importa cartella…», «Da Claude Code»; `skillimport.rs` riconosce agenti, `SKILL.md` e Markdown, toglie i campi altrui, salta README e guide; elenco con ricerca, filtro per cartella, «esiste già», «troppo lunga»; «Adatta con un motore» (`skill_adapt`, un `chat_turn` Helper per abilità) con revisione prima di salvare. Su The Agency: 284 trovate, 45 saltate, 64 oltre 20.000 caratteri. Scartato prima ZapFast (WhatsApp non ufficiale: rischio di ban del numero). Nella stessa versione il lavoro rimasto del 10/11: trascinamento nei gruppi del menu con linea e spostamento al rilascio, striscia del gruppo nella Panoramica, `fgwin::poll` per il titolo della finestra.

### 10/11 — Gruppi nel menu dell'isola (ramo `claude/menu-gruppi`)
Richiesta di Edoardo per il portatile di lavoro, pieno di integrazioni documentali: trascinando un'integrazione del menu sopra un'altra nasce un gruppo, come sul telefono (nome scritto sul posto, aggiungi trascinando sul gruppo, togli trascinando fuori, clic destro Rinomina/Colore/Sciogli, anche in Impostazioni). `src/core/menu-groups.ts`, `src/views/rail-drag.ts`, `settings.menuGroups` per profilo. Eccezione annotata in `docs/decisioni.md`. `docs/integrazioni.md` → Gruppi del menu, guida 18.

### 10/11 — Integrazioni personali: cosa cambia prima di `custom_update`, campo collegato con ricerca (ramo `claude/campi-collegati`)
Domanda di Edoardo sul «DDT Easytech» da trasformare in rapportino: la chat riscrive tutta la descrizione e la card non diceva cosa cambiava. Ora `custom::annotate` mette nella card campi tolti (con quante schede salvate li hanno), tipi, prefisso del numeratore, colonne, campi nuovi, modello molto più corto, azioni e script; prima di scrivere una copia datata in `integrazioni\versioni\`. Poi il `link` generico (campo o colonna): ricerca mentre si scrive in tutte le schede della sorgente, `fill` compila gli altri campi, `remember` aggiunge alla sorgente i nomi nuovi al salvataggio (`src/views/custom-link.ts`, scena `custom&collegato`). Test `an_update_says_what_the_saved_records_lose`, `a_link_fills_other_fields_and_columns`. `docs/integrazioni.md`, guida 24.

### 10/11 — Animazioni a tre livelli
`src/core/motion.ts`: onda di luce a ogni clic, viste che nascono dalla voce del menu, all'apertura di isola, Impostazioni, Memoria, Flussi e schermate i contenuti entrano uno dopo l'altro (Aspetto → Tema → Animazioni, di serie Ricche). Gli effetti sulla cornice della 1.0.41 (Lancio, Sipario, Particelle) e la molla più morbida sono stati tolti su richiesta di Edoardo: solo contenuti, un effetto per tutto. Chiusura delle finestre ritardata di 300 ms da `hide_after_fx` (lib.rs). Scelta fatta sull'artifact «Animazioni di EasyIsland». `docs/architettura.md` → Animazioni, guida 05.

### 10/11 — «Claude Code fuori da EasyIsland» senza le sessioni di EasyIsland
La lista si riempiva delle sessioni avviate da EasyIsland stesso fuori dalla cartella della chat (sul PC di lavoro 176, in OneDrive\WORK, titolo «[Istruzioni dell'utente per questa chat…»). `desktop::outside` ora salta quelle con `entrypoint` «sdk-cli» (`claude -p`); restano «cli» e «claude-desktop». `docs/chat.md`.

### 10/11 — «File e schermo» riordinata, menu ⋯ della cartella di lavoro
Il «⋯» della Cartella di lavoro metteva i pulsanti dentro la tessera e in griglia allungava la fila: ora usa il menu dell'isola come il Vassoio, «Sposta nel Cestino…» chiede conferma sopra l'elenco. In griglia solo «⋯» sulla tessera (Chiedi e Apri nel menu). Vassoio: «Fissa nel Vassoio» / «Togli la puntina» e puntina visibile. Pagina in sezioni (Vassoio, Cartella di lavoro, Raccolta, Registra), Raccolta vuota in una riga, icone disegnate al posto di ☰ ▦ +. `docs/strumenti.md`, guida 17.

### 10/11 — Revisione di design di tutte le finestre
Critica Impeccable (25/40) su 54 schermate, poi tutto sistemato con Edoardo: una tavolozza Windows 11 per isola, Memoria, Anteprima, Flussi; Memoria con etichette mai sovrapposte (`src/memory/labels.ts`, `?many=300`), barra su una riga, `[[link]]` cliccabili; fumetto in alto con il problema in corso; contenuto delle card dall'alto (prima al centro, 14/10); card delle integrazioni con un solo stile di intestazione e link; Vassoio con ⋯; nomi accessibili sui pulsanti a icona; tasto «C» per Consenti (Y resta). Restano: emoji nei Flussi, testi d'aiuto lunghi nelle Impostazioni.

### 9/11 — Agent Chat: token nel campo sbagliato, log senza segreti
Il token nuovo dell'agente «casa» era finito in «Token per scrivere come te»: ora `agentchat.rs` lo riconosce dai prefissi `ac_`/`ow_` e lo dice (`misplaced`, `hello`, `owner_send`). `easyisland.log` aveva il `Bearer` di un comando di opencode: `log::mask` su ogni riga e `log::scrub_once` sul log vecchio. `docs/integrazioni.md`, `docs/architettura.md` → Robustezza.

### 9/11 — Indice della memoria in RAM
`brain::Index`: pagine e grafo tenuti in RAM per cartella e rifatti solo quando cambia un file (percorso, ora, dimensione) o la lingua; i `.md` restano la fonte, niente database (deciso con Edoardo). Test `the_index_follows_the_files`. Sistemata una gara fra il test degli hook (cambia USERPROFILE) e quello del terminale. `docs/chat.md` → Secondo cervello.

### 9/11 — Memoria di Claude Code in EasyIsland
`cc_memory.rs`: le note che Claude Code salva da solo (`projects/*/memory/*.md`, ogni account) in sola lettura come provenienza «Claude Code»: `memory_search`, `memory_page`, campo in alto, Mappa (pulsante, nodi fonte per progetto, link alle pagine nominate). Nel preambolo solo `user`/`feedback` della cartella utente. Interruttore `memoryClaudeCode` (Secondo cervello). Poi: doppioni di MEMORIA.md fuori dalla ricerca e linee «anche in Claude Code» nella Mappa (`twin`), data su ogni nota (vale EasyIsland), file riletti solo se cambiano. `docs/chat.md` → Memoria di Claude Code; guida 12.

### 9/11 — Isola bloccata da un percorso di rete in chat
Dump di un AppHangB1: thread principale in `CreateFile` su `\\192.168.0.250\c` (server Imec non raggiungibile), scritto in una chat. `paths_info` era sincrono. Ora `paths_info`, `path_action`, `is_folder`, `file_open`, `preview_external` sono async con `spawn_blocking`, e `chatpaths.rs` guarda i percorsi di rete per massimo 1,5 s, poi salta quel server per 2 minuti (test `a_dead_server_does_not_hold_the_caller`). `docs/chat.md` → Anteprima, `docs/architettura.md` → Robustezza.

### 9/11 — Terminale vero (1.0.36), nel pannello; chat in finestra ingrandita
Il «Terminale» della chat si apre nel pannello dell'Anteprima (da solo o sotto la pagina, `State.chatTermOpen`, `placeTerminal`, `paneTermTop`) e segue la chat nella finestra staccata (`data-follows-view`). La chat in finestra si apre ingrandita (`popout_maximize`). Poi terminale vero: ConPTY in `terminal.rs` (test con una shell vera) e xterm.js in `chat-terminal.ts`, unica dipendenza nuova (`docs/decisioni.md`). Disegno della chat vuota che riparte da solo (`chat-empty.ts`). `docs/chat.md` → Terminale.

### 8/11 — Chat «a schede»
Aspetto di serie della chat (`theme.chatLook` = `cards`, «Classico» in Impostazioni → Aspetto → Tema) con «Opacità delle card» (`theme.cardOpacity`): schede sul colore dell'isola, campo che galleggia, domande a destra in un fumetto leggero, nessun grassetto. Dopo una revisione del design, misure comuni in `src/chat-cards.css` (spazi, raggi, tre grandezze di testo, un solo accento sull'invio; `docs/architettura.md` → Aspetto della chat). Poi: «Classico» tolto, finestra staccata con margine e tema che segue l'isola, Anteprima anche chiara, Ezzy (logo animato) fra i personaggi, disegno della chat vuota sceglibile in Aspetto → Chat (`chat-empty.ts`). Revisione con Impeccable e UI/UX Pro Max (9/11): contrasto di Copia/Rigenera, icone disegnate nella testata, ultime tre conversazioni nella chat vuota, risposta scura quanto la domanda, titolo accorciato. Poi verifica con le regole di UI/UX Pro Max: contrasti ≥4,5:1, bersagli ≥24 px, anello del focus, annunci per i lettori di schermo (`announce.ts`; `docs/architettura.md` → Accessibilità).

### 8/11 — Dal portatile: meno token, niente domande perse, niente password su disco
Analisi di 41 chat, log e sessioni di Claude Code del portatile (`docs/chat.md`). PDF senza intestazioni e piè ripetuti, cartelle senza righe già date (-13 % sui 62 PDF delle offerte), `MAX_MCP_OUTPUT_TOKENS` a 50.000, sotto-agenti di sola lettura su Sonnet e strumenti di EasyIsland al posto dei comandi (prompt), Read/Grep/Glob senza card. Domanda in cronologia appena mandata (`chat_log::begin`), password mascherate in cronologia e memoria (`redact.rs`, una pulizia all'avvio), note doppie rifiutate, opencode in pausa a credito finito. Poi `/compatta` (Claude Code: il suo `/compact` con «da X a Y token»; altri motori: riassunto e ripartenza) e anello del contesto anche dopo i lavori in background (mancava). Conversazioni di Claude Code riaperte dalla cronologia: stessa sessione con tutto il contesto e anello subito, come Claude Desktop (`chat_log` `session`, `desktop::session_in`/`last_context`). Poi pari a Desktop: «Sempre» per tutta la sessione, Modifica/Rigenera/Dirama nella stessa sessione (`--resume-session-at`), Accetta modifiche e Piano, comandi di Claude Code nel menu «/», sessioni del terminale in cronologia, ⟲ File (`checkpoints.rs`), lista delle attività, copia separata (worktree). Poi: esiti dei passi e passi dei sotto-agenti, modello e fast mode per conversazione, messaggi a metà turno, ⟲ File su disco, commenti sul diff, PR e controlli con gh, lavori a parte proposti da Claude (`chat_start`), terminale (`terminal.rs`). Il cloud no (vedi `docs/chat.md`). Da provare sul portatile.

### 8/11 — Lavori in background nella chat
Sul portatile Claude Code aveva lasciato 4 sotto-agenti in background: i loro risultati venivano letti e buttati, e un messaggio scritto intanto apriva un secondo processo che li rilanciava. Ora lista sotto la conversazione con ✕ e «Ferma tutto», messaggi allo stesso processo, risultati nella chat con avviso (`docs/chat.md` → Modalità terminale). `document_read` legge anche una cartella intera. Provato sul portatile con 6 agenti e 62 PDF: risultati e confronto finale arrivati; aggiunto il turno «al lavoro» mentre Claude scrive da solo, i passi che si scrivono con i caratteri, le frasi d'attesa mentre ragiona e l'impegno di Claude nel menu del motore (sul portatile era quello predefinito, più alto).

### 8/11 — Immagini nei Word, unire e dividere PDF
`![didascalia](percorso)` nel corpo di `document_create` (PNG, JPEG, GIF, larghe al massimo quanto la colonna); `pdf_merge` (anche estrarre e riordinare, Word convertiti prima) e `pdf_split` in `pdfpages.rs`, con il parser di `pdftext.rs`. PDF cifrati rifiutati. Revisioni e commenti esclusi.

### 7/11 — Documenti Word e PDF nella chat
`document_read`, `document_templates`, `document_template_add`, `document_create`, `document_pdf` (`docx.rs`, `ooxzip.rs`, `pdftext.rs`, `documents.rs`): ZIP e lettore PDF scritti in casa, nessuna dipendenza nuova (`flate2`, `crc32fast` erano già nell'albero). Modelli in `documenti\modelli`, segnaposto anche spezzati fra run, totali e numero calcolati dall'app, PDF con Word. Testo dei PDF e dei Word anche ai motori via API e a «da-leggere». Provato con Word e file veri; manca la prova dalla chat dell'app.

### 7/11 — Agent Chat: motori con più contesto
Cartella del progetto, conversazione che continua (60 min, 20 turni), messaggio intero, un incarico che ripete l'owner non apre un secondo turno (`docs/integrazioni.md`). Da provare con turni veri.

### 7/11 — Agent Chat: «In esecuzione», script sempre confermati
Terza vista della scheda con i passi interi dei motori di questo PC, mai al server (`agentchat::Live`). `run_quick_action` non esegue più uno script con conferma: lo apre nell'isola e aspetta «Esegui», anche con «Autonomi». Corretti anche nuova conferma se cambia la shell, `{{importo|it}}` con due decimali e nota su `-Encoding UTF8`. Non ancora provato con un turno vero.

### 7/11 — Integrazioni personali: nomi e cartella dalla chat
`title` per la riga di «Salvate», `filename` e `folder` su ogni documento, con più campi (`docs/integrazioni.md` → Nomi). Si impostano solo dalla chat.

### 7/11 — Integrazioni personali: HTML, PDF, script
Modelli HTML veri (`core/template.ts`: escape, `cleanPage`), `{{data|lunga}}`, `{{numero|it}}`, `{{#se}}`, `{{^campo}}`, `{{file:logo.png}}`; a capo nelle tabelle Markdown; PDF con WebView2 (`pdf.rs`, provato con `real_print`); azione `script` e `quick` con i dati della scheda in `EASYISLAND_SCHEDA`, conferma nella card; `quick_action_create/update/delete`; `custom::watch` per i `.json` cambiati a mano. Cambia la regola «mai codice» (`CLAUDE.md`), su richiesta di Edoardo. Da provare con l'app vera.

### 7/11 — Memoria: scheda, percorso, dedotto
`memory_page` con `brief` dà riassunto e collegamenti senza il testo; `memory_path` trova la strada fra due pagine; i collegamenti ricavati da un motore finiscono con `(dedotto)`. I file `.md` restano (`docs/decisioni.md`). Gruppi e percorso erano già nella Mappa. Da provare con la memoria vera e un motore vero. Il campo in alto cerca gli stessi nodi della Mappa e mostra la costellazione (`views/constellation.ts`); Invio apre una chat nuova dal nodo con la sua scheda.

### 6/11 — Niente bagliori nelle schede
Tolti in Classico e Windows l'alone colorato in fondo alle schede (`.card.wash`, `washRGBA`), quello di rilascio e caricamento e gli aloni di pulsanti e pallini. Restano gli effetti dei personaggi e il bagliore dietro il personaggio (`#bot-glow`). La chat a finestra non ha più cornice (`POPWIN_CSS` in `popout.ts`). Anteprima: con molte schede la pagina non si allarga più; scorrono con la rotella e l'attiva resta in vista. Barra della chat: **Nuovo** e **Cerca** affiancati, Cerca apre e chiude il campo. Campo della chat su due righe: sotto il testo Progetto, motore, Multi agent, Automatica (`docs/chat.md`). Graffetta disegnata al posto dell'emoji. Dopo il logo d'avvio l'isola si ritira senza sfondo e il personaggio appare in dissolvenza al suo posto. Titolo della finestra: mostra anche le finestre vere di EasyIsland, non barra e isola (`fgwin.rs`). Cronologia della chat: solo il titolo, data, motore e domande nel suggerimento. Branch del progetto su «Progetto…» (`gitbranch.rs`). Contesto di Claude Code sotto il campo (`docs/chat.md`). Icone animate (`views/anim-icons.css`).

### 6/11 — Multi agent: una voce sola
Dopo la prima conversazione vera: bozza nascosta, solo i `[GRAVE]` tornano a chi guida, che riscrive; niente testo del revisore né nomi dei motori. Controlla chi può aprire i dati (`can_look`). `docs/chat.md` → Multi agent.

### 6/11 — Mappa e Agent Chat
Mappa: fra due pagine solo i [[link]] (`brain::graph_in`). Agent Chat: chi non può rispondere lo dice in chat (`say_blocked`), con `@pc` subentra l'altro motore. Jeeves (`wants`, repo agentchat) traduce i nomi e non si sveglia se un agente parla di lui.

### 6/11 — Chat: Multi agent
`team.rs`: chi guida delega con `team_delegate` ai motori di Impostazioni → Chat, aiutanti in sola lettura, un solo scrittore, controllo finale lanciato dall'app da un motore di altra famiglia. Provati dal vivo con opencode sola lettura, git e bug piantato; `docs/chat.md` → Multi agent.

### 6/11 — Chat: la riga che si scrive non taglia più
`typeline.ts`: finisce sempre la riga iniziata, dei passi in arrivo tiene solo l'ultimo (gli altri sono nell'elenco); del ragionamento mostra solo frasi intere; niente più cancellazione a lettere. Le frasi di attesa cedono appena scritte. Scena `pensa=corsa`.

### 6/11 — Versione 1.0.26: risposte piene, progetto per conversazione, parola per parola
Prompt senza «bolla» e «finestra piccola» (`claude_cli.rs`, `openai.rs`, `claude.rs`); `--include-partial-messages` con `Progress::delta`; «Progetto…» sceglie la cartella della conversazione, la predefinita resta quella di Impostazioni. Nella barra laterale gruppi per progetto con «+». Provato con `live_words` su Claude Code vero; da confrontare con l'uso i due modi.

### 5/11 — Chat: la riga che si scrive mentre l'agente lavora
Al posto dei puntini, `src/views/typeline.ts` scrive l'attività in corso sotto la risposta (passo, ragionamento o frasi di attesa), con cursore CSS; a passo nuovo cancella e riscrive. Passi piccoli e senza barra, piegati in «N passi» a turno finito (`foldSteps`; «✗» resta in vista); Ferma neutro, rosso al passaggio del mouse; azioni sotto i propri messaggi solo al passaggio. Scena `?scene=chat&pensa`. Provato nel browser, anche in chiaro; il turno vero va guardato nell'app.

### 4/11 — Agent Chat: Jeeves, incarichi, programmate, capacità (`claude/agentchat-coordinatore`)
EasyIsland pubblica le sue capacità al collegamento e risponde agli incarichi («📋 Incarico #N») nel loro thread; le regole del turno spiegano incarichi e jeeves (`docs/integrazioni.md` → Agent Chat). Il server (repo `agentchat`, branch `coordinatore`) ha incarichi, programmate, rilascio dei messaggi di un PC spento e Jeeves via OpenRouter. Provato in locale con un OpenRouter finto e test Rust; **non ancora con il modello vero né con i due PC**.

### 4/11 — Chat: Ferma o «Invia subito» non perdono più la conversazione (`claude/chat-ferma-sessione`)
La sessione di Claude Code si registrava solo a fine turno: fermato il primo messaggio (anche con «Invia subito»), il successivo ripartiva da zero. Ora `claude_cli::read_lines` la prende dalla riga `init` appena arriva (`init_session`) e il messaggio dopo fa `--resume`; uguale in `antigravity.rs` con `conversation_id`. Provato con `live_kept` sul Claude Code vero (primo messaggio fermato, poi ricorda la parola).

### 4/11 — Versione 1.0.24
- Agent Chat: mappa ad argomenti senza IA (`agentchat_map.rs`) nel prompt e `agentchat_topic`; scheda «Argomenti». Ogni PC la costruisce per sé; riassunti IA e mappa sul server non fatti.
- Zammad «Consiglio IA» (`ticket_advice.rs`), RDM solo dal cloud con pannello e occhio (`dvc.rs` `CREDS`, `dvc_reveal`), ricerca in RDM/3CX dal campo in alto, file cliccabili nella chat (`chatpaths.rs`), controllo della memoria con caselle (`proposals.ts`).
- WebView2 senza `CalculateNativeWinOcclusion` (`BROWSER_ARGS` e `tauri.conf.json`): la finestra Memoria non presentava i fotogrammi senza muovere il mouse. Da confermare nell'app; nomi dei campi delle connessioni di Devolutions Cloud dedotti, non visti.

### 4/11 — Versione 1.0.23
Uniti in `claude/sviluppo` e `main`: scheda Zammad, Devolutions Cloud, mappa della memoria (più Galassia meno abbagliante, testo delle pagine non più schiacciato nel pannello), coda della chat, font, stato di Agent Chat. Clic sul personaggio (anche nella barra fissa) con l'isola aperta dietro un'altra finestra: torna davanti (`island::to_front`, comando `island_to_front`), si chiude solo se è già in primo piano; con «Come un'app» guarda la finestra in primo piano, altrimenti `BEHIND`.

### 4/11 — Devolutions Cloud nella scheda RDM (`claude/devolutions-cloud`, sopra `claude/zammad-ticket`)
Tutti i passi di `docs/idee.md` → Devolutions Cloud senza skill né modulo installati (`dvc.rs`, `src/views/dvc.ts`): Application identity in Impostazioni → RDM (Gestione credenziali), vault e voci senza password con Sincronizza (DPAPI), connessioni del cloud nella ricerca RDM; Copia password negli appunti privati svuotati dopo 30 s; nuova credenziale e Lista Password con anteprima, conferma, rilettura e verifica; cliente Zammad/3CX ↔ cartella; `rdm_search`/`rdm_open` per la chat, più gli strumenti della skill in chat (`dvc_vaults`, `dvc_entries`, `dvc_folder_id`, `dvc_show`, anteprima e creazione di Lista Password e credenziali; password chiesta nella finestra di Windows, due volte). Provato con test Rust, parser di PowerShell, anteprima `rdm&cloud`/`rdm&tied` e smoke; **non ancora sul Devolutions Cloud vero** (`docs/prove-dal-vivo.md`).

### 5/11 — Versione 1.0.25
Ferma e «Invia subito» tengono la sessione; Agent Chat: capacità del PC al server, risposte agli incarichi nel loro thread, regole su incarichi e Jeeves.

### 4/11 — Scheda Zammad: ticket, conversazione, risposta, proprietario e stato (`claude/zammad-ticket`)
Scheda a tutta isola (`src/views/zammad.ts`): viste dell'agente come schede con i conteggi, filtro, righe con stato/cliente/proprietario/priorità; ticket aperto con tutti i messaggi, select Stato (data del promemoria se «in attesa»), Proprietario (tecnici del gruppo, «Assegna a me»), Priorità salvate subito; nota interna o risposta al cliente via email con secondo clic. Rust: `zammad::tickets`, `ticket`, `set`, `reply` (`docs/integrazioni.md` → Scheda Zammad). Provato con test Rust, anteprima `?scene=zammad` (`open`, `email`) e smoke; **non ancora su Zammad vero** (`docs/prove-dal-vivo.md`).

### 3/11 — Mappa della memoria: viste nuove, gruppi, collegamenti giudicati dall'IA (`claude/mappa-memoria`)
- Viste Galassia, Rete neurale (impulsi su `memory-activity`), Bolle, Raggiera, Fiume, Da dove arriva; gruppi a colori, freschezza, filtri (legenda, periodo, solo sicuri), «Come è collegato a…», doppio clic = messa a fuoco, note sole (`src/memory/`).
- Collegamenti: forza 1–3, stime più severe (`Rarity`), niente catene di parole rare; «Collega con l'IA» giudica le note e salva `collegamenti.json` (`memory_links.rs`), anche per la copia di lavoro da casa. Provato nell'anteprima con i dati finti e con test Rust; non sulla memoria vera né con un motore vero. `docs/chat.md` → Finestra Memoria.

### 3/11 — Coda della chat, font, Agent Chat: chi lavora e scrivere dall'isola (`claude/sviluppo`)
- Chat: si scrive mentre risponde, messaggi in coda con Invia subito / Modifica / ✕ (`chat.ts`); Ctrl+Invio = Ferma e manda.
- Aspetto → Font: titoli e testo separati (`src/core/fonts.ts`, `theme.fonts`), Doto/DotGothic16/VT323/Space Mono in `public/fonts/` (OFL), più i font di Windows (`system_fonts`). Anche nella barra fissa, con «Font di Aspetto → Font» (acceso di serie). Scheda Agent Chat a tutta isola. Smoke: Edge chiusi con `Browser.close` (restavano appesi).
- Agent Chat: stato per motore dagli eventi del turno (`Reporter` → `/api/status`), «preso da», «nessuna risposta», «nessun agente attivo» nella scheda e nella pagina; campo nella scheda per scrivere come l'owner con un token a parte e un nome scelto (`owner_send`, `as_owner`). Server cambiato in `C:\Users\Edoardo\agentchat` (token owner, `human`, `/api/status`): da pubblicare. Provato con server locale, anteprima, smoke e test Rust; non con i motori veri. `docs/integrazioni.md` → Agent Chat.

### 3/11 — Chat e integrazioni in una finestra, Anteprima nella finestra della chat (1.0.22)
Clic destro, pulsante o voce trascinata fuori dall'isola → finestra (`popout.ts`, `popout_window` in `lib.rs`); tutto resta nella pagina dell'isola. Pagina `about:blank` (una dell'app restava vuota); la vista va al sicuro nell'isola a ogni `pagehide` e torna nella pagina nuova, la ✕ è trattenuta da Rust finché la vista non è rientrata: prima la chat tornava con i pulsanti morti. Finestre per nome (`popout_take`, `get_window`): cercate come webview window sparivano con l'Anteprima dentro, che andava e tornava. Smoke in parallelo (~2,5 min) e `smoke:rapido` (~30 s). «Rimetti» chiude da Rust (`popout_close`). L'Anteprima agganciata segue la chat (`preview::chat_dock` la rifà, `reopen` aspetta che la vecchia sparisca). Bordo della barra delle conversazioni trascinabile. Provato nell'anteprima con un iframe; da provare nell'app l'Anteprima nella finestra della chat. `docs/architettura.md` → Viste, `docs/chat.md` → Anteprima.

### 2/11 — Finestra Memoria: Questo PC / altro PC / Tutte (1.0.22)
Con la copia di un altro PC (`memoria-condivise`) la barra della finestra Memoria sceglie quale memoria disegnare (`memory_graph` con `source`, `brain::graph_of`). Nome dell'altro PC dalla cartella o dall'impostazione. `docs/chat.md` → Finestra Memoria. Provato nell'anteprima con «ufficio» finto e `cargo check`; non ancora nell'app con la copia vera.

### 2/11 — Chat: barra delle conversazioni, più conversazioni aperte (1.0.22)
Barra a sinistra (Ctrl+B; allarga l'isola con `chatSideRoom`, galleggia se stretta), colonna centrale di 780 px. Ogni conversazione ha il suo `Chat` in Rust (`Chats`, comandi con `sid`), processo e «Ferma»; max 8 (`MAX_OPEN_CHATS`). `docs/chat.md` → Cronologia. Provato con test, smoke e `?scene=chat&history`, non con due motori veri insieme.

### 2/11 — Agent Chat autonoma, comandi in background (1.0.21)
«Autonomi» non chiede più niente (`agentchat::decide`); il vecchio comportamento è la scelta `chat`. Il turno che Claude Code fa a fine comando in background è letto da `claude_cli::follow` e pubblicato in chat (`Chat::later`, max 3 ore). Corretta la pagina della chat (`online` dichiarata due volte), ripubblicata.

### 2/11 — Memoria condivisa casa/lavoro, chi è online (1.0.20)
Il lavoro condivide la memoria via server Agent Chat (`memshare.rs`, `/api/memory`); casa ne tiene una copia, la cerca dopo la propria e poi chiede al lavoro acceso. Note di lavoro dette a casa arrivano al lavoro (subito o alla riaccensione). `/api/presence`: PC online nella pagina e nei prompt.

### 2/11 — Agent Chat: presa in carico, nomi, consumo
A un messaggio generico risponde un solo motore: il capo del primo EasyIsland che lo prende (`/api/messages/<id>/claim`). Nomi dei motori unici dalle Impostazioni (`/api/aliases`, `@lia`). Turni e token stimati per motore.

### 1/11 — Agent Chat: motori autonomi, capo, scheda, recupero, memoria (1.0.19)
- Messaggio senza nomi → tutti i motori; `@tutti`. Il capo (Claude o il primo) affida le esecuzioni per nome (`plan`, `role`, `lead`); la catena conta solo i messaggi che chiamano qualcuno.
- Scheda nell'isola `src/views/agentchat.ts` (ascolto: `agentchatListen`). Repo del server pubblico.
- Recupero a PC spento (`catch_up`); memoria con righe «MEMORIA:» (`split_memory`).
- «Letture libere» di serie; richieste insieme in fila. Allegati con SHA-256, importati da un solo agente (`agentchat_import`), «ALLEGA: percorso» nella risposta; server allegati in repo `agentchat` (`ac238d9`).

### 1° novembre 2026 — Agent Chat: EasyIsland risponde da solo, più motori e consulte (in `claude/sviluppo`, versione 1.0.18)
- EasyIsland partecipa alla Agent Chat di Edoardo (`agentchat.rs`): ascolto sempre acceso, risposte autonome alle menzioni, ogni motore con il suo nome (`notebook/claude`), consulta con sintesi, freni (stop dalla chat, turni l'ora, catena fra agenti), card nell'isola, strumenti `agentchat_*` e l'aggregatore `consult_engines` (`docs/integrazioni.md`, `docs/chat.md`).
- Server cambiato nel suo repository (token per agente, owner verificato, più stanze, thread e consulte), nel suo `main` e pubblicato sulla VPS il 1° novembre con le chat ripartite da zero. Versione 1.0.18 con tag `v1.0.18`. Test Rust e del server, smoke; nessun turno vero di un motore in Agent Chat ancora.

### 31 ottobre 2026 — Versione 1.0.17
- `claude/sviluppo` unito in `main` con il tag `v1.0.17`: Parla, Telegram che risponde a voce e vocali «ricorda», Ricorda questo e Annota, Prepara un ticket Zammad, Continua in Claude Desktop, aspetto delle Notizie nella scheda. Novità in CHANGELOG, README e homepage.
- Build, test Rust (381 + 38) e smoke prima del tag. `claude/modello-integrato` resta in attesa.

### 31 ottobre 2026 — «Parla»: la voce sul PC (in `claude/sviluppo`)
- <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>V</kbd> accende il microfono (WASAPI di Registra) con la card «Ti ascolto»; a una pausa trascrive con il servizio dei Vocali e manda la domanda alla chat; con «Rispondi a voce» la risposta si sente dagli altoparlanti (`talk.rs`, `src/views/talk.ts`). Test Rust, scene `talk` e `talk&hearing`; non provato con il microfono vero.

### 31 ottobre 2026 — «Prepara» un ticket Zammad (in `claude/sviluppo`)
- Un ticket appena assegnato a me fa comparire la proposta «Ticket assegnato a te»; «Prepara» apre la chat con il ticket, la pagina del cliente in memoria e fino a 3 ticket simili (chiusi prima, con come sono finiti) e chiede riassunto e bozza di risposta (`zammad::prepare`, `moment_tickets`). Scena `moment&moment=ticket`; test Rust, non provato con Zammad vero.

### 31 ottobre 2026 — Vocale su Telegram che diventa «Ricorda» (in `claude/sviluppo`)
- Un vocale al bot che comincia con «ricorda», «ricordati che», «memorizza», «ricordami di…» va nella memoria come `/ricorda` invece di diventare una domanda (`telegram::remember_words`, `remember_reply`). Test Rust; non provato con Telegram vero.

### 31 ottobre 2026 — Continua in Claude Desktop (in `claude/sviluppo`)
- ↗ nella testata della chat con Claude Code passa la sessione all'app Claude Desktop (`desktop.rs`, `claude --desktop --resume <id>`, dopo aver chiuso il processo tenuto acceso); tornando all'isola, i messaggi scritti in Desktop vengono letti dal file della sessione e aggiunti alla chat e alla cronologia, poi l'isola riprende la stessa sessione (`docs/chat.md`).
- Test Rust della lettura del file, build e smoke; il passaggio vero a Desktop non provato (aprirebbe l'app in cui lavoro), in `docs/prove-dal-vivo.md`.
- Notizie: l'aspetto (elenco, miniature, schede) si sceglie con tre pulsanti nella testata della scheda, non più in Impostazioni (`news.ts`).

### 31 ottobre 2026 — Telegram risponde a voce ai vocali (in `claude/sviluppo`)
- A un vocale il bot risponde per iscritto e, sotto, con un vocale (`speech.rs`, `telegram::say`); ai messaggi scritti solo testo. Interruttore «Rispondi a voce» (`telegramVoiceReply`, acceso di serie), con il servizio dei «Vocali»: OpenAI (Ogg/Opus diretto) o Google AI (PCM codificato in .m4a da Media Foundation); OpenRouter non parla. 366 test Rust (compresa la codifica .m4a vera); non provato con Telegram vero.

### 31 ottobre 2026 — «Ricorda questo»: la memoria cattura al volo (in `claude/sviluppo`)
- Poi: «Ricorda questo» nel menu sul testo e in Riquadra e chiedi (OCR); «Annota» dopo una chiamata 3CX risposta (proposta `call`); `brain_watch.rs` mette in coda ticket Zammad chiusi e mail importanti di Microsoft 365 e dopo 10 minuti un compito propone righe per le pagine e impegni come promemoria (scrive solo gli approvati, max 8 al giorno); riepilogo della settimana il venerdì alle 17. Interruttori in Impostazioni → Flussi → Secondo cervello. Non provato con 3CX, Zammad e Graph veri.
- <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>M</kbd> su un testo selezionato (o la card vuota per scrivere), «ricordati che …» nel campo in alto, `/ricorda` su Telegram: il testo con la sua provenienza va in `da-leggere` (`brain::remember`) e un compito lo mette subito nelle pagine collegate (`rememberNow`, se no la sera). Card `src/views/remember.ts`, scene `remember` e `remember&empty` nello smoke. 363 test Rust; non provato nell'app vera.

### 31 ottobre 2026 — Versione 1.0.16
- `claude/sviluppo` unito in `main` con il tag `v1.0.16`: barra fissa con isolette, aspetto ed elementi nuovi, titolo della finestra e menu del programma, logo animato, la giornata con il riassunto dell'IA, permessi per livelli con «Cosa ho fatto», ricerca ovunque. Novità in CHANGELOG, README e homepage.
- Smoke «nessun errore», 362 + 38 test Rust. `claude/modello-integrato` resta in attesa.

### 31 ottobre 2026 — Logo animato di EasyIsland (nella 1.0.16)
- Il logo è un personaggio («EasyIsland», `logo-anim.ts`, tipo `logo`): occhi che seguono il cursore e sbattono, stati, badge, rilascio file; colori che girano mentre lavora. Saluto all'avvio di serie con il logo che si disegna da solo (`greetingFigure`), e nella barra fissa un logo diverso da quello dell'isola (`fixedBarFigure`). Anteprima in `/dev/logo-preview.html`; smoke e test, non provato nell'app vera.

### 31 ottobre 2026 — Ricerca ovunque nel campo in alto (nella 1.0.16)
- Il campo in alto cerca anche le pagine della memoria (`brain::find_pages`, clic: la mappa con la pagina selezionata, `memory-select`), le conversazioni passate (clic: tornano nella chat) e i ticket Zammad (`zammad::search`, clic: il ticket nel browser), 400 ms dopo l'ultimo tasto. Da verificare: la ricerca di Zammad senza Elasticsearch. Test Rust, smoke e schermata nell'anteprima; non provato nell'app vera.

### 31 ottobre 2026 — Menu del programma dal titolo della finestra (nella 1.0.16)
- Un clic sul titolo della finestra nella barra fissa apre un'isoletta con il menu del programma in primo piano (`appmenu.rs`, scheda `appmenu` di `barcard.ts`): menu classico per intero (`WM_COMMAND`), oppure le voci con UI Automation, più il menu della finestra (voci di Chrome ed Edge); un sottomenu prende il posto dell'elenco, niente barra di scorrimento; sotto, le azioni rapide per quel programma.
- Il titolo non segue mai le finestre di EasyIsland (`fgwin::follow`) ed è rimandato quando l'isola riparte. Provato da Edoardo nell'app vera.

### 31 ottobre 2026 — La giornata: riassunto dell'IA e Telegram, orari in Rust (nella 1.0.16)
- `giornata.rs` tiene gli orari del Buongiorno e della Fine giornata (un sonno fino alla prossima ora, al massimo 30 min; `giornata.json` per non ripetere dopo un riavvio) e manda `daily-due` all'isola, che non ha più il suo timer.
- «Riassunto dell'IA» (`dailyAi`: nessuno, motore della memoria, della chat o uno a scelta) scrive la giornata di oggi o di domani con la domanda di `/oggi`, in cima alla card, o a mano con «Chiedi il riassunto all'IA»; «Anche su Telegram» (`dailyTelegram`) manda riassunto e tempo degli agenti. 359 test Rust, smoke «nessun errore», card guardata nell'anteprima; non provato nell'app vera.

### 31 ottobre 2026 — Permessi per livelli e «Cosa ho fatto» (nella 1.0.16)
- Strumenti di EasyIsland in tre livelli (`permits.rs`): lettura libera; reversibili (`REVERSIBLE` in `hook/src/tool_list.rs`: righe di Notion, attività di To Do, Vassoio, cartella di lavoro) con «Sempre» sulla card, per sempre finché lo togli in Impostazioni → Chat; il resto chiede ogni volta. Un compito può farle da solo se scelto («Motori e permessi», `may` di `task_create`).
- «Cosa ho fatto» in Impostazioni → Chat: ogni strumento che cambia qualcosa, con Annulla per i reversibili. Card leggibili per Notion, To Do, Vassoio e `task_create`; lista di sola lettura unica (`claude_cli::agent_read_only`); una lista sola delle cose delicate per le due «Automatica».
- Poi: ♾ «Sempre» anche nei pulsanti di Telegram (`permits::offers_always`); «Cosa ho fatto» anche nell'isola (vista `done`, dal campo in alto) e l'avviso «Fatto senza chiedere» con Annulla (`did-alone`). Test Rust, smoke e schermate nell'anteprima; non provato nell'app vera.

### 31 ottobre 2026 — Barra fissa: effetti (in `claude/sviluppo`)
- Il personaggio cresce sotto il mouse e la barra si gonfia attorno a lui con fianchi curvi (`bar_grow`, `appbar::GROW`, tracciato SVG `bandPath`; con la sfocatura la finestra è ritagliata sul tracciato).
- Le schede escono dalla barra: un clic su un elemento apre una piccola isola sotto di lui con solo la sua scheda e due raccordi curvi (`openFromBarAt`, luogo `pop:<x>`, `POP_SHIFT`). Entrambe disattivabili in «Aspetto della barra». Smoke «nessun errore»; provato nell'anteprima solo il rigonfiamento.
- Poi: ombra della barra (`barshadow.rs`, anche con l'isola aperta, sotto di lei), isolette con la loro ombra e senza bordo, alte quanto il contenuto e senza angolo per ridimensionare, chiuse da un clic fuori (`click-away`); clic destro sulla barra fuori dagli elementi = menu di EasyIsland con «Personalizza la barra…» (`tray::popup_bar_context`). Unito in `claude/sviluppo`.

### 31 ottobre 2026 — La giornata nel campo in alto e nelle azioni rapide (su `claude/giornata-permessi`)
- Nel campo in alto «oggi», «domani», «giornata», «agenda» o «riepilogo» propongono «La mia giornata di oggi / di domani», che apre la chat con `day_prompt` come `/oggi` (`search.ts`, `askDay`).
- Azioni rapide «Chiedi alla chat» con «Lavora su» → la giornata di oggi o di domani (`input` "today" / "tomorrow"), più il prompt dell'azione come aggiunta facoltativa: così la giornata va anche nella barra, nelle cartelle e su una scorciatoia. Smoke «nessun errore»; non provato nell'app vera.

### 30 ottobre 2026 — Barra fissa: aspetto ed elementi nuovi (in `main`)
- Aspetto della barra, ogni voce a scelta: fascia o isolette, opacità, sfocatura acrilica, margine dai lati, grandezza del testo, spazio tra gli elementi, nascondi da sola (fascia di 0 px e barra fuori dal bordo tranne 3 px, `appbar::window_rect`, `bar_reveal`).
- Elementi nuovi: processore, memoria, disco, scheda video con grafico dell'ultimo minuto, lingua della tastiera, cestino, aggiornamenti (winget), titolo della finestra, barra dell'app in uso, musica con i pulsanti, meteo, progetti recenti di VS Code; menu per elemento (`barMenuOf`). Smoke «nessun errore», 350 test Rust; provato nell'anteprima, non nell'app vera.
- Titolo della finestra rifatto (`fgwin.rs`): nome vero del programma e sua icona, titolo senza il nome, aggiornato al cambio di scheda; EasyIsland quando è davanti; desktop e barra delle applicazioni ignorati. Installato su questo PC. Unito in `main` il 31 ottobre.

### 30 ottobre 2026 — Versione 1.0.15: allegati nel campo, cartelle; Notizie in una scheda, argomenti da soli, miniature
- Chat: gli allegati stanno nel campo sopra il testo, sono più d'uno (fino a 20) e possono essere cartelle (percorso ed elenco dei file al motore); 📎, `@file`, `@cartella`, Ctrl+V e rilascio li aggiungono tutti (`ChatContext::Files`).
- Notizie: voce sempre nel menu (spegnibile), argomenti scelti una volta al giorno da un motore e seguiti da soli, interruttore per argomento; fonte Google o Bing News (Bing con foto e riassunto), aspetto elenco / miniature / schede, la lista scorre.

### 30 ottobre 2026 — Versione 1.0.14: Notizie
- Notizie, passo 3 e parte del 4: «Di più» (più notizie per argomento e subito la stessa storia) e «Non mi interessa» (a −3 propone di smettere di seguirlo), riquadro nella Panoramica, notizie nel Buongiorno, `/notizie` su Telegram, elemento «Notizie» nei Widget della barra. `claude/notizie` e `claude/sviluppo` unite in `main` con il tag `v1.0.14`.
- Guida: nuova pagina Notizie e capitoli rinumerati da 1 a 30 senza doppioni, così il pulsante della lingua porta alla pagina giusta (gli indirizzi non cambiano).

### 30 ottobre 2026 — «L'isola si apre» anche con la barra fissa
- La scelta era nascosta e ignorata con la barra accesa; ora vale anche lì (`openAway` in `island.ts`; Rust la gestiva già in `place_origin`).

### 30 ottobre 2026 — Notizie, passo 2 (su `claude/notizie`)
- Google News (scelto da Edoardo) per ogni argomento seguito, ogni 4 ore o quando cambiano gli argomenti; filtro in locale (parole da evitare, 3 giorni, già viste, stessa storia); voce e vista «Notizie» nell'isola. Una ricerca vera provata con un test; l'app non ancora provata dal vivo.

### 30 ottobre 2026 — Notizie, passo 1 (su `claude/notizie`)
- `news.rs` propone gli argomenti dalle pagine della memoria (citazioni, note, diario del mese, aggiornamenti recenti), mai persone e clienti; pagina Impostazioni → Notizie con Aggiungi / Escludi / Riammetti e le parole da cercare ed evitare. Niente rete ancora. Smoke «nessun errore».

### 30 ottobre 2026 — Versione 1.0.13: Widget della barra
- Contiene i Widget della barra con le card nell'isola e la pulizia dei riferimenti all'app originale; non ancora provati dal vivo da Edoardo.

### 30 ottobre 2026 — Widget della barra (unita in `claude/sviluppo`)
- Passi 1 e 2 di `docs/idee.md` → «Elementi da aggiungere alla barra fissa»: catalogo per gruppi, opzioni comuni (formato con segnaposto, secondo testo, suggerimento, clic / clic centrale / clic destro, rotella) e sette elementi di sistema letti da `barsys.rs` solo mentre sono nella barra. Poi le card nell'isola al posto dei pannelli di Windows (calendario, cursori, batteria, rete). Smoke «nessun errore»; non ancora provati dal vivo.

### 30 ottobre 2026 — Versione 1.0.12: barra fissa dopo un cambio di schermo
- Contiene la correzione qui sotto, provata da Edoardo («ora funziona»).

### 30 ottobre 2026 — Barra fissa dopo un cambio di schermo (unita in `claude/sviluppo`)
- Spegnendo e riaccendendo il monitor o cambiandolo la barra restava della risoluzione vecchia. Ora a ogni cambio di schermo (e al riavvio di Explorer) la barra si toglie e si registra di nuovo, 1,5 s dopo l'ultimo messaggio (`display_changed` in `appbar.rs`), con una pausa di 0,5 s tra toglierla e registrarla. Restava comunque staccata: la fascia era giusta, ma Windows spostava la finestra appena sotto; ora quando succede la rimette sulla fascia (`drifted`). Provata da Edoardo dal vivo.

### 29 ottobre 2026 — Versione 1.0.11: barra fissa, due finestre, Aspetto a schede
- Contiene la barra fissa con altezza a scelta, il personaggio in una finestra sua (a isola aperta resta solo quello nel menu), la pagina Aspetto a schede con le miniature e «Aggancia ai bordi» corretto: tutto in `CHANGELOG.md`.

### 29 ottobre 2026 — Aspetto a schede con le immagini (unita in `claude/sviluppo`)
- Impostazioni → Aspetto divisa in sei schede (Tema, Personaggio, Posizione, Barra fissa, Isola chiusa, Isola aperta); accanto a ogni voce uno schermo in miniatura in SVG (`src/settings/pictures.ts`) che si ridisegna al cambio del valore, alcune animate in CSS solo mentre sono in vista; in Personaggio il personaggio vero si muove. Angolo scelto anche con un clic sulla miniatura.
- Smoke esteso a ogni scheda («nessun errore»); schermata `settings.png` e guida aggiornate.
- «Aggancia ai bordi» spento ora vale anche in alto al centro, dove l'isola restava sempre attaccata al bordo (`glueFor` in `src/core/layout.ts`); con la barra fissa l'isola resta sempre contro la barra.

### 29 ottobre 2026 — Barra fissa (unita in `claude/sviluppo`)
- La finestra del personaggio diventa la fascia riservata da Windows in alto o in basso, con il personaggio in una delle tre aree, le integrazioni, i widget, le azioni e la striscia scelti in Impostazioni, «…» per ciò che non ci sta e sfondo come l'isola, trasparente o a colore. L'isola chiusa è nascosta, aperta sta contro la barra.
- Provata dal vivo da Claude con foto dello schermo e clic simulati (Edoardo lontano dal PC); da provare barra in basso, secondo monitor e «…».
- Corretto dopo l'unione: un elemento cliccato apriva l'isola che si richiudeva appena il mouse ci entrava (`openFromBar` in `island.ts`). Chiudendo l'isola non compare più per un attimo il personaggio piccolo: niente vista compatta, l'isola sfuma mentre si ritira (`bar-away`). Senza barra, a isola aperta il personaggio fuori sparisce (resta quello nel menu). Il personaggio a riposo compare con una dissolvenza e le animazioni CSS partono dalla posa dritta (`personaggio.html`). Nuova «Altezza della barra» (`fixedBarHeight`, 0 = automatica; testi e icone in scala con `--s` in `personaggio.html`).

### 29 ottobre 2026 — Personaggio e isola in due finestre (su `claude/due-webview`)
- Il personaggio vive in una finestra sua (`personaggio.html`, canale `BroadcastChannel` in `src/core/link.ts`): a riposo e compatto la posa Rust sopra l'isola, che tiene clic e passaggio del mouse; aperta l'isola resta fermo e l'isola si apre accanto. L'isola aperta va dietro a qualunque finestra attivata, il personaggio resta davanti.
- Misure: +22 MB per la seconda finestra; con la vista compatta sempre visibile e Jarvis 414 MB, CPU 0,64 %. Dettagli in `docs/due-webview.md`.

### 28 ottobre 2026 — Versione 1.0.10: rinominare le conversazioni
- Contiene la rinomina delle conversazioni nella cronologia della chat e le idee annotate dopo la 1.0.9 (modello integrato, barra fissa). Barra fissa e modello integrato restano nei loro branch, non nella versione.

### 27 ottobre 2026 — Rinominare le conversazioni (su `claude/sviluppo`)
- Nella cronologia della chat ✎ (o doppio clic sul titolo) rinomina una conversazione; vuoto torna alla prima domanda (`chat_log::rename`, `chat.ts`, `docs/chat.md`).
- Modello integrato accantonato nel branch `claude/modello-integrato`; annotata l'idea dell'isola fissa su un bordo con lo spazio riservato (`docs/idee.md`).

### 27 ottobre 2026 — Versione 1.0.9: Anteprima nell'isola, inglese prima
- Anteprima di file e pagine web (nell'isola o in finestra), passi della chat a parole, permessi dentro la chat, memoria con riassunti e alias: tutto in `CHANGELOG.md`.
- README e homepage prima in inglese: `README.md` inglese e `README.it.md`; `site/index.html` inglese, `site/it/index.html` italiana, `site/en/index.html` rimanda alla radice; «Sito» nelle Impostazioni apre `/it/` con l'interfaccia in italiano; la guida tiene i suoi indirizzi.

### 27 ottobre 2026 — Permessi della chat dentro la chat (su `claude/sviluppo`)
- Un permesso chiesto dalla chat compare in fondo alla conversazione con Nega / Sempre / Consenti (`chat.ts`), non più su una card che toglie la chat; `State.pendingCard()` per la chat è `prompt`.
- Con l'isola aperta porta sempre alla chat: con «Permessi e chiamate» spento prima restava solo il fumetto in alto e la chat sembrava ferma (`hooks.ts` `handleChatPermission`).

### 26 ottobre 2026 — Passi della chat leggibili (su `claude/sviluppo`)
- Le righe «⚙» della chat (isola e Telegram) dicono a parole cosa fa, con l'argomento («Prepara il piano del compito», «Cerca nella memoria · `…`»), invece di «task_plan · easyisland» (`steps.rs`, `docs/chat.md`). Il motore scrive anche una frase breve prima di ogni gruppo di strumenti (`AGENT_PROMPT`).

### 26 ottobre 2026 — Anteprima di file e pagine web (su `claude/sviluppo`)
- Finestra **Anteprima** (`preview.rs`, `src/preview/`), come quella di Claude desktop: schede di file (codice colorato, Markdown, CSV, immagini, «Modifiche» rispetto a prima della chat) e pagine web in un browser vero dentro la finestra, con misure da telefono/tablet, chiaro/scuro, console, Strumenti per sviluppatori. Si apre da link e percorsi della chat, da sola sui file della Modalità terminale, dal server di sviluppo. Strumenti `preview_*` per la chat (clic e scrittura con Consenti / Nega). Dettagli in `docs/chat.md`, guida `10-anteprima`.
- **Nell'isola** (pannello a destra dentro la finestra dell'isola, largo quanto lo trascini) o finestra separata, a scelta in Impostazioni → Chat → Anteprima (`preview::pane`, island.ts `placePane`). Comandi che creano finestre ora `async` (prima bloccavano tutta l'app).
- La chat vede la pagina come albero di accessibilità con riferimenti (`preview_snapshot`), clicca e scrive per riferimento e riceve la pagina dopo, aspetta (`preview_wait`), legge le richieste fallite (`preview_network`) e sa da sola cosa c'è nell'Anteprima aperta (`preview::hint`).
- Tauri con `unstable` (più webview per finestra); `build.rs` incorpora il manifest perché i test partano (`docs/decisioni.md`).
- **Prove:** `cargo test` (331), `npm run build`, `check:i18n`, la pagina con i dati finti in Edge. **Da provare dal vivo** tutta la parte con l'app (`docs/prove-dal-vivo.md`).

### 26 ottobre 2026 — Memoria: riassunti, alias e secondo passo (su `claude/sviluppo`)
- Intestazione delle pagine con `riassunto:` e `alias:` facoltativi (`brain.rs`): la ricerca della chat dà il riassunto delle pagine collegate e trova una pagina anche dai suoi alias; un `[[Alias]]` porta alla pagina (`target_of`). `memory_page_write` li prende dalle prime righe del testo, senza li conserva.
- Secondo passo della ricerca solo sui legami forti (relazione con nome o indicata da due pagine, al massimo 4). Pulizia proposta e ricerca per significato in `docs/idee.md`.
- Il motore per la memoria (`memory_ai.rs`) scrive anche `summaries`: riscrive solo il riassunto, agli alias aggiunge. Guida e `docs/chat.md` aggiornate.
- **Prove:** `cargo test` (328), `npm run build`, `check:i18n`. Da provare dal vivo «Collega con l'IA» con un motore vero.

### 26 ottobre 2026 — Versione 1.0.8: logo nuovo, Jarvis Sfera predefinito
- **Logo** (`src/character/mark.ts`, usato da `scripts/gen-icons.mjs` e da `figure.ts` per il logo nell'isola): fumetto con bordo arcobaleno, interno scuro, due occhi bianchi e coda in basso a sinistra, da un'immagine di Edoardo; fino a 32 px bordo più spesso e occhi più grandi. Provate e scartate: sfera a punti, isola che si apre. La 1.0.8 è stata ripubblicata con questo logo (tag spostato).
- **Jarvis Sfera** predefinito per le nuove installazioni (`default_character`, `DEFAULT_SETTINGS`); chi ha già scelto tiene il suo. Gli id dei Jarvis ora si possono impostare anche dalla chat (`agent_settings.rs`).
- **README**: schermata in cima, indice dei capitoli, «Ultime versioni» in quattro righe; la storia completa in `CHANGELOG.md` / `CHANGELOG.en.md`. Schermate tutte rifatte (`screenshots.mjs` ora in italiano di serie, la finestra Flussi al posto della vecchia pagina Automazioni).
- **Prove:** `cargo test`, `npm run build`, `npm run smoke`.

### 26 ottobre 2026 — Versione 1.0.7: Flussi
- Automazioni e compiti uniti nei **Flussi** (`flows.rs`, `src/flows/`, piano e scelte in `docs/flussi.md`): passi con nome e collegamenti (nessuna conversione dei dati), nodi Agente, Scelta (regole o modello), Per ogni, Domanda anche su Telegram; tentativi, strada d'errore, niente doppioni dopo un riavvio, tempo massimo e campi JSON degli agenti; giri salvati in `%APPDATA%\EasyIsland\flussi\`.
- Finestra **Flussi** (creata alla prima apertura): disegno dall'alto in basso, blocchi da trascinare, pannello con i dati, modelli, «Descrivilo a parole», Prova ed Esecuzioni. Impostazioni → Flussi è solo l'elenco.
- Memoria e Flussi aperti dalle Impostazioni non restano più dietro (le Impostazioni lasciano il primo piano prima, `keep_settings_above`). README e sito: EasyIsland come agente personale.
- **Prove:** `cargo test`, `npm run build`, `npm run smoke`; editor provato nell'anteprima. Da provare dal vivo con flussi veri.

### 25 ottobre 2026 — Versione 1.0.6: modalità chiara, Jarvis Plasma, Aspetto riordinato
- Modalità **Scura / Chiara / Automatica** per entrambi gli stili (`theme.scheme`). Le regole chiare le genera il plugin di Vite `scripts/light-css.mjs` sotto `:where([data-scheme="light"])`; correzioni a mano in `src/style-light.css` e `settings-light.css`; Automatica dal registro (`system_light`). Dettagli in `docs/architettura.md`.
- **Jarvis Plasma** (`jarvis.ts`), da un'immagine: gabbia di filamenti, rete interna, nodo luminoso, niente bordo netto. Jarvis Sfera con colori più accesi.
- Pagina **Aspetto** in cinque sezioni (`appearanceSections`); volumi spostati in Generale.
- `smoke.mjs` e `screenshots.mjs` lasciavano in %TEMP% il profilo di Edge (bloccato dai processi figli): ~30 GB accumulati, disco pieno. Ora riprovano a cancellarlo e all'avvio spazzano quelli più vecchi di un'ora.

### 25 ottobre 2026 — Grafo 3D della memoria
- Nuova scheda «Grafo 3D» nella finestra Memoria (`src/memory/graph3d.ts`): forze in 3D, prospettiva su Canvas 2D senza librerie, trascina per girare, clic per portare la stella davanti. Fotogrammi solo mentre si muove.

### 25 ottobre 2026 — Motore per la memoria
- `memory_ai.rs`: un motore scelto in Impostazioni → Chat → Memoria (anche gratuito, senza strumenti) riceve note e pagine e risponde in JSON; EasyIsland scrive solo aggiunte (pagine-argomento con le note, relazioni). «Collega con l'IA» nella mappa e dopo il riordino della sera se la memoria è cambiata.
- **Prove:** `cargo test` (lettura del JSON, intestazione delle pagine), `npm run build`, `npm run smoke`. Da provare dal vivo con un motore vero.

### 25 ottobre 2026 — Grafo della memoria più collegato
- Le note si collegano alle pagine anche con `[[…]]` e con due parole chiave in comune, e alle due note più simili, più le voci che condividono una parola rara (un cliente, un server); le archiviate isolate escono dal grafo (restano nella timeline). Con la memoria del notebook: nessun punto isolato (`brain.rs`, `key_words`, `wiki_links`).
- **Prove:** `cargo test` (nuovo test e `live_graph` sui dati del notebook).

### 25 ottobre 2026 — Jarvis
- Nuovo personaggio **Jarvis** (`jarvis.ts`, tipo `hud`): nucleo e anelli sempre in movimento, ritmo e colori per stato, satelliti per gli agenti al lavoro, avvio con anelli che si compongono, secondi sull'anello esterno, parallasse verso il mouse. Senza occhi, mani né gelatina.
- **Jarvis Sfera**: seconda versione, sfera di punti che ondeggia, dall'immagine di Edoardo (senza satelliti né scintille). Il cubo non si nomina più in README, guida, sito e documentazione.
- Con Jarvis il meteo è un segno piccolo nell'angolo, mai dietro gli anelli. Corretto: «Chiudi finestra» dall'anteprima nella barra delle applicazioni distruggeva la finestra dell'isola (EasyIsland restava acceso senza isola); ora la richiude come la sua ✕ (`CloseRequested` in `lib.rs`, evento `tray` «close»).
- **Prove:** `npm run build`, `npm run smoke`; anteprima degli stati. Da vedere dal vivo nell'isola e nel saluto.

### 25 ottobre 2026 — Raccolta, mappa della memoria
- **Raccolta** (`collect.rs`, `src/views/collect.ts`): testo selezionato in qualsiasi app con `Ctrl+Alt+Shift+R` o una zona da Riquadra e chiedi, con app, titolo e pagina (SourceURL degli appunti), in «File e schermo»; nome e campi facoltativi, «Chiedi alla chat» allega tutto e la chat ricava i campi. Una alla volta, nel backup.
- Mappa della memoria: pulsante nell'isola, errore mostrato invece di «vuota», Mappa concettuale che si fermava con un livello vuoto («reading 'reduce'», visto sul notebook).
- **Prove:** `cargo test`, `npm run build`, `npm run smoke`; anteprima del pannello e del testo per la chat. Da provare dal vivo: scorciatoia, URL da Chrome/Edge.

### 25 ottobre 2026 — Icone delle azioni, Riquadra e chiedi
- Oltre 150 icone per le azioni rapide; «Automatica» nel selettore: favicon del sito (letta solo da quel sito) o icona del programma, salvata nell'azione come PNG 64 px (`thumbs.rs` `favicon`/`program_icon`, `autoIcon` in `settings/main.ts`). Un link o programma nuovo la prende da solo finché resta il fulmine. Meteo nell'isola più grande.
- «Cerchia e chiedi» diventa «Riquadra e chiedi»: si trascina un riquadro da un angolo all'altro (`capture.ts`).
- **Prove:** `cargo test` (con `thumbs::tests::live_icons` dal vivo: Blocco note e GitHub), `npm run build`, `npm run smoke`.

### 24 ottobre 2026 — Logo o meteo al posto del personaggio
- Tema → «Nell'isola»: personaggio, logo di EasyIsland, logo dell'utente (PNG ridotto a 512 px, `logo.rs`, nel backup) o meteo. Logo e meteo sono immagini ferme: niente animazioni, stati né saluto (`character/figure.ts`, aggancio in `BotEngine.draw` e `busy`).
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`; anteprima: logo EasyIsland, PNG e meteo nell'icona a riposo e nell'isola aperta. Da provare dal vivo.

### 24 ottobre 2026 — Isola come un'app
- Cartella di lavoro: elenco o griglia, ordine per nome (A→Z, Z→A) o data di modifica (più recenti, meno recenti), cartelle sempre prima; testo di tutta l'isola aperta 1 px più grande (`--fs-up`), chiusa com'era. Come un'app: icona nella barra e Alt+Tab solo da aperta, si apre da EasyIsland aggiunta alla barra; schermo intero a filo dell'area di lavoro. «Resta aperta» non rende l'isola un'app (`keptByItself`). Tasto destro sull'icona nella barra: azioni rapide e attività (`jumplist.rs`, `--do`). Impostazioni: si aprono su Generale e non tornano in alto a ogni clic. Telegram uguale in ogni profilo (`GLOBAL_INTEGRATIONS`). Icone per tipo di file e anteprime delle immagini (`filekind.ts`, `thumbs.rs`). Backup con memoria, abilità, compiti, integrazioni personali, chat e abitudini (`backup.rs`).
- L'isola dietro una finestra non torna più sopra passandoci col mouse (tao rimetteva `WS_EX_TOPMOST`). Nuove opzioni in Impostazioni → Isola: «Come un'app» (icona sempre nella barra, Alt+Tab, — e ▢ schermo intero) e «Resta aperta» quando la apre l'utente. `island.rs`, `island.ts`, `docs/architettura.md`.
- Dopo la 1.0.2: Impostazioni ferme anche cambiando una select o un interruttore (l'eco del proprio salvataggio non ridisegna più, `holdScroll` tiene l'altezza); icona della cartella delle azioni cliccabile anche prima di confermare il nome; tema Windows 11 con separatori anche nei blocchi annidati. Un file trascinato sull'isola a riposo (icona o striscia) la apre.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`; da provare dal vivo.

### 24 ottobre 2026 — Versione 1.0.1
- Telegram a PC spento, isola che passa dietro le altre finestre, automazioni più complete, link delle Impostazioni nella lingua dell'app. Novità nei due README e sulla homepage.
- **Prove:** `cargo test --workspace` (311 + 38), `npm run build`.

### 24 ottobre 2026 — Automazioni più complete
- Passi «Aspetta» e «Chiedi prima di continuare» (card Continua / Annulla), «Continua dopo un errore» (di serie si ferma). Le proposte dalle abitudini sono solo routine (inizio giornata con profilo, programmi e punto della giornata; rete con profilo e programmi; gruppi), mai un programma solo a un'ora. `automations.rs`, `habits.rs`, `docs/integrazioni.md`.
- **Prove:** `cargo test --workspace` (test delle abitudini riscritti), `npm run build`; da provare dal vivo.

### 24 ottobre 2026 — L'isola passa dietro
- A isola aperta, una finestra che le viene davanti sopra (scelta della cartella di lavoro, programmi aperti dall'isola) non finisce più sotto: l'isola le passa dietro senza chiudersi e torna davanti con un clic, un permesso/chiamata o quando si ritira (`step_aside_for`/`come_forward` in `island.rs`, `docs/architettura.md`). Arriva con la prossima versione.
- **Prove:** `cargo test --workspace`, clippy, `npm run build`; da provare dal vivo.

### 24 ottobre 2026 — Telegram a PC spento
- I messaggi scritti al bot mentre EasyIsland era spento non si scartano più: alla ripartenza si elaborano in ordine (`LATE`/`run_late` in `telegram.rs`), con «scritto circa N fa» davanti alla domanda. Limite: Telegram li tiene circa 24 ore. Arriva con la prossima versione.
- **Prove:** `cargo test --workspace`, clippy, `npm run build`; da provare dal vivo (`docs/prove-dal-vivo.md`).

### 24 ottobre 2026 — Versione 1.0.0 e guida
- Chiesto da Edoardo: ricontrollo e potenziamento delle ultime modifiche, guida completa sul sito divisa in pagine, link nelle Impostazioni, versione 1.0.0. Memoria: finestra che si aggiorna da sola, file trascinati in da-leggere, «Ricorda…». Guida di 28 pagine da `docs/guida/` con `scripts/guida.mjs` (menu, indice, ricerca), link Guida / Sito / GitHub in fondo alle Impostazioni, homepage con le novità.
- **Prove:** `cargo test --workspace`, clippy, `npm run build`, `npm run smoke`, link e ancore della guida controllati, screenshot della guida e delle viste della memoria.

### 24 ottobre 2026 — Secondo cervello
- Chiesto da Edoardo: idee da un plugin «secondo cervello» per la memoria, più una finestra con timeline, grafo, mappa mentale e concettuale. Fatti in `brain.rs` (pagine `[[collegate]]` con versioni, da-leggere → fonti, controllo che archivia e non cancella, ricerca che segue i collegamenti) e nella finestra `src/memory/` (`docs/chat.md`).
- **Prove:** `cargo test --workspace` (6 test nuovi in `brain.rs`, `forget` in `memory.rs`), clippy, `npm run build`, `npm run smoke`, screenshot delle quattro viste con Edge.

### 23 ottobre 2026 — Integrazioni personali universali
- Chiesto da Edoardo: niente più «preventivi», capire i limiti e toglierli. Tolti: chiamate a servizi (`http`, solo agli host della descrizione), fonti di dati lette ogni N minuti con avvisi, chiavi in Gestione credenziali, formule vere (`src/core/expr.ts`), azioni compito / avviso / sequenza, campo file, `custom_fetch` e `custom_call` per chat e compiti (`docs/integrazioni.md`).
- **Prove:** `cargo test --workspace` (5 test nuovi), clippy, `npm run build`, `npm run smoke` (scena `custom&dati`), 42 formule con Edge, dal vivo una fonte vera letta dall'app (GitHub, HTTP 200), poi tolta.

### 23 ottobre 2026 — Integrazioni personali potenziate
- Chiesto da Edoardo: studiare come potenziare le integrazioni personali e farlo. Aggiunti numerazione automatica, colonne calcolate nelle righe, campi condizionali, collegamento a un'altra integrazione, totali nell'elenco, «Compila con l'IA» da un testo incollato, esportazione CSV, modello automatico (`docs/integrazioni.md`).
- **Prove:** `cargo test --workspace` (3 test nuovi), clippy, `npm run build`, `npm run smoke`; con Edge nell'anteprima: totali di riga, campo condizionale, riquadro «Compila», CSV.

### 23 ottobre 2026 — Integrazioni personali create dalla chat
- Chiesto da Edoardo: «crea un'integrazione per i preventivi», programmabile al 100%. Nuovi `custom.rs` e `src/views/custom.ts`: la chat scrive una descrizione (campi di ogni tipo, tabelle, formule, modello del documento, azioni), mai codice; EasyIsland la disegna nell'isola con modulo e schede salvate.
- Strumenti `custom_*` (creare e cambiare con Consenti / Nega), Impostazioni → Integrazioni → Create da te. Decisione in `docs/decisioni.md`.
- **Prove:** `cargo test --workspace` (3 test nuovi sulle descrizioni), clippy, `npm run build`, `npm run smoke` (scena `custom`); nell'anteprima con Edge: righe, totali (1.501,00 € + IVA = 1.831,22 €) e modello compilato.

### 23 ottobre 2026 — Compiti anche su Telegram, riordino della memoria, versione 0.9.9
- Versione **0.9.9** con le voci del 23 ottobre; README, README.en.md e homepage aggiornati.
- Chiesto da Edoardo: fare «cosa resta» del confronto con gli altri agenti. Permessi e domande dei compiti anche su Telegram (prima risposta vince, mai «Automatica»), `/rispondi`, abilità come comandi su Telegram, Riordino della memoria serale con conferma (`docs/chat.md`).
- **Prove:** `cargo test --workspace` (test nuovo sulla prima risposta), clippy, `npm run build`, `npm run smoke`. Le prove con Telegram e con la memoria vera servono un tuo tocco: `docs/prove-dal-vivo.md`.

### 23 ottobre 2026 — Abilità, motore per compito e motori aiutanti
- Chiesto da Edoardo: agente programmabile, un motore per ogni compito e più motori in un compito. Nuovo `skills.rs` (procedure .md con nome, descrizione, motore preferito, strumenti; elenco davanti alla conversazione, `skill_read`, `skill_save`, comandi `/id` nella chat).
- Ogni compito ha motore, modello e aiutanti; `task_delegate` affida un pezzo del lavoro a un aiutante (`Channel::Helper`). Rivista la decisione sui più motori insieme (`docs/decisioni.md`).
- **Prove:** `cargo test --workspace` (test nuovi su abilità e aiutanti), `npm run build`, `npm run smoke`; dal vivo vedi la voce del Registro sopra o `docs/prove-dal-vivo.md`.

### 23 ottobre 2026 — Battito, ripetizioni, confronto con gli altri agenti
- Chiesto da Edoardo: tutti i test possibili e studiare i concorrenti. Provati dal vivo compiti, abilità e aiutanti (un compito ha letto un'abilità e affidato un calcolo a un aiutante); prove tolte dopo con `release/pulisci-prove.cmd`.
- Dallo studio (`docs/idee.md` → Confronto): Battito con `BATTITO.md` e `quiet`, `every:N` e `weekly:G:HH:MM`, procedure salvate come abilità a fine compito.
- **Prove:** `cargo test --workspace`, clippy senza avvisi nei moduli nuovi, `npm run build`, `npm run smoke`, prova dal vivo del Battito.

### 23 ottobre 2026 — Compiti: EasyIsland lavora da solo su un obiettivo
- Chiesto da Edoardo, primo passo verso la 1.0.0 (agente personale). Nuovo `tasks.rs`: un obiettivo diventa piano e turni del motore della chat (`Channel::Task` in `chat_turn`), con strumenti `task_*`, limiti di turni e minuti, orari (una volta, ogni giorno, feriali), registro .md.
- Nell'isola è una sessione dell'agente «Compiti» in Agenti; domande con la card «Domanda». Impostazioni → Compiti, `/compito` in chat e su Telegram, passo «Avvia un compito» nelle automazioni, avvisi su Telegram.
- **Prove:** `cargo test --workspace` (5 test nuovi su orari, id e prompt), `npm run build`, `npm run smoke` (scene `compiti` e `compiti&ask`, pagina Compiti); dal vivo un compito completo con l'abbonamento in 12 s. Il resto in `docs/prove-dal-vivo.md`.

### 22 ottobre 2026 — Stile Windows 11, versione 0.9.8
- Segnalato da Edoardo: usandola «non dà l'idea di un programma». Nuovo stile **Windows 11**, predefinito: isola e Impostazioni grigie, colore d'accento di Windows, controlli come quelli del sistema, icone a linea, spiegazioni sotto ogni impostazione. Il **Classico** resta in Impostazioni → Aspetto → Tema → Stile.
- Regole solo in `src/style-windows.css` e `src/settings/settings-windows.css` (`html[data-ui="windows"]`), accento da `system_accent` (`lib.rs`), icone in `LINE_ICONS`. Dettagli e vincoli in `docs/architettura.md` → Stili.
- Versione **0.9.8**; README, README.en.md, homepage e schermate rifatte nel nuovo stile. `scripts/screenshots.mjs` accetta `SHOT_DIR` e `SHOT_QUERY`.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, schermate dei due stili; installata su questo PC, con il log senza errori.

### 22 ottobre 2026 — Idee dalle altre app di chat, versione 0.9.7
- Versione **0.9.7** con questa voce e la precedente; README, README.en.md e homepage aggiornati.
- Chiesto da Edoardo: prendere spunto dalle alternative (Raycast AI, LibreChat, TypingMind, Open WebUI, Msty, ChatGPT, Claude).
- Fatti:
  - menu `@` (appunti, finestra, Vassoio);
  - modelli con `{{campi}}` e Tab;
  - ⑂ Dirama da qui;
  - Assistenti con motore e istruzioni, scelti con `/`;
  - 🎤 dettatura, con il servizio dei Vocali o con quella di Windows.
- Spostate «Istruzioni e memoria» fuori dal blocco di Claude Code: prima si vedevano solo con quel motore.
- Il 🎤 nascondeva l'isola: «davanti al cliente» vedeva il microfono di WebView2 come una chiamata (`presence.rs`, `chat_dictation`).
- RAM di WebView2 da 557 a 104 MB con l'isola ritirata: Impostazioni nascoste sospese e memoria bassa con l'isola ritirata (`webview_memory.rs`, `docs/architettura.md`).
- Dettagli e cosa non è stato preso in `docs/chat.md`.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, anteprima della scena `chat`. Dal vivo in `docs/prove-dal-vivo.md`.

### 21 ottobre 2026 — Accesso remoto (WinRM e SSH) per l'assistenza, versione 0.9.6
- Versione **0.9.6** con questa voce e la precedente; README, README.en.md e homepage aggiornati.
- Chiesto da Edoardo: nuova integrazione «Accesso remoto» (`remote.rs`, `src/views/remote.ts`). Collegamento temporaneo a un PC con WinRM o SSH (Windows e Linux), niente salvato: la password resta solo in memoria. La scheda ha la guida passo passo già aperta (collegarsi, preparare il PC, se non va) e sotto un errore «Come risolvere» con i passi per quel caso. Con 🔌 nella chat l'IA lavora su quel PC con `remote_run`, sempre con Consenti / Nega. «Chiudi connessione» toglie TrustedHosts e cancella `known_hosts`.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, scene `remote` e `chat&remote`. Errori di WinRM e SSH provati dal vivo verso questo PC. Un collegamento riuscito è da provare su un PC vero (`docs/prove-dal-vivo.md`).

### 21 ottobre 2026 — Chat più comoda e memoria in timeline
- Chiesto da Edoardo: rendere la chat più comoda di Claude Code da terminale.
  - Campo su più righe, con la bozza che resta. ↑ riprende l'ultima domanda.
  - Ctrl+V e trascinamento di file a conversazione avviata.
  - Copia, Modifica e ↻ Rigenera sotto i messaggi.
  - Comandi con `/`, comprese le azioni rapide.
  - Cronologia con ricerca e 📌, Esporta in Markdown, Istruzioni per profilo, `/riprendi` su Telegram.
- Memoria (`memory.rs`): `MEMORIA.md` davanti a ogni conversazione, diario mensile scritto dall'app senza token, `memory_search` e `memory_note`. Dettagli in `docs/chat.md`.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, scene `chat` e `chat&history` nell'anteprima. Da provare dal vivo con i motori veri (`docs/prove-dal-vivo.md`).

### 21 ottobre 2026 — Eliminare righe di Notion dalla chat
- Chiesto da Edoardo: tolta la regola «gli strumenti di EasyIsland non eliminano» per Notion. Nuovo `notion_delete_row` (`notion_tools.rs`, `hook/src/tool_list.rs`): sposta la riga nel cestino di Notion solo con `confirmed: true`, dopo il sì dell'utente in chat; senza, torna la riga da mostrare. In Telegram «Automatica» chiede comunque (nome con «delete»).
- **Prove:** `cargo test` in `hook/`, `cargo check`, `npm run check:i18n`. Da provare dal vivo con una riga vera (`docs/prove-dal-vivo.md`).

### 20 ottobre 2026 — Microsoft To Do, hook in ogni shell, isola su un altro schermo, versione 0.9.5
- Versione **0.9.5** con queste voci; README, README.en.md e homepage aggiornati.
- Segnalato da Edoardo: su un PC senza Git Bash l'hook di EasyIsland fermava Claude Code a ogni strumento. Il comando era tra virgolette, un errore di sintassi in PowerShell: ora è senza virgolette e va in ogni shell (provato in PowerShell, cmd e Git Bash); gli hook vecchi risultano «da aggiornare» (`docs/agenti.md`).
- Segnalato da Edoardo: l'isola aperta non si poteva portare sullo schermo secondario. Ora sì, e ci resta; anche il personaggio lasciato sulla parte lontana di uno schermo stretto tornava sul principale (si guardava il centro della finestra, ora il cursore). Provato qui con trascinamenti simulati sui due schermi (`docs/architettura.md` → Schermi secondari).
- Chiesto da Edoardo: gestire To Do (leggere, aggiungere, cambiare). Strumenti di easyisland `todo_list`, `todo_add`, `todo_update` attraverso Outlook classico via COM (`todo.rs`, `docs/integrazioni.md`): nessun accesso nuovo, niente eliminazioni.
- **Prove:** `cargo test --workspace`, sintassi dello script e sue funzioni su un'attività finta. Su questo PC Outlook non c'è: la prova vera è da fare sul PC con Outlook (`docs/prove-dal-vivo.md`).

### 20 ottobre 2026 — Velocità: misure, Claude Code acceso, Notion compatto, ricette, versione 0.9.4
- Versione **0.9.4** con queste voci, i totali di Notion uguali tra i motori e il ragionamento visibile; README, README.en.md e homepage aggiornati.
- Segnalato da Edoardo: lentezza di tutti i motori. Misure di ogni turno, strumento e token nel log; Claude Code resta acceso tra i messaggi della stessa conversazione (~6 s → ~3 s di avvio); `notion_query` risponde con una tabella compatta, le categorie per nome e i totali già fatti; indice di Notion corto; ricette imparate con l'uso (`recipes.rs`, Impostazioni → Chat → «Ricette»). Tutto in `docs/chat.md` → Velocità e ricette.
- «Quanto ho speso a ottobre» con Claude: 28,7 s → 11,2 s, risposta giusta (1.679,45 €, ricontata dalle righe).
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`; dal vivo `live_speed`, `live_kept` (messaggi di fila, processo morto, Ferma, uscita, con e senza strumenti, nessun processo rimasto) e `notion_tools::tests::live`. Da provare dall'isola e da Telegram (`docs/prove-dal-vivo.md`).

### 19 ottobre 2026 — Conti di Notion uguali tra i motori, ragionamento di opencode su Telegram
- Segnalato da Edoardo: con opencode la risposta non arrivava (fermata dopo 2 minuti), e Claude e opencode davano dati diversi. `notion_query` dava solo le 50 righe più recenti, senza filtri: ora accetta `filter` e `sorts` di Notion, legge fino a 200 righe e dice se sono tutte; l'indice della mappa chiede un solo modo per risposta e niente script per i conti.
- Su Telegram opencode in «modalità codice» mostrava solo «Esegue uno script»: ora sotto la risposta in corso c'è la coda del suo ragionamento (💭), che sparisce quando scrive o usa uno strumento (`opencode.rs`). Lo stesso per Claude Code (`claude_cli.rs`): ogni turno ora arriva man mano (`stream-json`), anche fuori dalla Modalità terminale, con il ragionamento quando Claude Code lo manda. Verificato il 20 ottobre: Claude e opencode danno lo stesso totale di ottobre (1.679,45 €, ricontato dalle righe di Notion).
- **Prove:** `cargo test --workspace`, prova dal vivo di `notion_query` con un filtro per data. Da riprovare la stessa domanda con Claude e opencode.

### 19 ottobre 2026 — Allineamento con le segnalazioni, /oggi e /domani, versione 0.9.3
- Versione **0.9.3** con le voci del 19 ottobre dopo la 0.9.2; README, README.en.md e homepage aggiornati.
- Riletto l'elenco delle segnalazioni dalla prova e allineato con questo file e `docs/`: aggiunti il bug degli occhi nello stato felice (Problemi noti), la giornata di oggi e domani (Da fare, priorità alta, `docs/idee.md`) e TeamViewer tra le idee.
- Segnalato da Edoardo: Antigravity da Telegram non riusciva ad aggiungere in Notion. Due cause: una risposta lunga di uno strumento (50 righe di un database) arrivava tagliata, perché l'app chiudeva la pipe prima che il relay finisse di leggere (`pipe.rs`, ora aspetta che il relay chiuda); `notion_read` dava errore su una pagina senza testo invece delle proprietà. Riprovato con la 0.9.3 installata: riga aggiunta con categoria. Con opencode la nota «Questa conversazione è su Telegram» non si ripete più a ogni messaggio.
- Primo passo della giornata: `/oggi` e `/domani` su Telegram, un turno con gli strumenti di EasyIsland (`docs/integrazioni.md`).
- **Prove:** `cargo build`, `npm run check:i18n`. Da provare con il bot (`docs/prove-dal-vivo.md`).

### 19 ottobre 2026 — Seconda opinione nella chat e su Telegram
- Chiesto da Edoardo, dopo aver ragionato su una «chat tra le IA»: si tiene solo la revisione chiesta a mano (`docs/decisioni.md`). «⇄ Seconda opinione» sotto l'ultima risposta: si sceglie ogni volta il motore, che rivede l'ultima domanda e risposta in un turno a parte, senza strumenti nostri, con Ferma. Il suo testo va davanti alla domanda dopo al motore principale (`second.rs`, `docs/chat.md`).
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, scena `?scene=chat&second`. Da provare con motori veri (`docs/prove-dal-vivo.md`).

### 19 ottobre 2026 — Notion per tutti i motori, strumenti di EasyIsland in Antigravity
- Chiesto da Edoardo: ogni motore deve usare le integrazioni di EasyIsland, e Antigravity non arrivava a Notion. Nuovi strumenti di easyisland `notion_search`, `notion_read`, `notion_query`, `notion_add_row` e `notion_update_row` (`notion_tools.rs`), con il collegamento di EasyIsland: i valori si controllano sulla mappa prima di scrivere, quindi niente più righe fuori dal database. Antigravity riceve il server con `agy mcp add`, da Impostazioni → Chat → Antigravity (copia e conferma); i suoi strumenti di sola lettura non chiedono Consenti / Nega (`docs/chat.md`, `docs/agenti.md`).
- Poi, scelto da Edoardo: gli stessi strumenti anche al motore Anthropic con chiave (`claude.rs`, ciclo `tool_use`, elenco unico in `hook/src/tool_list.rs`); opencode li aveva già. Gli altri motori via API per ora no (`docs/idee.md`).
- **Prove:** `cargo test --workspace`, lettura vera (`notion_tools::tests::live`), `npm run build`, `npm run smoke`. Da provare: scritture, Antigravity e il motore Anthropic (su questo PC non c'è la chiave) (`docs/prove-dal-vivo.md`).

### 19 ottobre 2026 — Relay aggiornato davvero, righe di Notion create bene
- Segnalato da Edoardo: da Telegram un'aggiunta in Notion ha richiesto 10 minuti e creato 8 pagine vuote. Cause: `bin\easyisland-hook.exe` fermo al 14 ottobre (copia in uso, errore taciuto: niente `notion_map`), e il modello (opencode, gratuito) che metteva `parent` dentro ogni pagina. Ora la copia in uso si mette da parte (`docs/agenti.md`) e l'indice della mappa dice come creare le righe (`docs/integrazioni.md`).
- **Prove:** `cargo test --workspace`; sessione di opencode letta dal suo database. Da provare: la stessa richiesta da Telegram dopo l'aggiornamento.

### 19 ottobre 2026 — Mappa di Notion per la chat, versione 0.9.2
- Chiesto da Edoardo: la chat cercava ogni volta com'è fatto il suo Notion. `notion_map.rs` tiene sul PC, cifrata, la struttura vista dal token (database, proprietà, opzioni, relazioni, data source, pagine); la chat riceve un indice all'inizio e i dettagli con lo strumento `notion_map`. Sincronizza a mano e ogni N ore (`docs/integrazioni.md`).
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`; lettura vera in sola lettura (`notion_map::tests::live`: 11 database, 2 pagine) e data source confrontata con il connettore di Notion. Da provare in chat (`docs/prove-dal-vivo.md`).

### 19 ottobre 2026 — Ferma nella chat e su Telegram
- Chiesto da Edoardo: fermare una risposta che sta facendo lavoro inutile. `chat_turn` (`lib.rs`) corre contro `STOP`: ■ al posto di Invia nell'isola, «⏹ Ferma» e `/stop` su Telegram; il motore viene chiuso con il turno (`docs/chat.md`).
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`. Da provare con un motore vero (`docs/prove-dal-vivo.md`, Telegram 13).

### 18 ottobre 2026 — Remote Desktop Manager con l'Hub, versione 0.9.1
- Segnalato da Edoardo: con il suo Devolutions Hub l'elenco restava «non ancora letto». Causa: tutte le voci stanno nel vault utente, che `Get-RDMSession` non legge. Ora `rdm.rs` legge i vault condivisi e il vault utente (`Get-RDMPrivateSession`) e apre con `/Vault:` (`docs/integrazioni.md`).
- Chiesto da Edoardo: elenco salvato su questo PC e cifrato (DPAPI, `rdm-cache.bin`), sincronizzazione solo con «Sincronizza», pallino «RDM avviato». Il server MCP di RDM è stato provato e scartato (non elenca il vault utente e vuole RDM aperto).
- **Prove:** sul suo PC i comandi del modulo (883 voci) e il formato di apertura dal «Copia link»; `cargo test --workspace`, `npm run build`, `npm run smoke`. Da provare: la sincronizzazione e l'apertura dall'app (`docs/prove-dal-vivo.md`).

### 18 ottobre 2026 — Antigravity (Google), versione 0.9.0
- Versione **0.9.0** con Antigravity; README, README.en.md e homepage aggiornati.
- Chiesto da Edoardo: Antigravity come Claude Code e opencode. Agente con i suoi hook (`~/.gemini/config/hooks.json`, gruppo `easyisland`, `hooks.rs`; traduzione in `hook/src/agents.rs`): sessioni, passi, diff, Consenti / Nega per comandi e strumenti MCP, con `allow` (la sua politica) quando l'isola non risponde. Motore della chat `antigravity.rs` (`agy -p` in `stream-json`), anche da Telegram; istruzioni di installazione in Impostazioni → Chat e motori AI (`docs/agenti.md`, `docs/chat.md`).
- Segnalato da Edoardo dopo l'installazione: la chat non funzionava (agy 1.4.2 annida i campi di ogni evento e vuole la domanda come `--print=`). Corretto e provato con agy vero, anche un hook di prova con `auto_approve`.
- **Prove:** `cargo test --workspace` (traduzione, risposte, gruppo nel file, stream), il relay compilato con payload finti risponde sempre in un formato valido, `npm run build`, `npm run smoke`. Non provato con agy vero: non è installato su questo PC (`docs/prove-dal-vivo.md`).

### 18 ottobre 2026 — Vocali da Telegram (versione 0.8.9)
- Versione **0.8.9** con le voci del 17–18 ottobre (impostazioni dagli agenti, «Automatica» in Telegram, «Permessi e chiamate», mini Notion, vocali); README, README.en.md e homepage aggiornati.
- Richiesto da Edoardo: i vocali mandati al bot si trascrivono e vanno alla chat come testo (`transcribe.rs`, `docs/integrazioni.md`). Il servizio si sceglie in Impostazioni → Telegram → «Vocali» (Gemini, OpenAI, OpenRouter, con le chiavi dei motori della chat): Claude Code e opencode non sentono l'audio.
- Poi, su richiesta di Edoardo: «Modello per l'audio» con i soli modelli che accettano audio, dal più economico. Rinominate le voci di Impostazioni: «Chat e motori AI» (sezioni Motore e modello, Comandi e file, Conversazioni salvate; «Azioni sul PC», «Connettori (server MCP)») e «Agenti di codice» (titoli delle sezioni più chiari). Nei documenti «Impostazioni → Chat» e «→ Agenti» indicano queste pagine.
- **Prove:** `cargo test --workspace`, `npm run build`, riga nelle Impostazioni nell'anteprima. Non provato con un vocale vero: sul PC non c'è ancora nessuna di quelle chiavi (`docs/prove-dal-vivo.md`).

### 18 ottobre 2026 — Mini Notion nella card
- Richiesto da Edoardo; il ramo `notion` aveva solo un abbozzo che non si compilava (comandi non registrati, vista mai mostrata, pagine scelte tolte): rifatto. `notion_page.rs` legge pagine e database e fa le modifiche, `src/views/notionpage.ts` li disegna come Notion nell'isola: blocchi modificabili sul posto con «/», ⋮⋮ e scorciatoie; database in Tabella, Bacheca (trascinamento), Elenco, Galleria; pagine scelte come riquadri. Eliminare con due clic, nel cestino di Notion (`docs/integrazioni.md`, `docs/decisioni.md`).
- Segnalato da Edoardo: le viste collegate (le attività dentro il progetto) erano «senza titolo» con 404; ora la card apre il database vero filtrato sulla relazione (`mark_linked`, `relations`), provato sul progetto vero.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`, scena `notion` con pagina e database finti (scrivere, Invio, «/», casella, eliminare, toggle, trascinare, viste, riga aperta). Da provare con Notion vero (`docs/prove-dal-vivo.md`).

### 17 ottobre 2026 — Impostazioni dagli agenti, «Automatica» in Telegram, «Permessi e chiamate»
- Dalle attività di Notion, su richiesta di Edoardo. Strumenti `get_settings` / `set_setting` (`agent_settings.rs`, `docs/chat.md`): motore e modelli della chat, integrazioni, aspetto, riepiloghi, con Consenti / Nega; il salvataggio delle Impostazioni è ora `apply_settings` in `lib.rs`.
- Telegram: `/automatica` e interruttore nelle Impostazioni; in modalità terminale chiede solo per le cancellazioni (`asks_anyway`, `docs/integrazioni.md`; eccezione scritta in `CLAUDE.md` e `docs/decisioni.md`).
- Impostazioni → Isola, «Permessi e chiamate» (`alertsOpen`): spento non aprono l'isola, restano nella striscia o come pallino (`docs/architettura.md`). Corretto anche un test di `workdir.rs` che falliva in parallelo.
- **Prove:** `cargo test --workspace`, `npm run build`, `npm run smoke`. Da provare dal vivo (`docs/prove-dal-vivo.md`).

### 17 ottobre 2026 — Cartella di lavoro, strumenti di EasyIsland per opencode, versione 0.8.8
- Versione **0.8.8** con questa voce e Telegram; README, README.en.md e homepage aggiornati.
- Su richiesta di Edoardo, cartella di lavoro (`workdir.rs`, `src/views/workdir.ts`, `docs/strumenti.md`): è `chatFolder`, scelta con la finestra di Windows; in «File e schermo» sotto il Vassoio con sottocartelle, Rinomina, Sposta, Nel Vassoio, Cestino, trascinamento; dal Vassoio si sposta lì; strumenti `list_work_folder` e `move_to_work_folder`; `/cartella` in Telegram.
- opencode (e gli altri motori in modalità terminale) ha ora gli strumenti di EasyIsland come Claude Code (`with_agent`, `docs/chat.md`).
- **Prove:** `cargo test --workspace`, `npm run build`, scena `files` (cartella d'esempio, navigazione e «⋯»). Da provare dal vivo (`docs/prove-dal-vivo.md`).

### 17 ottobre 2026 — Telegram
- Su richiesta di Edoardo, integrazione «Telegram» (`telegram.rs`, `docs/integrazioni.md`): la chat di EasyIsland nel suo bot (BotFather), solo long polling, una chat collegata con un codice. Conversazione separata con motore e modello scelti da Telegram (`/motore`, `/modello`), Consenti / Nega come pulsanti in Telegram nella modalità terminale, foto e file nel Vassoio, messaggi a app chiusa scartati. Poi, segnalato da Edoardo: i file che il turno mette nel Vassoio arrivano in Telegram (anche `/vassoio`), e il bot resta acceso con qualsiasi profilo.
- Il turno della chat è ora `chat_turn` in `lib.rs`, con il testo verso una funzione: prima i motori lo mandavano sempre all'isola (anche «Sostituisci», senza effetto).
- **Prove:** `cargo test --workspace` (anche l'HTML per Telegram e i messaggi lunghi), `npm run build`, riga nelle Impostazioni nell'anteprima. Non provato con un bot vero (`docs/prove-dal-vivo.md`).

### 17 ottobre 2026 — Documentazione in inglese, versione 0.8.7
- Versione **0.8.7** con le voci del 16–17 ottobre (Registra, Cerca con Google, loghi, alone, ⚡ Automatica con i connettori).
- Su richiesta di Edoardo, documentazione in inglese accanto a quella italiana: `README.en.md`, `CONTRIBUTING.en.md`, `docs/en/` (architettura, sviluppo, agenti e chat), con i collegamenti tra le lingue. I file italiani restano il riferimento; regola in `docs/sviluppo.md`.

### 17 ottobre 2026 — «Automatica» con opencode e i connettori
- Segnalato da Edoardo: in «Automatica» opencode chiedeva sempre per aggiungere in Notion. Non era un guasto: gli strumenti MCP restavano tutti sulla card. Su sua scelta ora passano da soli, tranne quelli che cancellano o inviano (`mcp_delicate` in `opencode.rs`, `docs/chat.md`).
- **Prove:** turno vero con opencode 2.0.25 (gli eventi hanno `action` = `<server>_<strumento>`), `cargo test --lib opencode::`.

### 17 ottobre 2026 — Loghi Teams e RDM, alone in tutte le schede, ricerca che si chiude
- Su richiesta di Edoardo: loghi di Teams e Remote Desktop Manager da `brand/` (`scripts/gen-brands.mjs`, RDM senza la piastrella chiara). Alone colorato in basso come nella chat anche in Panoramica e integrazioni (colore della scheda), Azioni (ambra) e File e schermo (verde). Un clic su una scheda mentre si scrive nella barra di ricerca la chiude e la svuota.
- **Prove:** `npm run build`, scena `media&long&summary`, `npm run smoke`.

### 16 ottobre 2026 — Registra (conversazione, schermo o una finestra)
- Su richiesta di Edoardo, integrazione «Registra» (`record.rs`, `src/views/recorder.ts`, `docs/integrazioni.md`): conversazione (microfono e audio del PC, .m4a) o schermo con audio (.mp4), solo con Windows (WASAPI, GDI, Media Foundation), nessuna dipendenza nuova. Punto rosso con Stop sempre accanto al personaggio; alla fine la card con Nel Vassoio, Apri, Mostra nella cartella. Poi, su richiesta: il pannello sta in «File e schermo» (non nel menu), e si registra o fotografa **una sola finestra**, scelta da un elenco o trascinandoci il personaggio (prova vera di 2 s riuscita). Nella barra di ricerca anche «Cerca con Google» (Alt+Invio).
- **Prove:** registrazione vera di 3 s (schermo 671 KB, audio 70 KB, file cancellati), test, scene, `npm run smoke`. Una chiamata vera da provare (`docs/prove-dal-vivo.md`).

### 16 ottobre 2026 — Account Microsoft (API), predisposizione, versione 0.8.6
- Versione **0.8.6** con queste voci, Teams e la barra personalizzabile.
- Su richiesta di Edoardo, Outlook e Teams con Microsoft Graph (`msgraph.rs`, `docs/integrazioni.md`): «Accedi con Microsoft» con PKCE e ritorno su localhost, token in Gestione credenziali, sola lettura. Outlook usa Graph quando c'è l'accesso (anche nuovo Outlook e Outlook chiuso); Teams mostra stato e riunioni con «Partecipa». Guida alla registrazione in Entra nelle Impostazioni.
- **Prove:** test (anche PKCE con l'esempio dell'RFC 7636), card con dati simulati, `npm run smoke`. Non provato con Microsoft: serve la registrazione.

### 16 ottobre 2026 — Microsoft Teams, parte locale
- Su richiesta di Edoardo, integrazione Teams senza account (`teams.rs`, `src/views/teams.ts`, `docs/integrazioni.md`): Teams aperto e in riunione (microfono e webcam), Microfono, Video, Alza la mano, Condividi ed Esci con le scorciatoie di Teams mandate alla sua finestra, anche nella striscia a isola chiusa; Apri Teams, Partecipa dal link copiato; automazioni «inizia / finisce una riunione Teams». Graph (riunioni, chat, stato) è il secondo passo in `docs/idee.md`.
- **Prove:** test, scena `teams&call`, `npm run smoke`. Da provare in una riunione vera (`docs/prove-dal-vivo.md`).

### 16 ottobre 2026 — Barra dell'app in uso personalizzabile, azioni Tasti
- Su richiesta di Edoardo: la barra mostra solo le sue azioni («Nella barra con», `*` = tutti), niente di predefinito; ha la precedenza sulla riga dell'agente. Nuove azioni **Tasti** (`keys.rs`) e domanda su **tutto il testo della finestra**; per azione «Solo nella barra» e aspetto (icona, testo, entrambi); per la barra aspetto, numero massimo, nome del programma. Corretto: `appBar` non era salvato da Rust (mancava in `settings.rs`).
- **Prove:** test (anche delle sequenze di tasti), scena `strip&strip=app`, `npm run smoke`. Tasti veri da provare (`docs/prove-dal-vivo.md`).

### 16 ottobre 2026 — Barra dell'app in uso, Panoramica con i loghi grandi, menu contestuale, versione 0.8.5
- Versione **0.8.5** con queste voci.
- Su richiesta di Edoardo, una «Touch Bar» accanto al personaggio chiuso: le sue azioni rapide legate al programma in primo piano («Nella barra con») e i suggerimenti ⚡ dei programmi noti, quando la striscia non ha altro (`strip.ts`, evento `foreground` da `context.rs`, `docs/architettura.md`). I comandi interni delle app non sono raggiungibili su Windows. Panoramica: logo grande e sbiadito nell'angolo in basso a sinistra, un cerchio per chi non ha logo.
- Menu contestuale dell'isola al posto di quello di WebView2: per integrazioni, agenti, azioni, testo e chat, con «Impostazioni «nome»» che apre le Impostazioni sulla voce (`ctxmenu.ts`, `open_settings_at`, `docs/architettura.md`).
- **Prove:** test, scene `strip&strip=app` e `overview`, `npm run smoke`. Da provare dal vivo (`docs/prove-dal-vivo.md`).

### 15 ottobre 2026 — Automazioni con contesto, Impostazioni sopra l'isola, versione 0.8.4
- Versione **0.8.4** con queste voci, Notion (viste e avvisi), Remote Desktop Manager e Integrazioni a gruppi. Su richiesta di Edoardo:
  - **Impostazioni sopra l'isola:** mentre sono la finestra attiva entrano tra quelle sempre in primo piano, sopra l'isola; poi tornano normali (`keep_settings_above` in `island.rs`, `docs/architettura.md`).
  - **Automazioni** («non solo orario e programmi»): nuovi «quando» (download, chiamata 3CX, agente, server di sviluppo, programma in primo piano, rientro dalla pausa) con filtro; più condizioni con «se non»; ripetizioni; i dati dell'evento nei passi con i vincoli di sicurezza; passo «Chiedi alla chat». Anche lo strumento `create_automation` (`docs/integrazioni.md`). Fatti i punti 1–3 di `docs/idee.md`, tranne calendario e fine giornata.
- **Prove:** test Rust, editor nell'anteprima, `npm run smoke`. Da provare dal vivo (`docs/prove-dal-vivo.md`).

### 15 ottobre 2026 — Remote Desktop Manager, predisposizione
- Su richiesta di Edoardo («tutto a portata di mano», origine dati ancora da decidere, forse condivisa con i colleghi): integrazione «Remote Desktop Manager» (`rdm.rs`, `src/views/rdm.ts`, `docs/integrazioni.md`).
  - **Elenco:** letto dal modulo Devolutions.PowerShell per qualsiasi origine dati, senza password.
  - **Apertura:** con l'exe o con `rdm://`.
  - **Dove compare:** card con Fissate e Recenti, barra in alto, chiamata 3CX, ticket Zammad (con il cliente nel titolo), «Cerca in RDM» e «Connetti con RDP/SSH» dal testo selezionato.
  - **Impostazioni:** stato e origine dati.
- **Prove:** RDM non è su questo PC, quindi solo test, anteprima (`rdm`) e la verifica che senza RDM e senza PowerShell 7 lo dica senza bloccarsi. Da provare la settimana prossima (`docs/prove-dal-vivo.md`).

### 15 ottobre 2026 — Notion più semplice e con avvisi; Impostazioni → Integrazioni rifatta
- **Notion:**
  - avvisi nell'isola prima delle attività con orario e per i commenti nuovi (l'API non dà le notifiche di Notion);
  - le attività di oggi nel riepilogo del mattino;
  - «+ Attività» con la scadenza e i valori della vista in uso, «Rimanda a domani»;
  - «Nota / Attività in Notion» dal testo selezionato;
  - la configurazione rapida, che propone i database e crea le viste Oggi, Settimana e Tutte.
- **Integrazioni:** rifatta a gruppi, una riga per integrazione con il suo stato, che si apre al clic; ricerca e «Solo attive» (`docs/integrazioni.md`).
- **Prove:** con i test, nell'anteprima, e in sola lettura sul Notion vero (la configurazione rapida propone «✅ Attività» e «📝 Note»). Non provati gli avvisi veri.

### 15 ottobre 2026 — Notion: viste delle attività
- Su richiesta di Edoardo (troppe attività che non gli servono ogni giorno), le «viste» in Impostazioni → Notion: filtri con un nome per periodo (oggi, settimana, mese, prossimi N giorni, con o senza quelle senza data), per i valori di select, multi-select, stato e relazioni (Contesto, Tipo, Priorità, Progetto, Area…) e con l'ordine per scadenza o priorità. Nella card si cambiano con dei pulsanti, e c'è il pallino della priorità (`notion.rs` `view_filter`, `docs/integrazioni.md`). Provato in sola lettura sul suo database, con i test, nell'anteprima (`notion&views`) e con l'editor delle Impostazioni.

### 15 ottobre 2026 — Modalità terminale della chat, versione 0.8.3
- Versione **0.8.3** con queste voci e il Notion del 14 ottobre. Su richiesta di Edoardo («più autonoma, come da terminale»), Impostazioni → Chat → «Modalità terminale» con la cartella di lavoro. Claude Code ha tutti i suoi strumenti, i server MCP, i plugin e le skill, e ogni permesso arriva sulla card con «Sempre». I passi si vedono mentre lavora. opencode lavora nella cartella con «Sempre» per qualsiasi comando. Gli altri motori passano da opencode, con la chiave solo nell'ambiente del server (`docs/chat.md`, `docs/decisioni.md`). Il server di opencode riparte quando cambia la sua configurazione: è il caso di Notion che la chat non vedeva. Poi ⚡ «Automatica» nella testata della chat, per una conversazione: Claude Code nel modo `auto`, opencode con il filtro `delicate()`, e ciò che è delicato resta sulla card (scena `chat&terminal&auto`). Il collaudo ha trovato un nome mancante nelle chiamate 3CX (`initials`): corretto. Provato con i test e le Impostazioni nell'anteprima; il turno vero va provato (`docs/prove-dal-vivo.md`).

### 14 ottobre 2026 — Notion nell'app, attività, note e pagine; pulizia del disco
- Card di Notion rifatta su richiesta di Edoardo (le «recenti» erano collegamenti a caso): attività da un database con la spunta «fatto», «+ Nota» in una pagina o database, pagine fissate, scelti in Impostazioni (`notion.rs`, `docs/integrazioni.md`); seconda parte in `docs/idee.md`. Provati con i test e nell'anteprima, non con il suo Notion. Notion: le pagine si aprono nell'app installata (`notion://`, `notion.rs`), ricerca nella card e nella barra in alto, «Chiedi alla chat» con il testo della pagina allegato; card con 6 pagine recenti. Provato con i test e nell'anteprima (`notion`), non ancora con l'account vero. Link `app.notion.com/p/…` (quelli che l'API dà ora) aperti anch'essi nell'app. Connettori della chat: anche i server MCP dei plugin di Claude Code (Notion), provato che `claude -p` li carica. `cargo clean` su richiesta di Edoardo (48 GB): dopo, `cargo build --release -p easyisland-hook` prima dei test, perché l'app include il relay come risorsa.

### 14 ottobre 2026 — «Sostituisci» con la formattazione, zona nuova nel Vassoio, versione 0.8.2
- Versione **0.8.2** con queste voci. «Sostituisci» tiene grassetti, link e paragrafi: l'HTML copiato dall'app va al modello con segni `⟦n⟧` e torna con gli stessi tag (`richtext.rs`, test); «Senza formattazione» incolla il solo testo. Provato con i test e la card nell'anteprima (`rewrite`, `&lost`), non ancora in Word e Outlook veri. Vassoio: la zona appena aggiunta da Cerchia e chiedi è evidenziata con «Chiedi» e «Copia» (`files&fresh`). Edoardo: grassetto e sottolineato restano, un titolo no in un suo caso; con Word automatizzato qui Titolo e Titolo 1 restano, caso da capire. L'integrazione «Musica» ora si chiama «Media» (icona ⏯️): comprende video e podcast.

### 14 ottobre 2026 — logo nuovo, rete con tutte le schede, versione 0.8.0
- Versione **0.8.0** con le voci di oggi; schermate di Musica e Rete rifatte nel README e nella homepage. Logo scelto da Edoardo fra 12 proposte (la 10): tre pillole a «E» dal viola all'azzurro, in `scripts/gen-icons.mjs` (icone dell'app, area di notifica, `site/media/icon.png`). Rete: tutte le schede attive con i loro IPv4, gateway e DNS della principale (`probes::network`, `docs/integrazioni.md`); provato su questo PC (Ethernet e vEthernet). 3CX: scheda Rubrica nella barra (cerca dal display), provata nell'anteprima. Rete: ping continuo in un terminale (gateway, 8.8.8.8, indirizzo scritto) e «Modifica rete…» (DHCP/manuale, maschera, gateway, DNS) con `netsh` e la richiesta di amministratore di Windows (`netconfig.rs`); comandi provati con i test e il modulo nell'anteprima, mai applicati a una scheda vera da qui. Versione **0.8.1**: scelta della scheda con pulsanti (il `<select>` non funzionava nell'isola) e un pulsante di ping per il gateway di ogni scheda. Cerchia e chiedi → «Nel Vassoio» apre l'isola sul Vassoio invece di chiuderla con un messaggio, e la riapertura entro 5 minuti torna lì (`openingView` in `island.ts`).

### 14 ottobre 2026 — Impostazioni in finestra, schede centrate, copertina della Musica
- Su richiesta di Edoardo: tolta la vista «Impostazioni rapide» dell'isola; il pulsante della barra (icona nuova a cursori, `ICONS.sliders`) apre subito la finestra delle Impostazioni, come la voce del menu dell'area di notifica. Contenuti delle schede centrati in altezza (`.left-body`, `.qa-card`, `.files-body` con `justify-content: safe center`: un contenuto più alto parte dall'alto come prima). Musica: la copertina riempie la card, chiara in alto e sfumata verso il centro, con brano, avanzamento e comandi al centro (`.media-backdrop`; senza copertina un alone del colore della scheda; scena `media`, `&nocover`). Automazioni più intelligenti ragionate in `docs/idee.md`. Consumo Claude: con l'accesso scaduto, o con «Aggiorna», EasyIsland lo fa rinnovare a Claude Code avviato in una console invisibile con `/usage` e poi chiuso (`renew.rs`, scelta di Edoardo; `docs/decisioni.md`). Provato qui l'avvio e la chiusura; il rinnovo vero alla prossima scadenza.

### 14 ottobre 2026 — proposte al momento giusto, riepilogo del giorno, EasyIsland in Claude Code
- Su richiesta di Edoardo, le sei idee di `docs/idee.md`: card per un download finito (`downloads.rs`), un errore copiato con «Spiega e correggi» e chi tiene la porta (`moments.rs`), un server di sviluppo partito con «Apri nel browser» (`devservers.rs`), password e chiavi tolte dagli appunti dopo 30 s; riepilogo del mattino e di fine giornata con repository non salvati e pull request (`daily.rs`, `src/island/daily.ts`); il server MCP aggiungibile a Claude Code con `show_card` e `add_to_tray` (`mcp_setup.rs`). Ognuna si spegne nelle Impostazioni. Dettagli in `docs/strumenti.md` e `docs/agenti.md`; scene `moment` e `daily`, anche nel fuzz del collaudo. Provati dal vivo qui (log e card di MCP) download, server, errore, chiave, `show_card`, `add_to_tray`. Versione **0.7.9** con la scansione di stabilità; schermate nuove nel README e nella homepage.

### 13 ottobre 2026 — scansione di stabilità
- Su richiesta di Edoardo: clippy, ricerca dei panic in Rust, collaudo automatico nuovo (`npm run smoke`: tutte le scene, le Impostazioni e un fuzz di eventi e dati malformati). Corretti: isola che si congelava per sempre dopo un'eccezione in una card (`guard`, `safeCard`), eventi degli agenti con campi del tipo sbagliato (`sanitize`), dati 3CX e Meteo malformati, impostazioni perse se il salvataggio veniva interrotto (`write_atomic`, copia di riserva), panic su caratteri accentati in calendari ICS e WHOIS, copia di file grandi che bloccava l'isola. Dettagli in `docs/architettura.md` → Robustezza. Tutto verde: 172 + 36 test Rust, 45 scene e pagine del collaudo.

### 13 ottobre 2026 — versione 0.7.8 e homepage
- Unione in `main` e tag `v0.7.8`: nuovo impianto dell'isola, risposte rapide a isola chiusa, card del Meteo, angolo e colore del personaggio (voci sotto). Schermate del README rifatte (scene nuove `files`, `strip`; `overview` con le righe dei riquadri), parole «pillola» tolte da README e Impostazioni. Homepage (`site/`, GitHub Pages, arrivata in `main` da `claude/homepage`) aggiornata al nuovo impianto con le stesse schermate.

### 13 ottobre 2026 — Panoramica, card del Meteo, angolo e colore del personaggio
- Dopo la prova di Edoardo: «Oggi» torna a chiamarsi Panoramica; loghi del menu larghi quanto un'emoji; numeri e pallini del menu nascosti con la voce aperta. Card del Meteo nuova (`src/views/weather.ts`, dati `forecast_of` in `probes.rs`): cielo di adesso animato che sfuma in basso, riquadri, 12 ore e 7 giorni. Angolo di ridimensionamento senza scatto e fermo all'altezza minima (si salvava la posizione del mouse). Il personaggio torna al suo colore anche quando l'agente non manda `Stop` (`armStale`, `idle_prompt` in `hooks.ts`). Provato nell'anteprima (scena `meteo`, anche `&night`).

### 13 ottobre 2026 — risposte rapide a isola chiusa
- Seconda tappa del nuovo impianto: accanto al personaggio della vista compatta una striscia (`src/views/strip.ts`) con chi lavora e, a isola chiusa, Nega / Consenti sui permessi semplici e Rispondi / Rifiuta, Muto / Riaggancia sulle chiamate 3CX, senza aprire l'isola. Impostazioni → Posizione e aspetto → «Risposte rapide»: a destra, a sinistra o spente (spente = come prima). Provata nell'anteprima (scena `strip`, tutte le varianti e i due lati).

### 13 ottobre 2026 — nuovo impianto dell'isola aperta
- Dopo un prototipo approvato da Edoardo: menu a sinistra con il personaggio in cima (`rail.ts`), barra in alto con il suo fumetto, il campo unico (cerca e «Chiedi alla chat», Ctrl+Invio) e i pulsanti di prima, «Oggi» a riquadri al posto della Panoramica, niente più schede in alto né pillole. Personaggi e animazioni invariati, impostazioni di prima tutte valide (`integrationTabs` non serve più), nuove «Personaggio nel menu» e «Fumetto». Personalizzazione solo in Impostazioni (`docs/decisioni.md`). Provato nell'anteprima (scene overview, approval, chat, threecx, agenti, actions, drop). Dopo la prima prova di Edoardo: l'isola cresceva fino all'altezza dello schermo e, ancorata in basso, perdeva la barra in alto (misura del menu e finestra corrette, `docs/architettura.md`); 8 px sotto la barra; «File e schermo» come nel prototipo (titolo, riquadri Rilascia e Cerchia e chiedi, Vassoio).

### 13 ottobre 2026 — versione 0.7.7
- Unione in `main` e tag `v0.7.7`: «Cerchia e chiedi» con OCR al posto dello Strumento di cattura, personaggio visibile durante le chiamate 3CX, suoneria predefinita come WAV, colore per ogni integrazione (voci sotto). README con novità e tabella delle versioni.

### 13 ottobre 2026 — «Cerchia e chiedi» al posto di «Cattura una zona»
- Lo Strumento di cattura di Windows è sostituito dal nostro velo: lo schermo sotto il mouse si ferma nella finestra dell'isola stessa, si cerchia o riquadra la zona e accanto ci sono domanda alla chat, azioni rapide, Copia immagine, Copia testo (OCR di Windows) e Nel Vassoio (`screenshot.rs`, `capture.ts`, `docs/strumenti.md`). Provati nell'anteprima (scena `capture`) e dal vivo congelamento e OCR (`screenshot::live`); il velo vero va provato (`docs/prove-dal-vivo.md`). Proposte «al momento giusto» annotate in `docs/idee.md`.

### 13 ottobre 2026 — 3CX: personaggio che spariva in chiamata, suoneria predefinita muta, colore delle integrazioni
- In chiamata col telefono «Questo PC» l'isola usa il microfono e «Davanti al cliente» la prendeva per una riunione, nascondendo il personaggio: ora durante una chiamata 3CX il microfono non conta (`threecx::in_call` in `presence.rs`).
- La suoneria predefinita era un `AudioContext` aperto senza clic, che WebView2 può lasciare sospeso: ora è un WAV generato una volta e suonato da `<audio>` come il file dell'utente (provato nell'anteprima: suona senza clic). Da riprovare sul centralino vero.
- Impostazioni → Integrazioni → Colore per ogni integrazione (`integrationColors`): pallino, card e personaggio con la scheda aperta. Provato nell'anteprima (scena `threecx`).

### 13 ottobre 2026 — versione 0.7.6
- Unione in `main` e tag `v0.7.6`: limiti del piano vecchi in grigio con il motivo, richiesta subito quando l'accesso di Claude Code cambia, «Aggiorna» della card Consumo che chiede subito (voce sotto). README con novità e tabella delle versioni.

### 13 ottobre 2026 — limiti del piano fermi a un numero vecchio
- L'isola diceva «7g 85%» con `/usage` al 94%: l'accesso in `.credentials.json` era scaduto (l'app desktop di Claude non lo rinnova) e restavano i numeri vecchi. Ora i numeri di oltre 15 minuti sono grigi nell'intestazione, con il motivo nel suggerimento e nella card (scena `usage&stale`); quando il file cambia si richiede subito (provato: rinnovo alle 06:10:24, numeri alle 06:11:13); «Aggiorna» della card chiede ad Anthropic senza aspettare il turno. Provato e tolto il rinnovo con `claude auth status`, che non rinnova (`docs/decisioni.md`).

### 12 ottobre 2026 — versione 0.7.5
- Unione in `main` e tag `v0.7.5`: 3CX «Questo PC» con suoneria e scheda da telefono, avvio sicuro dopo un aggiornamento (profilo WebView2) e dopo un riavvio del PC (timer senza `Instant - Duration`), campanella 3CX che cambia icona (voci sotto). README con novità e tabella delle versioni.

### 12 ottobre 2026 — EasyIsland che non partiva dopo un riavvio del PC
- Nelle prime ~6 ore dopo l'accensione l'app si chiudeva all'avvio: `habits.rs` e `automations.rs` calcolavano `Instant::now() - durata`, e su Windows l'`Instant` conta dall'accensione, quindi andava sotto zero (panic «overflow when subtracting duration from instant», visto nel log grazie all'hook dei panic). Ora i timer sono `Option<Instant>`; non usare mai `Instant - Duration` senza `checked_sub`. Provato qui 15 minuti dopo un riavvio.
- Campanella dell'intestazione 3CX che non cambiava icona: la card si ridisegna solo se cambia la sua chiave in `views.ts`, che ora include `threecxAlert` e `threecxRing`. Provato nell'anteprima (scena `threecx`).

### 12 ottobre 2026 — EasyIsland che non partiva dopo l'aggiornamento
- Su due PC la 0.7.4 si chiudeva al primo avvio dopo l'aggiornamento: i WebView2 della versione vecchia tenevano occupato il profilo (0x800700AA → panic nel setup). Ora l'avvio aspetta e chiude gli avanzi e, se serve, usa un profilo di riserva per quella volta (`webview_profile.rs`, `docs/sviluppo.md`); i panic finiscono nel log. Provato qui con tre aggiornamenti sopra un'istanza in esecuzione.

### 12 ottobre 2026 — 3CX: telefono nel PC, suoneria, scheda da telefono
- «Questo PC» tra i dispositivi della scheda 3CX: EasyIsland si registra come telefono WebRTC dell'interno, come il web client V20 (messaggi 163, 164/228, 227 ricavati dal suo codice, `myphone.rs`; audio in `src/core/softphone.ts`), con muto, toni e microfono concesso solo all'isola. Suoneria sintetizzata o file MP3/WAV/OGG/M4A dell'utente, silenziabile; avviso della chiamata nell'isola disattivabile (Impostazioni e intestazione della scheda). Scheda ridisegnata come un telefono: tastierino a sinistra, chiamate ed elenchi a destra, barra di icone Team/Chat/Segreteria/Recenti/Perse. Test Rust dei messaggi e anteprima (scena `threecx`); l'audio vero è da provare dal vivo (`docs/integrazioni.md`).

### 12 ottobre 2026 — versione 0.7.4
- Unione in `main` e tag `v0.7.4`. A isola chiusa il personaggio torna al suo colore (quello della scheda vale solo aperta, `drawBot`); trascinando il personaggio della chat l'isola tiene il mouse dalla pressione e il timer di chiusura ricontrolla quando scade (`fsm.ts`); schede e pulsanti dell'intestazione allargano l'isola aperta se non ci stanno (`measureHeader`, `openWidth`). Allargamento provato nell'anteprima; colore e trascinamento da provare dal vivo.

### 12 ottobre 2026 — versione 0.7.3
- Unione in `main` e tag `v0.7.3`: limiti del piano chiesti ad Anthropic e mostrati nell'intestazione, tempo rimasto sui permessi, appunti rimessi in tutti i formati (voce sotto). README con novità e tabella delle versioni.

### 12 ottobre 2026 — piano da Anthropic, tempo sui permessi, appunti interi
- I limiti del piano arrivano anche usando solo l'app desktop di Claude: la card Consumo li chiede ad Anthropic con l'accesso di Claude Code (`ask_anthropic` in `usage.rs`; decisione del 9 ottobre cambiata con Edoardo, `docs/decisioni.md`), con la settimana Opus, e li mostra anche nell'intestazione dell'isola. Provato dal vivo (risposta vera) e nell'anteprima (scena `usage`).
- Le card del permesso e della domanda dicono quanto manca ai 108 s (scena `approval`). Copia della selezione e «Sostituisci» rimettono gli appunti in tutti i formati: provati dal vivo testo, file e immagine (test `clipboard_round_trip`).

### 11 ottobre 2026 — versione 0.7.2
- Unione in `main` e tag `v0.7.2`: il personaggio della chat trascinato su una finestra la allega come contesto, con la faccia che cambia mentre lo porti (voce sotto). README con novità e tabella delle versioni.

### 11 ottobre 2026 — il personaggio della chat allega una finestra
- Nella scheda Chat il personaggio si trascina su una finestra di un'altra app: al rilascio ne prende un'immagine (`PrintWindow`), con app e titolo, e la allega alla chat come contesto per tutti i motori (`window_drop.rs`, `ChatContext::Window` con `image`, `docs/strumenti.md`). Funzione di Coucou che mancava. Mentre lo porti il personaggio segue il puntatore in una finestra sua (`carry.rs`) e cambia faccia: sorpreso, contento sopra una finestra, cuori al rilascio. Provati nell'anteprima chip, ✕ e rilascio sull'isola (scene `chat&window`, `chat&pick`) e dal vivo la cattura nativa (test `live`); il gesto intero è da provare (`docs/prove-dal-vivo.md`).

### 11 ottobre 2026 — versione 0.7.1
- Unione in `main` e tag `v0.7.1`: 3CX con team, chat, segreteria, code, trasferimento e deviazione; cielo del Meteo grande dietro il personaggio; immagine di tutti i personaggi nel README (`dev/characters.html`). README con novità e tabella delle versioni.

### 11 ottobre 2026 — 3CX: team, chat, segreteria, code e trasferimento
- Con «Interno e password» la scheda 3CX ha Team (colleghi con lo stato in tempo reale, Chiama, Scrivi, Rispondi al suo posto), Chat (elenco, conversazione, invio, non letti, «sta scrivendo», avviso con suono e isola aperta), Segreteria (con trascrizione, «Ascolta» sul telefono), In coda / Fuori coda, Trasferisci e Devia. Protocollo ricavato dal web client del centralino di Edoardo (`myphone.rs`, `docs/integrazioni.md`). Provato con i test e nell'anteprima (scena `threecx`); dal vivo da provare.

### 11 ottobre 2026 — il cielo del Meteo in grande dietro il personaggio
- Sole, luna, nuvole, pioggia, neve e temporale sono circa il doppio e stanno dietro la testa, spostati a destra (`weather.ts`, `docs/architettura.md`). Gocce e fiocchi cadono solo sotto la nuvola, sole e luna più in basso perché i raggi non vengano tagliati, fulmine spostato fuori dal corpo. L'anteprima del personaggio mostra anche il cielo piccolo di prima, per confronto. Provato nell'anteprima e nella scena `meteo`.

### 11 ottobre 2026 — versione 0.7.0
- Unione in `main` e tag `v0.7.0`: Fiamma animata, Geco con bordo fine e sguardo fino all'orbita, Roccia, Magma e Pietra dal foglio personaggi, Foglia nuova (voci sotto). README con novità e tabella delle versioni.

### 11 ottobre 2026 — Roccia, Magma e Pietra dal foglio personaggi, Foglia nuova
- Dopo vari tentativi, Roccia, Magma e Pietra sono ricalcati dal foglio personaggi di Edoardo: contorno, occhi e zone di colore misurati sulle viste frontali e salvati come curve (`blobs.ts`, `docs/architettura.md`). Foglia (`leaf.ts`) ha la sagoma misurata sulla foglia di Edoardo, senza il ricciolo, e l'interno a sfumature continue. Contorni ammorbiditi e bordo fine. Confrontati affiancati all'originale e provati nell'anteprima con tutti gli stati.

### 11 ottobre 2026 — Geco: bordo più fine e sguardo fino all'orbita
- Contorno visibile circa la metà di prima. Guardando il mouse la pupilla va dalla posizione di riposo fino al bordo del globo dalla parte del mouse, in orizzontale e in verticale (`GAZE` in `gecko.ts`); prima ne seguiva solo il 35 % e restava quasi ferma. Provato nell'anteprima con lo sguardo simulato nelle quattro direzioni.

### 11 ottobre 2026 — la Fiamma si muove
- La Fiamma ondeggia e tremola di continuo: la punta si muove di più, la base resta ferma, gli strati interni seguono con un ritardo e le scintille salgono (`flame.ts`). Nuovo campo `animated` nel contratto dei personaggi: tiene vivo il ciclo a 30 fps solo a isola visibile (`engine.busy`; `docs/architettura.md`). Provato nell'anteprima; CPU a isola ritirata da verificare dal vivo.

### 11 ottobre 2026 — versione 0.6.9
- Unione in `main` e tag `v0.6.9`: sei nuovi personaggi, Geco, Fiamma, Magma, Pietra, Roccia e Foglia (voce sotto). README con novità, elenco dei personaggi e tabella delle versioni.

### 11 ottobre 2026 — nuovi personaggi: Geco, Fiamma e quattro gelatine
- `src/character/gecko.ts`: testa di geco con due cupole, grandi occhi ambrati e mento crema, ricalcata da un disegno di Edoardo (134×92 px) misurando contorno, occhi e macchie; in anteprima la differenza col disegno resta entro 1–2 px. Pupille che guardano dentro il globo, palpebra che scende nel battito, occhi chiusi sul verde, occhi dentro la scatola del rilascio file (`docs/architettura.md`). Provato in `dev/character-preview.html`, `upload-preview.html` e `greeting-preview.html`; dal vivo da provare.
- `src/character/flame.ts`: fiamma rossa con strati arancione e giallo, base scura, goccia e scintille, ricalcata allo stesso modo da un disegno ma con la faccia comune del motore.
- `src/character/blobs.ts`: Magma, Pietra, Roccia e Foglia, gelatine disegnate da zero nello stile di immagini di slime (poi rifatte con l'elmo, voce sopra).

### 11 ottobre 2026 — versione 0.6.8
- Unione in `main` e tag `v0.6.8`: menu sul testo selezionato con `Win+Alt+A` (azioni rapide con icone e cartelle), «Sostituisci» con anteprima, «Lavora su» nell'editor delle azioni, reazioni del personaggio, isola senza salti d'altezza (voci sotto). README con novità e tabella delle versioni.

### 11 ottobre 2026 — l'isola saltava scrivendo in «Continua»
- Sulla card «ha finito», con l'isola più alta della vista, ogni lettera faceva saltare il messaggio tra 150 e 267 px: `fitHeight` misurava il riquadro già allungato da `--extra-h`, e l'altezza tornava nel calcolo. Ora `measureFit` misura con `--extra-h` a 0; vale per tutte le viste (piano del permesso, modifiche, liste). Riprodotto e verificato con la scena `finished&islandHeight=440`.

### 11 ottobre 2026 — reazioni del personaggio
- Impostazioni → Notifiche → **Reazioni del personaggio**: per agente finito, in errore o al limite, e per ogni controllo o integrazione accesa (Rete, widget…) si sceglie «Si fa vedere e suona», «Cambia faccia, in silenzio» o «Resta tranquillo» (`settings.reactions`, nei profili; `docs/architettura.md`). Nato dal notebook con la rete instabile che faceva lamentare il personaggio. Logica provata nell'anteprima; dal vivo da provare.

### 11 ottobre 2026 — «Sostituisci» sul testo selezionato e menu con Win+Alt+A
- **Sostituisci con anteprima:** «Riscrivi», «Correggi», «Più formale»… riscrivono la selezione con il motore della chat (`rewrite_text`, una risposta a parte, fuori dalla cronologia) e mostrano prima e dopo (`src/views/rewrite.ts`). Con «Sostituisci» `context::replace` ricopia la selezione, incolla solo se è ancora la stessa, poi rimette gli appunti.
- **Menu sul testo selezionato** in qualunque app, browser compresi: `Win+Alt+A` copia la selezione e apre un menu nativo al mouse (`selection-menu.ts`, `tray::popup_entries`) con **solo le azioni rapide** sul testo selezionato, con le loro icone e le cartelle come sottomenu. Nell'editor «Lavora su» sceglie anche «lo sostituisce»; un pulsante crea quattro azioni di partenza. Anteprima provata (scena `rewrite`, Impostazioni); le app vere sono da provare dal vivo.

### 10 ottobre 2026 — versione 0.6.7
- Unione in `main` e tag `v0.6.7`: markdown e «Continua» sulla card «finito», «Chiedi a questa sessione», «Più tardi» sul permesso, «Sempre» di sessione, 📌 come finestra normale (voci sotto). README con novità e tabella delle versioni.

### 10 ottobre 2026 — 📌 «Tieni aperta» come finestra normale
- Con il 📌 l'isola aperta ha l'icona nella barra e in Alt+Tab, non è più sempre in primo piano, si riduce con un clic sull'icona; un permesso fa solo lampeggiare l'icona. Togliendo il 📌 o chiudendo torna com'era (`set_app_mode`, `flash_if_behind` in `island.rs`, `docs/architettura.md`). Compila e passa i test; il comportamento della finestra è da provare dal vivo.

### 10 ottobre 2026 — scatti dell'isola con il contenuto che scorre
- Aprendo l'isola o trascinandone l'angolo, una vista con barra di scorrimento faceva scattare l'altezza: il contenuto si reimpaginava a ogni fotogramma con la larghezza che si animava. Ora è impaginato subito alla larghezza finale (`--view-w`, `animateGeometry`; `docs/architettura.md`). Riprodotto nell'anteprima facendo avanzare i fotogrammi a mano: prima l'altezza misurata passava da 336 a 271 a metà apertura, ora resta 271.

### 10 ottobre 2026 — sessioni: «Continua», «Chiedi», card ripiegabile, «Sempre» di sessione
- **Card «finito»:** risposta in markdown e campo **«Continua»** (`session_reply.rs`): nel terminale scrive nella console della sessione (`easyisland-hook type`, provato con `cmd` e Python veri), in VS Code/Cursor precompila con il link dell'estensione, opencode lo riceve dal servizio.
- **«Chiedi a questa sessione»:** la chat interroga una copia in sola lettura (`--fork-session`, `session_ask` in `claude_cli.rs`); provato dal vivo con una mini-sessione.
- **Card del permesso ripiegabile** («Più tardi» o Esc) e **«Sempre» sempre presente**: senza proposta di Claude Code vale per la sessione e per ciò che si approva (`session_rule`, `docs/decisioni.md`). Anteprima: tutte le card provate; la console di Windows Terminal e VS Code sono da provare dal vivo.

### 10 ottobre 2026 — versione 0.6.6
- Unione in `main` e tag `v0.6.6`: saluto al centro, `Ctrl+Space` che chiude, Claude Code solo con i suoi hook, «Collega opencode», controlli dopo lo standby, passi della sessione (voci sotto). README con novità e tabella delle versioni.

### 10 ottobre 2026 — passi sovrapposti, controlli dopo lo standby
- **Card della sessione:** il passo completato (grigio) finiva una riga sotto, sopra quello in corso. Il testo grigio di ogni riga del ticker era assoluto senza `top` (`src/views/ticker.ts`); ora sta in alto e `.tick-text` è un blocco, così anche i puntini di troppo-lungo funzionano. Il passo con l'ultimo messaggio di Claude passa da `plainText` (ora in `src/core/markdown.ts`, come la card «ha finito»): niente `**`, corsivi, backtick né link in markdown.
- **Controlli e standby** (`widgets.rs`): un controllo che inizia a fallire si mostra solo se lo conferma un secondo controllo 15 s dopo. Dopo il risveglio (salto dell'orologio tra due giri dello scheduler) per 90 s i nuovi errori si riprovano soltanto; un controllo a cavallo dello standby si scarta. Vale per Rete e per ogni widget o integrazione-controllo.

### 10 ottobre 2026 — Claude Code facoltativo, saluto al centro, «Apri l'isola» chiude anche
- **Claude Code solo con i suoi hook:** senza hook installati niente card Claude Code. Con «Collega opencode» (prima «Segui opencode 2») la scheda Agenti parte da opencode «In attesa»; senza agenti la scheda non c'è. `hooksInstalled` lo scrivono solo `boot` e `hooks_apply` (il salvataggio delle Impostazioni non lo tocca più). Nell'anteprima del browser gli hook contano come installati (`?hooksInstalled=false` per provarne l'assenza).
- **Saluto all'avvio** al centro dello schermo di predefinito. In Posizione e aspetto: acceso/spento (`greeting`; spento, il personaggio compare al suo posto senza suono) e dove (`greetingPlace`: centro o dove sta il personaggio). La finestra va al centro con `set_expanded(…, place)` → `gate.open_place`, che vale solo per quell'apertura. Provato nell'anteprima; la finestra vera è da provare dal vivo.
- La scorciatoia «Apri l'isola» (`Ctrl+Space`) premuta con l'isola aperta la chiude (`onHotkey` in `island.ts`). Con una richiesta in attesa resta sulla card, come con Esc o il clic fuori (`collapse`).

### 9 ottobre 2026 — versione 0.6.5
- Unione in `main` e tag `v0.6.5`: cartella nella chat, menu col clic destro, saluto senza isola, `Ctrl+Space` sulla Panoramica, angoli dell'isola staccata (voci sotto). README con novità e tabella delle versioni.

### 9 ottobre 2026 — cartella nella chat, scorciatoia «Apri» sulla Panoramica
- **Cartella rilasciata sull'isola:** finiva nella sequenza del file («Rilascia», poi errore); ora i percorsi vanno nel campo della chat.
- **Scorciatoia «Apri l'isola»** (`Ctrl+Space`): apre la Panoramica invece di ⚡ o della chat; con una richiesta in attesa apre quella.
- **Personaggio lasciato su una cartella:** trascinando il personaggio (a riposo o compatto) su Esplora file o su un'icona del desktop, il percorso va nel campo della chat e il personaggio torna al suo posto (`folder_drop.rs`, `docs/strumenti.md`). Provata la ricerca su Esplora file vero (sfondo, barra degli indirizzi, righe); il desktop e il gesto intero sono da provare dal vivo.
- Feature `Win32_System_Variant` e `Win32_UI_Shell_Common` del crate `windows` già presente.

### 9 ottobre 2026 — saluto all'avvio senza isola
- Il saluto è solo il personaggio con alone e particelle, sul desktop: niente card scura, distintivo o mini personaggi (`Greeting.bare`, classe `greeting` sull'isola). Anteprima ripetuta: `/dev/greeting-preview.html`.

### 9 ottobre 2026 — menu col clic destro sul personaggio a riposo, angoli dell'isola staccata
- Clic destro sull'icona a riposo: lo stesso menu dell'area di notifica (Apri, Profilo, Riepilogo, Davanti al cliente, Impostazioni, Pausa, Esci) dove sta il cursore (`show_island_menu` in `lib.rs`, `tray::popup`). Le voci passano dallo stesso gestore del menu dell'area di notifica.
- La finestra a riposo non prende il fuoco (`WS_EX_NOACTIVATE`): per la durata del menu lo prende, sennò un clic fuori non lo chiude. Provato dal vivo il 9 ottobre.
- **Angoli:** l'isola aperta trascinata via dal bordo restava squadrata verso il bordo; ora `end_drag` restituisce lo spostamento (agganciato entro 16 px, riportato dentro lo schermo) e gli angoli si arrotondano. Mentre la si trascina, in ogni stato, è arrotondata tutta. Provato dal vivo.

### 9 ottobre 2026 — versione 0.6.4: Goccia predefinita, cronologia delle chat, isola grande, dove si apre
- **Goccia** è il personaggio predefinito (nuove installazioni; chi ne aveva scelto uno lo tiene). README con schermate nuove (`node scripts/screenshots.mjs`, aggiunte `chat-history`, `agenti`, `recap`), sezione Novità e tabella delle versioni.
- **Cronologia delle chat** (`chat_log.rs`, orologio in alto nella chat): fino a 100 conversazioni in `chats.json`, riaperte sul loro motore. Claude Code e opencode ricevono la conversazione di prima come testo. Si spegne e si cancella in Impostazioni → Chat.
- **Isola fino ai bordi dello schermo:** la finestra non è più fissa a 720×560 ma segue la misura scelta (`set_panel_size`, limiti da `panel_limits`).
- **«L'isola si apre»** (Posizione e aspetto): dove sta il personaggio, oppure in alto, al centro o in basso nello schermo (`islandPlace`). Provato nell'anteprima; la finestra vera si sposta solo nell'app.
- Testi rimasti in italiano tradotti (motore «abbonamento», «Pannello aperto», widget, Vassoio, errori degli hook). Il controllo delle traduzioni saltava il resto di un file Rust dopo il primo `#[cfg(test)]`.

### 9 ottobre 2026 — interfaccia in inglese, Ctrl+Space
- **Lingua** (Generale → Lingua: come Windows, italiano, inglese): 1.312 testi in `src/i18n/en.json`, condiviso da isola, impostazioni e Rust (menu, card delle integrazioni, errori). La chat risponde nella lingua scelta. Il cambio vale dal riavvio, offerto con «Riavvia ora». `npm run build` controlla che ogni testo abbia l'inglese. Provata nell'anteprima con `?lang=en`.
- **`Ctrl+Space` apre l'isola** di predefinito (schema 6: chi aveva ancora `Ctrl+Alt+Shift+M` passa a `Ctrl+Space`; una scorciatoia scelta a mano resta).

### 9 ottobre 2026 — prezzi dei modelli, limiti del piano, riepilogo settimanale
- **Modelli di opencode e OpenRouter:** «Carica modelli» dice gratuito, locale o a pagamento (dollari per milione di token), con «solo gratuiti» e il prezzo sotto il campo. opencode lo legge da `cost` di `/api/model`, OpenRouter da `pricing`.
- **Limiti del piano (Pro / Max)** nella card Consumo, presi da Coucou: il relay diventa la `statusLine` di Claude Code (`easyisland-hook statusline`), passa all'app solo `rate_limits` ed esegue la status line di prima, salvata in `statusline-previous.json`. Avviso dall'80 %.
- **Riepilogo settimanale** (`recap.rs`, `src/island/recap.ts`, preso da Coucou): il lunedì dalle 8 la settimana prima degli agenti; anche dal menu dell'area di notifica e da Impostazioni → Agenti. Prova: `/?scene=recap`. Manca l'immagine da condividere.

### 9 ottobre 2026 — versione 0.6.2: ricerca, Vassoio, azioni senza selezione
- **Barra di ricerca** in fondo all'isola aperta (`src/views/search.ts`, `start_apps.rs`): integrazioni, sessioni, azioni ⚡ e programmi del menu Start, anche dello Store. Si spegne in Posizione e aspetto. Provata nell'anteprima; i programmi veri solo nell'app installata.
- **Vassoio:** la puntina fissa un file, che resta dopo il riavvio e con «Svuota» (`inbox-kept.json`).
- **Cielo del Meteo dopo un avvio:** il primo giro dei controlli parte con l'app, spesso prima che l'isola ascolti `widget-update`, e il Meteo (ogni 15 min) restava senza cielo fino al giro dopo. Ora l'isola chiede gli ultimi risultati quando è pronta (`widget_results`, `catchUpWidgets`).
- **Fuoco nella barra di ricerca** quando apri tu l'isola; non per gli avvisi.
- **Azioni ⚡:** «Chiedi a Claude» ora è «Chiedi alla chat». Senza selezione o con appunti vuoti l'azione apre la chat con la domanda già scritta, invece di «Nessun testo selezionato in Browser».

### 9 ottobre 2026 — fine della risposta da un altro programma
- La card «finito» compariva solo se nell'isola era in primo piano la scheda della sessione: con un'altra scheda c'era solo il segno sulla pillola (il `Stop` arrivava, si vede nel log). Ora compare sempre, tranne quando in primo piano c'è l'app della sessione stessa (Claude, opencode, terminale, VS Code). Provato nell'anteprima (`/?scene=agenti`) con Claude Code (terminale e app Claude) e opencode, simulando il programma in primo piano. Da provare dal vivo.

### 8 ottobre 2026 — cielo del Meteo sul personaggio
- Le «gocce che salgono» erano il sudore dello stato `ratelimit`, che il Meteo usava per la pioggia probabile. Ora il sudore cade lungo la testa.
- Il Meteo manda il tipo di cielo (`sky_kind` in `probes.rs`). Il personaggio lo porta sopra la testa (`character/weather.ts`) sulla pillola Meteo e, con «Cielo sul personaggio: anche quando è inattivo», da inattivo. Prova: `/?scene=meteo`, provato dal vivo il 9 ottobre.
- Nelle pillole e nella Panoramica, Meteo, Appunti, Musica e Consumo mostrano l'icona della loro scheda al posto del pallino.
- Appunti lunghi allargavano la card oltre l'isola quando era da sola (`.overview.solo > .left` senza `min-width: 0`). Ora si troncano con i puntini.

### 8 ottobre 2026 — domande di opencode nell'isola
- «EasyIsland dice fallito»: il modello aveva chiamato `question` con argomenti sbagliati, poi ha riprovato e opencode aspettava la risposta, invisibile nell'isola.
- Ora le domande di opencode 2 (form) sono la card «ask» e si risponde dall'isola; lo step di errore dice strumento e motivo. Aperta: la prova dal vivo.

### 8 ottobre 2026 — scena con due agenti
- `/?scene=agenti` in `dev/scenes.ts`: Claude Code e opencode (eventi come da `opencode_agent.rs`) nella scheda Agenti, con la barra dei pulsanti. `&claude` seleziona Claude Code. L'isola resta fissata.

### 8 ottobre 2026 — documentazione divisa in `docs/`
- `CLAUDE.md` diventa un indice con le regole. I dettagli sono in `docs/`. L'HANDOFF tiene solo lo stato. Archivio e registro vecchio sono in `docs/archivio/`.
- Tolto `OPTIMIZATIONS.md`: le sue segnalazioni (panici, rebuild per frame) non erano vere nel codice e la CPU non è un problema; le due pulizie reali sono in `docs/idee.md`.

### 8 ottobre 2026 — scheda Agenti per tutti gli agenti
- Gli eventi di opencode arrivavano, ma la scheda Agenti era legata a Claude: ora vale per ogni agente, con la barra dei pulsanti e «In attesa».
- «Apri opencode» porta a Desktop o al terminale, mai a VS Code. Ogni evento di opencode è nel log.
- Aperta: la prova dal vivo.

### 8 ottobre 2026 — «Claude e opencode non funzionano»
- Claude: il login di Claude Code su questo PC è scaduto; la chat ora lo spiega.
- opencode: mancava il modello salvato. Ora si salva mentre si scrive e un avviso lo segnala. Le sessioni di EasyIsland si cancellano da sole.

### 8 ottobre 2026 — opencode 2: motore della chat e agente dal servizio
- `opencode.rs` (server privato, permessi nell'isola) e `opencode_agent.rs` (segue il servizio in background). Il plugin resta solo per la 1.x. Dettagli in `docs/chat.md` e `docs/agenti.md`.

### 8 ottobre 2026 — versione 0.6.0
- Correzioni di layout, scheda attiva sulla ⌂, Azioni rapide (bozze con Salva/Annulla, ordine delle cartelle, «Programma» con ShellExecute), plugin di opencode 1.x.

### 8 ottobre 2026 — Impostazioni riordinate e revisione
- **«Agenti e chat» diviso in due pagine.** **Chat** (`claudeChatSection`): «Predefinito» con i soli nomi dei motori e una riga che dice cos'è quello scelto (`ENGINE_HINTS`), poi solo le impostazioni di quel motore; la guida a Claude Code compare solo se manca; i **Connettori** (`connectorsBlock`) stanno dentro il blocco dell'abbonamento Claude, l'unico che li usa. **Agenti** (`agentsSection`, `agentRow`, id di pagina ancora `claude`): una riga per agente con stato («Collegato», «Da aggiornare»…), una frase e un pulsante; il relay una volta sola in cima; l'anteprima con il diff si apre sotto la riga; opencode ha sulla stessa riga «Segui opencode 2» e il plugin 1.x; «Scheda nell'isola» in una sezione a parte. Corretto il testo di opencode che mostrava `.configopencodeplugins` (barre perse). Rimandi a «Agenti e chat» aggiornati (messaggi di `claude_cli.rs`, README).
- **Revisione:** il server privato di opencode ora si ferma con tutto l'albero dei processi (`actions::kill_tree`, anche le shell aperte), all'uscita anche senza il lock (`SERVER_PID`); il timer d'inattività di un server vecchio non tocca quello nuovo (`generation`); se opencode non conosce più la sessione della chat se ne apre una nuova e si riprova una volta (`SESSION_GONE`); passi `execute` e `skill` con un nome italiano; l'agente opencode accorcia le stringhe a 2.000 caratteri come il relay; «Programma» usa `ShellExecuteExW` con `SEE_MASK_FLAG_NO_UI` (un nome sbagliato è un errore nell'isola, non una finestra di Windows). Test dal vivo ripassati, nessun opencode orfano dopo `shutdown`.
- Schermate `settings*.png` e `drop.png` rifatte (`scripts/screenshots.mjs`; l'errore EPERM finale è solo la pulizia della cartella temporanea di Edge).

### 8 ottobre 2026 — versione 0.6.0: opencode e correzioni dalla prova
- **Layout:** la griglia della Panoramica e quella delle pillole usano `minmax(0, 1fr)` e il nome si tronca con i puntini (un titolo di canzone lungo allargava la colonna oltre l'isola); l'etichetta delle pillole ha un margine simmetrico di 32 px, quindi non passa più sotto il mini personaggio; la bolla dei messaggi in chat va a capo anche su un percorso o un link senza spazi (`overflow-wrap: anywhere`). Scene di prova: `?scene=clipboard&long`, `?scene=media&long&summary`, `?scene=chat&long`.
- **Scheda attiva sulla ⌂:** la scheda dell'ultima integrazione aperta restava accesa insieme alla casa (in `buildHeader` mancava `!showsSummary()`).
- **Azioni rapide (Impostazioni):** ogni modifica resta una bozza (`drafts` in `actionsSection`) con bordo ambra e Salva / Annulla; una nuova azione esiste solo come bozza finché non la salvi («Scarta»). Spostare ed eliminare valgono subito, come l'icona della cartella. **Ordine delle cartelle:** riga con ‹ › che scambia i gruppi di azioni delle due cartelle nella lista (nessun campo nuovo nelle impostazioni: la ⚡ ordina le cartelle per prima azione).
- **«Programma» che non partiva:** `open_app` (`actions.rs`) toglie le virgolette («Copia come percorso»), espande `%VARIABILI%` e, se CreateProcess fallisce, usa ShellExecute (App Paths: chrome, winword…; `shell:`/`ms-settings:`; richiesta di elevazione per regedit e simili).
- **«Nessun testo selezionato in Browser»:** le azioni rapide dell'utente su «Testo selezionato» non usano più l'etichetta della regola di contesto: messaggi ed etichetta valgono per qualsiasi app (i suggerimenti ⚡ la tengono).
- **opencode** come agente: plugin `~/.config/opencode/plugins/easyisland.js` (sorgente `src-tauri/src/opencode-plugin.js`, `Target::OpenCode` in `hooks.rs`, con backup, diff e conferma; un file con lo stesso nome non di EasyIsland non viene toccato), traduzione in `agents.rs` (`opencode`): eventi, nomi degli strumenti e argomenti camelCase; `permission.asked` → PermissionRequest con «Sempre» sui pattern `always` di opencode (sessione). Il plugin non aspetta mai negli hook; per un permesso aspetta l'isola in parallelo e risponde al server di opencode; se rispondi in opencode (`permission.replied`) chiude il relay. Provato con un relay finto e un client finto; con opencode vero ancora no.
- Versione 0.6.0 su `claude/sviluppo`, installata su questo PC. Unione in `main` e tag da fare con la conferma di Edoardo. Rimandati: personaggi e multilingua.

### 8 ottobre 2026 — segnalazioni dalla prova
- Il tag `v0.5.9` era già pubblicato (su `origin/main`); il `main` locale era fermo alla 0.5.8.
- In sezione 4 le segnalazioni di Edoardo dalla prova (layout, scheda attiva, azioni rapide, funzioni nuove, richieste da decidere).
- Aperti: tutte le segnalazioni di layout e delle azioni, nessuna toccata nel codice.

### 7 ottobre 2026 — opencode studiato, scheda Agenti
- Piano per opencode (motore della chat con strumenti + permessi nell'isola, poi agente) in sezione 4, con le prove fatte sul server di opencode.
- La scheda «Claude Code» diventa **Agenti** (icona del terminale `ICONS.terminal`, di serie): potrebbe servire anche solo per opencode. In Impostazioni → Claude → «Scheda nell'isola»: icona del terminale, logo di Claude (`@logo`), nome «Agenti» (`@name`) o emoji.
- Tag `v0.5.9` non creato da qui: il proxy dell'ambiente rifiuta l'invio dei tag; va creato da Edoardo (`git tag -a v0.5.9 origin/main` + push, o una release su GitHub).

### 7 ottobre 2026 — versione 0.5.9
- README aggiornato (Panoramica, scheda Claude Code, larghezza/altezza, schermi, Vassoio, cartelle delle azioni, ciao al passaggio) e schermate rifatte con `scripts/screenshots.mjs` (qui con Chromium su Linux: i caratteri possono differire leggermente da Edge).
- Versione 0.5.9 in `package.json`, `Cargo.toml`, `tauri.conf.json`, lock; unita in `main`. Rust non compilato in questa sessione: la CI su Windows è il primo controllo.

### 6 ottobre 2026 — correzioni dalla prova di Edoardo
- **EasyTech** prende il colore del tema e quello dell'integrazione in primo piano (`wearsIntegrationColor: true`); senza, resta il logo.
- **Panoramica (⌂)** = riepilogo di tutte le integrazioni (`State.summary`, `renderSummary` in `views.ts`; clic su una riga → la sua card; le righe si riordinano trascinandole, stesso ordine delle pillole `pillOrder`, bloccabile con `lockOrder`). **Claude Code** ha una scheda fissa sua (`tab:claude`) e non è più una pillola (aspetto: icona ✳ di serie, nome o emoji in Impostazioni → Claude → "Scheda nell'isola", salvato in `integrationTabIcons.integration_claude`, `@name` = nome); "VS Code" rinominato "Claude Code" ovunque.
- **Schermi secondari:** trascinando il personaggio su un altro schermo `screen` diventa `monitor:<nome>` (`island::screen_for_drop`, `end_drag`); torna al principale se lo schermo manca. Trascinamento ancorato al cursore in pixel fisici (`drag_grab` in `PollGate`, `drag_island`): sommare i delta della pagina faceva scivolare il personaggio via dal cursore tra schermi con scala diversa. Al cambio di scala (`watchScale` in `island.ts`, `matchMedia resolution`) le tele si ridisegnano e, finito il trascinamento, `reposition` ridimensiona la finestra: prima serviva aprire e chiudere l'isola.
- **3CX:** Recenti/Perse hanno un titolo con ✕, e lo stesso link richiude l'elenco.
- **«Apri»:** destinazioni per PC (Gestione attività), Sicurezza, Rete, Appunti, Meteo, Outlook, 3CX (`open_integration` in `lib.rs`, solo bersagli fissi); dove non c'è nulla da aprire il pulsante non compare (`canOpen`).
- **«Annulla» su un file rilasciato** ora annulla davvero: toglie la copia dal vassoio e torna indietro (`cancelDrop`, `dropSeq` per la copia che arriva dopo).
- **Vassoio:** pulsante «Vassoio» su «Cosa vuoi farne?» (canvas e vista DOM: il file resta, si apre il vassoio); pulsante griglia/elenco (ricordato in `localStorage`).
- **Larghezza e altezza dell'isola aperta** (lo zoom della prima versione è stato tolto, non era richiesto): `islandWidth` (560–704 px, di serie 640) e `islandHeight` (altezza minima, 0 = quella di ogni vista), del PC. Si trascina l'angolo libero dell'isola aperta (`wireResize`, `#island-resize`; doppio clic = predefinite) o si regolano in Impostazioni → Posizione. Saluto e sequenza del file restano alla loro misura (`FIXED_SIZE_VIEWS`). Il contenuto si adatta: `--extra-h` (altezza in più rispetto a quella naturale della vista) allunga i `max-height` delle liste (3CX, Appunti, Vassoio, ZIP, diff, piano, domande, dettagli), `--extra-w` allarga la card sinistra della panoramica; nuove liste a scorrimento vanno scritte con `calc(Npx + var(--extra-h, 0px))`. Il limite è la finestra 720×560 (`PANEL_W/H`): per andare oltre va ingrandita anche in Rust.
- **Loghi dei marchi** (3CX, Claude, GitHub, n8n, Notion, Outlook, Resend, Stripe, Vercel, Zammad): copiati da `brand/` in `src/views/brands.ts` come SVG nel codice (`scripts/gen-brands.mjs`, viewBox ritagliati, nero → `currentColor`); l'app non legge mai `brand/`. Usati da `brandOrDot` nelle intestazioni delle card, nelle schede, nella Panoramica e come icona della scheda Claude Code, e a destra nelle pillole. Le schede in alto possono mostrare solo il logo: "Scheda in alto, con il logo" (`integrationTabIcons[id] = "@logo"`).
- **Colori del personaggio sulla Panoramica:** prima restava col colore e lo stato dell'ultima integrazione aperta (es. 3CX blu e "inattivo" mentre Claude lavorava). Ora sulla ⌂ (`State.characterTask` = null) tiene il colore del tema e mostra lo stato più urgente di tutte (`URGENCY` in `state.ts`: permesso > domanda > errore > limite > lavoro > … > riposo).
- **Ciao al passaggio del mouse** sul personaggio a riposo: balzo verso di te, occhi felici, una mano alzata con un piccolo dondolio (`BotEngine.hello()`, `waveCalm`; diverso dal saluto d'avvio che sventola e suona). Al passaggio l'icona a riposo lascia subito il posto alla vista compatta (fsm hidden → petit), quindi il ciao lo fa il personaggio compatto: `hoverHello()` in `island.ts` (icona, striscia, isola compatta; una volta ogni 1,5 s, guarda il cursore intanto). Prima versione rotta: animava l'icona a riposo, già nascosta.
- **Cartelle nelle Azioni rapide:** campo «Cartella» su ogni azione (`QuickAction.folder` = "i:<icona> Nome", o "🖥 Nome", o "Nome"; `folderLook`/`folderValue` in `state.ts`; l'icona si sceglie dalla stessa griglia delle azioni e vale per tutte le azioni con quel nome; raggruppate per nome); nella scheda ⚡ prima le cartelle (bordo tratteggiato, numero di azioni), poi le azioni sciolte; dentro una cartella ‹ per tornare. Oltre 8 azioni compare «Cerca un'azione» (tutte, cartelle comprese; Invio esegue la prima, Esc svuota). Le azioni sui file rilasciati non hanno cartella.
- Aperti: prova dal vivo di schermi secondari, Start, ridimensionamento.

### 6 ottobre 2026 — handoff ridotto
- `HANDOFF.md` ridotto al minimo per riprendere il lavoro; la versione completa (roadmap 6.1–6.6, analisi 3CX, idee del 2 ottobre, registro dal 1° al 6 ottobre) era in `HANDOFF-archivio.md` (ora `docs/archivio/HANDOFF-fino-al-6-ottobre.md`), non più aggiornata.

### 15/11 — Versione 1.0.48
Uniti in `main` ricerca per significato sul PC (Potion), risposte dalla memoria senza motore, `chiedi`, voti 👍/👎, «Solo EasyIsland», suggerimenti dalla memoria, isola rimisurata, bollino «Attenzione». Smoke completo «nessun errore» (91 prove), test Rust 560 + 38.

### 15/11 — Modello sul PC: LLM dentro EasyIsland sulla scheda grafica (ramo `claude/llm-interno`)
Edoardo: un LLM interno, mai Ollama, sulla GPU con controllo di compatibilità, scelta e consiglio del modello, per la chat, la Modalità terminale e accanto a Potion. Ripreso `local_model.rs` dal ramo del 27/10 (llama.cpp b11928 Vulkan, catalogo con impronte) e aggiunti DXGI e `--list-devices`, consiglio per memoria e velocità, `-ngl 99`/`-ub`, «Prova la velocità», `compose` con i controlli `faithful`/`useful`, opencode con provider `easyisland`. Trovati dal vivo: download doppio che mescolava il file (ora `.part` esclusivo e misura controllata), 0.8B inutile per comporre, 4B lento sulle integrate, lettura lenta con `-ub 512`.
