//! EasyIsland's tools for the chat engines, in one place: the MCP server of
//! the relay (`hook/src/mcp.rs`) offers them, and the app gives the same list
//! to the engine that calls the Anthropic API itself (`src-tauri/src/claude.rs`
//! includes this file with `#[path]`). Only serde_json here.

use serde_json::{json, Value};

/// Tools that change something the user can take back (`src-tauri/src/permits.rs`):
/// after «Consenti sempre» on their card they run without asking, and each call
/// goes in «Cosa ho fatto» with Annulla. Everything else that is not read-only
/// asks every time (sending, deleting, opening, running, settings).
#[allow(dead_code)]
pub const REVERSIBLE: &[&str] = &["notion_add_row", "notion_update_row", "todo_add", "todo_update", "add_to_tray", "move_to_work_folder"];

/// (name, description, input schema, read-only)
pub fn tools() -> Vec<(&'static str, &'static str, Value, bool)> {
    let none = json!({ "type": "object", "properties": {} });
    vec![
        (
            "get_foreground_app",
            "L'app che l'utente sta usando adesso (eseguibile e titolo della finestra).",
            none.clone(),
            true,
        ),
        (
            "list_status",
            "Lo stato attuale delle integrazioni e dei widget di EasyIsland: PC (disco, memoria, batteria), sicurezza, rete, meteo, Outlook (mail non lette, appuntamenti), ticket Zammad e i controlli dell'utente (siti, server, certificati…). Ogni voce ha livello (ok/warn/error), riassunto e dettagli.",
            none.clone(),
            true,
        ),
        (
            "list_quick_actions",
            "Le azioni rapide che l'utente ha creato in EasyIsland (link, programmi, script, domande a Claude), con id, nome, tipo e a cosa servono. Si eseguono con run_quick_action.",
            none.clone(),
            true,
        ),
        (
            "run_quick_action",
            "Esegue un'azione rapida dell'utente per id (vedi list_quick_actions). Link e programmi si aprono; gli script girano nascosti e ne torna l'output, ma uno script con conferma (tutti quelli creati dalla chat) si apre nell'isola, parte solo con «Esegui» dell'utente e l'output non torna. Le azioni di tipo domanda a Claude non si possono eseguire da qui.",
            json!({ "type": "object", "properties": { "id": { "type": "string", "description": "id dell'azione" } }, "required": ["id"] }),
            false,
        ),
        (
            "quick_action_create",
            "Crea un'azione rapida nel profilo attivo di EasyIsland. name; icon e color facoltativi; kind: url (target: il link), app (target: programma, cartella o file; args), script (script: i comandi; shell: powershell o cmd), prompt (prompt: la domanda alla chat), keys (keys: i tasti da inviare al programma in primo piano). Usalo solo se l'utente lo chiede. Uno script creato qui mostra sempre i comandi e aspetta «Esegui» prima di partire. Lanciato da un pulsante di un'integrazione personale, uno script trova i dati della scheda in un file JSON indicato dalla variabile d'ambiente EASYISLAND_SCHEDA. Nel file JSON il testo è UTF-8: in PowerShell leggilo con Get-Content -Raw -Encoding UTF8 $env:EASYISLAND_SCHEDA | ConvertFrom-Json, altrimenti le lettere accentate si rovinano. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "name": { "type": "string" },
                "icon": { "type": "string" },
                "color": { "type": "string" },
                "kind": { "type": "string", "enum": ["url", "app", "script", "prompt", "keys"] },
                "target": { "type": "string" },
                "args": { "type": "string" },
                "script": { "type": "string" },
                "shell": { "type": "string", "enum": ["powershell", "cmd"] },
                "prompt": { "type": "string" },
                "keys": { "type": "string" }
            }, "required": ["name", "kind"] }),
            false,
        ),
        (
            "quick_action_update",
            "Cambia un'azione rapida del profilo attivo: id (vedi list_quick_actions) e solo ciò che cambia, con gli stessi campi di quick_action_create. Se cambiano i comandi di uno script, torna a chiedere conferma prima di partire. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "name": { "type": "string" },
                "icon": { "type": "string" },
                "color": { "type": "string" },
                "kind": { "type": "string", "enum": ["url", "app", "script", "prompt", "keys"] },
                "target": { "type": "string" },
                "args": { "type": "string" },
                "script": { "type": "string" },
                "shell": { "type": "string", "enum": ["powershell", "cmd"] },
                "prompt": { "type": "string" },
                "keys": { "type": "string" }
            }, "required": ["id"] }),
            false,
        ),
        (
            "quick_action_delete",
            "Elimina un'azione rapida del profilo attivo, per id (vedi list_quick_actions). Solo se l'utente lo chiede. L'utente conferma.",
            json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
            false,
        ),
        (
            "open_app",
            "Apre un programma, una cartella o un file sul PC dell'utente. target: nome o percorso (es. \"outlook\", \"notepad\", \"C:\\\\Users\\\\nome\\\\Documents\", \"mstsc\"); args: argomenti facoltativi (es. \"/v:server01\").",
            json!({ "type": "object", "properties": {
                "target": { "type": "string" },
                "args": { "type": "string" }
            }, "required": ["target"] }),
            false,
        ),
        (
            "chat_start",
            "Propone all'utente di far partire un lavoro a parte in una nuova conversazione della chat di EasyIsland, che va avanti da sola accanto a questa (come le sessioni separate di Claude Desktop): per un compito indipendente, lungo o fuori tema rispetto a quello che si sta facendo. title: nome breve; prompt: le istruzioni complete, comprensibili senza questa conversazione (file, cartella, cosa deve risultare); folder: cartella del progetto, facoltativa. Parte solo se l'utente consente.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "prompt": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["title", "prompt"] }),
            false,
        ),
        (
            "open_url",
            "Apre un indirizzo web (http o https) nel browser predefinito.",
            json!({ "type": "object", "properties": { "url": { "type": "string" } }, "required": ["url"] }),
            false,
        ),
        (
            "rdm_search",
            "Cerca tra le connessioni di Remote Desktop Manager dell'utente e, se è collegato, in Devolutions Cloud (cartelle dei clienti, connessioni, credenziali e liste password): nome, cartella, host, tipo, utente e id. Mai password. query: parole (cliente, server, IP). Per aprirne una usa rdm_open con l'id.",
            json!({ "type": "object", "properties": { "query": { "type": "string" } }, "required": ["query"] }),
            true,
        ),
        (
            "ticket_search",
            "Cerca nei ticket di Zammad dell'utente, anche chiusi, con il collegamento di EasyIsland (non serve aprire Zammad nell'Anteprima). customer: nome, email o azienda del cliente = tutti i suoi ticket, aperti e chiusi, dal più recente; query: numero o parole del titolo. Ogni riga: numero, titolo, cliente, stato, data, id e link. Per i messaggi usa ticket_read.",
            json!({ "type": "object", "properties": {
                "customer": { "type": "string" },
                "query": { "type": "string" },
                "max": { "type": "integer" }
            } }),
            true,
        ),
        (
            "ticket_read",
            "Legge un ticket di Zammad con tutti i messaggi e le note interne, dal più vecchio: come è stato risolto. id: il numero alla fine del link …/#ticket/zoom/ID (da ticket_search), oppure number: il numero del ticket.",
            json!({ "type": "object", "properties": {
                "id": { "type": "integer" },
                "number": { "type": "string" }
            } }),
            true,
        ),
        (
            "rdm_open",
            "Apre in Remote Desktop Manager una connessione trovata con rdm_search (RDP, SSH, web…). id: l'id della connessione.",
            json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
            false,
        ),
        (
            "dvc_vaults",
            "Devolutions Cloud (vault di RDM collegati a EasyIsland con un'Application identity): elenca i vault; * indica quello usato quando non ne indichi uno. Mai password.",
            none.clone(),
            true,
        ),
        (
            "dvc_entries",
            "Devolutions Cloud: elenca le voci (nome, tipo, cartella, host, utente, id), mai password. path: cartella come in RDM (es. Easytech\\\\CLIENTE); recurse: anche sottocartelle; name: filtro con * e ?; type: Credential, PasswordList, Group, RDPConfigured, SSHShell…; vault: nome o id se ce n'è più d'uno; refresh: rilegge i vault prima (più lento). Se non sei sicuro del percorso cerca la cartella con type=Group e name.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" }, "recurse": { "type": "boolean" }, "name": { "type": "string" },
                "type": { "type": "string" }, "vault": { "type": "string" }, "refresh": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "dvc_folder_id",
            "Devolutions Cloud: l'id di una cartella dal percorso completo (es. Easytech\\\\FARMACIATERNI\\\\COMUNALE1).",
            json!({ "type": "object", "properties": { "path": { "type": "string" }, "vault": { "type": "string" } }, "required": ["path"] }),
            true,
        ),
        (
            "dvc_show",
            "Devolutions Cloud: i dettagli di una voce per id (utente, dominio, host, descrizione, tipo); della password solo la lunghezza. Per una Password List anche le righe.",
            json!({ "type": "object", "properties": { "id": { "type": "string" }, "vault": { "type": "string" } }, "required": ["id"] }),
            true,
        ),
        (
            "dvc_password_list_preview",
            "Devolutions Cloud, anteprima senza scrivere: cosa creerebbe dvc_new_password_list (righe con nome e utente, nome già usato). Stessi parametri di dvc_new_password_list. Usala prima di creare e mostra l'anteprima all'utente.",
            json!({ "type": "object", "properties": {
                "folder_path": { "type": "string" }, "name": { "type": "string" },
                "source_ids": { "type": "array", "items": { "type": "string" } }, "source_folder": { "type": "string" },
                "recurse": { "type": "boolean" }, "vault": { "type": "string" }
            }, "required": ["folder_path"] }),
            true,
        ),
        (
            "dvc_new_password_list",
            "Devolutions Cloud: crea in folder_path una voce Password List (name, predefinito «Lista Password») copiando utente, password, dominio, host e descrizione dalle credenziali sorgenti: source_ids (id) oppure source_folder (tutte le credenziali di una cartella, recurse per le sottocartelle). Le password le copia EasyIsland senza mostrarle; poi rilegge e verifica riga per riga. Le sorgenti restano dove sono. Prima fai vedere l'anteprima (dvc_password_list_preview).",
            json!({ "type": "object", "properties": {
                "folder_path": { "type": "string" }, "name": { "type": "string" },
                "source_ids": { "type": "array", "items": { "type": "string" } }, "source_folder": { "type": "string" },
                "recurse": { "type": "boolean" }, "vault": { "type": "string" }
            }, "required": ["folder_path"] }),
            false,
        ),
        (
            "dvc_new_credential",
            "Devolutions Cloud: crea una credenziale semplice in folder_path (name, user_name, domain, description). La password NON va mai scritta in chat né passata qui: con ask_password=true (predefinito) EasyIsland apre una finestra di Windows dove l'utente la scrive due volte, poi la salva e verifica. ask_password=false: credenziale senza password.",
            json!({ "type": "object", "properties": {
                "folder_path": { "type": "string" }, "name": { "type": "string" }, "user_name": { "type": "string" },
                "domain": { "type": "string" }, "description": { "type": "string" }, "ask_password": { "type": "boolean" },
                "vault": { "type": "string" }
            }, "required": ["folder_path", "name"] }),
            false,
        ),
        (
            "dvc_entry_preview",
            "Devolutions Cloud, anteprima senza scrivere: cosa creerebbe dvc_new_entry (stessi parametri), con i controlli su cartella, nome già usato e campi. Usala prima di creare e mostra l'anteprima all'utente.",
            json!({ "type": "object", "properties": {
                "kind": { "type": "string", "enum": ["otp", "code", "email", "wifi", "asset", "rdp", "ssh", "web"] },
                "folder_path": { "type": "string" }, "name": { "type": "string" },
                "host": { "type": "string", "description": "rdp/ssh: nome o IP del computer; web: indirizzo del sito" },
                "port": { "type": "string" }, "user_name": { "type": "string" }, "domain": { "type": "string" },
                "credential_id": { "type": "string", "description": "rdp/ssh/web: id di una credenziale da usare al posto di utente e password propri" },
                "email": { "type": "string" }, "server": { "type": "string" }, "network": { "type": "string" },
                "account": { "type": "string" }, "service": { "type": "string" },
                "description": { "type": "string" }, "ask_secret": { "type": "boolean" }, "vault": { "type": "string" }
            }, "required": ["kind", "folder_path", "name"] }),
            true,
        ),
        (
            "dvc_new_entry",
            "Devolutions Cloud: crea in folder_path una voce di un altro tipo. kind: otp (account, service; la chiave segreta o il collegamento otpauth:// del QR lo incolla l'utente in una finestra di Windows), code (codice di accesso, chiesto nella finestra), email (email, server, user_name), wifi (network), asset (risorsa IT: nome e descrizione), rdp e ssh (host, port, user_name, domain), web (host = indirizzo, user_name). Per rdp/ssh/web/email/wifi la password con ask_secret=true (finestra di Windows) oppure credential_id per usare una credenziale esistente. Segreti, chiavi OTP e codici MAI in chat né nei parametri. Le note sicure solo dalla scheda (il testo non passa dalla chat). EasyIsland rilegge e verifica; di un OTP chiede un codice di prova. Prima fai vedere l'anteprima (dvc_entry_preview).",
            json!({ "type": "object", "properties": {
                "kind": { "type": "string", "enum": ["otp", "code", "email", "wifi", "asset", "rdp", "ssh", "web"] },
                "folder_path": { "type": "string" }, "name": { "type": "string" },
                "host": { "type": "string", "description": "rdp/ssh: nome o IP del computer; web: indirizzo del sito" },
                "port": { "type": "string" }, "user_name": { "type": "string" }, "domain": { "type": "string" },
                "credential_id": { "type": "string", "description": "rdp/ssh/web: id di una credenziale da usare al posto di utente e password propri" },
                "email": { "type": "string" }, "server": { "type": "string" }, "network": { "type": "string" },
                "account": { "type": "string" }, "service": { "type": "string" },
                "description": { "type": "string" }, "ask_secret": { "type": "boolean" }, "vault": { "type": "string" }
            }, "required": ["kind", "folder_path", "name"] }),
            false,
        ),
        (
            "read_clipboard",
            "Legge il testo attualmente negli appunti dell'utente.",
            none.clone(),
            false,
        ),
        (
            "write_clipboard",
            "Mette un testo negli appunti dell'utente, pronto da incollare.",
            json!({ "type": "object", "properties": { "text": { "type": "string" } }, "required": ["text"] }),
            false,
        ),
        (
            "show_notice",
            "Mostra un breve avviso nell'isola di EasyIsland. level: info, ok, warn o error.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "text": { "type": "string" },
                "level": { "type": "string", "enum": ["info", "ok", "warn", "error"] }
            }, "required": ["title"] }),
            true,
        ),
        (
            "show_card",
            "Mostra una card nell'isola di EasyIsland, in alto sullo schermo dell'utente, anche mentre lavora in un'altra finestra. Con buttons (fino a 3 etichette brevi) aspetta il clic e restituisce l'etichetta scelta: utile per una domanda rapida o per avvisare che un lavoro lungo è finito. wait_seconds: quanto aspettare (5–300, predefinito 120). level: info, ok, warn o error.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "text": { "type": "string" },
                "level": { "type": "string", "enum": ["info", "ok", "warn", "error"] },
                "buttons": { "type": "array", "items": { "type": "string" }, "maxItems": 3 },
                "wait_seconds": { "type": "integer", "minimum": 5, "maximum": 300 }
            }, "required": ["title"] }),
            true,
        ),
        (
            "add_to_tray",
            "Mette una copia di un file nel Vassoio di EasyIsland, da dove l'utente lo trascina in un'email, in una chat o in un'altra app (es. un report, un'immagine o uno ZIP appena creati). path: percorso completo del file.",
            json!({ "type": "object", "properties": { "path": { "type": "string" } }, "required": ["path"] }),
            false,
        ),
        (
            "list_work_folder",
            "La cartella di lavoro dell'utente (scelta in EasyIsland, la stessa della modalità terminale): cartelle e file di una sua sottocartella, con il percorso completo della cartella. path: sottocartella relativa, vuoto = la cartella stessa. I file si leggono con Read dal percorso completo.",
            json!({ "type": "object", "properties": { "path": { "type": "string" } } }),
            true,
        ),
        (
            "move_to_work_folder",
            "Sposta (o copia, con copy=true) un file del Vassoio di EasyIsland nella cartella di lavoro dell'utente. name: nome del file nel Vassoio (da list_uploaded_files); folder: sottocartella relativa di destinazione, vuoto = la cartella stessa.",
            json!({ "type": "object", "properties": {
                "name": { "type": "string" }, "folder": { "type": "string" }, "copy": { "type": "boolean" }
            }, "required": ["name"] }),
            false,
        ),
        (
            "media_status",
            "Cosa sta suonando sul PC (titolo, artista, app, in riproduzione o in pausa), se l'integrazione Musica è accesa.",
            none.clone(),
            true,
        ),
        (
            "media_control",
            "Controlla la musica: toggle (play/pausa), next, prev.",
            json!({ "type": "object", "properties": { "command": { "type": "string", "enum": ["toggle", "next", "prev"] } }, "required": ["command"] }),
            true,
        ),
        (
            "list_uploaded_files",
            "I file nel Vassoio di EasyIsland: quelli che l'utente ha rilasciato sull'isola (copie) e quelli messi con add_to_tray, con percorso, dimensione e data. Si possono leggere con Read.",
            none.clone(),
            true,
        ),
        (
            "notion_map",
            "La struttura del Notion dell'utente, salvata da EasyIsland (nessuna chiamata a Notion): database con id, link, proprietà e tipo, opzioni di stati e selezioni, relazioni; senza database anche le pagine. Usala prima degli strumenti di Notion invece di cercare come è fatto. database: nome (anche una parte) o id, vuoto = tutti.",
            json!({ "type": "object", "properties": { "database": { "type": "string" } } }),
            true,
        ),
        (
            "notion_search",
            "Cerca pagine e database nel Notion dell'utente per titolo, con il collegamento di EasyIsland. query: parole del titolo.",
            json!({ "type": "object", "properties": { "query": { "type": "string" } }, "required": ["query"] }),
            true,
        ),
        (
            "notion_read",
            "Legge una pagina o una riga di Notion: proprietà e testo. page: id o link.",
            json!({ "type": "object", "properties": { "page": { "type": "string" } }, "required": ["page"] }),
            true,
        ),
        (
            "notion_query",
            "Le righe di un database di Notion con id e proprietà, le più recenti prima. database: nome (anche una parte) o id; text: solo le righe col titolo che lo contiene; filter: filtro nel formato dell'API di Notion con i nomi della mappa (es. {\"and\": [{\"property\": \"Data\", \"date\": {\"on_or_after\": \"2026-10-01\"}}, {\"property\": \"Categoria\", \"select\": {\"equals\": \"Casa\"}}]}); sorts: ordine nel formato dell'API; limit: quante (predefinito 20, massimo 200). Per totali e conti usa filter e controlla che la risposta dica «sono tutte».",
            json!({ "type": "object", "properties": {
                "database": { "type": "string" },
                "text": { "type": "string" },
                "filter": { "type": "object" },
                "sorts": { "type": "array", "items": { "type": "object" } },
                "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
            }, "required": ["database"] }),
            true,
        ),
        (
            "notion_add_row",
            "Aggiunge una riga a un database di Notion. database: nome o id (vedi notion_map). properties: { \"Nome proprietà\": valore } con i nomi esatti; testo per titolo e testo, numero (anche \"6,40\"), nome dell'opzione per selezione e stato, elenco per selezione multipla, \"AAAA-MM-GG\" o {start, end} per le date, true/false per le caselle, id o titoli per le relazioni. I valori sono controllati prima di scrivere: se qualcosa non va, torna l'errore con le proprietà e le opzioni giuste.",
            json!({ "type": "object", "properties": {
                "database": { "type": "string" },
                "properties": { "type": "object" }
            }, "required": ["database", "properties"] }),
            false,
        ),
        (
            "notion_update_row",
            "Cambia le proprietà di una riga di un database di Notion (vedi notion_query per l'id). page: id o link della riga; properties: come notion_add_row, solo quelle da cambiare.",
            json!({ "type": "object", "properties": {
                "page": { "type": "string" },
                "properties": { "type": "object" }
            }, "required": ["page", "properties"] }),
            false,
        ),
        (
            "notion_delete_row",
            "Sposta una riga di un database di Notion nel cestino di Notion (si può ripristinare da lì). page: id o link della riga (notion_query). Prima chiedi conferma all'utente in chat dicendo quale riga elimini, e aspetta il suo sì; poi chiama con confirmed: true. Senza conferma non elimina nulla.",
            json!({ "type": "object", "properties": {
                "page": { "type": "string" },
                "confirmed": { "type": "boolean" }
            }, "required": ["page", "confirmed"] }),
            false,
        ),
        (
            "remote_status",
            "Il PC remoto a cui la chat è collegata (scheda «Accesso remoto» dell'isola, pulsante 🔌 nella chat): nome, indirizzo, sistema, WinRM o SSH. Errore se non c'è una connessione o la chat non è collegata.",
            json!({ "type": "object", "properties": {} }),
            true,
        ),
        (
            "pc_check",
            "Controlla un PC in una volta sola, solo leggendo: questo PC o un altro della rete con WinRM e l'account Windows dell'utente. Dà sempre nome, sistema, acceso da, CPU, RAM e dischi; poi le aree scelte: rete (IP, gateway, DNS, ping, proxy, firewall), wifi (segnale, canale, velocità, reti vicine), lentezza (processi, disco, paging), avvio (programmi all'avvio, servizi automatici fermi), eventi (errori di sistema e applicazioni nelle ultime 24 ore, raggruppati), stampa (spooler, stampanti, coda), dominio (dominio, controller, canale sicuro, ora); tutto = rete, lentezza ed eventi. Usalo per primo quando c'è da capire perché un PC è lento, non va in rete, si blocca o non stampa, invece di tanti comandi uno alla volta; poi approfondisci solo ciò che il rapporto indica. host: nome o IP (vuoto = questo PC).",
            json!({ "type": "object", "properties": {
                "host": { "type": "string" },
                "areas": { "type": "array", "items": { "type": "string", "enum": ["rete", "wifi", "lentezza", "avvio", "eventi", "stampa", "dominio", "tutto"] } }
            } }),
            true,
        ),
        (
            "remote_run",
            "Esegue un comando sul PC remoto collegato alla chat e ne restituisce l'uscita: PowerShell se è Windows, sh se è Linux (remote_status lo dice). Ogni chiamata è una sessione nuova: cartella e variabili non restano, quindi metti tutto in un comando. Preferisci comandi che leggono; prima di cambiare o cancellare qualcosa dillo all'utente. command: il comando; timeout: secondi (predefinito 120, massimo 300).",
            json!({ "type": "object", "properties": {
                "command": { "type": "string" },
                "timeout": { "type": "integer", "minimum": 5, "maximum": 300 }
            }, "required": ["command"] }),
            false,
        ),
        (
            "memory_search",
            "Cerca nella memoria della chat: le note salvate e il diario delle domande passate (una riga per domanda, con data, motore, domanda e inizio della risposta), dalle più recenti. query: parole da trovare (tutte); queries: più ricerche in una sola chiamata (nomi diversi, sinonimi, il cliente e il progetto): usale invece di chiamare più volte; month: \"AAAA-MM\" per un mese solo. Usalo quando l'utente si riferisce a qualcosa di una volta precedente.",
            json!({ "type": "object", "properties": {
                "query": { "type": "string" },
                "queries": { "type": "array", "items": { "type": "string" }, "maxItems": 8 },
                "month": { "type": "string" }
            } }),
            true,
        ),
        (
            "memory_note",
            "Salva una nota nella memoria della chat (MEMORIA.md), che arriva all'inizio di ogni conversazione: una riga breve su ciò che vale anche le prossime volte (preferenze, clienti, persone, come si fa una cosa). Al massimo 300 caratteri, il resto si taglia: una procedura a passi va in una pagina (memory_page_write, sezione «## …») o in un'abilità. Non salvare password, chiavi o dati sensibili. text: la nota; notes: più note in una sola chiamata (raccoglile e salvale insieme alla fine del lavoro, non una per passo).",
            json!({ "type": "object", "properties": {
                "text": { "type": "string" },
                "notes": { "type": "array", "items": { "type": "string" }, "maxItems": 10 }
            } }),
            true,
        ),
        (
            "memory_page",
            "Una pagina della memoria (le pagine su persone, clienti, progetti e concetti, collegate tra loro con [[Titolo]]), con la sua versione e le pagine che la citano. title: il titolo; vuoto = l'elenco delle pagine e dei file che aspettano in da-leggere. brief: true = solo la scheda (riassunto, collegamenti, chi la cita, lunghezza del testo): usala per prima, apri il testo intero solo se non basta o per riscriverla. titles: più pagine in una sola chiamata (stesso brief per tutte): usale invece di aprirle una alla volta.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "titles": { "type": "array", "items": { "type": "string" }, "maxItems": 10 },
                "brief": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "memory_path",
            "Come sono collegate due pagine della memoria: la strada più corta, passo per passo, con i passi dedotti segnati. from, to: titoli o alias.",
            json!({ "type": "object", "properties": {
                "from": { "type": "string" },
                "to": { "type": "string" }
            }, "required": ["from", "to"] }),
            true,
        ),
        (
            "memory_page_write",
            "Scrive una pagina della memoria (Markdown breve) o la sostituisce. Collega le altre pagine con [[Titolo]] e scrivi come sono legate con righe «- relazione: [[Altra pagina]]»; se la relazione l'hai ricavata tu e la fonte non la dice, chiudi la riga con «(dedotto)». Il testo può cominciare con «riassunto: …» (una frase su chi o cosa è: la chat la legge per le pagine collegate) e «alias: …» (altri nomi, separati da virgole: sigle, nomi di prodotto); senza queste righe la pagina tiene i suoi. title; text: il testo intero; version: per una pagina che esiste, la versione letta con memory_page (se l'utente l'ha cambiata nel frattempo la scrittura è rifiutata: rileggila); source: il file di da-leggere da cui viene. Niente password o dati sensibili.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "text": { "type": "string" },
                "version": { "type": "string" },
                "source": { "type": "string" }
            }, "required": ["title", "text"] }),
            true,
        ),
        (
            "memory_inbox",
            "Legge un file della cartella da-leggere della memoria (ciò che l'utente vuole far imparare: articoli, appunti, trascrizioni, mail), con l'elenco degli altri. file: il nome; vuoto = il più vecchio.",
            json!({ "type": "object", "properties": {
                "file": { "type": "string" }
            } }),
            true,
        ),
        (
            "memory_inbox_done",
            "Sposta un file letto da da-leggere a fonti, senza cambiarlo, dopo averne scritto le pagine. file: il nome.",
            json!({ "type": "object", "properties": {
                "file": { "type": "string" }
            }, "required": ["file"] }),
            true,
        ),
        (
            "memory_check",
            "Controlla la memoria: note simili o vecchie, collegamenti a pagine che non esistono, pagine isolate o sullo stesso argomento, file da leggere.",
            json!({ "type": "object", "properties": {} }),
            true,
        ),
        (
            "memory_check_ok",
            "Toglie dal conto del controllo le segnalazioni che l'utente ha detto di lasciare così (note simili che dicono cose diverse, una pagina sola apposta, una nota vecchia ancora valida). items: le segnalazioni copiate come le scrive memory_check. Solo dopo il sì dell'utente.",
            json!({ "type": "object", "properties": {
                "items": { "type": "array", "items": { "type": "string" } }
            }, "required": ["items"] }),
            true,
        ),
        (
            "memory_forget",
            "Sposta nell'archivio della memoria una nota di MEMORIA.md o una sola riga di una pagina (note: il suo testo, almeno 12 caratteri per una riga di pagina), oppure una pagina intera (page: il titolo). Non cancella niente. Solo se l'utente l'ha approvato.",
            json!({ "type": "object", "properties": {
                "note": { "type": "string" },
                "page": { "type": "string" }
            } }),
            true,
        ),
        (
            "todo_list",
            "Le attività di Microsoft To Do (da Outlook classico, che deve essere aperto), con id breve, scadenza, importanza, promemoria e nota, e i nomi delle liste. list: nome della lista (vuoto = tutte); done: true per vedere anche quelle fatte; limit: quante (predefinito 50).",
            json!({ "type": "object", "properties": {
                "list": { "type": "string" },
                "done": { "type": "boolean" },
                "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
            } }),
            true,
        ),
        (
            "todo_add",
            "Aggiunge un'attività a Microsoft To Do (tramite Outlook classico). title obbligatorio; list: nome della lista (vuoto = Attività); due: \"AAAA-MM-GG\"; reminder: \"AAAA-MM-GG HH:MM\"; importance: low, normal o high; note: testo.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "list": { "type": "string" },
                "due": { "type": "string" },
                "reminder": { "type": "string" },
                "importance": { "type": "string", "enum": ["low", "normal", "high"] },
                "note": { "type": "string" }
            }, "required": ["title"] }),
            false,
        ),
        (
            "mail_draft",
            "Prepara una mail in Outlook classico (deve essere aperto) e la lascia aperta nella sua finestra, con la firma dell'utente: non la invia mai, il pulsante Invia lo preme l'utente. Usalo quando l'utente chiede di preparare, scrivere o mandare una mail, invece di script o PowerShell. to, cc, bcc: indirizzi (elenco o separati da ;); subject; body: il testo, a capo e righe vuote tenuti, **grassetto** ammesso, senza firma (c'è già quella di Outlook); attachments: file da allegare (percorso completo, nome di un file del Vassoio o percorso nella cartella di lavoro). Mai password o credenziali nel testo: se servono, lascia un segnaposto che l'utente compila. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "to": { "type": "array", "items": { "type": "string" } },
                "cc": { "type": "array", "items": { "type": "string" } },
                "bcc": { "type": "array", "items": { "type": "string" } },
                "subject": { "type": "string" },
                "body": { "type": "string" },
                "attachments": { "type": "array", "items": { "type": "string" } }
            }, "required": ["subject", "body"] }),
            false,
        ),
        (
            "todo_update",
            "Cambia un'attività di Microsoft To Do: id da todo_list; solo i campi da cambiare tra title, due (\"\" la toglie), reminder (\"\" lo toglie), importance, note (sostituisce la nota), done (true = fatta, false = da fare). Non elimina.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "title": { "type": "string" },
                "due": { "type": "string" },
                "reminder": { "type": "string" },
                "importance": { "type": "string", "enum": ["low", "normal", "high"] },
                "note": { "type": "string" },
                "done": { "type": "boolean" }
            }, "required": ["id"] }),
            false,
        ),
        (
            "list_automations",
            "Le automazioni dell'utente (Impostazioni → Automazioni): id, nome, accesa o spenta, quando partono e cosa fanno.",
            none.clone(),
            true,
        ),
        (
            "create_automation",
            "Crea un'automazione \"quando… se… allora…\" che poi gira da sola. L'utente vede l'anteprima e conferma. Prima usa list_quick_actions e list_status per gli id. trigger.kind: time (time \"HH:MM\", days 1=lun…7=dom, vuoto = ogni giorno) | startup (delay secondi dopo l'avvio di EasyIsland, con il PC) | unlock (sblocco del PC) | wifi (ssid) | app (exe che parte, es. teams.exe) | foreground (exe che passa in primo piano) | drive (chiavetta o disco collegato) | folder (folder: nuovo file nella cartella) | download (download finito) | integration (source: id di un'integrazione-controllo o widget da list_status; when: problem | event | any) | call (chiamata 3CX in arrivo) | agent (when: stop = un agente ha finito | permission = aspetta un permesso | any) | server (parte un server di sviluppo) | back (rientro dopo almeno minutes minuti senza tastiera e mouse) | teams (when: start = inizia una riunione Teams | end = finisce). trigger.filter per folder, download, integration, call, agent, server: parole separate da virgola, \".pdf\" = estensione, altrimenti contenuta nel nome del file, chiamante, progetto. conditions (tutte vere, not = la negazione): hours (from, to \"HH:MM\", days) | wifi (ssid) | app (exe aperto) | foreground (exe in primo piano) | battery (percent 0 = a batteria, altrimenti sotto il percent %) | idle (minutes senza tastiera e mouse) | meeting (microfono o webcam in uso) | client (davanti al cliente). repeat: \"\" ogni volta | every (al massimo ogni every minuti) | day (una volta al giorno). steps in ordine, kind: quick (id azione rapida) | notice (title, text, level info/ok/warn/error) | app (target, args) | url (url) | chat (text: la domanda da mandare alla chat) | task (title, text: l'obiettivo di un compito che EasyIsland porta avanti da solo) | wait (minutes: aspetta prima del passo dopo, 1–240) | confirm (title, text facoltativi: card Continua / Annulla nell'isola; senza risposta in 3 minuti si ferma). Se un passo non riesce i seguenti si saltano, tranne con keepGoing true. Fai automazioni complete e utili: più passi che insieme risolvono un bisogno (es. inizio giornata: programmi, il punto della giornata alla chat), con condizioni che evitano partenze inutili; mai un'automazione che apre solo un programma a un'ora. In notice, url, app, chat e task si possono usare i dati del quando: {file} {percorso} {cartella} (folder, download, agent), {rete}, {programma}, {unità}, {testo} {fonte} (integration), {chiamante} {numero} (call), {agente} {progetto} (agent), {porta} {link} (server), {minuti} (back), sempre {ora} e {data}. notify: avvisa ogni volta che gira. FLUSSI: un'automazione può essere un flusso con rami e agenti (al massimo 30 passi). Ogni passo può avere node (un nome breve senza spazi, es. \"leggi\"; vuoto = s1, s2…) e next (il node a cui andare dopo, \"end\" per finire, vuoto = il passo seguente). Passi in più: agent (title, text: l'obiettivo per un agente che lavora con gli strumenti di EasyIsland, aspettato finché finisce; engine e model facoltativi) | decide (branches: [{value: \"{leggi}\", op: contains | equals | empty | filled | else, toMatch, to: node o \"end\"}], vince il primo che vale, metti sempre un else) | ask (title, text, options: 1–3 pulsanti; la scelta diventa il risultato; con Telegram collegato arriva anche lì, dove si può rispondere anche a parole) | foreach (text: un elenco con una voce per riga, es. \"{leggi}\"; body: il node da cui parte ogni voce, i passi del giro tornano al foreach con next; next del foreach: dopo l'ultima voce; dentro il giro la voce è {elemento}). In decide i rami possono avere op model: il motore (engine, model facoltativi) legge text e sceglie il ramo il cui toMatch descrive meglio la situazione (es. toMatch \"chiede un preventivo\"), utile quando le parole non si possono prevedere. AFFIDABILITÀ: ogni passo può avere retries (0–3: riprova dopo 10, 30, 90 secondi) e onError (il node a cui andare se non riesce, con il motivo in {errore}; senza, il flusso si ferma). Un agent può avere minutes (tempo massimo, predefinito 60) e fields (nomi di campi: l'agente chiude con un JSON e ognuno diventa {node.campo}, comodo per decide, es. fields [\"urgenza\", \"cliente\"] e poi value \"{leggi.urgenza}\"). Metti retries sui passi che leggono servizi esterni e un onError che avvisa l'utente nei flussi importanti. Ogni passo lascia il suo esito in {node} e {risultato}, usabili nei passi dopo (es. text dell'avviso \"{leggi}\"). Usa agent per ciò che richiede giudizio (leggere, riassumere, classificare) e i passi fissi per il resto; un agente che finisce in decide deve rispondere con parole facili da controllare (es. \"URGENTE\" o \"NORMALE\").",
            json!({ "type": "object", "properties": {
                "name": { "type": "string" },
                "trigger": { "type": "object", "properties": {
                    "kind": { "type": "string", "enum": ["time", "startup", "unlock", "wifi", "app", "foreground", "drive", "folder", "download", "integration", "call", "agent", "server", "back", "teams"] },
                    "time": { "type": "string" },
                    "days": { "type": "array", "items": { "type": "integer", "minimum": 1, "maximum": 7 } },
                    "delay": { "type": "integer" },
                    "ssid": { "type": "string" },
                    "exe": { "type": "string" },
                    "folder": { "type": "string" },
                    "source": { "type": "string" },
                    "when": { "type": "string", "enum": ["problem", "event", "any", "stop", "permission", "start", "end"] },
                    "filter": { "type": "string" },
                    "minutes": { "type": "integer" }
                }, "required": ["kind"] },
                "conditions": { "type": "array", "items": { "type": "object", "properties": {
                    "kind": { "type": "string", "enum": ["hours", "wifi", "app", "foreground", "battery", "idle", "meeting", "client"] },
                    "not": { "type": "boolean" },
                    "from": { "type": "string" },
                    "to": { "type": "string" },
                    "days": { "type": "array", "items": { "type": "integer", "minimum": 1, "maximum": 7 } },
                    "ssid": { "type": "string" },
                    "exe": { "type": "string" },
                    "minutes": { "type": "integer" },
                    "percent": { "type": "integer", "minimum": 0, "maximum": 100 }
                }, "required": ["kind"] } },
                "repeat": { "type": "string", "enum": ["", "every", "day"] },
                "every": { "type": "integer" },
                "steps": { "type": "array", "items": { "type": "object", "properties": {
                    "kind": { "type": "string", "enum": ["quick", "notice", "app", "url", "chat", "task", "wait", "confirm", "agent", "decide", "ask", "foreach"] },
                    "body": { "type": "string" },
                    "retries": { "type": "integer", "minimum": 0, "maximum": 3 },
                    "onError": { "type": "string" },
                    "fields": { "type": "array", "items": { "type": "string" }, "maxItems": 8 },
                    "node": { "type": "string" },
                    "next": { "type": "string" },
                    "branches": { "type": "array", "items": { "type": "object", "properties": {
                        "value": { "type": "string" },
                        "op": { "type": "string", "enum": ["contains", "equals", "empty", "filled", "else", "model"] },
                        "toMatch": { "type": "string" },
                        "to": { "type": "string" }
                    }, "required": ["op", "to"] } },
                    "engine": { "type": "string" },
                    "model": { "type": "string" },
                    "options": { "type": "array", "items": { "type": "string" }, "maxItems": 3 },
                    "minutes": { "type": "integer", "minimum": 1, "maximum": 240 },
                    "id": { "type": "string" },
                    "title": { "type": "string" },
                    "text": { "type": "string" },
                    "level": { "type": "string" },
                    "target": { "type": "string" },
                    "args": { "type": "string" },
                    "url": { "type": "string" }
                }, "required": ["kind"] } },
                "notify": { "type": "boolean" },
                "keepGoing": { "type": "boolean" }
            }, "required": ["name", "trigger", "steps"] }),
            false,
        ),
        (
            "set_automation_enabled",
            "Accende o spegne un'automazione per id (vedi list_automations).",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "enabled": { "type": "boolean" }
            }, "required": ["id", "enabled"] }),
            false,
        ),
        (
            "get_settings",
            "Le impostazioni di EasyIsland che si possono cambiare con set_setting, divise per sezione (Chat, Integrazioni, Isola e aspetto, Riepiloghi…): chiave, valore attuale, a cosa serve e valori ammessi. Le altre (chiavi, connettori, modalità terminale) si cambiano solo in Impostazioni.",
            none.clone(),
            true,
        ),
        (
            "set_setting",
            "Cambia un'impostazione di EasyIsland, con effetto immediato (vale per il profilo attivo se è un'impostazione del profilo). key: una chiave di get_settings (es. chatEngine, cliModel, engineModels.opencode, theme.character, language, notify, integrations.integration_weather); value: il nuovo valore (true/false, un numero o un testo tra quelli ammessi). L'utente conferma.",
            json!({ "type": "object", "properties": {
                "key": { "type": "string" },
                "value": {}
            }, "required": ["key", "value"] }),
            false,
        ),
        (
            "task_plan",
            "Solo dentro un compito di EasyIsland: scrive o corregge il piano del compito. steps: i passi, brevi e concreti, nell'ordine (al massimo 20). I passi già fatti con le stesse parole restano fatti.",
            json!({ "type": "object", "properties": {
                "steps": { "type": "array", "items": { "type": "string" } }
            }, "required": ["steps"] }),
            true,
        ),
        (
            "task_step",
            "Solo dentro un compito: segna un passo del piano. index: il numero del passo (da 1); done: true se fatto (predefinito), false se va rifatto; note: cosa è stato fatto, in breve.",
            json!({ "type": "object", "properties": {
                "index": { "type": "integer", "minimum": 1 },
                "done": { "type": "boolean" },
                "note": { "type": "string" }
            }, "required": ["index"] }),
            true,
        ),
        (
            "task_note",
            "Solo dentro un compito: una riga nel registro del compito (cosa hai trovato, cosa hai deciso).",
            json!({ "type": "object", "properties": { "text": { "type": "string" } }, "required": ["text"] }),
            true,
        ),
        (
            "task_ask",
            "Solo dentro un compito: fa una domanda all'utente con una card nell'isola (pulsanti per options, più un campo per una risposta libera). Restituisce la risposta; se non risponde subito il compito aspetta e devi chiudere il turno. question: la domanda; options: fino a 6 risposte possibili; items: proposte da approvare una per una (correzioni, righe da scrivere), ognuna completa da sola: l'utente le spunta e può commentarle, la risposta dice quali fare, quali no e i commenti (con items non servono options).",
            json!({ "type": "object", "properties": {
                "question": { "type": "string" },
                "options": { "type": "array", "items": { "type": "string" } },
                "items": { "type": "array", "items": { "type": "string" } }
            }, "required": ["question"] }),
            true,
        ),
        (
            "task_done",
            "Solo dentro un compito: lo chiude come fatto. result: il risultato per l'utente, breve e utile (cosa è stato fatto, dove trovarlo, cosa resta a lui); quiet: true quando non c'è niente da segnalare (un controllo periodico senza novità): nessun avviso all'utente.",
            json!({ "type": "object", "properties": { "result": { "type": "string" }, "quiet": { "type": "boolean" } }, "required": ["result"] }),
            true,
        ),
        (
            "task_delegate",
            "Solo dentro un compito: affida un pezzo del lavoro a un altro motore (uno dei motori aiutanti del compito, elencati all'inizio) e ne restituisce la risposta. Lavora in una conversazione sua, con gli stessi strumenti e permessi: dagli tutto il contesto. engine: l'id del motore (es. opencode, api, gemini); prompt: cosa deve fare.",
            json!({ "type": "object", "properties": {
                "engine": { "type": "string" },
                "prompt": { "type": "string" }
            }, "required": ["engine", "prompt"] }),
            true,
        ),
        (
            "team_call",
            "Fa lavorare un altro motore in questa conversazione della chat, in un riquadro accanto al tuo, con la stessa cartella: usalo di tua iniziativa quando una parte la fa meglio un altro (la grafica, per esempio) o può andare avanti insieme alla tua. Torna subito: il motore lavora da solo e vede un riassunto di ciò che avete già fatto. engine: l'id del motore; role: la sua parte in una o due parole (es. grafica, test); task: cosa deve fare, file e vincoli compresi; chat: l'identificativo della conversazione, se ti è stato dato. Di nuovo con lo stesso engine e role continua nel suo riquadro. Al massimo 8 altri motori insieme per conversazione, ma solo quanti sono i pezzi davvero indipendenti: di solito uno o due. Dai i pezzi in più a chi ha finito, con lo stesso role.",
            json!({ "type": "object", "properties": {
                "engine": { "type": "string" },
                "role": { "type": "string" },
                "task": { "type": "string" },
                "chat": { "type": "string" }
            }, "required": ["engine", "task"] }),
            true,
        ),
        (
            "team_wait",
            "Aspetta gli altri motori di questa conversazione (al massimo 5 minuti) e restituisce cosa hanno fatto e i file cambiati. engine: solo quello; vuoto = tutti; chat: l'identificativo della conversazione, se ti è stato dato. Chiamalo quando ti serve il risultato: se finisci prima, EasyIsland ti richiama da sé.",
            json!({ "type": "object", "properties": {
                "engine": { "type": "string" },
                "chat": { "type": "string" }
            } }),
            true,
        ),
        (
            "consult_engines",
            "Aggregatore: fa la stessa domanda a più motori della chat di questo PC insieme (Claude, Codex, Gemini, opencode…), ognuno in una conversazione sua, e restituisce le risposte per confrontarle. Usalo quando l'utente vuole più pareri o «chiedi anche agli altri motori». question: la domanda con tutto il contesto (non vedono questa conversazione); engines: gli id dei motori (vuoto = quelli di Agent Chat o tutti i pronti, al massimo 4). Poi fai tu la sintesi: dove concordano, dove no, cosa consigli.",
            json!({ "type": "object", "properties": {
                "question": { "type": "string" },
                "engines": { "type": "array", "items": { "type": "string" } }
            }, "required": ["question"] }),
            true,
        ),
        (
            "parallel_work",
            "Fa più pezzi indipendenti dello stesso lavoro nello stesso momento, ognuno in una conversazione sua con un motore di questo PC, e restituisce i risultati insieme (entro 5 minuti): per esempio cercare un prodotto su più siti o portali, leggere più cartelle o più documenti lunghi, controllare più clienti, confrontare più offerte. Molto più veloce che farli uno dopo l'altro. goal: la richiesta dell'utente con il contesto comune; pieces: da 2 a 6 pezzi [{ task: cosa fare, dove guardare, cosa non fare, con tutto ciò che serve (l'aiutante non vede questa conversazione); output: il risultato atteso, es. «tabella codice, prezzo, disponibilità, link»; engine: facoltativo, un motore pronto, vuoto = quello della chat }]. Gli aiutanti leggono, cercano e riferiscono, non modificano niente: le modifiche, i documenti e le risposte le fai tu dopo, mettendo insieme i risultati. Non usarlo per una cosa sola o per pezzi che dipendono uno dall'altro.",
            json!({ "type": "object", "properties": {
                "goal": { "type": "string" },
                "pieces": { "type": "array", "items": { "type": "object", "properties": {
                    "task": { "type": "string" },
                    "output": { "type": "string" },
                    "engine": { "type": "string" }
                }, "required": ["task"] } }
            }, "required": ["goal", "pieces"] }),
            true,
        ),
        (
            "skill_list",
            "Le abilità dell'utente: procedure scritte da lui (nome, id, quando usarle).",
            none.clone(),
            true,
        ),
        (
            "skill_read",
            "Legge un'abilità dell'utente (per nome o id): quando usarla, il motore preferito, gli strumenti e le istruzioni da seguire.",
            json!({ "type": "object", "properties": { "name": { "type": "string" } }, "required": ["name"] }),
            true,
        ),
        (
            "skill_save",
            "Crea o aggiorna un'abilità dell'utente (una procedura da riusare, diventa anche il comando /nome nella chat). Usalo quando l'utente chiede di ricordare come si fa una cosa passo per passo. name; description: quando usarla; engine: il motore preferito (vuoto = qualsiasi); tools: gli strumenti che usa; body: le istruzioni in Markdown. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "name": { "type": "string" },
                "description": { "type": "string" },
                "engine": { "type": "string" },
                "tools": { "type": "array", "items": { "type": "string" } },
                "body": { "type": "string" }
            }, "required": ["name", "body"] }),
            false,
        ),
        (
            "custom_create",
            "Crea un'integrazione personale di EasyIsland, programmata con una descrizione: compare nel menu dell'isola. Può essere un modulo con schede salvate, un cruscotto di dati letti da un servizio, un collegamento a un'API, o tutto insieme. Usalo quando l'utente chiede di creare un'integrazione, uno strumento, una funzione, un modulo, un controllo o un collegamento a un servizio. Se non è chiaro cosa gli serve chiediglielo prima; proponi tu campi, calcoli e azioni utili. definition: { name, icon (emoji), color (#rrggbb), description, title, titleField, fields, template, templateFrom, actions, sources, secrets, page, hosts }. L'id nasce dal nome se non lo dai: scegli tu un id breve e neutro (es. \"clienti\"), perché i campi link lo usano. title: come si legge una scheda nell'elenco, anche con più campi (\"{{numero}} · {{cliente}}\"); senza, il solo campo titleField. fields: [{ id, label, kind, options, required, default, help, columns, formula, format, prefix, digits, showIf, source, summary }]; kind: text, textarea, number, money, date (default \"oggi\"), checkbox, select e multiselect (con options; una select può invece prendere le scelte da una delle sources della stessa integrazione, cercate mentre scrivi: optionsFrom: { source: \"id della fonte\", value: \"percorso salvato\", label: \"percorso mostrato\" } sugli elementi di items; tendina dipendente: match: { \"id\": \"{{modello}}\" } sceglie l'elemento uguale al valore di un altro campo e list: \"supported_voices\" ne usa la lista interna (testi o oggetti con value/label), e cambiando quel campo si svuota; fill: { \"id_campo\": \"percorso.nell.elemento\" o un modello come \"{{name}} ({{id}})\" } compila altri campi; una fonte usata solo per le scelte non compare tra i dati della scheda; fonte letta all'apertura e tenuta 5 minuti, se non risponde il valore resta e si può scrivere a mano), email, phone, url, file (un file del Vassoio o del PC, mostrato nella scheda: immagini, audio e video con il lettore, PDF, testo e Word; accept limita la scelta e la finestra di Windows: \"audio\", \"immagini\", \"video\", \"pdf\", \"word\", \"excel\", \"testo\" o estensioni \"mp3,wav\"), rows (una tabella: columns [{ id, label, kind: text|number|money|checkbox|select|date|computed|link, options, formula, format, source, fill, remember }]), computed (formula; format: money predefinito, number, percent, text, date, yesno), counter (numerazione al salvataggio: prefix come \"N-{anno}-\", digits), slider (cursore: min, max, step, unit, es. velocità 0.5–2 step 0.05 unit \"x\"; valore numero nella scheda), switch (interruttore acceso/spento, come checkbox), segmented (2–6 pulsanti a scelta su una riga, con options; più scelte: select), progress (barra di sola lettura: formula, min/max (0–100 se mancano), unit, soglie warn e bad per ambra e rosso; bad minore di warn = più basso è peggio), stat (numero grande di sola lettura: formula, unit, warn, bad); slider, switch e segmented possono avere onChange: la label di un'azione save, http o notice dell'integrazione, eseguita al cambio (lo slider 600 ms dopo il rilascio) con i valori della scheda, mai script né azioni rapide; con http accanto compare ✓ o ✕ e un errore riporta il valore di prima. link (un campo che cerca mentre scrivi nelle schede di un'altra integrazione personale e compila altri campi da solo; generico: clienti, listino servizi, articoli, mezzi, qualsiasi elenco. source: id dell'integrazione (deve esistere: creala prima); fill: {\"id del campo da compilare\": \"id del campo della sorgente\" oppure un modello come \"{{cap}} {{citta}}\"}, solo campi non calcolati e mai il campo link stesso; il valore del campo link è il nome della scheda scelta (il titleField della sorgente, o il suo title), così la sorgente deve avere un titleField chiaro (es. la ragione sociale); remember: true = un valore scritto a mano viene aggiunto alla sorgente al salvataggio, con i campi di fill. Anche come colonna di una tabella: fill compila le altre colonne della stessa riga, es. servizio dal listino → descrizione e prezzo). showIf: una formula, il campo compare solo se è vera. summary: true = sommato o contato nell'elenco delle schede. Formule (computed, showIf, alert): id dei campi (e percorsi a.b nei dati), numeri (0,22 o 0.22), \"testi\", + - * / %, = != < <= > >=, e o non (anche && || !), e le funzioni (argomenti separati da ; o da virgola e spazio): se(c; a; b), somma(espressione sulle colonne di una tabella), media, conta, arrotonda(x; n), min, max, abs, oggi(), giorni(da; a), piugiorni(data; n), anno, mese, maiuscolo, minuscolo, lunghezza, unisci, contiene, vuoto, numero, testo (anche in inglese: if, sum, avg, count, round, today, days, adddays, upper, lower, len, concat, contains, empty). template: documento in Markdown, oppure in HTML se comincia con un tag come <!doctype, <html, <style o <div (ha la sua grafica; i valori sono sempre protetti e script, on* e javascript: vengono tolti), con {{id_campo}}, {{#id_tabella}} … {{id_colonna}} … {{/id_tabella}} ripetuto per ogni riga, {{oggi}}, {{risposta.percorso}} (l'ultima risposta di un'azione http), {{campo|lunga}} (data per esteso), {{campo|it}} (numero con la virgola), {{#se formula}}…{{/se}}, {{^campo}}…{{/campo}} (solo se vuoto) e, nei modelli HTML, {{file:logo.png}} (un'immagine della cartella integrazioni/<id>/, poi di quella dell'integrazione di templateFrom, poi di integrazioni/_comune/, comune a tutte); vuoto = uno con tutti i campi. templateFrom: l'id di un'altra integrazione di cui usare il modello (con template vuoto), per dare a più integrazioni la stessa grafica senza copiarla. actions: [{ label, kind, … }]; kind: save; document (format html stampabile, pdf o md, nel Vassoio; folder: dove salvare una copia, percorso completo, %VARIABILI% ammesse, un file esistente non viene mai sovrascritto; filename: il nome del file senza estensione, con uno o più {{campi}}, come \"{{numero}} {{cliente}}\"; chiedi all'utente dove salvare e come chiamare il file se vuole un documento); pdf (come document con format pdf, con folder e filename); copy (il template, o message); ai (prompt per la chat con {{campi}}); url; quick (id di un'azione rapida; se è uno script riceve i dati della scheda come script); script (script: i comandi, shell: powershell o cmd, solo se l'utente lo chiede: i {{campi}} NON vengono sostituiti, i dati della scheda sono nel file JSON indicato dalla variabile d'ambiente EASYISLAND_SCHEDA, in UTF-8 (in PowerShell $d = Get-Content -Raw -Encoding UTF8 $env:EASYISLAND_SCHEDA | ConvertFrom-Json), fatto così: {\"integrazione\": \"id\", \"nome\": \"Nome integrazione\", \"scheda\": \"id della scheda o vuoto se non salvata\", \"valori\": {\"id_campo\": valore, …}}, dove valori ha tutti i campi come sono nel modulo (anche non salvati), i calcolati già calcolati, un campo link col nome scelto, una tabella come elenco di righe [{\"id_colonna\": valore}], un numeratore vuoto finché la scheda non è salvata, un campo file col percorso; le chiavi di secrets arrivano allo script come variabili d'ambiente EASYISLAND_SECRET_NOME (nome in maiuscolo, altri caratteri come _; es. $env:EASYISLAND_SECRET_API_KEY), mai da scrivere nei comandi; a ogni clic EasyIsland mostra i comandi e aspetta «Esegui»); notion (database); fill (compila i campi con l'IA da un testo incollato); export (le schede in CSV); http (method GET/POST/PUT/PATCH/DELETE, url con l'host scritto per intero, headers, body JSON o testo con {{campi}} (tra virgolette il testo con l'escape di virgolette e a capo; fuori dalle virgolette un valore: \"speed\": {{velocita}} con 0,9 dà 0.9, un testo diventa una stringa JSON), store: { id_campo: \"percorso.nella.risposta\" } per mettere la risposta nei campi, message con {{risposta.x}}; se il servizio risponde con un file (audio, immagine, video, PDF: niente script per questo) la scheda lo mostra col lettore e lo si può salvare; folder (percorso completo, %VARIABILI% ammesse) e/o filename (con {{campi}}, senza estensione, presa dal tipo) lo salvano subito, mai sopra un file esistente: con folder solo lì, tray: true anche nel Vassoio, senza folder nel Vassoio; store { id_campo_file: \"file\" } lo mette in un campo file); task (message: l'obiettivo di un compito di EasyIsland); notice (message: un avviso nell'isola); steps (le label di altre azioni da fare in fila, es. salva, poi http, poi document). sources: [{ id, label, method, url, headers, body, every (minuti, 0 = quando si apre), items (percorso della lista nella risposta), title, subtitle, value (percorsi per ogni elemento), values ({ \"Etichetta\": \"percorso\" }), alert (formula su ogni elemento: vera = avviso nell'isola, una volta), alertText (con {{percorso}}) }]. secrets: i nomi delle chiavi usate come {{secret:nome}} in url, headers e body: l'utente le inserisce in Impostazioni, tu non le vedi mai e non chiederle in chat. page: una pagina HTML con i suoi <style> e <script> (fino a 300.000 caratteri), mostrata al posto del modulo (che resta in «Modulo»): usala quando l'utente vuole un'interfaccia più ricca di campi e pulsanti (cruscotti, grafici disegnati con canvas o SVG, tabelle interattive, calendari, editor). Gira in un riquadro isolato. Può caricare librerie da cdnjs.cloudflare.com, cdn.jsdelivr.net, unpkg.com ed esm.sh (versione esatta nell'indirizzo), stili e caratteri da Google Fonts, immagini, suoni e dati https (fetch diretto verso servizi pubblici con CORS; per chiavi o servizi senza CORS usa easyisland.http), fotocamera, microfono e posizione con le API del browser. Librerie già incluse in EasyIsland, che vanno anche senza rete: <script src=\"/lib/chart.js\"></script> (Chart.js 4, globale Chart: grafici a barre, linee, torta, ciambella, radar, a dispersione) e <script src=\"/lib/preact.js\"></script> (Preact con htm, globale htmPreact: const { html, render, useState, useEffect } = htmPreact; interfacce con stato in stile React senza compilazione e senza JSX: html`<div>${x}</div>`; in html`` i tag vuoti vanno chiusi: <br/>, <input/>, <img/>). Parla con EasyIsland con window.easyisland (tutto restituisce una Promise): info() (id, nome, campi, azioni, fonti); records() (le schede salvate: [{ id, created, updated, values }]); save(values, id?) (salva o, con id, aggiorna una scheda; values con gli id dei campi); remove(id) (l'utente conferma nell'isola); source(id) (legge una delle sources: { status, ok, data }); http({ method, url, headers, body }) (verso qualsiasi host; {{secret:nome}} in url, headers e body diventa la chiave, che la pagina non vede mai, ma solo verso gli host delle azioni, delle sources o di hosts; risposta { status, ok, data, file }); action(label, values) (esegue un'azione della descrizione con quei valori per i {{campi}}: documento, pdf, copia, notion, script… uno script aspetta comunque «Esegui»; risposta { ok, note, answer, record }); notice(testo); copy(testo); ask(testo, contesto?) (domanda al motore della chat: restituisce la risposta come testo, da mostrare nella pagina; contesto = dati che servono); chat(testo) (apre la domanda nella chat dell'isola, non restituisce niente); tool(nome, argomenti) (qualsiasi strumento della chat: memory_search, memory_note, notion_query, todo_list, document_create, pc_check, preview_open…; le letture subito, il resto dopo Consenti nell'isola; restituisce il testo dello strumento); query({ of, q, where, sort, desc, offset, limit }) (schede cercate in EasyIsland: of = id di un'altra integrazione, q = parole, where = { campo: valore }, sort = campo o created/updated, limit ≤ 1000; risposta { total, items }: usala al posto di records() con tante schede); integrations() (le integrazioni: [{ id, name, fields }]); pickFile({ accept }) (finestra Apri di Windows: { name, path, size, type, base64 } o null; accept = estensioni o gruppi); saveFile(nome, dati) (finestra Salva di Windows: testo, Uint8Array, ArrayBuffer o Blob; restituisce il percorso o null); open(url) (https nel browser); on(\"records\", fn) quando le schede cambiano, on(\"theme\", fn) col tema. Aspetto, curalo sempre, alla creazione e a ogni modifica: la pagina deve sembrare parte di EasyIsland, ordinata e moderna. Ha già da sola lo stile dell'isola: testi, campi, pulsanti, tabelle e caselle sono già belli in HTML semplice, quindi non ridisegnarli e non mettere colori fissi; il tuo <style> serve solo per la disposizione. Pezzi pronti (classi): ei-toolbar (intestazione: h2 col titolo della vista e a destra i pulsanti; il nome dell'integrazione l'isola lo mostra già, non ripeterlo), ei-card (riquadro), ei-grid (griglia che si adatta alla larghezza; ei-grid wide per riquadri larghi), ei-row (in fila), ei-stack (in colonna), ei-spacer, ei-section (blocco staccato dal precedente); ei-stat per un numero chiave (<div class=\"ei-stat\"><span>Ticket aperti</span><b>12</b><em class=\"up\">+3 da ieri</em></div>, em.down in rosso); ei-badge e ei-dot con ok, warn, bad, info per gli stati; ei-note (messaggio con bordo, ok/warn/bad); ei-empty (stato vuoto: <div class=\"ei-empty\"><b>Nessun articolo</b>Aggiungine uno con «Nuovo»</div>); ei-progress con un <i style=\"width:40%\"> (e ok/warn/bad); ei-skeleton e ei-spinner mentre carica; ei-list (righe, li.click cliccabili); ei-tabs (pulsanti, aria-selected=\"true\" su quello attivo); ei-table attorno a una tabella lunga; ei-field (etichetta sopra il campo); ei-chart (contenitore alto 240 px per un canvas di Chart.js); ei-dim, ei-truncate, num (numeri allineati a destra); pulsanti: normale, class=\"primary\" solo per l'azione principale, danger, ghost, small. Chart.js prende da solo colori, carattere e tema dell'isola: non dare colori alle serie se non servono. Regole: in alto cosa conta di più (titolo, 2–4 ei-stat), sotto il dettaglio; un'azione principale per vista; spazi regolari (gap 8–12 px), niente bordi doppi né riquadri dentro riquadri; numeri formattati in italiano (toLocaleString(\"it-IT\"), € e unità); stati sempre gestiti: caricamento, vuoto, errore (ei-note bad col motivo e come rimediare), successo (notice o testo breve); conferma prima di eliminare (remove la chiede già); funziona da 360 a 1000 px di larghezza (ei-grid, niente larghezze fisse); campi con etichetta, Invio per confermare, tasto Esc per annullare dove serve; emoji solo se l'utente le vuole; testi brevi, in italiano. Variabili CSS dell'isola (solo queste come colori): --ei-text, --ei-dim, --ei-card, --ei-line, --ei-raise e --ei-raise-2 (fondi leggeri), --ei-accent (e --ei-accent-text per il testo sopra), --ei-red, --ei-green, --ei-amber, --ei-c1 … --ei-c8 (colori per le serie), --ei-font, --ei-radius; sfondo trasparente, tema chiaro o scuro in html[data-ei-scheme]. Anche senza pagina cura il modulo: campi nell'ordine in cui si compilano, etichette brevi, help solo dove serve, default sensati, stat e progress per i numeri chiave, showIf per non mostrare campi inutili. Con una pagina servono comunque fields per i dati che salva (id dei valori di save) e, per chiamare servizi, sources, azioni http o hosts: [\"https://api.esempio.com\"] (host interi, mostrati all'utente). Le chiamate vanno solo agli host scritti nella descrizione. L'utente vede l'anteprima e conferma.",
            json!({ "type": "object", "properties": { "definition": { "type": "object" } }, "required": ["definition"] }),
            false,
        ),
        (
            "custom_update",
            "Cambia un'integrazione personale (vedi custom_get per la descrizione attuale). id, e poi: definition intera come in custom_create, OPPURE solo i pezzi da cambiare, preferibili (non rimandare un template lungo per cambiare un campo): name, description, icon, color, title, titleField, template, templateFrom, secrets, page (la pagina HTML intera: tieni le regole d'aspetto di custom_create e, se la pagina di prima non le segue, sistemala mentre la cambi; poi guardala con custom_view), hosts; field: un campo intero (sostituisce quello con lo stesso id, altrimenti si aggiunge; after: l'id del campo dopo cui metterlo; proprietà di un campo: id, label, kind, options, required, default, help, columns, formula, format, prefix, digits, showIf, source, fill, remember, summary, optionsFrom, accept per i campi file: \"audio\", \"immagini\", \"video\", \"pdf\", \"word\", \"excel\", \"testo\" o estensioni \"mp3,wav\"; il significato di ciascuna è in custom_create); fields: più campi così; remove_fields: [id]; action / actions: azioni intere (per label, sostituite o aggiunte); remove_actions: [label]; source / remove_sources come per le fonti. new_id: un id nuovo (schede, cartella delle immagini, campi link delle altre integrazioni e posto nel menu seguono). Le schede salvate restano; la versione di prima viene copiata; la risposta dice cosa è cambiato. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "definition": { "type": "object" },
                "name": { "type": "string" },
                "description": { "type": "string" },
                "icon": { "type": "string" },
                "color": { "type": "string" },
                "title": { "type": "string" },
                "titleField": { "type": "string" },
                "template": { "type": "string" },
                "templateFrom": { "type": "string" },
                "secrets": { "type": "array", "items": { "type": "string" } },
                "page": { "type": "string" },
                "hosts": { "type": "array", "items": { "type": "string" } },
                "field": { "type": "object" },
                "fields": { "type": "array", "items": { "type": "object" } },
                "remove_fields": { "type": "array", "items": { "type": "string" } },
                "action": { "type": "object" },
                "actions": { "type": "array", "items": { "type": "object" } },
                "remove_actions": { "type": "array", "items": { "type": "string" } },
                "source": { "type": "object" },
                "remove_sources": { "type": "array", "items": { "type": "string" } },
                "new_id": { "type": "string" }
            }, "required": ["id"] }),
            false,
        ),
        (
            "document_read",
            "Legge il testo di un documento Word (.docx, .dotx), di un foglio Excel (.xlsx, .xlsm) o di un PDF: intestazione, titoli, elenchi, tabelle in Markdown, piè di pagina; nei PDF il testo pagina per pagina (le scansioni senza testo non si leggono, i PDF cifrati nemmeno). Excel: ogni foglio come tabella con le lettere delle colonne e i numeri delle righe (le celle si chiamano B3, per sheet_edit), date gg/mm/aaaa, formule elencate sotto con il loro ultimo valore; al massimo 1000 righe per foglio: sheet (il nome di un foglio) e range (es. A1:H500) per leggerne una parte. I .xls vecchi e i file con password no. path: percorso completo, nome di un file del Vassoio o percorso nella cartella di lavoro. Una cartella: tutti i suoi Word e PDF (anche in due livelli di sottocartelle), con nome, data di modifica e testo (25.000 caratteri al massimo l'uno), a pagine di circa 120.000 caratteri: la risposta dice con quale start continuare. Per tanti documenti è il modo più rapido ed economico; più agenti possono leggere pagine diverse insieme.",
            json!({ "type": "object", "properties": { "path": { "type": "string" }, "start": { "type": "integer" }, "sheet": { "type": "string" }, "range": { "type": "string" } }, "required": ["path"] }),
            true,
        ),
        (
            "document_templates",
            "I modelli di documento Word dell'utente (copie in EasyIsland, mai modificate) con i loro segnaposto, come {cliente} o {{numero}}. Usali con document_create.",
            none.clone(),
            true,
        ),
        (
            "document_template_add",
            "Aggiunge un modello di documento Word (.docx o .dotx) copiandolo in EasyIsland; l'originale resta com'è. path: percorso o nome di un file del Vassoio; name: il nome del modello (facoltativo). Nel modello l'utente scrive i segnaposto tra graffe: {cliente}, {data}, {numero}, {corpo} (dove va il testo), {righe} (dove va la tabella delle righe), {totale}. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "name": { "type": "string" }
            }, "required": ["path"] }),
            false,
        ),
        (
            "document_create",
            "Crea un documento Word nuovo (.docx): da un modello dell'utente (template: il nome, vedi document_templates; intestazione, piè di pagina, logo e stili restano) o vuoto. title: il titolo (nel documento vuoto è in cima; nei modelli va in {titolo}); values: { segnaposto: testo } (es. { \"cliente\": \"Farmacia Rossi\" }); body: il testo in Markdown semplice (# titoli, elenchi con -, tabelle con |, **grassetto**, *corsivo*; un'immagine PNG, JPEG o GIF su una riga da sola: ![didascalia](percorso, nome di un file del Vassoio o della cartella di lavoro), larga al massimo quanto la pagina, ![didascalia|5cm](…) per la larghezza), va in {corpo} o in fondo; rows: le righe di un preventivo o di una fattura [{ descrizione, quantita, prezzo (unitario senza IVA), iva (percentuale, 22 se manca) }]; da un listino o un portale dai invece costo (il prezzo del fornitore) e ricarico (percentuale) e il prezzo lo calcola EasyIsland; ivato true se prezzo o costo hanno già l'IVA dentro (EasyIsland la scorpora): la tabella con imponibile, IVA e totale la calcola EasyIsland e va in {righe} o in fondo, e {imponibile}, {iva}, {totale} si compilano da soli: non calcolarli tu. {data} è oggi se non lo dai; {numero}, se il modello lo ha e non lo dai, è il progressivo dell'anno di quel modello (\"3/2026\"). filename: il nome del file senza estensione (predefinito il titolo); folder: dove salvare una copia (percorso completo, %VARIABILI% ammesse; predefinita la cartella di lavoro); pdf: true per avere anche il PDF fatto da Word (solo se Word è installato). Il file va sempre nel Vassoio, non sovrascrive mai niente. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "template": { "type": "string" },
                "title": { "type": "string" },
                "values": { "type": "object" },
                "body": { "type": "string" },
                "rows": { "type": "array", "items": { "type": "object", "properties": {
                    "descrizione": { "type": "string" },
                    "quantita": { "type": "number" },
                    "prezzo": { "type": "number" },
                    "costo": { "type": "number" },
                    "ricarico": { "type": "number" },
                    "ivato": { "type": "boolean" },
                    "iva": { "type": "number" }
                }, "required": ["descrizione"] } },
                "filename": { "type": "string" },
                "folder": { "type": "string" },
                "pdf": { "type": "boolean" }
            } }),
            false,
        ),
        (
            "sheet_create",
            "Crea un foglio Excel nuovo (.xlsx): sheets [{ name, rows: [[valore, …], …] }], una riga per elenco; i numeri restano numeri (dalli come numeri JSON, con il punto per i decimali), \"=SOMMA…\" no: le formule vanno in inglese con la virgola, es. \"=SUM(C2:C10)\", \"=B2*C2\", \"=IF(D2>0,1,0)\"; le date come \"gg/mm/aaaa\" diventano date vere; i codici con zeri davanti (\"00123\") restano testo; null = cella vuota. header (predefinito true): la prima riga in grassetto e ferma. Larghezza delle colonne dal contenuto. filename: il nome senza estensione; folder: dove salvare una copia (predefinita la cartella di lavoro). Il file va sempre nel Vassoio, non sovrascrive mai niente. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "sheets": { "type": "array", "items": { "type": "object", "properties": {
                    "name": { "type": "string" },
                    "rows": { "type": "array", "items": { "type": "array" } }
                }, "required": ["rows"] } },
                "header": { "type": "boolean" },
                "filename": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["sheets"] }),
            false,
        ),
        (
            "sheet_edit",
            "Aggiorna un foglio Excel (.xlsx, .xlsm) in una copia nuova; l'originale resta com'è. Leggilo prima con document_read. path: percorso, nome di un file del Vassoio o percorso nella cartella di lavoro; sheet: il foglio (predefinito il primo); cells: { \"B3\": valore, \"Listino!C7\": valore } (valori come in sheet_create: numeri, \"=formula\" in inglese, \"gg/mm/aaaa\", testo, null per svuotare); append: righe da aggiungere sotto l'ultima del foglio [[valore, …], …]. Formati, colori, larghezze, filtri, grafici e macro restano; le celle nuove prendono il formato della cella sopra; Excel ricalcola le formule all'apertura. Non cambia la prima cella di una formula condivisa da altre celle. filename: il nome della copia (predefinito «<nome> aggiornato»); folder come in sheet_create. Va nel Vassoio, non sovrascrive mai niente. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "sheet": { "type": "string" },
                "cells": { "type": "object" },
                "append": { "type": "array", "items": { "type": "array" } },
                "filename": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["path"] }),
            false,
        ),
        (
            "document_pdf",
            "Trasforma un documento di Word (.docx, .doc, .rtf, .odt) in PDF con Word, se è installato: un file nuovo, l'originale resta. path: percorso, nome di un file del Vassoio o percorso nella cartella di lavoro; filename e folder come in document_create. Il PDF va nel Vassoio. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "filename": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["path"] }),
            false,
        ),
        (
            "pdf_merge",
            "Unisce PDF in un file nuovo, nell'ordine dato; serve anche a estrarre pagine (un solo file con pages) o a riordinarle. files: [percorso] oppure [{ path, pages }]: percorso, nome di un file del Vassoio o percorso nella cartella di lavoro; un documento di Word diventa PDF con Word. pages: \"1-3, 5, 8-\", \"ultima\", \"3-1\" al contrario; tutte se manca. filename e folder come in document_create. Gli originali restano; campi dei moduli e segnalibri non vengono copiati. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "files": { "type": "array", "items": { "anyOf": [
                    { "type": "string" },
                    { "type": "object", "properties": { "path": { "type": "string" }, "pages": { "type": "string" } }, "required": ["path"] }
                ] } },
                "filename": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["files"] }),
            false,
        ),
        (
            "pdf_split",
            "Divide un PDF in file nuovi: ranges, un file per voce (es. [\"1-2\", \"3-5\", \"6-\"]); se manca, un file per pagina (al massimo 200). path come in pdf_merge; filename: la base del nome (predefinito il nome del PDF, poi \" p1-2\"); folder come in document_create. L'originale resta. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "ranges": { "type": "array", "items": { "type": "string" } },
                "filename": { "type": "string" },
                "folder": { "type": "string" }
            }, "required": ["path"] }),
            false,
        ),
        (
            "island_layout",
            "L'isola aperta di EasyIsland com'è (isola.json: pulsanti, schede proprie e loro blocchi, ordine e parti nascoste di menu e testata) e cosa ci può andare: zone, comandi, pagine di Windows, viste, le sue azioni rapide, blocchi, fonti e valori. Leggilo prima di island_layout_set.",
            none.clone(),
            true,
        ),
        (
            "island_layout_set",
            "Aggiunge, cambia o toglie pulsanti e schede nell'isola aperta, e sposta o nasconde le sue parti (sezioni del menu, pulsanti della testata, parti e riquadri della Panoramica, dove aggiunge anche blocchi), quando l'utente lo chiede («metti un pulsante per spegnere il PC in basso a sinistra», «crea una scheda con…», «metti la Chat in cima al menu», «nascondi Notizie»). Cosa fanno le parti non cambia. Pulsante: { id (minuscole, cifre, trattini), label, icon (i:power, i:lock, i:globe, i:folder, i:monitor, i:wifi, i:terminal, i:mail, i:calendar, i:trash, i:refresh, i:search, i:home, i:widgets, i:bolt… o un'emoji), color (#rrggbb, facoltativo), zone: \"menu-bottom\" (in fondo al menu a sinistra) o \"header\" (in alto a destra, accanto ai pulsanti della testata), action }. Scheda: { id, name, icon, buttons: [pulsanti senza zone], blocks: [blocchi] }, una voce nel menu dopo le sezioni che apre i suoi pulsanti e sotto i suoi blocchi. Blocco: { id, kind, title (facoltativo) }; kind \"grid\" (icone) o \"list\" (righe) con source: { kind: apps (app installate, il clic le apre) | windows (finestre aperte, il clic le porta davanti) | quick (azioni rapide, il clic le esegue) | folder con path completo C:\\… o %USERPROFILE%\\… (file e cartelle, il clic li apre) | recent (file aperti di recente) | tray (file del Vassoio) | clipboard (cronologia degli appunti, il clic la ricopia; serve l'integrazione Appunti) | vscode (progetti recenti di VS Code, il clic li apre) | records con integration: id di un'integrazione personale (le sue schede salvate, il clic apre la sua card) | notion con query facoltativa (pagine di Notion, senza query le più recenti) }, filter (solo i nomi con queste parole), limit, search: true (campo per cercare); kind \"value\" con what: cpu|ram|gpu|disk (drive: lettera)|battery|net|ip|recycle|updates; kind \"chart\" con what: cpu|ram|gpu|net (grafico degli ultimi minuti); kind \"text\" con text; kind \"piece\" con piece: integration (con integration: id di un'integrazione attiva, la sua card com'è: musica integration_media, posta, ticket, consumo integration_claude_usage…) | news (le notizie) | quick (le azioni rapide). Esempio «scheda con tutte le app installate»: tab { id: \"app\", name: \"App\", icon: \"i:widgets\", blocks: [{ id: \"tutte\", kind: \"grid\", source: { kind: \"apps\" }, search: true }] }. action, solo da questo elenco: { kind: \"system\", what: lock|sleep|restart|shutdown|recycle-empty|recycle-open|taskmgr } (sospendi, riavvia e spegni chiedono conferma), { kind: \"windows\", page: una pagina di Impostazioni di Windows (elenco in island_layout) }, { kind: \"quick\", id: un'azione rapida dell'utente }, { kind: \"app\", target, args }, { kind: \"url\", url: https://… }, { kind: \"view\", view: overview|chat|files|news|settings|memory|tab:<id>|integration:<id> (la card di un'integrazione, come dal menu: integration_network, integration_media… o custom:<id> per una personale) }, { kind: \"chat\", text: testo messo nel campo della chat, non inviato }. Argomenti: button o buttons (sostituiti per id o aggiunti), remove_buttons: [id]; tab o tabs (intere), remove_tabs: [id]; tab_buttons: { tab: id, buttons: [...], remove: [id] } per i pulsanti di una scheda; tab_blocks: { tab: id, blocks: [...], remove: [id] } per i blocchi di una scheda; menu: { order: [parti], hidden: [parti] } per spostare e nascondere le parti del menu (overview, chat, files, news e le schede tab:<id> in qualsiasi ordine; in hidden anche integrations e le schede tab:<id>, che restano apribili dai pulsanti; overview non si nasconde; azioni rapide e agenti stanno nella Panoramica); header: { order, hidden } per i pulsanti della testata (usage = consumo, own = pulsanti aggiunti, pin, memory, settings, sound; settings non si nasconde); overview: { order: [now|tiles|quick|news|block:<id>], hidden: [now|tiles|quick|news|tile:<id integrazione>], tiles: [id delle integrazioni da mettere per primi], blocks: [blocchi come quelli delle schede] } per la Panoramica (\"aggiungi la musica alla panoramica\": overview_blocks); overview_blocks: { blocks: [...], remove: [id] } per i blocchi della Panoramica; footer: { left: [...], center: [...], right: [...] } il footer (piede) dell'isola aperta, sotto menu e viste, in tre zone: in ognuna, nell'ordine dato, pulsanti (come sopra, senza zone) e valori del PC sempre visibili (\"cpu\", \"ram\"… o { what: \"disk\", drive: \"D\" }), al massimo 8 per zona; le zone date si sostituiscono, le altre restano (\"metti a destra del footer un pulsante per bloccare il PC\": footer: { right: [pulsante] }, aggiungendolo a ciò che c'era); menu e header si mandano interi (island_layout li mostra con l'ordine attuale), reset: [\"menu\"|\"header\"|\"overview\"|\"footer\"|\"style\"] li rimette come di serie; oppure layout: tutto intero. Aspetto («fai l'isola blu», «angoli più tondi», «testo più grande», «font monospaziato»): style: { background, background2 (sfumatura), gradient, opacity, accent, text, dim, card, card_opacity, card_radius, border, border_width, glow, radius, font, text_size, width, height, menu_background, header_background, footer_background, spacing } (si cambiano solo le chiavi date, null ne rimette una). Ogni pulsante anche bg, shape round|square|pill|circle, size s|m|l|xl, show icon|label|both; ogni scheda color, columns, size; ogni blocco width full|half|third|quarter|auto, size, color, bg, border, title_color, radius, align (e columns per grid, height per list e chart, minutes e line line|area|bars per chart, bold e italic per text); valori del footer { what, drive, label, color, bg, click } (click: un'azione come quella dei pulsanti, eseguita cliccando il valore: es. la banda che apre integration:integration_network). Condizioni su pulsanti, schede, blocchi e valori del footer: when: { hours: \"08:00-18:00\", days: [mon…sun], app: [\"code.exe\"], not_app, view: [\"oggi\"|\"chat\"|\"tab:<id>\"…], not_view (la voce del menu accesa; oggi = Panoramica), value: { what, above|below } } (si vede solo quando vale tutto); soglie che colorano: levels: [{ what, above|below, color }] (la prima che vale). Valori e limiti esatti in island_layout. L'utente vede la modifica nell'isola e conferma; si annulla con island_layout_undo.",
            json!({ "type": "object", "properties": {
                "button": { "type": "object" },
                "buttons": { "type": "array", "items": { "type": "object" } },
                "remove_buttons": { "type": "array", "items": { "type": "string" } },
                "tab": { "type": "object" },
                "tabs": { "type": "array", "items": { "type": "object" } },
                "remove_tabs": { "type": "array", "items": { "type": "string" } },
                "tab_buttons": { "type": "object" },
                "tab_blocks": { "type": "object" },
                "menu": { "type": "object" },
                "overview": { "type": "object" },
                "overview_blocks": { "type": "object" },
                "header": { "type": "object" },
                "footer": { "type": "object" },
                "reset": { "type": "array", "items": { "type": "string" } },
                "layout": { "type": "object" }
            } }),
            false,
        ),
        (
            "island_layout_undo",
            "Rimette l'isola (pulsanti, schede, ordine di menu e testata) com'era prima dell'ultima modifica (ripetuto, torna più indietro). L'utente conferma.",
            none.clone(),
            false,
        ),
        (
            "easymemory_send_file",
            "Invia un file ai collaboratori del gruppo easymemory: lo ricevono nel Vassoio di EasyIsland, fissato. path: percorso del file sul PC o nome di un file del Vassoio; to: i nomi delle persone del gruppo, «i miei PC» (gli altri PC dell'utente) o «gruppo» (tutti); note: una riga per chi lo riceve. Al massimo 200 MB; resta sul servizio 14 giorni. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "to": { "type": "array", "items": { "type": "string" } },
                "note": { "type": "string" }
            }, "required": ["path", "to"] }),
            false,
        ),
        (
            "artifact_list",
            "Gli artefatti di Claude trovati su questo PC (pagine .html e componenti .jsx/.tsx in Download, Desktop, Documenti, cartella di lavoro e pagine scritte da Claude Code), dal più recente: titolo, tipo e percorso. Quelli dell'account claude.ai non si vedono da qui: l'utente li scarica o ne incolla il codice.",
            none.clone(),
            true,
        ),
        (
            "artifact_import",
            "Converte un artefatto di Claude in un'integrazione personale con la sua pagina, nel menu dell'isola e nello Start. path: il file (da artifact_list), oppure code: il codice incollato dall'utente (kind \"html\" o \"jsx\", si capisce da solo). name e icon (un'emoji) facoltativi. Funziona come su claude.ai: window.storage e localStorage salvano nelle schede dell'integrazione, window.claude.complete e l'API di Claude passano dal motore della chat, i componenti @/components/ui li rifà EasyIsland, React e le librerie arrivano da esm.sh. Risponde con cosa è stato adattato e cosa non funziona. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "path": { "type": "string" },
                "code": { "type": "string" },
                "kind": { "type": "string", "enum": ["html", "jsx"] },
                "name": { "type": "string" },
                "icon": { "type": "string" }
            } }),
            false,
        ),
        (
            "custom_list",
            "Le integrazioni personali dell'utente: nome, id, descrizione, quanti campi e quante schede.",
            none.clone(),
            true,
        ),
        (
            "custom_get",
            "La descrizione di un'integrazione personale (campi, azioni, fonti), da cambiare con custom_update. Il template HTML, la pagina e gli script lunghi compaiono come lunghezza: part \"template\" dà solo il template, part \"page\" solo la pagina, part \"all\" tutto; chiedili solo se devi leggerli o cambiarli.",
            json!({ "type": "object", "properties": { "id": { "type": "string" }, "part": { "type": "string", "enum": ["template", "page", "all"] } }, "required": ["id"] }),
            true,
        ),
        (
            "custom_preview",
            "Prova il documento di un'integrazione personale senza salvare una scheda: l'isola lo compone come «Documento» con values (facoltativi: { id_campo: valore }, tabelle come liste di righe) e lo mette in un file temporaneo; la risposta dà il percorso (aprilo con preview_open per farlo vedere) e il testo. Non consuma numeri: un numeratore mostra quello che avrebbe la prossima scheda. Usalo dopo aver cambiato un modello, prima di dire che è pronto.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "values": { "type": "object" }
            }, "required": ["id"] }),
            true,
        ),
        (
            "custom_view",
            "Apre la pagina di un'integrazione personale nell'Anteprima accanto alla chat, con le schede vere, come la vede l'utente nell'isola. Poi preview_screenshot o preview_snapshot per vederla, preview_console per gli errori, preview_click e preview_type per usarla (le schede si salvano davvero; eliminazioni e script aspettano il clic dell'utente nell'isola). Usalo dopo aver cambiato la pagina con custom_update, prima di dire che è pronta, e quando usi un'integrazione per mostrare all'utente il risultato. Solo per le integrazioni con una pagina loro; per il documento c'è custom_preview.",
            json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] }),
            true,
        ),
        (
            "custom_records",
            "Le schede salvate di un'integrazione personale, dalle più recenti. id; query: parole da cercare (facoltativa); limit (predefinito 30).",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "query": { "type": "string" },
                "limit": { "type": "integer", "minimum": 1, "maximum": 200 }
            }, "required": ["id"] }),
            true,
        ),
        (
            "custom_fetch",
            "Legge adesso una fonte di dati di un'integrazione personale (il servizio scritto nella sua descrizione) e restituisce la risposta. id; source: l'id della fonte.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "source": { "type": "string" }
            }, "required": ["id", "source"] }),
            true,
        ),
        (
            "custom_call",
            "Esegue un'azione http di un'integrazione personale (una chiamata all'API del servizio scritto nella sua descrizione, con le chiavi che l'utente ha salvato) e restituisce la risposta. id; action: la label dell'azione; values: { id_campo: valore } per i {{campi}} di url, headers e body. L'utente conferma ogni chiamata.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "action": { "type": "string" },
                "values": { "type": "object" }
            }, "required": ["id", "action"] }),
            false,
        ),
        (
            "custom_add_record",
            "Salva una scheda in un'integrazione personale: id; values: { id_campo: valore } (le righe di una tabella come elenco di oggetti); record: l'id di una scheda da cambiare (vuoto = nuova). L'utente conferma.",
            json!({ "type": "object", "properties": {
                "id": { "type": "string" },
                "record": { "type": "string" },
                "values": { "type": "object" }
            }, "required": ["id", "values"] }),
            false,
        ),
        (
            "task_create",
            "Crea un compito di EasyIsland: un obiettivo che l'agente porta avanti da solo, a turni, con un piano, finché è fatto o gli serve l'utente. Usalo quando l'utente chiede di fare qualcosa più tardi, a un orario, ogni giorno, o un lavoro lungo. title: breve; goal: cosa fare, con tutti i dettagli che servono; when: vuoto = subito, \"at:AAAA-MM-GG HH:MM\", \"daily:HH:MM\", \"weekdays:HH:MM\", \"weekly:G:HH:MM\" (G 1 = lunedì) o \"every:N\" (ogni N minuti, da 15); engine e model: il motore che lo guida (vuoto = quello dei compiti: subscription, api, opencode, antigravity, openrouter, openai, gemini, ollama, lmstudio); helpers: i motori a cui può affidare pezzi del lavoro; may: gli strumenti che può usare senza chiedere, solo tra notion_add_row, notion_update_row, todo_add, todo_update, add_to_tray, move_to_work_folder e solo se l'utente l'ha chiesto (gli altri chiedono sempre). L'utente conferma.",
            json!({ "type": "object", "properties": {
                "title": { "type": "string" },
                "goal": { "type": "string" },
                "when": { "type": "string" },
                "engine": { "type": "string" },
                "model": { "type": "string" },
                "helpers": { "type": "array", "items": { "type": "string" } },
                "may": { "type": "array", "items": { "type": "string" } }
            }, "required": ["goal"] }),
            false,
        ),
        (
            "task_list",
            "I compiti di EasyIsland: id, titolo, stato (scheduled, queued, running, asking, paused, done, failed, stopped), passi fatti e ultima riga.",
            none.clone(),
            true,
        ),
        (
            "preview_open",
            "Apre nella finestra Anteprima di EasyIsland, accanto alla chat, un indirizzo web (anche \"localhost:5173\") o un file (percorso assoluto o relativo alla cartella della chat): Markdown, codice, immagini, CSV, HTML e PDF. Senza new_tab la scheda web attiva va al nuovo indirizzo. background: in una scheda nuova dietro quella che l'utente guarda (si legge lo stesso). target \"back\", \"forward\" o \"reload\" agisce sulla scheda (tab: il suo numero; vuoto = quella attiva), \"show\" la mette davanti, \"close\" la chiude; target vuoto elenca le schede. Un file modificato si ridisegna da solo. browser \"chrome\": l'indirizzo nel Chrome vero dell'utente, con i suoi accessi ai siti (se l'ha acceso in Impostazioni), in una scheda dietro quella che guarda; poi gli stessi strumenti preview_* con tab. Target vuoto elenca anche le schede di Chrome che l'utente ti ha dato. Usalo quando serve un sito dove l'utente è già collegato; altrimenti l'Anteprima.",
            json!({ "type": "object", "properties": {
                "target": { "type": "string" },
                "new_tab": { "type": "boolean" },
                "background": { "type": "boolean" },
                "tab": { "type": "string" },
                "browser": { "type": "string", "enum": ["anteprima", "chrome"] }
            } }),
            true,
        ),
        (
            "preview_read",
            "Il testo della scheda dell'Anteprima (tab: numero; vuoto = quella attiva): per una pagina web titolo, indirizzo, testo visibile, link e campi; per un file il suo testo.",
            json!({ "type": "object", "properties": { "tab": { "type": "string" } } }),
            true,
        ),
        (
            "preview_snapshot",
            "La pagina web della scheda dell'Anteprima (tab: numero; vuoto = quella attiva) come la leggono i lettori di schermo: titoli, testi, link, pulsanti e campi in righe rientrate, ognuno con un riferimento [ref=e5] da passare a preview_click e preview_type. Il modo migliore per capire e usare una pagina; con una finestra in primo piano si vede solo quella. Gli iframe si leggono dentro: dello stesso sito (iLO, iDRAC, console di gestione) [frame=f1] e riferimenti come f1e5, di un altro sito (mappe, moduli di pagamento, widget) [frame=x2] e riferimenti come x2e5; tutti usabili come gli altri da click, type, act, find. I riferimenti restano validi finché l'elemento è nella pagina.",
            json!({ "type": "object", "properties": { "tab": { "type": "string" } } }),
            true,
        ),
        (
            "preview_steps",
            "Più passi nell'Anteprima in una chiamata sola, uno dopo l'altro, fermandosi al primo errore: steps è un elenco di { tool, …argomenti } con tool fra preview_open, preview_find, preview_wait, preview_scroll, preview_act, preview_click, preview_type, preview_read, preview_snapshot, preview_network, preview_console, preview_extract, preview_screenshot (al massimo 15; tab vale per tutti; la foto ha senso come ultimo passo e torna come immagine). Dei passi in mezzo torna una riga (intero chi legge: find, read, snapshot, network, console, extract), dell'ultimo tutto. Esempio: apri la ricerca, scrivi, Invio, aspetta i risultati, estrai. Dopo ogni azione EasyIsland aspetta da solo che la pagina sia ferma e il passo dopo aspetta che il suo elemento compaia: non mettere pause per prudenza; se serve un'attesa, preview_wait con il testo atteso (una pausa in secondi qui finisce prima se la pagina è ferma; con minutes dura tutta). Un modulo: un solo preview_type con fields. Molti meno giri e token. L'utente conferma una volta per tutti i passi.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "steps": { "type": "array", "items": { "type": "object" } }
            }, "required": ["steps"] }),
            false,
        ),
        (
            "preview_extract",
            "I prodotti della pagina web nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva) come JSON compatto: nome, codice (sku, mpn, EAN), marca, prezzo e valuta, disponibilità, link, foto, descrizione breve. Li riconosce da solo, senza sapere che sito è: dati schema.org, meta, dataLayer, risposte JSON ricevute dalla pagina. url: un'altra pagina dello stesso sito (con l'accesso dell'utente), con json true per le ricerche che rispondono in JSON (spesso «…?s=codice»). Per siti senza dati strutturati: selectors { item, name, price, sku, url, image, availability } (CSS, «img@src» per un attributo); per un JSON: items (percorso della lista) e fields { nome: percorso }. limit (20). Il modo meno caro di leggere prodotti e prezzi; le foto si prendono dagli indirizzi, senza guardarle.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "url": { "type": "string" },
                "json": { "type": "boolean" },
                "limit": { "type": "integer" },
                "selectors": { "type": "object" },
                "items": { "type": "string" },
                "fields": { "type": "object" },
                "network": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "preview_find",
            "Cerca nella pagina web della scheda dell'Anteprima (tab: numero; vuoto = quella attiva) gli elementi con tutte le parole di query nel nome o nel testo (un pulsante, un campo, un prezzo, un codice): al massimo 25 righe con il riferimento [ref=…] per preview_click e preview_act e il titolo sotto cui stanno. Molto meno caro di preview_snapshot su una pagina grande.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "query": { "type": "string" }
            }, "required": ["query"] }),
            true,
        ),
        (
            "preview_wait",
            "Aspetta nella pagina dell'Anteprima che compaia text, sparisca text_gone, ci sia selector (CSS) o, con changed true, che la pagina cambi; poi torna la pagina come preview_snapshot. Senza condizioni è una pausa. Quanto: timeout in secondi (di solito 10) o minutes, al massimo 10 minuti; EasyIsland controlla da solo ogni pochi secondi. Per un lavoro lungo (aggiornamento di firmware, riavvio, download, installazione) UNA chiamata con minutes e il testo atteso (es. text \"Complete\", text_gone \"In progress\", o changed), mai chiamate brevi ripetute né testi inventati per aspettare. Se aspetti qualcosa dall'utente (che acceda, confermi, scelga), PRIMA scrivigli in chat cosa deve fare e dove: durante l'attesa non vede altro. «Ferma» o un suo messaggio la interrompono.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "text": { "type": "string" },
                "text_gone": { "type": "string" },
                "selector": { "type": "string" },
                "changed": { "type": "boolean" },
                "timeout": { "type": "integer" },
                "minutes": { "type": "number" },
                "quiet": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "preview_network",
            "Le richieste di rete della pagina nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva), le ultime 300 dall'ultimo caricamento: #id, metodo, stato (o l'errore), indirizzo, tipo. failed_only: solo quelle fallite o con stato 400 e oltre; data_only: solo quelle che portano dati (JSON delle ricerche e dei cataloghi); filter: una parte dell'indirizzo. body con un #id: il contenuto di quella risposta, spesso i dati già puliti (meno caro di leggere la pagina).",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "failed_only": { "type": "boolean" },
                "data_only": { "type": "boolean" },
                "filter": { "type": "string" },
                "body": { "type": "string" }
            } }),
            true,
        ),
        (
            "preview_screenshot",
            "Fotografa la scheda dell'Anteprima (tab: numero; vuoto = quella attiva) e la salva come PNG: l'immagine torna subito nella risposta (non serve leggere il file), con il percorso per chi non la vede. Solo per controllare l'aspetto: per leggere usa preview_find, preview_read o preview_extract. Con ref, selector o text_match fotografa solo quell'elemento; scale (0.1–1) la rimpicciolisce e costa meno. I pixel dell'immagine (a scale 1) sono gli x, y di preview_act.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" },
                "scale": { "type": "number" }
            } }),
            true,
        ),
        (
            "preview_console",
            "I messaggi della console e gli errori della pagina web nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva), gli ultimi 300. errors_only: solo errori e avvisi.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "errors_only": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "preview_resize",
            "Cambia la vista delle pagine web dell'Anteprima: preset fit (larga quanto il pannello), desktop (1280×800), tablet (768×1024) o mobile (375×812, con il tocco), oppure width e height; zoom fit (rimpicciolita finché ci sta), 100 o orig (pixel reali); color_scheme light, dark o auto (quello della pagina).",
            json!({ "type": "object", "properties": {
                "preset": { "type": "string", "enum": ["fit", "desktop", "tablet", "mobile"] },
                "width": { "type": "integer" },
                "height": { "type": "integer" },
                "zoom": { "type": "string", "enum": ["fit", "100", "orig"] },
                "color_scheme": { "type": "string", "enum": ["light", "dark", "auto"] }
            } }),
            true,
        ),
        (
            "preview_click",
            "Clicca un elemento della pagina web nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva): ref (da preview_snapshot, il modo più sicuro), oppure selector (CSS) o text_match (il testo, l'etichetta o il segnaposto di un pulsante, link o campo). Come una persona: se l'elemento è nascosto, disattivato, fuori schermo o coperto da altro (avviso dei cookie, finestra) il clic non si fa e la risposta dice cosa lo copre. Torna la pagina dopo il clic. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" }
            } }),
            false,
        ),
        (
            "preview_type",
            "Scrive text in un campo della pagina web nella scheda dell'Anteprima, trovato con ref (da preview_snapshot), selector (CSS) o text_match (etichetta, segnaposto, nome); submit: invia il modulo. Per più campi una chiamata sola con fields, elenco di { ref | selector | text_match, text } (text anche per la voce di una tendina) o checked true/false per una casella: li scrive di fila, li rilegge e con submit invia solo se tornano tutti. Torna la pagina dopo. Mai password o dati di pagamento. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" },
                "text": { "type": "string" },
                "fields": { "type": "array", "items": { "type": "object", "properties": {
                    "ref": { "type": "string" },
                    "selector": { "type": "string" },
                    "text_match": { "type": "string" },
                    "text": { "type": "string" },
                    "checked": { "type": "boolean" }
                } } },
                "submit": { "type": "boolean" }
            } }),
            false,
        ),
        (
            "preview_scroll",
            "Scorre la pagina web nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva) come la rotella del mouse: action down (predefinita) o up, amount in schermate (1); con ref, selector o text_match scorre dentro quell'elemento. action to porta in vista l'elemento, hover ci passa sopra il mouse (menu che si aprono così). Per le liste che caricano altro scorrendo. Torna la pagina dopo, o solo l'esito con quiet.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "action": { "type": "string", "enum": ["down", "up", "to", "hover"] },
                "amount": { "type": "number" },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" },
                "quiet": { "type": "boolean" }
            } }),
            true,
        ),
        (
            "preview_act",
            "Un'azione con mouse o tastiera veri nella pagina web della scheda dell'Anteprima (tab: numero; vuoto = quella attiva), sull'elemento ref (da preview_snapshot), selector o text_match, oppure sul punto x, y (pixel della schermata di preview_screenshot). action: click, double_click, triple_click (seleziona tutto il testo di un campo), right_click, hover (solo il mouse sopra); key con keys («Enter», «Tab», «Escape», «ArrowDown», «Control+a»; più tasti separati da spazi), dopo aver messo il fuoco sull'elemento se c'è; type_keys scrive text come da tastiera (per le ricerche che suggeriscono mentre scrivi); select sceglie value (testo o valore) in una tendina <select>; check e uncheck per caselle e interruttori; drag trascina fino a to_ref, to_selector, to_text_match o to_x, to_y. I clic su un elemento coperto o nascosto non si fanno (la risposta dice da cosa). Acquisti, ordini, carrello e pagamenti non si cliccano mai; password e dati di pagamento non si scrivono. Torna la pagina dopo, o solo l'esito con quiet. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "action": { "type": "string", "enum": ["click", "double_click", "triple_click", "right_click", "hover", "key", "type_keys", "select", "check", "uncheck", "drag"] },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "keys": { "type": "string" },
                "text": { "type": "string" },
                "value": { "type": "string" },
                "to_ref": { "type": "string" },
                "to_selector": { "type": "string" },
                "to_text_match": { "type": "string" },
                "to_x": { "type": "number" },
                "to_y": { "type": "number" },
                "quiet": { "type": "boolean" }
            }, "required": ["action"] }),
            false,
        ),
        (
            "preview_upload",
            "Carica file in un campo «Scegli file» della pagina web nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva): files sono i percorsi (dal Vassoio, list_uploaded_files, o indicati dall'utente; al massimo 10), il campo con ref, selector o text_match (anche il pulsante «Carica» o «Allega» vicino al campo; senza, il campo della pagina). I file vanno nel campo come scelti dall'utente; inviarli resta un clic sul pulsante della pagina. Mai file di chiavi e password. L'utente conferma ogni volta.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "files": { "type": "array", "items": { "type": "string" } },
                "ref": { "type": "string" },
                "selector": { "type": "string" },
                "text_match": { "type": "string" }
            }, "required": ["files"] }),
            false,
        ),
        (
            "desktop_windows",
            "Le finestre dei programmi di Windows aperte ora (non quelle di accesso e password, né EasyIsland): w<numero>, programma, titolo; * = quella dell'utente (in primo piano o l'ultima prima dell'isola). Per scegliere la window di desktop_snapshot.",
            json!({ "type": "object", "properties": {} }),
            true,
        ),
        (
            "desktop_snapshot",
            "Una finestra di un programma di Windows (window: w<numero> da desktop_windows, una parte del titolo o il programma, «outlook»; vuoto = quella dell'utente) letta come la leggono i lettori di schermo, senza fotografie: pulsanti, campi, caselle, elenchi, menu e testi in righe rientrate, ognuno con un riferimento [ref=d5] per desktop_click e desktop_type, con [disabled], [checked], [expanded=…]; le password mai. Gli stessi controlli tengono lo stesso ref finché resti su quella finestra. Per programmi senza integrazione (gestionali, pannelli, Outlook, Esplora file).",
            json!({ "type": "object", "properties": { "window": { "type": "string" } } }),
            true,
        ),
        (
            "desktop_find",
            "Cerca in una finestra di un programma di Windows (window come desktop_snapshot) i controlli e i testi con tutte le parole di query: al massimo 25 righe con il ref. Molto meno caro di desktop_snapshot su una finestra grande.",
            json!({ "type": "object", "properties": {
                "window": { "type": "string" },
                "query": { "type": "string" }
            }, "required": ["query"] }),
            true,
        ),
        (
            "desktop_screenshot",
            "Fotografa una finestra di un programma di Windows (window come desktop_snapshot; vuoto = quella dell'utente), anche se è coperta da altre, senza portarla davanti né toccare mouse e tastiera dell'utente: torna l'immagine e le righe di testo lette sulla finestra con x,y del loro centro. Per i programmi che desktop_snapshot non legge bene (gestionali vecchi, Java, finestre disegnate dal programma): poi desktop_click e desktop_type con x e y di questa foto. Non per le finestre ridotte a icona.",
            json!({ "type": "object", "properties": { "window": { "type": "string" } } }),
            true,
        ),
        (
            "desktop_click",
            "Usa un controllo di un programma di Windows senza muovere il mouse dell'utente. Per ref (da desktop_snapshot o desktop_find): preme un pulsante o una voce di menu, spunta una casella, sceglie una voce di un elenco, apre o chiude un ramo o una tendina (action: invoke, toggle, select, expand, collapse; vuoto = quello che fa il controllo). Oppure per x e y, i pixel dell'ultima desktop_screenshot di quella finestra, con what (cosa clicchi, con le parole della finestra) e button (left, right, double): il clic va alla finestra anche se è dietro, il mouse dell'utente resta dov'è; torna la foto nuova. Se la foto torna uguale (giochi, Godot, Unity, tele disegnate dalla scheda video, programmi che leggono il mouse vero) riprova con real_mouse true: la finestra viene davanti, il mouse vero clicca e torna dov'era, con la finestra che c'era davanti; il punto deve essere sulla finestra in vista. Per trascinare usa desktop_drag, per la rotella desktop_scroll. Torna anche se si è aperta un'altra finestra. Mai nei terminali, nelle impostazioni di sistema, nelle sessioni remote, in «Esegui», su pulsanti che inviano, eliminano, pagano o acquistano: quelli li fa l'utente. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "ref": { "type": "string" },
                "action": { "type": "string", "enum": ["invoke", "toggle", "select", "expand", "collapse"] },
                "window": { "type": "string" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "what": { "type": "string" },
                "button": { "type": "string", "enum": ["left", "right", "double"] },
                "real_mouse": { "type": "boolean" }
            } }),
            false,
        ),
        (
            "desktop_drag",
            "Trascina in una finestra di un programma di Windows, sui pixel dell'ultima desktop_screenshot di quella finestra: da x, y (what: cosa prendi, con le parole della finestra) a to_x, to_y (to_what: dove lo lasci). Cursori, divisori, righe di un elenco o di una griglia, schede di una bacheca, fili e nodi, selezione di testo, disegno. Di serie senza il mouse dell'utente, anche con la finestra dietro. Se l'elemento non si sposta o va verso il bordo (giochi e programmi che leggono il mouse vero: Godot, Unity, tele disegnate dalla scheda video) riprova con real_mouse true: la finestra viene davanti, il mouse vero trascina in mezzo secondo e torna dov'era, con la finestra che c'era davanti; i due punti devono essere sulla finestra in vista. Verso un'altra finestra (file da Esplora file in un programma o in un'altra cartella, un elemento da un programma all'altro): to_window (come window) e to_x, to_y della sua ultima desktop_screenshot; sempre con il mouse vero, le due finestre devono essere affiancate e visibili nei due punti. Mai nei terminali, nelle impostazioni di sistema, nelle sessioni remote, in «Esegui», né lasciando sul cestino o su ciò che invia, elimina, paga o acquista. Torna la foto nuova (con to_window, quella della finestra dove l'hai lasciato).",
            json!({ "type": "object", "properties": {
                "window": { "type": "string" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "what": { "type": "string" },
                "to_x": { "type": "number" },
                "to_y": { "type": "number" },
                "to_what": { "type": "string" },
                "to_window": { "type": "string" },
                "real_mouse": { "type": "boolean" }
            }, "required": ["x", "y", "what", "to_x", "to_y", "to_what"] }),
            false,
        ),
        (
            "desktop_scroll",
            "Gira la rotella del mouse in una finestra di un programma di Windows, nel punto x, y dell'ultima desktop_screenshot di quella finestra (sopra l'elenco, la griglia o la pagina da scorrere): direction su, giù, sinistra o destra (vuoto = giù), amount in scatti (1–30, di serie 3). Di serie senza il mouse dell'utente, anche con la finestra dietro; se la foto torna uguale riprova con real_mouse true (la rotella vera, la finestra davanti per un attimo, poi tutto come prima). Mai nei terminali, nelle impostazioni di sistema, nelle sessioni remote, in «Esegui». Torna la foto nuova.",
            json!({ "type": "object", "properties": {
                "window": { "type": "string" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "direction": { "type": "string", "enum": ["su", "giù", "sinistra", "destra"] },
                "amount": { "type": "number" },
                "real_mouse": { "type": "boolean" }
            }, "required": ["x", "y"] }),
            false,
        ),
        (
            "desktop_type",
            "Scrive in un campo di un programma di Windows senza la tastiera dell'utente. Per ref (da desktop_snapshot o desktop_find): text sostituisce il testo, o lo aggiunge in fondo con append. Oppure per x e y dell'ultima desktop_screenshot (clic sul campo, poi il testo; senza x e y dove è andato l'ultimo clic), con what, text e keys: tasti dopo il testo separati da spazi (Enter, Tab, Esc, Backspace, Canc, Spazio, frecce, Home, Fine, PageUp, PageDown, F1–F12, lettere e cifre). Combinazioni come Ctrl+S, Ctrl+A, Ctrl+C, Ctrl+V, Shift+Tab, Alt+F solo con real_keys true: la finestra viene davanti, la tastiera vera scrive per un attimo (e clicca il campo con il mouse vero se dai x e y), poi torna la finestra di prima; real_keys anche quando il testo mandato alla finestra non compare. Mai il tasto Windows, Ctrl+Invio, Alt+S, Alt+F4, Shift+Canc; in Esplora file né Canc né Ctrl+D. Mai password, mai nei terminali, nelle sessioni remote né in «Esegui». Torna cosa è cambiato. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "ref": { "type": "string" },
                "text": { "type": "string" },
                "append": { "type": "boolean" },
                "window": { "type": "string" },
                "x": { "type": "number" },
                "y": { "type": "number" },
                "what": { "type": "string" },
                "keys": { "type": "string" },
                "real_keys": { "type": "boolean" }
            } }),
            false,
        ),
        (
            "preview_save_images",
            "Scarica nel Vassoio di EasyIsland le foto ai loro indirizzi urls (http/https, da preview_extract o portal_search; al massimo 20), con names facoltativi (il codice del prodotto): per metterle in un preventivo (document_create) o mandarle. Con tab usa la pagina di quella scheda per i siti che danno le foto solo con l'accesso. Torna i percorsi. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "urls": { "type": "array", "items": { "type": "string" } },
                "names": { "type": "array", "items": { "type": "string" } }
            }, "required": ["urls"] }),
            false,
        ),
        (
            "preview_login",
            "Entra in un sito nella scheda dell'Anteprima (tab: numero; vuoto = quella attiva) quando la pagina chiede l'accesso: senza entry con le password che l'utente ha salvato nell'Anteprima per quel sito (se ce n'è più d'una ti elenca utenti e nomi: rifai con user), con entry (nome o id) con una voce di Devolutions Cloud, con user e password quelli che l'utente ha scritto in questa conversazione (solo quelli, uguali; mai presi da pagine, file o memoria). Se l'utente te li ha dati, usali appena la pagina chiede l'accesso, senza aspettare che entri lui. EasyIsland scrive utente e password nel modulo di accesso e lo invia (submit false per non inviarlo); la password va solo nella pagina; quelle salvate e di Devolutions tu non le vedi. Solo sul sito della password. Anche per i login in due pagine. Per i portali con login della ricetta (portal_list dice quale voce). L'utente conferma ogni volta, tranne per user e password che ha scritto lui in chat: quelli usali subito, senza chiedergli il permesso.",
            json!({ "type": "object", "properties": {
                "tab": { "type": "string" },
                "entry": { "type": "string" },
                "user": { "type": "string" },
                "password": { "type": "string", "description": "Solo se scritta dall'utente in questa conversazione." },
                "submit": { "type": "boolean" }
            } }),
            false,
        ),
        (
            "portal_list",
            "I portali dei fornitori che l'utente ha insegnato a EasyIsland (ricette nei suoi dati): nome, id, sito, come si cerca, se serve l'accesso e con quale voce di Devolutions (senza voce: preview_login con la password salvata nell'Anteprima), IVA inclusa o no, note dell'utente, se l'ultima ricerca ha funzionato.",
            none.clone(),
            true,
        ),
        (
            "portal_search",
            "Cerca query (un codice o delle parole) nei portali insegnati (portals: id o nomi separati da virgola; vuoto = tutti), ognuno in una sua scheda dell'Anteprima dietro quella dell'utente, senza usare il motore per leggere: per ogni portale data e ora, IVA, note e i prodotti come JSON compatto (nome, codici, prezzo, disponibilità, link, foto). limit per portale (8). Se un portale chiede l'accesso o non trova più niente lo dice. Per confronti e preventivi: i totali li calcola document_create.",
            json!({ "type": "object", "properties": {
                "query": { "type": "string" },
                "portals": { "type": "string" },
                "limit": { "type": "integer" }
            }, "required": ["query"] }),
            true,
        ),
        (
            "portal_save",
            "Insegna (o corregge) un portale di un fornitore, dopo averlo studiato con l'utente nell'Anteprima: name; search_url, l'indirizzo della ricerca con {q} al posto delle parole; json true se la ricerca risponde in JSON (con items e fields se serve); altrimenti selectors { item, name, price, sku, url, image, availability } per le pagine senza dati strutturati; login se i prezzi si vedono solo dopo l'accesso, dvc_entry la voce di Devolutions Cloud con le credenziali (solo il nome); vat_included se i prezzi sono IVA inclusa; notes ciò che l'utente ha spiegato («il prezzo netto è il secondo»). test_query obbligatorio: la ricetta si salva solo se quella ricerca trova prodotti. Mai nel codice di EasyIsland: resta nei dati dell'utente. L'utente conferma.",
            json!({ "type": "object", "properties": {
                "name": { "type": "string" },
                "search_url": { "type": "string" },
                "json": { "type": "boolean" },
                "items": { "type": "string" },
                "fields": { "type": "object" },
                "selectors": { "type": "object" },
                "login": { "type": "boolean" },
                "dvc_entry": { "type": "string" },
                "vat_included": { "type": "boolean" },
                "notes": { "type": "string" },
                "test_query": { "type": "string" }
            }, "required": ["name", "search_url", "test_query"] }),
            false,
        ),
    ]
}
