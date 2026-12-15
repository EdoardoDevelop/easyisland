# Anteprima nel browser: tutte le query string

Con `npm run dev` l'app gira nel browser, all'indirizzo `http://localhost:1420/`, senza Rust. L'URL decide la scena, la lingua, il tema e qualsiasi impostazione che sia un valore semplice. I parametri senza valore vanno scritti da soli: `?scene=chat&terminal&pane`. `wide` dà all'isola tutta la finestra del browser come area di lavoro (per vedere la chat larga, con `islandWidth`). `launcher=true`: il Launcher, l'isola aperta a tutta la finestra del browser (anche con una scena, es. `?scene=chat&launcher=true`).

Dove si leggono:
- `src/main.ts`: parametri generali e sovrascrittura delle impostazioni;
- `dev/scenes.ts`: le scene;
- `src/core/i18n.ts`: `lang`;
- `src/settings/main.ts` e `src/memory/main.ts`: le loro pagine.

**Se aggiungi una scena o un parametro, aggiorna questo file.**

## Parametri generali dell'isola (`index.html`)

| Query | Effetto |
|---|---|
| `scene=<nome>` | prepara una scena (vedi sotto); funziona solo con il server di sviluppo |
| `lang=en` / `lang=it` | lingua dell'interfaccia (vale per ogni pagina) |
| `ui=classic` | il look originale (`theme.style`) |
| `scheme=light` / `scheme=auto` | modo chiaro o automatico (`theme.scheme`; scuro se assente) |
| `character=<id>` | il personaggio (`theme.character`, per esempio `drop`) |
| `bg=dark` / `bg=<colore CSS>` | fondo della pagina (`#` va scritto `%23`: `bg=%23ffffff`) |

## Impostazioni dall'URL

Ogni chiave di `Settings` (`src/core/state.ts`) presente in `DEFAULT_SETTINGS` si può sovrascrivere dall'URL. La conversione segue il tipo del valore di serie:
- **numero**: `iconSize=32`;
- **sì/no**: `true` oppure `false`, e qualsiasi altro valore vale `false`;
- **elenco**: valori separati da virgola, e vuoto vuol dire elenco vuoto (`activeIntegrations=` spegne tutte le integrazioni);
- **testo**: il valore così com'è.

Esempio per le animazioni (`src/core/motion.ts`): `?animations=sobrie`; per vedere l'apertura in una scena: `window.island.collapse(true)` e poi `window.island.expand("overview")` dalla console (dopo un `expand` così l'anteprima non richiude più). `settings.html` legge anche lei `animations`.

Le chiavi che non sono in `DEFAULT_SETTINGS` vengono ignorate. Lo stesso vale, in pratica, per quelle che contengono un oggetto, perché il valore diventerebbe un testo. Tutte queste chiavi si preparano solo nelle scene.

Nel browser, `hooksInstalled` parte da `true`, così la card di Claude Code è visibile.

### Generali e lingua

