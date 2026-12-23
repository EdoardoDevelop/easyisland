<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="Icona di EasyIsland">

# EasyIsland

**L'app di Windows per Claude Code e gli agenti AI: il tuo agente personale in una finestra, che aspetta nell'area di notifica finché non ha bisogno di te.**

Guida i tuoi agenti di programmazione (Claude Code, Codex, opencode, Antigravity), porta avanti da solo i compiti che gli affidi, ricorda clienti, persone e progetti in un secondo cervello che puoi esplorare, lavora con i tuoi servizi e i tuoi strumenti, e ti raggiunge anche su Telegram. Con il motore AI che scegli tu, anche gratuito o locale, e senza interrompere quello che stai facendo. Lo vuoi sempre sullo schermo? Trasformalo in una Dynamic Island, con un personaggio animato in cima allo schermo.

![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows)
![Tauri 2](https://img.shields.io/badge/Tauri-2-FFC131?logo=tauri&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-backend-000?logo=rust)
![Licenza: MIT](https://img.shields.io/badge/licenza-MIT-green)

[English](README.md) · **Italiano** · **[📖 Guida completa](https://edoardodevelop.github.io/easyisland/guida/)**

</div>

<img src="screenshots/overview.png" width="760" alt="La finestra di EasyIsland: il menu con le sezioni e le integrazioni, la Panoramica con l'agente al lavoro e un riquadro per integrazione">

**Capitoli:** [Cosa fa](#cosa-fa) · [Ultime versioni](#ultime-versioni) · [Installazione](#installazione) · [Come si usa](#come-si-usa) · [Modalità Isola e aspetto](#modalità-isola-e-aspetto) · [Azioni rapide e scorciatoie](#azioni-rapide-e-scorciatoie) · [Integrazioni](#integrazioni) · [Widget](#widget) · [Davanti al cliente](#davanti-al-cliente) · [Messaggi dagli script](#messaggi-dagli-script) · [Tema e backup](#tema-e-backup) · [Claude Code](#claude-code) · [Chat con Claude](#chat-con-claude) · [Automazioni](#automazioni) · [Compilarlo da te](#compilarlo-da-te) · [Licenza](#licenza)

## Cosa fa

- **Un agente che lavora per te**: gli affidi un **compito** e lo porta avanti da solo,
  con un piano, i tuoi strumenti e un motore a scelta per ogni compito, chiedendoti
  solo quello che sai solo tu (anche su **Telegram**); un **Battito** controlla ogni
  tanto quello che gli dici e parla solo se serve; le **Abilità** sono le tue
  procedure in file .md; la **Modalità terminale** gli fa usare comandi e file con il
  tuo Consenti / Nega, oppure da solo in modalità **Libera** con **⟲ File** per
  tornare indietro ([Chat con Claude](#chat-con-claude)).
- **Claude Code in una finestra**: vedi le sessioni lavorare, rispondi ai permessi
  con **Nega / Consenti / Sempre** e alle domande, guarda le **modifiche ai file**
  in tempo reale, torna all'app della sessione con un clic; anche **Codex**,
  **opencode**, **Antigravity** di Google e Claude Code nel terminale di **Cursor**; il
  **riepilogo settimanale** degli agenti e i **limiti del piano** Pro/Max
  ([Claude Code](#claude-code)).
- **Chat** con Claude (abbonamento o chiave API), **opencode**, **Antigravity**, **OpenRouter**,
  **OpenAI**, **Gemini** o modelli locali **Ollama** e **LM Studio**; allega
  testo, file, immagini copiate o una **zona dello schermo**; risposte formattate
  (elenchi, tabelle, codice con **Copia**); calcolatrice nel campo;
  **cronologia** delle conversazioni da riaprire ([Chat con Claude](#chat-con-claude)).
- **Azioni rapide** (link, programmi, script, tasti, domande a Claude) con scorciatoie
  globali, oltre 150 icone o quella **automatica** (la favicon del sito, l'icona del
  programma), e suggerimenti per l'app che stai usando
  ([Azioni rapide](#azioni-rapide-e-scorciatoie)).
- **Integrazioni** nel menu: 3CX (chiamate, rubrica, chiamate in
  arrivo), Zammad, Outlook, stato del PC, sicurezza, rete, meteo, appunti con
  testi e immagini, musica, GitHub, Vercel, Stripe, n8n e altre
  ([Integrazioni](#integrazioni)); **widget** per siti, certificati, server,
  domini, calendari, API ([Widget](#widget)).
- **Automazioni** "quando… allora…", create dalle Impostazioni o a parole in
  chat; Claude può anche usare il PC per te, con
  il tuo consenso ([Automazioni](#automazioni)).
- **File e schermo**: domande su un file, estrazione degli ZIP, il **Vassoio** dei
  file rilasciati, la **cartella di lavoro** in griglia con le anteprime, **Riquadra
  e chiedi** su una zona dello schermo e la **Raccolta**: con `Ctrl+Alt+Shift+R`
  metti da parte testo da qualsiasi app (anche nome e prezzo dal sito di un
  fornitore) con la sua fonte, e poi lo passi tutto insieme alla chat
  ([Come si usa](#come-si-usa)).
- **Un secondo cervello**: la memoria della chat in file .md che vedi e correggi,
  con pagine collegate su clienti, persone e progetti, file da far imparare, un
  motore che la riordina e una finestra per esplorarla (**grafo** anche in 3D, mappa
  mentale, mappa concettuale, timeline); **notizie** dal web sugli argomenti di cui
  parla, solo quelli che scegli tu.
- **Integrazioni personali**: chiedi alla chat la funzione che ti manca e diventa
  un modulo, un cruscotto o un collegamento alle API di un tuo servizio; anche gli
  **artefatti** di Claude diventano integrazioni.
- **Memoria con il gruppo**: la memoria della chat uguale su tutti i tuoi PC e,
  voce per voce, condivisa con i collaboratori, con un catalogo del gruppo di
  abilità e integrazioni (il servizio easymemory, Impostazioni → Condivisione).
- **Non disturbare**, modalità **davanti al cliente**, messaggi da qualsiasi
  script, backup delle impostazioni.
- **Una finestra di Windows o un'isola**: di serie EasyIsland è una finestra come
  le altre (menu Start, barra delle applicazioni, Alt+Tab, `Ctrl+Spazio`) che
  aspetta nell'area di notifica e si fa avanti per permessi e chiamate; oppure
  l'**isola**, un personaggio animato in cima allo schermo con la stessa app che
  si apre accanto a lui.
- **Undici personaggi** (Goccia, la predefinita, Slime, Geco, Fiamma, Magma,
  Pietra, Roccia, Foglia, **Jarvis**, **Jarvis Sfera** e **Jarvis Plasma**) in cima al menu, oppure al loro posto il
  **logo di EasyIsland, il tuo logo PNG o il meteo**; sei stili (Windows 11, Classico, Monolite, Titanio, Vetro, Carta) in modalità **chiara, scura o automatica**, suoni
  generati nel codice, interfaccia in **italiano o inglese**; leggera a batteria,
  nessuna telemetria.

## Ultime versioni

- **1.0.78** — **fino a 9 motori nella stessa chat**, in riquadri a griglia; Modello sul PC **sulla NPU** dei Ryzen AI; «Automatica» chiede **solo per le azioni delicate**; accessi ai siti con **le password scritte in chat**; Claude Code **mai chiuso mentre rinnova l'accesso**.
- **1.0.77** — Antigravity in «Automatica» **senza card di troppo**; permessi della chat che **aspettano 10 minuti**; ricerca dei ticket con gli **Zammad recenti** e campo della risposta **chiaro o scuro** come il tema.
- **1.0.76** — Zammad: **rispondi a tutti**, **firma HTML** e **testo formattato** nelle email; la chat **non perde più la tastiera** mentre lavora.
- **1.0.75** — la chat **entra davvero con le password salvate**; l'elenco di Windows non copre più i suggerimenti dell'Anteprima; Consenti ogni volta.
- **1.0.74** — la chat sa di poter **entrare nei siti con le password salvate** nell'Anteprima.
- **1.0.72** — **password salvate e suggerite nell'Anteprima**, solo in Gestione credenziali e mai alla chat; Anteprima **più veloce** a cliccare e a compilare i moduli; Devolutions legge l'indirizzo dei portali ed elimina una voce con conferma.
- **1.0.66** — motore **«Server»**: la chat con l'agente sul server di easymemory, con il tuo account e la tua memoria, anche a PC spento; **riquadro Contesto** sull'anello con cosa occupa il contesto e «Compatta ora»; conferme dei siti e nuove finestre nell'Anteprima come in un browser.
Tutte le versioni, con i dettagli: [CHANGELOG.md](CHANGELOG.md).

---

## Installazione

**Il modo più semplice:** scarica `EasyIsland-Windows-X.Y.Z-setup.exe`
dall'[ultima release](https://github.com/EdoardoDevelop/easyisland/releases/latest)
ed eseguilo. L'installazione è solo per l'utente corrente: nessuna richiesta di
amministratore. L'installer non è ancora firmato, quindi Windows SmartScreen
mostra un avviso: clicca **Ulteriori informazioni → Esegui comunque**. Poi vai a
[Dopo l'installazione](#dopo-linstallazione). Gli aggiornamenti successivi
arrivano da soli (vedi [Aggiornare](#aggiornare)).

**Oppure compilalo sul tuo PC**, con i passi 1–4 qui sotto: alla fine si ottiene
lo stesso installer `.exe`. Ci vogliono circa 15–20 minuti la prima volta (quasi
tutti di download e compilazione), pochi minuti le volte successive.

### 1. Strumenti (solo la prima volta)

Apri **PowerShell** e installa i quattro strumenti con `winget`, già presente in
Windows 10/11:

```powershell
winget install --id Git.Git -e
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

| Strumento | A cosa serve |
|---|---|
| Git | scaricare il progetto |
| Node.js (LTS, 20 o più recente) | compilare l'interfaccia |
| Rust (rustup) | compilare l'app e il relay `easyisland-hook.exe` |
| Visual Studio Build Tools, carico "Sviluppo di applicazioni desktop con C++" | il linker e le librerie di Windows che usa Rust |

L'ultimo comando scarica alcuni GB e può richiedere parecchi minuti. WebView2,
che disegna l'interfaccia, è già incluso in Windows 10/11.

**Chiudi e riapri PowerShell** al termine, così i nuovi comandi (`git`, `npm`,
`cargo`) vengono trovati. Per controllare:

```powershell
git --version; node --version; cargo --version
```

### 2. Scarica il progetto

```powershell
cd $HOME
git clone https://github.com/EdoardoDevelop/easyisland.git
cd easyisland
```

> Se le modifiche più recenti sono ancora su un branch di sviluppo e non in
> `main`, passa a quel branch: `git checkout <nome-del-branch>`.

### 3. Compila l'installer

```powershell
npm install
npm run pack
```

`npm run pack` compila il relay, l'interfaccia e l'app, e alla fine lascia due
file nella cartella `release\`:

```
EasyIsland-Windows-X.Y.Z-setup.exe    l'installer con la versione
EasyIsland-Windows-setup.exe          lo stesso file con il nome fisso
```

### 4. Installa

```powershell
start .\release\EasyIsland-Windows-setup.exe
```

L'installer non è firmato, quindi Windows SmartScreen mostra un avviso: clicca
**Ulteriori informazioni → Esegui comunque**.

### Dopo l'installazione

EasyIsland si avvia nell'area di notifica (la freccia ^ accanto all'orologio) e
sta nel menu Start come **EasyIsland**: apri la finestra da lì, dall'icona sul
desktop o con `Ctrl+Spazio`. Dall'icona di EasyIsland nell'area di notifica →
**Impostazioni…**:

1. **Agenti di codice → Claude Code → Installa…** per vedere le sessioni
   in EasyIsland (vedi sotto). Funziona anche con l'app desktop di Claude.
2. **Chat**: scegli il motore. "Claude (abbonamento)" usa il tuo
   piano Pro o Max ma **richiede Claude Code da riga di comando** installato e con
   il login (vedi [Chat con Claude](#chat-con-claude)); altrimenti scegli una
   chiave API o un altro motore.
3. **Generale → Come usi EasyIsland**: **Launcher** (di serie, una finestra di Windows) o **Isola** (il personaggio sullo schermo); poi in **Aspetto** stile, tema e personaggio.

### Aggiornare

**Da solo:** all'avvio e poi una volta al giorno EasyIsland guarda se su GitHub
c'è una release più recente. Se c'è, EasyIsland mostra **Aggiornamento
disponibile** con **Installa** / **Più tardi**: niente si installa senza il tuo
clic. L'aggiornamento è firmato e l'app ne verifica la firma prima di eseguirlo;
installando, si chiude e si riapre da sola. Si controlla anche a mano, o si
spegne il controllo, in **Impostazioni → Generale → Aggiornamenti**.

**Se l'hai compilato tu:**

```powershell
cd $HOME\easyisland
git pull
npm install
npm run pack
start .\release\EasyIsland-Windows-setup.exe
```

L'installer sostituisce la versione precedente; impostazioni e chiavi restano.

### Disinstallare

Prima, in **Impostazioni… → Agenti**, sulla riga di Claude Code clicca **Disinstalla…**: il
disinstallatore volutamente non tocca il `settings.json` di Claude Code. Poi
**Impostazioni di Windows → App → App installate → EasyIsland → Disinstalla**.

### Se qualcosa va storto

| Errore | Soluzione |
|---|---|
| `npm`, `cargo` o `git` "non riconosciuto" | chiudi e riapri PowerShell dopo l'installazione degli strumenti |
| `linker 'link.exe' not found` | mancano i Visual Studio Build Tools con il carico C++: rilancia l'ultimo comando `winget` del passo 1 |
| `error: toolchain 'stable-x86_64-pc-windows-msvc' is not installed` | `rustup default stable-msvc` |
| l'installer viene bloccato da Defender | è il falso positivo descritto sopra: usa "Esegui comunque", oppure lancia direttamente `target\release\easyisland.exe` |
| EasyIsland non si apre | guarda nell'area di notifica (la freccia ^ accanto all'orologio), aprila dal menu Start e controlla il log in `%LOCALAPPDATA%\EasyIsland\easyisland.log` |
| le Impostazioni | sono divise in pagine (Generale, Aspetto, Notifiche, Chat e motori AI, Agenti di codice, Azioni rapide, Flussi, Integrazioni, Widget, Notizie, Condivisione, Backup) nel menu a sinistra, con la ricerca in cima; la finestra ricorda l'ultima aperta |
| una chiave o una password "non si salva" | Gestione credenziali di Windows è piena (spesso di centinaia di token in cache di Xbox o di altre app) e rifiuta le voci nuove: le Impostazioni lo dicono sotto il campo. Elimina le voci che non servono da Pannello di controllo → Gestione credenziali → Credenziali generiche e riprova |
| vuoi aprire le impostazioni senza l'area di notifica | `"%LOCALAPPDATA%\EasyIsland\easyisland.exe" --settings` (anche come collegamento) |

## Come si usa

<img src="screenshots/overview.png" width="640" alt="La Panoramica: l'agente al lavoro in cima e le integrazioni a riquadri con il loro stato">
<img src="screenshots/approval.png" width="640" alt="Una richiesta di permesso di Claude Code, con Nega e Consenti">
<img src="screenshots/agenti.png" width="640" alt="La sessione di Claude Code aperta dalla Panoramica">
<img src="screenshots/chat-history.png" width="640" alt="La chat: le conversazioni a sinistra, le schede in alto e la risposta di Claude">
<img src="screenshots/files.png" width="640" alt="File e schermo: rilascia un file, Riquadra e chiedi e il Vassoio">

_Schermate generate dall'anteprima con `node scripts/screenshots.mjs` (serve `npm run dev` acceso), con dati di prova delle scene in `dev/scenes.ts`._

EasyIsland è una **finestra di Windows** (il **Launcher**, di serie): la apri dal
menu Start, dalla barra delle applicazioni, dall'icona sul desktop, dall'area di
notifica o con `Ctrl+Spazio`, e si riapre dove e grande come l'avevi lasciata.
Chiusa, aspetta nell'area di notifica e continua a lavorare: gli avvisi arrivano
nella loro finestrella e le richieste di permesso la aprono da sole. **Impostazioni
→ Generale → Apri la finestra all'avvio** la apre all'accesso a Windows. Per
fissarla sulla barra delle applicazioni, mentre è aperta fai clic destro sulla sua
icona → **Aggiungi alla barra delle applicazioni**. Preferisci il personaggio
sempre sullo schermo? Vedi [Modalità Isola](#modalità-isola-e-aspetto).

| Cosa fai | Cosa succede |
|---|---|
| Il **menu a sinistra** | In cima il personaggio, poi le **Sezioni** (**Panoramica**, **Chat**, **File e schermo**, **Notizie**) e sotto **Integrazioni**, ognuna con il suo logo (o un'emoji) e un pallino quando ha novità. La freccia accanto a «Sezioni» lo stringe a sole icone. In alto il personaggio ti dice in un fumetto cosa succede |
| **Panoramica** | In cima la sessione dell'agente al lavoro con **Apri**, poi tutte le integrazioni e gli agenti a riquadri, ognuno con la sua icona e il suo stato; un clic ne apre uno, trascinandoli li riordini. In fondo le tue azioni rapide. Accanto a «Panoramica» il numero di agenti al lavoro |
| Un agente nella Panoramica | La sessione dell'agente di programmazione (Claude Code, Codex…): avanzamento, modifiche, permessi |
| Trascini una voce delle integrazioni nel menu o un riquadro della Panoramica | Cambia posto (si blocca in Impostazioni → Integrazioni) |
| Scrivi nel **campo in alto** | Trova integrazioni, sessioni degli agenti, azioni ⚡ e programmi installati (anche quelli dello Store), e in fondo **Chiedi alla chat** con quello che hai scritto; frecce per scegliere, **Invio** per aprire, **Ctrl+Invio** per chiedere alla chat, **Esc** per svuotare |
| La barra a sinistra della chat (<kbd>Ctrl</kbd>+<kbd>B</kbd>) | Le **conversazioni** per giorno, con la ricerca: più d'una resta aperta e continua a rispondere mentre passi all'altra; un clic ne riapre una vecchia |
| Scrivi un calcolo nella chat, es. `840 + 22%` o `15% di 840` | Compare subito il risultato; **Invio** lo copia negli appunti, **Ctrl+Invio** chiede comunque alla chat. Il calcolo è fatto in locale, senza Claude |
| Trascini un file su EasyIsland | Il personaggio diventa una scatola, lo inghiotte e poi si offre di rispondere a domande sul file |
| Rilasci uno ZIP | Oltre a "Fai una domanda" c'è **Estrai…**: vedi cosa contiene e lo estrai in una cartella nuova accanto all'originale, in Download o sul Desktop |
| **File e schermo** → **Riquadra e chiedi** (o `Ctrl+Alt+Shift+S`) | Lo schermo si ferma e si scurisce: riquadra una zona e accanto compare **Chiedi…** (Invio: la chat si apre con la zona e la domanda), le tue azioni rapide, **Copia immagine**, **Copia testo** (riconosciuto da Windows) e **Nel Vassoio**. Esc o il tasto destro annullano |
| Selezioni del testo in qualsiasi app e premi `Ctrl+Alt+Shift+R` (o **Nella raccolta** in Riquadra e chiedi) | Finisce nella **Raccolta** di **File e schermo** con la sua fonte: programma, titolo della finestra e, da Chrome o Edge, l'indirizzo della pagina. Le dai un nome e i campi da ricavare (es. «Prodotto, Prezzo, Fornitore»); **Chiedi alla chat** passa tutto insieme e la chat ricava i campi in una tabella |
| Il pulsante con i tre nodi in alto | Apre la **mappa della memoria**: grafo, mappa mentale, mappa concettuale e timeline |
| **File e schermo** (o il pulsante **Vassoio** dopo aver rilasciato un file) | I file rilasciati, in elenco o a griglia, tenuti finché EasyIsland non si riavvia, tranne quelli fissati con la puntina: trascinali in un'altra app (mail, chat, cartella), chiedi alla chat, apri, mostra nella cartella, fissa, togli uno o tutti. Sono copie: gli originali non vengono toccati |
| `Esc` o la ✕ della finestra | Chiude la finestra; EasyIsland resta nell'area di notifica |
| Icona nell'area di notifica | Apri, Impostazioni…, Pausa, Esci |

Tutto il resto succede da solo: una richiesta di permesso di Claude Code porta
davanti EasyIsland con **Nega / Consenti** (e **Sempre** quando Claude Code propone una regola
da ricordare: la card dice quale; anche sopra un'altra scheda; resta finché non
rispondi), una sessione finita mostra l'ultimo messaggio
di Claude e le tue integrazioni stanno nel menu a sinistra, sotto il personaggio. Non c'è un
numero massimo di integrazioni e widget: il menu scorre.

**Modifiche in tempo reale:** mentre Claude Code lavora, ogni file che modifica
compare nei passi con le righe aggiunte in verde e tolte in rosso (`+12 −3`), e
sotto c'è il riepilogo della sessione. Un clic apre la scheda **Modifiche**: una
linguetta per file, ogni modifica con 3 righe di contesto e i numeri di riga, ↗
per aprire il file in VS Code alla riga cambiata. Il diff viene dai dati che
Claude Code passa all'hook, senza leggere il file; resta solo in memoria (50
modifiche al massimo, un'ora al massimo, cancellate a fine sessione). Oltre
200 KB o 4.000 righe si vede solo il bilancio.

## Modalità Isola e aspetto

<img src="screenshots/compact.png" width="288" alt="L'isola compatta a barra, con le integrazioni come mini personaggi">
<img src="screenshots/strip-approval.png" width="298" alt="Isola chiusa: accanto al personaggio la richiesta di permesso con Nega e Consenti">
<img src="screenshots/strip-call.png" width="312" alt="Isola chiusa: una chiamata 3CX in arrivo con Rispondi e Rifiuta">
<img src="screenshots/drop.png" width="640" alt="Il personaggio trasformato in una scatola, in attesa di un file">

**Impostazioni → Generale → Come usi EasyIsland → Isola** (EasyIsland si riavvia
per cambiare): il personaggio animato resta sullo schermo, di serie in alto al
centro, e la stessa app si apre accanto a lui come **isola**. A isola chiusa
permessi e chiamate 3CX si rispondono direttamente accanto al personaggio.

| Cosa fai | Cosa succede |
|---|---|
| Porti il mouse sull'icona del personaggio | Il personaggio si ingrandisce (o resta sempre così, con **Sempre visibile**), fa un balzo, ti guarda e alza una mano |
| Clicchi sul personaggio, o lasci il mouse sopra per un attimo se "Apri dopo" lo prevede | Si apre l'isola, allineata a quel lato |
| Trascini il personaggio tenendo premuto il tasto sinistro (anche l'icona a riposo) | Si sposta dove lo lasci, anche su un altro schermo, e la posizione resta salvata |
| Trascini l'angolo in basso dell'isola aperta | Cambia larghezza e altezza dell'isola, fino ai bordi dello schermo; il contenuto si adatta. Doppio clic sull'angolo: misure predefinite |
| Trascini l'isola aperta dalla barra in alto | Resta lì finché è aperta; chiudendola torna al posto del personaggio |
| Clicchi sul personaggio | Si infastidisce. Tre volte di fila e gli gira la testa |
| Lasci il puntatore sul personaggio per due secondi | Cuori |
| Nella chat, trascini il personaggio su una finestra di un'altra app | La finestra diventa il contesto della chat: ne prende un'immagine, con il nome dell'app e il titolo, e la tua domanda parte insieme a lei. La ✕ sul chip la toglie, Esc annulla mentre lo trascini |
| Trascini un file sull'isola, anche sull'icona a riposo o sul bordo | Si apre anche se è impostata "solo con un clic" |
| `Esc`, la ✕ in alto a destra o **Chiudi finestra** dall'anteprima nella barra delle applicazioni | Chiude subito l'isola, senza aspettare i secondi della chiusura automatica |
| 📌 in alto a destra | **Tieni aperta**: l'isola non si chiude più da sola finché non la togli (Esc e ✕ la chiudono comunque) |

**Impostazioni… → Aspetto** sceglie tema e personaggio in tutte e due le modalità; con l'isola decide anche dove vive il personaggio e quanto si fa notare, a schede (Tema, Font, Personaggio, Posizione, Barra fissa, Isola chiusa, Isola aperta), ognuna con una miniatura che mostra l'effetto:

<img src="screenshots/settings.png" width="700" alt="La finestra delle impostazioni, pagina Aspetto">

- **Posizione**: in alto o in basso, a sinistra, al centro o a destra. Quando si
  apre, l'isola cresce dall'angolo scelto e il contenuto resta allineato a quel
  lato. Puoi anche **trascinare il personaggio** con il mouse dove vuoi: al rilascio la
  posizione resta salvata, e il lato da cui si apre l'isola viene
  scelto da solo (il terzo e la metà dello schermo in cui lo lasci), così il
  pannello cresce verso l'interno. Vicino a un bordo o al centro si aggancia.
  Scegliere di nuovo una posizione qui lo riporta al bordo. Si trascina anche
  l'icona a riposo (un clic la apre). L'isola **aperta** si sposta tenendo premuto
  sullo spazio vuoto dell'intestazione: resta lì finché è aperta, poi alla chiusura
  torna scivolando al posto del personaggio e si riapre sempre da lì.
- **Schermo**: principale, quello sotto il cursore, oppure quello su cui hai
  trascinato il personaggio (se viene scollegato, torna sul principale).
- **L'isola si apre**: dove sta il personaggio (predefinito), oppure sempre **in
  alto al centro**, **al centro dello schermo** o **in basso al centro**. Il
  personaggio resta al suo posto; chiudendosi, l'isola torna da lui.
- **Larghezza** e **Altezza minima** dell'isola aperta, fino ai bordi dello
  schermo (anche trascinando il suo angolo in basso; *Predefinite* le riporta a
  640 px e all'altezza di ogni vista).
- **Sopra la barra**: il personaggio può stare anche sopra la barra delle applicazioni
  (spento: resta sopra di essa, nell'area di lavoro).
- **Aggancia ai bordi**: lasciato a pochi pixel da un bordo dello schermo, lo
  sfondo si attacca al bordo con gli angoli squadrati da quel lato; altrimenti è
  una bolla solo intorno all'icona. Spento: si attacca solo in alto al centro.
- **Vista compatta**: il personaggio più grande e animato, oppure la barra compatta
  con le integrazioni, con dimensione regolabile.
- **Risposte rapide**: a isola chiusa, accanto al personaggio (a destra o a
  sinistra, a scelta) chi lavora e cosa fa, **Nega / Consenti** sui permessi e
  **Rispondi / Rifiuta** e **Riaggancia** sulle chiamate 3CX, senza aprire
  l'isola. Spente, permessi e chiamate aprono l'isola come prima.
- **Segue il mouse**: se attivo, anche nella vista compatta il personaggio
  guarda il cursore. Spento (predefinito): si guarda intorno da solo, sbatte le
  palpebre e ogni tanto fa una smorfia, e consuma meno. A isola aperta segue
  sempre il mouse.
- **Sempre visibile**: la vista compatta resta sempre sullo schermo e non torna
  mai all'icona a riposo. Costa un po' di CPU (il personaggio è animato): sul portatile a
  batteria valuta se spegnerla.
- **Icona a riposo** e **Torna a riposo dopo** (solo se *Sempre visibile* è
  spenta): il personaggio fermo, un pallino con il colore dello stato, oppure nulla (solo
  una striscia invisibile sul bordo), e dopo quanti secondi tornarci. L'icona a
  riposo è un'immagine ferma: non consuma CPU.
- **Apri dopo**: quanto tenere il mouse sopra prima che si apra, oppure **solo
  con un clic**. Trascinare un file sopra il personaggio lo apre sempre.
- **Pannello aperto**: dopo quanti secondi dall'uscita del mouse il pannello si
  riduce alla vista compatta.
- **Pulsante chiudi**: la ✕ in alto a destra del pannello per chiuderlo subito.
- **Schermo intero**: durante video, giochi e presentazioni il personaggio sparisce; le
  richieste di permesso compaiono comunque.
- **Nell'isola** (Impostazioni → Aspetto → Tema): il personaggio, il **logo di
  EasyIsland**, il **tuo logo** (un PNG, meglio con lo sfondo trasparente, che resta su
  questo PC ed entra nel backup) o il **meteo** (cielo e temperatura dell'integrazione
  Meteo). Logo e meteo sono immagini ferme, senza animazioni né stati: più
  professionale, e la CPU resta a zero.

Per provare le combinazioni senza compilare l'app (basta Node, niente Rust):

```powershell
npm install
npm run ui
```

Si apre il browser su un finto desktop: il riquadro tratteggiato è la finestra
di EasyIsland. Le impostazioni si cambiano nell'indirizzo, per esempio
`http://localhost:1420/?anchorV=bottom&anchorH=left&iconStyle=dot&iconSize=32&hoverSize=48&openDelay=1&revealDuration=3&bg=dark`.

## Azioni rapide e scorciatoie

**Impostazioni… → Azioni rapide** crea i pulsanti che trovi in fondo alla Panoramica e nella vista **Azioni rapide**:

<img src="screenshots/actions.png" width="640" alt="Le azioni rapide: i suggerimenti per Outlook in alto e le tue azioni sotto">

| Tipo | Cosa fa |
|---|---|
| **Chiedi alla chat** | manda un prompt salvato, applicato al testo copiato negli appunti o al file rilasciato su EasyIsland |
| **Script** | esegue comandi PowerShell o del Prompt dei comandi, nascosti, e mostra l'output in EasyIsland (con *Interrompi*, timeout di 5 minuti). Parte **solo dopo un clic**; con "Chiedi conferma" mostra prima i comandi |
| **Programma / cartella** | avvia un programma con i suoi argomenti (es. `mstsc /v:server01`) o apre una cartella |
| **Link** | apre un indirizzo nel browser |
| **Tasti** | manda scorciatoie o testo al programma in uso (es. `Ctrl+Shift+V`) |

**Cartelle**: ogni azione può stare in una cartella (campo *Cartella*, con
un'icona scelta dalla griglia). Nella scheda ⚡ le cartelle compaiono prima delle
altre azioni, con il numero di azioni dentro; un clic le apre, **‹** torna
indietro. Con più di 8 azioni compare **Cerca un'azione**: cerca anche dentro le
cartelle, Invio esegue la prima trovata.

**Icone**: oltre 150 disegnate nel codice, oppure **Automatica**: per un link la favicon
del sito, per un programma la sua icona (presa una volta e salvata nell'azione; un
link o un programma nuovo la prende da solo finché non ne scegli un'altra).

**Suggerimenti per l'app in uso**: in cima alla scheda ⚡ compaiono azioni pronte
per l'app che stai usando, applicate al testo che hai selezionato: per Outlook
*Riassumi la mail*, *Scrivi una risposta*; per Excel *Spiega questi dati*; per
Word *Correggi*, *Rendi più formale*; per il browser *Riassumi*, *Traduci*; per
l'editor di codice *Spiega*, *Trova bug*; per il terminale *Spiega l'errore*; per
Teams e i PDF; per qualsiasi altra app *Riassumi*, *Traduci*, *Correggi*. Al clic
EasyIsland copia la selezione (e poi rimette negli appunti quello che c'era),
quindi apre la chat con il testo allegato. Si spegne in Azioni rapide.

Ogni azione si può riordinare con ↑ ↓ ed eliminare con ✕. L'icona si sceglie
con un clic sul riquadro a sinistra del nome, tra una cinquantina di icone
disegnate nel codice (terminale, cartella, sito, server, rete, lucchetto,
calendario, posta…); prende il colore dell'azione.

**Scorciatoie globali**, valide in ogni app (modificabili):

- `Ctrl+Space` apre la **ricerca** in una finestra sua, sopra tutto (con una richiesta in attesa apre quella; nel Launcher apre la finestra);
- `Ctrl+Alt+K` apre la chat con il testo (o l'immagine) copiato già allegato: scrivi la domanda;
- `Ctrl+Alt+H` apre la cronologia degli **Appunti** (se l'integrazione è accesa);
- `Ctrl+Alt+Shift+S` **riquadra e chiedi**: lo schermo si ferma, riquadri la zona
  e accanto scrivi la domanda (per esempio per farti spiegare una finestra
  d'errore), oppure ne copi l'immagine o il testo, o la tieni nel Vassoio.
  Si può fare anche da **File e schermo** nel menu, con **Riquadra e chiedi**;
- `Ctrl+Alt+Shift+R` mette il **testo selezionato** nella **Raccolta**, con la sua fonte;
- `Ctrl+Alt+Shift+P` va alla **richiesta in attesa** (permesso o domanda) e dà la
  tastiera a EasyIsland: `N` nega, `Y` consente, `S` sempre, `1`–`9` sceglie una risposta;
- `Ctrl+Alt+Shift+T` porta avanti l'**app della sessione** (terminale, VS Code,
  Cursor o l'app di Claude);
- **integrazione successiva** e **suoni sì / no**: vuote di serie, si assegnano in
  Impostazioni → Azioni rapide;
- ogni azione può avere la sua scorciatoia, es. `Ctrl+Alt+E` per "Spiega errore".

**In EasyIsland aperta da tastiera** (o nella chat): `←` `→` passano all'integrazione successiva,
`↑` `↓` scorrono la lista, `Ctrl+N` apre una nuova chat, `Ctrl+P` la tiene aperta,
`Esc` la chiude. Con il mouse EasyIsland non prende la tastiera, per non rubarla
all'app che stai usando.

Per cambiarne una basta un clic sul campo e premere la combinazione: il campo la
registra da solo (Esc annulla, Canc la toglie, ✕ la svuota). Mentre il campo è in
ascolto le altre scorciatoie sono sospese, così i tasti arrivano lì.
Se una scorciatoia è già usata da un'altra app, le Impostazioni lo segnalano.

## Integrazioni

**Impostazioni… → Integrazioni** accende le integrazioni, una per tipo, che
compaiono nel menu a sinistra e nei riquadri della **Panoramica**. Chiavi, token e
indirizzi stanno in Gestione credenziali di Windows.

Le integrazioni si **riordinano trascinandole** nel menu o nella Panoramica (un clic senza
trascinare le apre come sempre). In
Integrazioni c'è **Blocca lo spostamento**, per non spostarle per sbaglio, e
**Ripristina l'ordine**.

| Integrazione | Cosa mostra |
|---|---|
| **GitHub, Vercel, Stripe, Resend, Notion, Cal.com, n8n** | l'attività del servizio (deploy, pagamenti, email, prenotazioni, esecuzioni), con la chiave del servizio |
| **Zammad** | ticket assegnati a te, non assegnati e in escalation; avvisa quando arriva un nuovo ticket da assegnare. Indirizzo e token di accesso (Profilo → Token di accesso, permesso `ticket.agent`) |
| **Telegram** | la chat di EasyIsland nel tuo bot di Telegram (token da @BotFather, collegamento con un codice valido 10 minuti, poi per sempre e solo con la tua chat). Conversazione separata con motore e modello scelti da lì (`/motore`, `/modello`, `/nuova`, `/stato`); Consenti / Nega come pulsanti; foto e file nel Vassoio; i file della chat ti arrivano lì; `/vassoio` e `/cartella`. Solo con il PC acceso: i messaggi arrivati a EasyIsland chiuso si scartano |
| **Outlook** | mail non lette e appuntamenti di oggi e domani da Outlook classico già aperto (non lo avvia mai); avvisa qualche minuto prima di una riunione. Il nuovo Outlook non è supportato |
| **Accesso remoto** | un collegamento temporaneo al PC di un cliente con WinRM o SSH (Windows e Linux): indirizzo, utente e password solo in memoria, guida passo passo per prepararlo; con 🔌 la chat ci esegue i comandi, ognuno con Consenti / Nega. «Chiudi connessione» rimette a posto TrustedHosts |
| **Stato del PC** | spazio sul disco di sistema (arancione sotto la soglia, 10 %, rosso sotto il 5 %), memoria, batteria, da quanto è acceso, riavvio richiesto da Windows. Pulsante **Copia info PC**: nome, utente, Windows, modello, numero di serie, IP e MAC negli appunti, pronti per un ticket |
| **Sicurezza** | antivirus (Defender o un altro, dal Centro sicurezza di Windows), età delle firme, ultima scansione, firewall, minacce rilevate |
| **Rete** | Wi-Fi o cavo, IP locale e pubblico (api.ipify.org, al massimo ogni 15 minuti), gateway e DNS, le altre schede di rete con i loro IP, VPN attive, latenza verso 1.1.1.1; avvisa se internet non risponde o è lento |
| **Meteo** | meteo di una città (Open-Meteo, gratuito e senza chiave): in cima il cielo di adesso animato, poi umidità, vento, alba e tramonto, le prossime 12 ore e i prossimi 7 giorni; avvisa se è probabile pioggia nelle prossime ore |
| **Appunti** | gli ultimi 30 testi e immagini copiati (fino a 10 immagini), più quelli fissati: clic per incollarli nell'app in primo piano, oppure copia, trasforma (MAIUSCOLO, minuscolo, una riga, senza spazi, JSON, URL), fissa, elimina; sulle immagini **Chiedi alla chat**. Solo in memoria, mai su disco; ciò che i gestori di password segnano come privato non viene registrato |
| **Media** | cosa è in riproduzione (musica, video, podcast) in qualsiasi app che compare nei controlli multimediali di Windows (Spotify, il browser, Lettore multimediale…), con copertina, avanzamento e ⏮ ⏯ ⏭; la Panoramica mostra il titolo del brano. Tutto in locale |
| **3CX** | il centralino 3CX V20: chiamare (numero o ricerca in rubrica, da un dispositivo a scelta), chiamate in arrivo in EasyIsland con **Rispondi** / **Rifiuta**, **Riaggancia**, durata, stato, chiamate perse e recenti. Due accessi: **interno e password** (come l'app 3CX, senza licenze in più; accesso non documentato da 3CX) o un **client API** dell'Admin Console (licenza 8SC+; senza stato e cronologia). Numeri e nomi solo in memoria |

Nel menu ogni integrazione mostra il suo logo (o il pallino del suo colore) oppure
un'emoji a scelta ("Nel menu"), e ha un **colore** a scelta, che il personaggio
indossa quando la sua scheda è aperta.

<img src="screenshots/meteo.png" width="640" alt="Meteo: il cielo di adesso animato, umidità, vento, alba e tramonto, le prossime ore e i prossimi giorni">
<img src="screenshots/threecx.png" width="640" alt="3CX: una chiamata in arrivo con Rispondi e Rifiuta, una chiamata in linea e la ricerca in rubrica">
<img src="screenshots/clipboard.png" width="640" alt="Appunti: un'immagine copiata, un link, un indirizzo fissato e un JSON">
<img src="screenshots/media.png" width="640" alt="Media: ciò che è in riproduzione, con i controlli">
<img src="screenshots/network.png" width="640" alt="Rete: schede con IP, gateway e DNS, VPN, latenza e ping continuo">
<img src="screenshots/settings-integrations.png" width="700" alt="Impostazioni, pagina Integrazioni">

### 3CX

Chiamate, rubrica e chiamate in arrivo del tuo interno, da EasyIsland, su un
centralino **3CX V20**. In **Impostazioni → Integrazioni → 3CX** scegli
l'accesso:

- **Interno e password** (consigliato): EasyIsland entra come fa l'app 3CX, con
  l'indirizzo del centralino (es. `https://azienda.my3cx.it:5001`), il tuo interno
  o la tua e-mail e la password del web client. Nessuna licenza in più e niente
  da fare nell'Admin Console. È il modo in cui funziona il web client di 3CX, non
  un'interfaccia documentata: un aggiornamento del centralino potrebbe
  richiedere un aggiornamento di EasyIsland. La verifica in due passaggi non è
  ancora supportata.
- **Client API**: nell'Admin Console di 3CX, **Integrazioni → API → Aggiungi**,
  spunta *3CX Call Control API Access* (e *Configuration API Access* per la
  rubrica) e aggiungi il tuo interno tra quelli monitorati; in EasyIsland metti
  indirizzo, Client ID, chiave API e interno. Serve una licenza **8SC o
  superiore**. Stato e cronologia non sono disponibili in questo modo.

Nella scheda **3CX**:

- **Chiamare**: scrivi un numero o cerca un nome, un'azienda o un collega e
  clicca il numero; **Invio** chiama il primo risultato.
- **Dispositivo**: in fondo, **Da …** sceglie da dove parte la chiamata (app 3CX
  per Windows, telefono da scrivania, smartphone) oppure *automatico*.
- **Chiamate in arrivo**: EasyIsland si apre sulla scheda 3CX con un suono e resta
  aperta finché squilla, con **Rispondi** (se il dispositivo si può comandare a
  distanza, come l'app 3CX) e **Rifiuta**. Con "davanti al cliente" attivo compare
  solo il pallino nel menu, senza il nome di chi chiama. Con le **risposte rapide**
  accese e l'isola chiusa (modalità Isola), Rispondi e Rifiuta compaiono accanto al personaggio.
- **In linea**: durata della chiamata e **Riaggancia**.
- **Stato** (Disponibile, Assente, Non disturbare…) dal menu accanto a "3CX",
  **chiamate perse** e **Recenti** (solo con interno e password).

EasyIsland resta collegato solo con l'integrazione accesa e non in pausa, e si
ricollega da solo se il collegamento cade. Numeri e nomi restano in memoria.

## Widget

**Impostazioni… → Widget** aggiunge controlli ripetibili, quanti ne servono
(un sito per cliente, un server per sede…), senza scrivere codice:

| Tipo | Cosa controlla |
|---|---|
| **Calendario** | i prossimi appuntamenti da un link ICS (Google Calendar, Outlook.com, iCloud), senza login; avvisa qualche minuto prima. Il link è segreto e sta in Gestione credenziali |
| **Scadenza domini** | i giorni alla scadenza di uno o più domini (RDAP, o WHOIS per i registri che non lo hanno, come .it) |
| **Sito web** | che un indirizzo risponda (stato 2xx/3xx o quello che indichi) e in quanto tempo |
| **Certificato HTTPS** | i giorni alla scadenza del certificato di un dominio: arancione sotto la soglia (30 giorni), rosso sotto i 7 o se scaduto |
| **Ping** | che un host risponda al ping (senza diritti di amministratore) |
| **Porta TCP** | che una porta sia aperta, es. 3389 (Desktop remoto), 22, 443 |
| **Servizio Windows** | che un servizio locale sia in esecuzione, es. `Spooler` |
| **API JSON** | qualsiasi API: scegli i campi da mostrare (percorso tipo `data.items[0].stato`) e una regola di avviso (es. `aperti > 10`). Le intestazioni segrete (token, chiavi) vanno in Gestione credenziali |

Quando un controllo (widget o integrazione come Stato del PC, Rete, Outlook…)
passa da OK a problema, la sua voce nel menu prende un pallino, il personaggio suona e EasyIsland si fa
vedere (secondo le regole di notifica). Il pulsante ▶ prova un widget
subito. I controlli si fermano con EasyIsland in pausa e diventano tre volte più
radi a batteria.

## Davanti al cliente

**Impostazioni… → Notifiche → Davanti al cliente**: il personaggio si fa da parte quando
qualcuno potrebbe vedere il tuo schermo.

- **Durante le chiamate**: microfono o webcam in uso da qualsiasi app (Teams,
  Zoom, Meet nel browser, Webex…). EasyIsland lo legge da dove Windows annota chi li
  sta usando, senza bisogno dell'API di Teams.
- **Durante l'assistenza**: qualcuno è collegato a questo PC (Desktop remoto,
  Assistenza rapida, TeamViewer), più i programmi che aggiungi tu.
- **A mano**: icona nell'area di notifica → **Davanti al cliente**.
- **Cosa fa**: nasconde il personaggio e silenzia i suoni (le richieste di permesso di
  Claude Code compaiono comunque), oppure solo silenzio.

## Messaggi dagli script

Qualsiasi script, attività pianificata, flusso n8n o programma può mostrare un
messaggio in EasyIsland:

```powershell
& "$env:LOCALAPPDATA\EasyIsland\bin\easyisland-hook.exe" notify "Backup" "Completato in 4 minuti" --stato ok
```

`--stato` è `ok`, `avviso`, `errore` o `info`; `--apri https://…` aggiunge un
pulsante con un link; `--help` mostra l'aiuto. Esce con 0 se il messaggio è
arrivato e con 2 se EasyIsland non è in esecuzione, quindi uno script non resta mai
bloccato. Valgono le regole di notifica. In **Impostazioni… →
Notifiche** c'è il comando pronto da copiare e un pulsante **Prova**.

## Tema e backup

**Lingua** (Impostazioni → Generale): come Windows, italiano o inglese. Vale
dal riavvio, offerto con **Riavvia ora**; anche la chat risponde in quella lingua.

- **Notifiche**: tutto, solo avvisi, oppure solo le richieste di permesso.
  **Non disturbare**, nel menu dell'icona nell'area di notifica, passa a solo
  le richieste di permesso e poi torna alla scelta di prima.
- **Tema**: il personaggio (**Goccia**, la predefinita, **Slime**, **Geco**,
  **Fiamma**, **Magma**, **Pietra**, **Roccia**, **Foglia**, **Jarvis**, **Jarvis Sfera** o **Jarvis Plasma**), il suo
  colore, colore e opacità dell'isola, **sfondo a isola chiusa** (spento, a
  isola chiusa resta solo il personaggio, senza il cerchio o la barra), volume
  separato per avvisi, interfaccia ed emozioni. Slime è uno slime di gelatina verde che ondeggia quando si
  muove; Goccia è un piccolo spirito d'acqua azzurro, lucido, a forma di goccia;
  Geco è una testa di geco con gli occhi ambrati che
  sbattono le palpebre, Fiamma una fiammella a strati che ondeggia, Magma, Pietra e Roccia
  tre sassolini con grandi occhi neri (Roccia col muschio, Magma con la lava, Pietra col germoglio) e Foglia una foglia lucida con le venature.
  Jarvis è l'interfaccia di un assistente: un nucleo luminoso dentro anelli sempre in movimento, con un
  satellite per ogni agente al lavoro e i secondi sull'anello esterno; Jarvis Sfera è una sfera di
  punti che ondeggia come un suono, fredda in alto e calda in basso. Negli
  altri stati tutti prendono il colore dello stato (blu mentre lavora, ambra per
  un permesso, rosso per un errore…); i due Jarvis cambiano anche ritmo. Anteprima senza
  compilare: `npm run ui`, poi aggiungi `?character=drop` o `?character=jarvis`
  all'indirizzo.
- **Backup e trasferimento**: *Esporta…* salva tutte le impostazioni in un file JSON nella cartella Documenti; *Importa…* le carica su un
  altro PC. Le chiavi API non sono mai nel file: vanno reinserite.

## Claude Code

Apri **Impostazioni… → Agenti** e sulla riga di Claude Code clicca **Installa…**. Vedi il diff esatto di cosa
cambierà in `%USERPROFILE%\.claude\settings.json` e il percorso della copia di
backup datata che verrà creata. Non viene scritto nulla finché non clicchi. I tuoi
hook non vengono mai toccati e la disinstallazione rimuove solo le voci di EasyIsland.

Il relay è un piccolo eseguibile, `easyisland-hook.exe`, copiato in
`%LOCALAPPDATA%\EasyIsland\bin\` all'avvio. Ha 300 ms per raggiungere EasyIsland ed esce
in modo pulito se l'app è chiusa, lenta o crashata: **una sessione di Claude Code
non viene mai bloccata né rallentata da EasyIsland.** Se nessuno risponde in tempo a
una richiesta di permesso, EasyIsland resta in silenzio e Claude Code la chiede nel
terminale come al solito.

Funziona da qualsiasi terminale: Windows Terminal, PowerShell, VS Code, Git Bash,
e nel terminale di **Cursor** ("Apri" riporta a Cursor).

<img src="screenshots/recap.png" width="640" alt="Il riepilogo settimanale degli agenti: ore al lavoro, sessioni, file, righe e comandi">

**Riepilogo settimanale**: il lunedì dalle 8 EasyIsland mostra la settimana prima
degli agenti (ore al lavoro, sessioni, file e righe cambiati, comandi, permessi);
anche dal menu dell'icona nell'area di notifica. Tiene solo i conteggi e il nome
della cartella del progetto, mai comandi o contenuti. **Limiti del piano** (Pro e
Max): la card Consumo mostra le percentuali delle 5 ore, della settimana e della
settimana Opus, con un avviso dall'80 %, e le riporta in alto nel menu (si tolgono
in Impostazioni → Integrazioni → Consumo; un clic lì passa al motore successivo: opencode, Antigravity, OpenRouter con il credito). Le chiede ad Anthropic ogni 5 minuti
con l'accesso già fatto in Claude Code (lo stesso dato di `/usage`; l'accesso viene
solo letto), anche se usi solo l'app desktop di Claude; arrivano anche dalla status
line delle sessioni nel terminale o in VS Code.

**Codex, opencode e Antigravity.** Nella stessa pagina (Impostazioni → Agenti di codice) ci sono
i loro hook, installati con le stesse regole: diff, backup datato, conferma.
Ogni agente ha la sua sessione nella **Panoramica**, con passi, modifiche ai file e ultimo messaggio.

- **Codex** (`%USERPROFILE%\.codex\hooks.json`): anche le richieste di permesso,
  con **Consenti / Nega** in EasyIsland. Dopo l'installazione apri `/hooks` in Codex e
  approva gli hook di EasyIsland (Codex chiede di fidarsi degli hook nuovi).
- **opencode**: con opencode 2 accendi **Collega opencode**. EasyIsland legge il
  servizio in background di opencode sul tuo PC, senza installare nulla. Le
  richieste di permesso arrivano in EasyIsland con **Consenti / Nega / Sempre**, e
  puoi rispondere anche in opencode come sempre. Con opencode 1.x c'è invece un
  plugin (`%USERPROFILE%\.config\opencode\plugins\easyisland.js`); dopo
  l'installazione riavvia opencode.
- **Antigravity** di Google (`%USERPROFILE%\.gemini\config\hooks.json`, un gruppo
  «easyisland» tutto suo): sessioni della CLI `agy`, dell'IDE e dell'app, con passi e
  diff; comandi e strumenti MCP con **Consenti / Nega** in EasyIsland. Se non rispondi
  decide Antigravity, come sempre. È anche un **motore della chat** (Impostazioni →
  Chat e motori AI → Antigravity): installi la CLI con
  `irm https://antigravity.google/cli/install.ps1 | iex`, poi scrivi `agy` e accedi con
  Google; con gli hook installati i comandi della chat chiedono Consenti / Nega.

**Altri strumenti.** Qualsiasi programma può comparire tra gli agenti della **Panoramica** mandando gli eventi
a `easyisland-hook <Evento>` con un campo `easyisland_agent`:
`{"id": "mio-bot", "name": "Il mio bot", "color": "#22C55E"}` (gli eventi e i campi
sono quelli degli hook di Claude Code).

## Chat con Claude

**Cartella di lavoro.** In **«File e schermo»** o in **Impostazioni… → Chat**, «Scegli…»
indica una cartella del PC. In «File e schermo» la sfogli sotto il Vassoio (doppio clic
per entrare in una cartella o aprire un file) e con «⋯» rinomini, sposti, metti nel
Vassoio, copi il percorso o mandi nel Cestino; l'icona verde del Vassoio sposta un file
lì. La chat (con gli strumenti di EasyIsland) la legge senza chiedere e ci sposta i file
del Vassoio; con la modalità terminale è la cartella in cui lavora. Da Telegram:
`/cartella`.

**Impostazioni… → Chat** ti fa scegliere il motore **predefinito**
della chat. Dal nome del modello in alto a destra nella chat puoi sceglierne un
altro solo per quella conversazione (il menu mostra solo i motori pronti):

- **Abbonamento Claude (tramite Claude Code)**, il predefinito. EasyIsland usa
  Claude Code installato sul PC (`claude -p`, nascosto, senza finestre) e il tuo
  abbonamento Pro o Max: nessuna chiave e nessun costo extra, ma le domande
  contano nei limiti d'uso del piano.

  > **Serve Claude Code da riga di comando (la CLI), con il login fatto.**
  > L'app desktop di Claude da sola non basta: il suo Claude Code è chiuso
  > dentro l'app e usa il login dell'app, che gli altri programmi non possono
  > usare. Lo stesso vale per quello dell'estensione di VS Code, che di solito
  > non ha un login suo. Per installare la CLI, una volta sola:
  >
  > 1. in PowerShell: `irm https://claude.ai/install.ps1 | iex`
  > 2. chiudi e riapri PowerShell, scrivi `claude` e accedi con il tuo account
  >    Claude (Pro o Max);
  > 3. in Impostazioni → Chat premi **Ricontrolla**: il pallino
  >    diventa verde.
  >
  > Le sessioni di Claude Code in EasyIsland (permessi, modifiche…) invece
  > funzionano anche solo con l'app desktop: passano dagli hook.

  Claude Code gira in una cartella vuota
  (`%LOCALAPPDATA%\EasyIsland\chat`), con gli hook disattivati e solo con ricerca
  web, lettura di pagine web e lettura dei file che rilasci.
- **Chiave API Anthropic**. EasyIsland chiama direttamente l'API con la tua chiave,
  pagata a consumo dalla Console di Anthropic.
- **OpenRouter** (una chiave per centinaia di modelli), **OpenAI** e **Gemini**
  (Google AI Studio): la chiave va in Gestione credenziali, il modello si sceglie
  dall'elenco (**Carica modelli**). Si paga a consumo da loro.
- **Ollama** e **LM Studio**: modelli sul tuo PC (o su un altro della rete), nessuna
  chiave, solo l'indirizzo (vuoto = quello predefinito). Nulla esce dalla rete.
- **opencode** (serve opencode 2 sul PC): modelli gratuiti di opencode Zen, locali
  (Ollama, LM Studio) o dei fornitori collegati in opencode, **con strumenti**. Il
  modello può eseguire comandi, leggere e modificare file e cercare sul web, e ogni
  comando, modifica o accesso al web chiede **Consenti / Nega** in EasyIsland
  (**Sempre** solo per i comandi che leggono soltanto); se non rispondi è un no.
  EasyIsland avvia un server privato di opencode solo mentre chatti, lo spegne dopo
  10 minuti e lavora in `%LOCALAPPDATA%\EasyIsland\opencode`. Il modello si scrive
  come `fornitore/modello` (**Carica modelli**). Le chiavi dei fornitori restano in
  opencode (`opencode auth login`). **Attenzione ai modelli gratuiti online:** per
  quasi tutti i dati possono essere usati per migliorare il modello, quindi
  niente dati dei clienti; per quelli usa un modello locale.

Con OpenRouter, OpenAI, Gemini, Ollama e LM Studio la risposta compare mentre arriva e il "ragionamento" dei
modelli che lo mostrano resta nascosto; non hanno strumenti (niente ricerche sul
web né azioni sul PC). Le immagini vanno ai modelli che le leggono, i file di testo
nel messaggio; i PDF solo con Claude.

**Connettori** (Impostazioni → Chat, solo con "Abbonamento Claude"): la chat può usare i
server MCP che hai configurato in Claude Code per l'utente
(`claude mcp add --scope user …`), scegliendo quali. Con
"chiedi conferma" (predefinito) ogni operazione su quel connettore compare
in EasyIsland con **Consenti / Nega**; disattivala solo per i connettori di sola
lettura. EasyIsland legge solo i nomi dei server, mai la loro configurazione. I
connettori di claude.ai non sono disponibili quando Claude Code gira in questo
modo.

Le chiavi stanno in **Gestione credenziali di Windows**, mai su disco e mai
nell'interfaccia: l'interfaccia può solo chiedere se una chiave esiste. Lo stesso vale
per le chiavi di ogni integrazione.

Alla chat si può allegare il testo copiato o un'immagine (`Ctrl+Alt+K`), un file
rilasciato su EasyIsland, una **zona dello schermo** (`Ctrl+Alt+Shift+S` o scheda
**+**) o un'immagine della cronologia Appunti (**Chiedi alla chat**).

La chat risponde nella lingua dell'interfaccia, a meno che tu non gli scriva in un'altra lingua.
**Nuova chat**, a sinistra del campo di testo, dimentica la conversazione (e il
file o il testo a cui si riferiva) e ne comincia una da zero.

**Cronologia**: la barra a sinistra della chat mostra le conversazioni di prima
(fino a 100, salvate solo su questo PC in `%LOCALAPPDATA%\EasyIsland\chats.json`).
Un clic ne riapre una sul suo motore e la continui: con chiave API, OpenRouter,
OpenAI, Gemini, Ollama e LM Studio riprende esattamente da dove era; con
l'abbonamento e con opencode la conversazione di prima viene passata come testo
insieme alla nuova domanda. I file allegati non vengono salvati. Impostazioni →
Chat → **Cronologia** la spegne (e la cancella) o la svuota.

Con "Abbonamento Claude", EasyIsland cerca Claude Code nel `PATH`, in
`%USERPROFILE%\.local\bin` e nella cartella di npm; se non c'è un'installazione
a sé, usa la copia inclusa nell'app desktop di Claude
(`%APPDATA%\Claude\claude-code\<versione>`) o nell'estensione per VS Code,
sempre la versione più recente.

Nessuna telemetria. Le richieste di rete di EasyIsland vanno ai servizi che
configuri tu, più una sola altra: il controllo degli aggiornamenti, che legge un
file della release su GitHub (si spegne in Impostazioni → Generale →
Aggiornamenti).

## Automazioni

**Impostazioni… → Flussi**: quando succede qualcosa, EasyIsland fa
qualcosa per te.

<img src="screenshots/settings-automations.png" width="700" alt="La finestra Flussi con un'automazione">

| Quando | Esempio |
|---|---|
| a un orario, nei giorni scelti | alle 9 dei giorni feriali apri Outlook e il gestionale |
| all'avvio (con il PC) | dopo 30 secondi apre la posta e il gestionale |
| quando sblocchi il PC | mostra un avviso con il promemoria del giorno |
| quando ti colleghi a una rete Wi-Fi | in ufficio apri la cartella condivisa |
| quando parte un programma | quando apri Teams, esegui l'azione "Silenzia" |
| quando colleghi una chiavetta o un disco | esegui lo script di backup |
| quando arriva un file in una cartella | avvisami delle nuove scansioni |
| quando un'integrazione o un widget segnala un problema o una novità | se il sito del cliente va giù, esegui lo script di controllo; nuovo ticket → avviso |

Si possono anche **chiedere a Claude a parole** nella chat (con l'abbonamento):
"ogni giorno feriale alle 9 apri Outlook e il gestionale", "quando colleghi una
chiavetta lancia il backup". Claude prepara l'automazione e EasyIsland te la mostra
(Quando… / Allora…) con **Consenti / Nega**: confermando, viene creata e accesa.

**Allora** è una sequenza di passi: un'azione rapida, un avviso in EasyIsland,
aprire un programma o una cartella, aprire un link. Ogni automazione si può
provare subito con **Prova ora**;
il **Registro** mostra le ultime esecuzioni. Partono senza chiedere, perché
le hai create tu, tranne gli script con "Chiedi conferma" e le domande a
Claude, che si aprono in EasyIsland. Con EasyIsland in pausa non parte niente.

### Claude può usare il PC

Con l'abbonamento (motore Claude Code), nella chat Claude può anche agire su
questo PC tramite EasyIsland: aprire programmi, cartelle e link, eseguire le
tue **azioni rapide** (anche gli script, di cui legge l'output), leggere lo
stato di PC, rete, meteo, posta e ticket, leggere o riempire gli appunti,
controllare la musica, mostrare un avviso. Esempi: "apri
Outlook e il portale fornitori", "com'è messo il PC?", "lancia il backup".

Tutto ciò che apre, esegue o cambia qualcosa chiede prima **Consenti / Nega**
in EasyIsland, con una descrizione chiara di cosa sta per fare. Claude non può
eseguire comandi qualsiasi: solo le azioni rapide che hai creato tu. Si spegne
in **Impostazioni → Chat → Può usare il PC**.

## Compilarlo da te

Per chi lavora sul codice. Gli strumenti sono gli stessi del passo 1 di
[Installazione](#installazione).

```powershell
npm install
npm run tauri dev      # l'app vera, con ricaricamento automatico dell'interfaccia
npm run ui             # solo l'interfaccia nel browser (non serve Rust)
npm run build          # controllo dei tipi + build dell'interfaccia
npm run pack           # crea l'installer e lo mette in release/
```

`npm run ui` serve il front end in un normale browser senza compilare nulla in
Rust, che basta per lavorare all'aspetto della finestra e dell'isola (vedi "Modalità Isola e aspetto").
Serve anche `dev/upload-preview.html`, che
ripete in loop tutta la coreografia del rilascio di un file: è l'unica parte
dell'interfaccia che altrimenti richiede un vero trascinamento da Esplora file.
Nessuna delle due pagine finisce nell'app.

`npm run pack` lascia due file in `release/`, con gli stessi nomi che pubblica la
workflow di release:

```
EasyIsland-Windows-X.Y.Z-setup.exe    l'installer con la versione
EasyIsland-Windows-setup.exe          lo stesso file con il nome fisso
```

Installare è facoltativo: `target/release/easyisland.exe` funziona da solo. Non c'è
nessuna console: la finestra (o l'isola in cima allo schermo) e l'icona
nell'area di notifica sono tutta l'app, ed Esci sta nel suo menu.

I 28 suoni sono generati nel codice, in `src/core/synth.ts`: nessun file audio.
Per ascoltarli e ritoccarli: `npm run dev`, poi `/dev/sounds-preview.html`.

L'icona dell'app e quella dell'area di notifica sono disegnate nel codice: sono
l'isola stessa, uguale qualunque personaggio tu scelga:

```powershell
npm run icons          # rigenera src-tauri/icons da scripts/gen-icons.mjs
```

### Pubblicare una versione

1. Alza la versione, uguale, in `package.json`, `Cargo.toml` e
   `src-tauri/tauri.conf.json` (la CI controlla che coincidano), e fai il commit.
2. Crea e invia il tag:

   ```powershell
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

3. La workflow **Build** compila l'installer, lo firma per l'aggiornamento e
   pubblica la release con `EasyIsland-Windows-X.Y.Z-setup.exe`, la sua firma
   (`.sig`) e `latest.json`, il file che le app installate leggono per
   aggiornarsi.

Serve una volta sola il secret **`TAURI_SIGNING_PRIVATE_KEY`** del repository
(Settings → Secrets and variables → Actions), con il contenuto della chiave
privata creata con `npx tauri signer generate`; la chiave pubblica è in
`tauri.conf.json`. Se la chiave privata va persa, le app installate non
accettano più aggiornamenti firmati con una nuova: andrebbero reinstallate a
mano. Tienine una copia al sicuro.

### Struttura

```
./
  src/                 front end (TypeScript, nessun framework)
    character/         i personaggi (Goccia, Slime, Geco, Fiamma, gelatine, Jarvis) e il saluto, in Canvas 2D
    island/            macchina a stati, hook, integrazioni
    views/             tutte le viste della finestra e dell'isola
    settings/          la finestra delle impostazioni
  src-tauri/           backend Rust: finestra, named pipe, API Claude, integrazioni, 3CX, automazioni
  hook/                easyisland-hook.exe: il relay per Claude Code e il connettore MCP "easyisland"
  scripts/             icone, impacchettamento dell'installer, schermate del README
  dev/                 anteprime nel browser (personaggi, suoni, rilascio) e scene delle schermate
  screenshots/         le immagini di questo README
```

### Log

`%LOCALAPPDATA%\EasyIsland\easyisland.log`: eventi degli hook, decisioni sui permessi,
problemi dei poller. Resta sul tuo computer.

## Licenza

MIT per il codice: vedi `LICENSE`. Nomi, personaggi, icone e suoni di EasyIsland sono
disegnati o sintetizzati nel codice.