| Chiave | Valori | Di serie |
|---|---|---|
| `language` | `it`, `en`, `""` (quella di Windows) | `""` (per l'anteprima usa `lang`) |
| `soundEnabled` | `true`/`false` | `true` |
| `soundVolume` | 0–1 | `0.12` |
| `autoCloseInterval` | secondi | `15` |
| `absenceInterval` | secondi | `180` |
| `autostart` | `true`/`false` | `false` |
| `updateCheck` | `true`/`false` | `true` |
| `schemaVersion` | numero | `2` (non toccare) |
| `screen` | `primary`, `cursor`, `monitor:<nome>` | `primary` |

### Posizione e forma dell'isola

| Chiave | Valori | Di serie |
|---|---|---|
| `anchorV` | `top`, `middle`, `bottom` | `top` |
| `anchorH` | `left`, `center`, `right` | `center` |
| `offsetX`, `offsetY` | px dalla posizione di partenza | `0` |
| `glueEdges` | `true`/`false` | `true` |
| `overTaskbar` | `true`/`false` | `false` |
| `islandWidth` | px | `640` |
| `islandHeight` | px; `0` = l'altezza di ogni vista | `0` |
| `islandPlace` | `character`, `top`, `center`, `bottom` | `character` |
| `islandApp` | `true`/`false` | `false` |
| `stayOpenByUser` | `true`/`false` | `false` |
| `closeButton` | `true`/`false` | `true` |
| `followCursorCompact` | `true`/`false` | `false` |
| `quietFullscreen` | `true`/`false` | `true` |

### Isola chiusa, passaggio del mouse e striscia

| Chiave | Valori | Di serie |
|---|---|---|
| `iconStyle` | `character`, `dot`, `none` | `character` |
| `iconSize` | px | `24` |
| `hoverStyle` | `icon`, `bar` | `icon` |
| `hoverSize` | px | `40` |
| `openDelay` | secondi; `0` = solo al clic | `0.6` |
| `revealDuration` | secondi | `8` |
| `compactStrip` | `right`, `left`, `off` | `right` |
| `appBar` | `true`/`false` | `true` |
| `appBarLook` | `both`, `icon`, `text` | `both` |
| `appBarMax` | numero | `6` |
| `appBarName` | `true`/`false` | `true` |

### Barra fissa

Nel browser la fascia non si disegna: la disegna la finestra del personaggio solo dentro Tauri (`characterMode` in `island.ts`). `fixedBar=top|bottom` sposta soltanto l'isola contro il bordo, nella posizione indicata da `fixedBarSlot`; le card degli elementi di sistema si vedono con `?scene=barcard`.

| Chiave | Valori | Di serie |
|---|---|---|
| `fixedBar` | `""`, `top`, `bottom` | `""` |
| `fixedBarSlot` | `start`, `center`, `end` | `center` |
| `fixedBarItems` | elenco di elementi (vedi `BarItem` in `state.ts`) | vuoto |
| `fixedBarBackground` | `""`, `transparent`, `#rrggbb` (`%23rrggbb`) | `""` |
| `fixedBarHeight` | px; `0` = automatica | `0` |

### Isola aperta, menu e intestazione

| Chiave | Valori | Di serie |
|---|---|---|
| `searchBar` | `true`/`false` | `true` |
| `menuCharacter` | `large`, `medium`, `small` | `large` |
| `characterBubble` | `true`/`false` | `true` |
| `integrationTabs` | elenco di id di integrazione | vuoto |
| `pillOrder`, `tabOrder` | elenco di id | vuoto |
| `lockOrder` | `true`/`false` | `false` |
| `contextActions` | `true`/`false` | `true` |
| `greeting` | `true`/`false` | `true` |
| `greetingPlace` | `center`, `character` | `center` |

### Notifiche e «Davanti al cliente»

| Chiave | Valori | Di serie |
|---|---|---|
| `notify` | `all`, `alerts`, `permissions` | `all` |
| `presenceMeeting` | `true`/`false` | `true` |
| `presenceRemote` | `true`/`false` | `true` |
| `presenceApps` | elenco di eseguibili | vuoto |
| `presenceMode` | `hide`, `silent` | `hide` |
| `momentDownloads`, `momentErrors`, `momentServers` | `true`/`false` | `true` |
| `clearSecrets` | `true`/`false` | `true` |

### Chat e motori

| Chiave | Valori | Di serie |
|---|---|---|
| `chatEngine` | `subscription`, `api`, `opencode`, `antigravity`, `openrouter`, `openai`, `gemini`, `ollama`, `lmstudio` | `subscription` |
| `model` | modello Claude per la chiave API | `claude-opus-5-5` |
| `cliModel` | alias per Claude Code; `""` = quello di serie | `""` |
| `chatHistory` | `true`/`false` | `true` |
| `agentTools` | `true`/`false` | `true` |
| `chatTerminal` | `true`/`false` | `false` |
| `chatFolder` | percorso; `""` = la cartella dell'utente | `""` |
| `chatPreview` | `true`/`false` | `true` |
| `previewDocked` | `true`/`false` | `false` |
| `previewWidth` | px; `0` = la solita | `0` |
| `chatInstructions` | testo | `""` |
| `opencodeWatch` | `true`/`false` | `false` |
| `memoryEngine` | `""` o id di un motore | `""` |
| `rememberNow` | `true` / `false` | `true` |
| `brainTickets` | `true` / `false` | `true` |
| `brainMail` | `true` / `false` | `true` |
| `brainPromises` | `true` / `false` | `true` |
| `momentCalls` | `true` / `false` | `true` |
| `tasksEngine` | `""` (quello della chat) o id di un motore | `""` |
| `tasksMaxTurns` | numero | `12` |
| `tasksMaxMinutes` | minuti | `30` |

### Agenti di codice e riepiloghi

| Chiave | Valori | Di serie |
|---|---|---|
| `hooksInstalled` | `true`/`false` | `true` nel browser |
| `weeklyRecap` | `true`/`false` | `true` |
| `dailyRecap` | `both`, `morning`, `evening`, `off` | `both` |
| `eveningHour` | 12–23 | `18` |
| `dailyAi` | `""`, `memory`, `chat` o id di un motore | `""` |
| `dailyTelegram` | `true`/`false` | `false` |

### Integrazioni

| Chiave | Valori | Di serie |
|---|---|---|
| `activeIntegrations` | elenco di id (`integration_media`, `integration_weather`, `integration_claude_usage`…; vedi `src/integrations/`) | `integration_resend,integration_n8n,integration_vercel,integration_github` |

### Scorciatoie

Si scrivono come nelle Impostazioni, per esempio `hotkeyOpen=Ctrl%2BSpace`, perché il `+` nell'URL va scritto `%2B`. `""` le spegne.

| Chiave | Di serie |
|---|---|
| `hotkeyOpen` | `Ctrl+Space` |
| `hotkeyAsk` | `Ctrl+Alt+K` |
| `hotkeyClipboard` | `Ctrl+Alt+H` |
| `hotkeyScreenshot` | `Ctrl+Alt+Shift+S` |
| `hotkeyPending` | `Ctrl+Alt+Shift+P` |
| `hotkeySession` | `Ctrl+Alt+Shift+T` |
| `hotkeyNextPill` | `""` |
| `hotkeyMute` | `""` |
| `hotkeySelectionMenu` | `Win+Alt+A` |
| `hotkeyCollect` | `Ctrl+Alt+Shift+R` |
| `hotkeyRemember` | `Win+Alt+M` |
| `hotkeyTalk` | `Win+Alt+V` |

### Non impostabili dall'URL

Queste chiavi contengono oggetti, o elenchi di oggetti, oppure non hanno un valore di serie in `DEFAULT_SETTINGS`. Si preparano nelle scene.

| Chiave | Tipo di valore |
|---|---|
| `theme` | oggetto; dall'URL solo con `character`, `ui` e `scheme` |
| `integrationConfig` | oggetto con le opzioni di meteo, 3CX, Notion e RDM |
| `integrationTabIcons`, `integrationColors` | oggetto |
| `reactions` | oggetto |
| `suggestionsSnoozed` | oggetto |
| `actions`, `widgets`, `mcpServers`, `automations`, `chatAssistants`, `suggestionsDismissed` | elenchi di oggetti |
| `news`, `fixedBarLook`, `engineModels`, `engineUrls` | oggetti senza valore di serie |
| `alertsOpen`, `toolsAllowed` | senza valore di serie |

## Scene (`?scene=<nome>`)

| Scena | Cosa mostra | Parametri in più |
|---|---|---|
| `greeting` | il saluto all'avvio | — |
| `compact` | la barra compatta | da usare con `hoverStyle=bar&revealDuration=0` |
| `strip` | la striscia dell'isola chiusa | `strip=approval\|call\|live\|work\|app`; con `compactStrip=left` sta a sinistra |
| `overview` | la panoramica | `news`, con `look=thumbs\|cards` e `many`; `gruppi` (due gruppi nel menu, uno aperto e uno chiuso) |
| `files` | il Vassoio | `fresh`: una zona appena aggiunta |
| `approval` | il permesso con il tempo rimasto | — |
| `chat` | la chat | `procedura` (procedura da spuntare e comandi con i campi `{{…}}`), `ritorno` (conversazione riaperta dopo 5 ore con il riquadro «Bentornato» e la risposta con i pulsanti di scelta; «Riassunto del motore» finto), `segna` (screenshot allegato con ✎ per segnarlo), `lunga` (conversazione lunga con la mappa a destra, una domanda con due versioni «‹ 2/2 ›» e una che cita una risposta), `modifiche` (passi che cambiano file con le righe tolte e aggiunte e un blocco diff; `modifiche=corso` durante il turno, `modifiche=permesso` con la card Consenti/Nega), `vuota=<nome>` (conversazione vuota con quel disegno, `tutti` uno a caso), `vivace` (avvisi nei cinque tipi, tabella con barre e stati colorati, tabella lunga con l'intestazione ferma), `diagrammi` (risposte con blocchi Mermaid disegnati; `diagrammi=0`…`31` uno solo, il 5 non si può disegnare; dall'8 un esempio per ogni altro tipo; 26–30 grafici ```chart, il 31 illeggibile), `terminal` (modalità terminale), `project` con `terminal` (progetto con branch), `context=<percento>` con `terminal` (contesto; clic sull'anello: riquadro con le voci di Claude Code, `stima` con quelle stimate), `auto` (⚡ Automatica accesa), `pane`, `remote` (`linked` per il PC remoto collegato), `second`, `long`, `history` (`progetti` per i gruppi di progetto; barra laterale con tre conversazioni aperte: una sullo schermo, una che risponde, una con risposta nuova; con l'area di prova a 720 px galleggia sopra la chat), `window` (finestra allegata), `pick` (personaggio trascinato su una finestra), `pensa` (turno in corso con la riga che si scrive; `pensa=passo`, `pensa=testo`, `pensa=fine` con i passi piegati, `pensa=corsa` con ragionamento e passi più veloci della riga, `pensa=squadra` con due motori al lavoro nei loro riquadri (`squadra-tre` tre, `squadra-chiede` uno chiede un permesso, `squadra-fine` finito), `pensa=diretta` con una risposta diretta dello smistatore e «Chiedi al motore», `pensa=comando` con un comando e «Esegui», `pensa=significato` con le note trovate per significato sotto la risposta, `pensa=solo` con «Solo EasyIsland», una risposta dalla memoria e il 👍 dato) |
| `clipboard` | gli appunti | `long` |
| `media` | la musica | `long`, `nocover`, `summary` |
| `recorder` | il registratore | `live`: registra da 83 s |
| `remote` | Accesso remoto | `guide`, `live`, `linked`, `error` |
| `agentchat` | Agent Chat (con `activeIntegrations=integration_agentchat`) | `busy` (due motori rispondono, con chi sta lavorando, «preso da», «in coda», «nessuna risposta»), `write` (il campo per scrivere come te), `off` (ascolto spento), `empty` (non configurata) |
| `teams` | Teams | `call` |
| `threecx` | 3CX | — |
| `capture` | il velo di «Riquadra e chiedi» (`window.capture` dice cosa ha chiesto a Rust) | — |
| `network` | la rete (con `activeIntegrations=integration_network`) | `form`: le impostazioni della scheda di rete aperte |
| `notion` | Notion | `views`, `noinbox` |
| `rdm` | RDM | `q=<ricerca>`, `nolist` |
| `usage` | il consumo per motore (Claude Code, opencode, Antigravity, OpenRouter) | `stale`: numeri di Claude vecchi di 7 ore; `motore=openrouter` (o `opencode`, `antigravity`): quello nell'intestazione |
| `meteo` | il meteo | `sky=rain\|sun\|moon\|sun-cloud\|moon-cloud\|cloud\|fog\|snow\|storm`, `night`, `idle` |
| `actions` | le azioni rapide | — |
| `finished` | la card «ha finito» con «Continua» | va bene con `islandHeight=440` |
| `rewrite` | la card di «Sostituisci» | `loading`, `changed`, `plain`, `lost` |
| `drop` | il rilascio di un file | — |
| `diff` | le modifiche di Claude Code, dal gestore vero degli hook | — |
| `agents` | Codex come lo manda il relay, opencode in attesa di una risposta | — |
| `agenti` | la scheda Agenti | `claude`: l'altro pulsante |
| `custom` | un'integrazione personale | `dati`; `collegato` (Cliente cercato in «Clienti» e servizio delle righe in «Listino», con `fill` e `remember`; i salvataggi in `window.savedRecords`); `media` («Messaggi vocali»: campo file con un'immagine e «Genera la voce» che risponde con un audio, salvato con `filename`); `opzioni` («TTSpeak»: Motore e Voce da una fonte finta con `optionsFrom`, 97 voci in «Molte voci», prezzo e nota compilati); `pagina` («Magazzino» con la sua pagina HTML fatta con il kit `ei-…`: numeri chiave, modulo, tabella con stati e livelli, grafico Chart.js coi colori dell'isola; «Aggiungi» salva e avvisa sotto i 5 pezzi; ponte e kit in `srcdoc`, senza Rust: dopo averli cambiati riavviare `npm run dev`) |
| `documento` | la chat chiede di creare un documento Word (card Consenti/Nega di `document_create`) | — |
| `pdf` | la chat chiede di unire dei PDF (card Consenti/Nega di `pdf_merge`) | — |
| `domanda` | Claude Code nella chat fa una domanda con le scelte (`AskUserQuestion`) | `multi` (due domande, la seconda a più scelte); `piano` (il piano da approvare, `ExitPlanMode`); `agy` con `chatEngine=antigravity` (il piano di Antigravity in «Piano») |
| `chat&background` | lavori lasciati in background da Claude Code sotto la conversazione, con ✕ e «Ferma tutto» | — |
| `chat&nonletto` | messaggio scritto durante un comando lungo e non ancora letto: riga «non ancora letto» con «Ferma e rispondi» | — |
| `compiti` | i Compiti | `ask`, `proposte` (correzioni con caselle e Commenta) |
| `moment` | una proposta al momento giusto | `moment=download\|recording\|call\|ticket\|…` |
| `daily` | Buongiorno / Fine giornata | `evening`, `news`, `ai` (con il riassunto dell'IA), `ai=ask` (con «Chiedi il riassunto all'IA») |
| `search` | il campo in alto con risultati di memoria, conversazioni e Zammad inventati | `q=<testo>` (di serie `rossi`) |
| `done` | «Cosa ho fatto» su un registro inventato | `alone`: la card di un'azione fatta senza chiedere, con Annulla |
| `remember` | La card «Ricorda» con un testo selezionato in Outlook | `empty`: la card vuota, da scrivere; `call`: dopo «Annota» di una chiamata |
| `talk` | «Parla»: il microfono acceso mentre parli | `hearing`: la trascrizione |
| `news` | le notizie | `ask`, `look=thumbs\|cards`, `many` |
| `barcard` | le card della barra fissa | `card=clock\|volume\|mic\|brightness\|battery\|net` |
| `recap` | il riepilogo settimanale | — |
| `stop` | una sessione finita con un messaggio lungo in markdown, dal gestore vero | — |
| `permission` | non è una schermata: un PermissionRequest vero mentre l'isola mostra un'altra scheda, per controllare che la card compaia, resti e torni | — |
| `fuzz` | eventi casuali per il collaudo | `seed=<n>` (di serie 7), `steps=<n>` (di serie 600) |

Le scene scrivono `scene ready` nel titolo quando sono pronte (lo aspetta `scripts/screenshots.mjs`) ed espongono `window.island` e `window.State` nella console.

## Altre pagine

| Pagina | Query |
|---|---|
| `settings.html` | `page=generale\|aspetto\|notifiche\|chat\|claude\|azioni\|compiti\|integrazioni\|widget\|notizie\|backup`; `tab=tema\|font\|personaggio\|posizione\|barra\|chiusa\|aperta` (solo in `page=aspetto`); `lang`, `ui=classic`, `scheme=light\|auto`; `launcher=1` (le voci come con il Launcher); `importa` (con `page=compiti`: import di abilità con file e motore finti) |
| `memoria.html` | senza `tab` la Panoramica; `tab=timeline\|graph\|graph3d\|mind\|concept\|…`, `few` (una pagina e tre note), `select=<id del nodo>`, `ui=classic`, `scheme=light\|auto`, `many=<n>` (memoria finta grande, fino a 3000 nodi, per provare le etichette) |
| `anteprima.html` | `tab=<numero>` (di serie 2) |
| `dev/icons-preview.html` | solo le icone animate |
| `dev/character-preview.html` | `character=<id>` |
| `dev/greeting-preview.html` | `character=<id>` (di serie `drop`) |
| `dev/upload-preview.html` | `character=<id>`, `azioni=<numero>` (di serie 2) |
| `flussi.html`, `personaggio.html`, `dev/characters.html`, `dev/sounds-preview.html` | solo `lang` |

## Esempi

- `/?scene=daily&evening&ai&scheme=light`
- `/?scene=meteo&activeIntegrations=integration_weather&sky=snow&night`
- `/?scene=chat&terminal&auto&lang=en`
- `/?scene=chat&tips=products` (suggerimenti sopra il campo: `products`, `login`, `page`, `pdf`, `portal`, `memoria` per le domande dalla memoria; svuota il campo per vederli)
- `/?anchorV=bottom&anchorH=left&iconSize=32&hoverStyle=bar`
- `/settings.html?page=aspetto&tab=barra&lang=en`
- `/?scene=fuzz&seed=3&steps=3000`
