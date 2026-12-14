# Modalità terminale e strumenti
> sezione: Intelligenza artificiale
> in breve: Cosa può fare l'AI sul tuo PC, con quali permessi, e come lavorare come da terminale.

## Gli strumenti di EasyIsland
Con **Impostazioni → Chat → Può usare il PC** acceso (predefinito), i motori con strumenti (abbonamento Claude, chiave API Anthropic, opencode, Antigravity, e gli altri con la modalità terminale) possono agire sul PC **attraverso EasyIsland**:

| Area | Cosa può fare | Chiede conferma? |
|---|---|---|
| PC e app | Aprire programmi, cartelle e link; sapere l'app in primo piano | Sì |
| Azioni rapide | Elencarle ed eseguirle (anche gli script, di cui legge l'output) | Sì, per eseguire |
| Stato | Leggere PC, rete, meteo, posta, ticket, integrazioni | No |
| Appunti | Leggere e riempire gli appunti | Leggere no, scrivere sì |
| Musica | Stato e comandi del lettore | Comandi sì |
| Isola | Mostrare un avviso | No |
| File | Il Vassoio, la cartella di lavoro (leggere), spostare file nella cartella | Spostare sì |
| Impostazioni | Leggere le impostazioni, cambiarne una | Cambiare sì |
| Automazioni | Elencarle, crearle, accenderle e spegnerle | Creare e cambiare sì |
| Notion | Mappa, ricerca, lettura, righe di database; aggiungere, cambiare, eliminare righe | Scrivere sì; eliminare solo dopo il sì in chat |
| Microsoft To Do | Elencare, aggiungere e aggiornare attività (Outlook classico) | Scrivere sì |
| Accesso remoto | Comandi sul PC del cliente collegato alla chat | Sempre, uno per uno |
| Memoria | Cercare, salvare note, scrivere pagine, leggere le fonti, controllare | No (scrive solo nella memoria, non cancella) |
| Compiti e abilità | Creare compiti, elencarli; leggere e salvare abilità | Salvare un'abilità sì |
| Integrazioni personali | Crearle, modificarle, leggere schede e fonti, aggiungere schede, chiamare le loro azioni | Creare, scrivere e chiamare sì |
| Documenti Word e PDF | Leggerli; creare documenti Word nuovi, anche dai tuoi modelli e con immagini; farne il PDF con Word; unire e dividere PDF | Creare, fare il PDF, unire e dividere sì |
| Fogli Excel | Leggerli; crearne di nuovi; aggiornarne una copia (celle e righe in fondo) | Creare e aggiornare sì |

Tutto ciò che apre, esegue o cambia qualcosa chiede **Consenti / Nega** in EasyIsland, con una descrizione chiara.

**Permessi per livelli.** Leggere è sempre libero. Le azioni che si possono annullare (aggiungere o cambiare righe di Notion e attività di To Do, mettere file nel Vassoio, spostarli nella cartella di lavoro) hanno anche **Sempre** sulla card: da lì in poi la chat le fa senza chiedere, finché non le togli in **Impostazioni → Chat → Permessi degli strumenti**. «Sempre» c'è anche nei pulsanti di Telegram. **Cosa ho fatto** elenca ogni azione che ha cambiato qualcosa, dalla chat, da Telegram o da un compito, con **Annulla** per quelle che si possono annullare: è in Impostazioni → Chat e in EasyIsland (scrivi «cosa ho fatto» nel campo in alto). Quando un'azione passa senza chiedere, EasyIsland te lo dice con **Annulla** a portata di clic. Inviare, eliminare, aprire, eseguire e cambiare le impostazioni chiedono ogni volta.

**Per tutto il lavoro.** Quando vuoi che la chat porti avanti da sola un lavoro lungo (compilare un gestionale, ripetere gli stessi passi su molte righe), alla prima conferma premi **Per tutto il lavoro**: le richieste successive di quella domanda passano senza chiedere, comprese quelle delicate, finché la chat non ha finito e ti ha risposto. Alla domanda dopo le conferme tornano. Restano comunque fuori i divieti degli strumenti: niente acquisti, niente pulsanti che inviano o eliminano nei programmi, niente password scritte dalla chat, e l'accesso ai siti con le password di Devolutions chiede sempre.

Le regole che non cambiano mai:
- nessuno strumento esegue **comandi qualsiasi su questo PC** (per quello c'è la modalità terminale, con un permesso per ogni comando);
- nessuno strumento **invia email**;
- nessuno strumento **elimina**, tranne una riga di Notion nel cestino dopo il tuo sì in chat.

Puoi chiedere a parole: «apri Outlook e il portale fornitori», «com'è messo il PC?», «lancia il backup», «aggiungi a To Do: chiamare Rossi domani», «quanto ho speso a ottobre?» (da Notion).

## I programmi di Windows
La chat può usare anche i **programmi del PC** che non hanno un'integrazione (un gestionale, un pannello, Outlook, Esplora file): legge la finestra come i programmi per non vedenti, con pulsanti, campi, caselle ed elenchi, senza fotografarla e **senza muovere il tuo mouse** né la tastiera. Così può premere un pulsante, spuntare una casella, scegliere una voce o compilare un campo mentre tu lavori.
- Leggere non chiede niente; in **Automatica** clic e scrittura passano senza chiedere; in **Manuale** chiedono **Consenti / Nega**, e con **Sempre** non lo chiede più **in quel programma** fino alla fine della conversazione. I divieti qui sotto valgono sempre.
- Non tocca mai le finestre di accesso e delle password, non scrive password, non clicca pulsanti che inviano, eliminano, pagano o acquistano, e non agisce nei terminali, nelle impostazioni di Windows, nelle sessioni remote e in «Esegui»: quelli li fai tu.
- **Programmi che non si lasciano leggere** (gestionali vecchi, programmi in Java, finestre disegnate dal programma): la chat **fotografa quella sola finestra**, anche se è dietro le altre, legge il testo che c'è sopra e clicca o scrive nel punto giusto mandando i comandi direttamente alla finestra. Il tuo mouse resta dov'è e la finestra non viene portata davanti, quindi intanto continui a lavorare. Una finestra ridotta a icona non si fotografa: riaprila, anche dietro le altre. Valgono le stesse conferme e gli stessi divieti.
- **Trascinare**: sulla foto della finestra la chat può anche trascinare dentro quel programma (un cursore, una riga di un elenco, una scheda da una colonna all'altra, fili e nodi, una selezione di testo), **senza chiederti niente** e di serie senza il tuo mouse. Nei giochi e nei programmi che seguono il mouse vero (Godot, Unity) usa il mouse vero per mezzo secondo: porta la finestra davanti, trascina e rimette il mouse e la finestra di prima. Trascina anche **da un programma all'altro**, per esempio file da Esplora file in un programma o in un'altra cartella: lì usa sempre il mouse vero, e le due finestre devono essere affiancate e visibili. Non lascia mai niente sul cestino.
- **Scorrere**: gira la rotella sopra un elenco o una pagina, anche lui senza chiederti niente.
- **Mouse e tastiera veri**: se un programma non reagisce ai comandi mandati alla finestra (la foto torna uguale), la chat riprova con il mouse o la tastiera veri, che servono anche per le combinazioni come **Ctrl+S** o **Shift+Tab**. Prima aspetta che tu stacchi le mani per mezzo secondo, porta la finestra davanti, fa l'azione e rimette il mouse e la finestra di prima. Non preme mai il tasto Windows, né combinazioni che inviano, chiudono o eliminano (Ctrl+Invio, Alt+S, Alt+F4, Shift+Canc, Canc in Esplora file).

## Documenti Word e PDF
La chat legge i **documenti Word** (`.docx`) e i **PDF**: trascinali nella chat o nel Vassoio, oppure dì dove sono («leggi il contratto in Documenti\Rossi.pdf»). Dei Word legge anche intestazione, tabelle e piè di pagina; dei PDF il testo pagina per pagina. Le **scansioni** (fotografie di fogli) e i PDF protetti da password non si leggono. Lo stesso testo arriva a tutti i motori, anche quelli che da soli non aprono i documenti, e alla memoria quando metti un PDF o un Word in «da leggere».

Può anche **scrivere documenti Word nuovi**:
- **da zero:** «scrivimi una lettera per Rossi sul rinnovo del contratto, in Word»;
- **da un tuo modello:** prima di' «usa questo file come modello» (un `.docx` o `.dotx` nel Vassoio o sul PC). EasyIsland ne tiene una copia e non lo modifica mai. Nel modello scrivi tra graffe dove vanno i dati: `{cliente}`, `{data}`, `{numero}`, `{corpo}` per il testo, `{righe}` per la tabella, `{totale}`. I nomi li scegli tu: `{partita iva}`, `{scadenza}`, `{referente}`… la chat li compila con quello che le dici, e ti dice quali sono rimasti vuoti. Intestazione, logo, piè di pagina e stili restano i tuoi;
- **preventivi:** la chat passa solo le righe (descrizione, quantità, prezzo, IVA): **imponibile, IVA e totale li calcola EasyIsland**, mai l'AI, e `{numero}` diventa il progressivo dell'anno di quel modello (1/2026, 2/2026…).

Il documento va **sempre nel Vassoio** e nella cartella di lavoro, o nella cartella che chiedi; non sovrascrive mai un file. Con **Word installato** fa anche il **PDF** («…e fammi anche il PDF», o «trasforma questo Word in PDF»). Ogni documento nuovo chiede **Consenti / Nega**.

**Immagini:** «metti il logo che ho nel Vassoio in cima» o «aggiungi la foto del sopralluogo, larga 8 cm». PNG, JPEG e GIF, al massimo larghe quanto la pagina.

Può leggere anche **una cartella intera** di Word e PDF («analizza le offerte nella cartella Offerte PDF»), più rapido ed economico che estrarre il testo con altri programmi.

**Unire e dividere PDF:** «unisci questi tre PDF», «metti prima il preventivo, poi le pagine 1-2 delle condizioni», «estrai le pagine 3-5», «dividi il PDF in un file per pagina» o «in 1-2 e 3-fine». Anche un Word fra i file da unire: diventa PDF con Word. Gli originali non cambiano; i file nuovi vanno nel Vassoio e nella cartella di lavoro. I campi compilabili e i segnalibri non vengono copiati; i PDF protetti non si possono unire (aprili e stampali con «Microsoft Print to PDF», poi unisci quella copia).

## Fogli Excel
La chat legge i **fogli Excel** (`.xlsx`, `.xlsm`) come i Word: ogni foglio diventa una tabella con le lettere delle colonne e i numeri delle righe, le date restano date e le formule si vedono con il loro risultato. «Quanto vale il magazzino nel file Inventario?», «trova i prodotti sotto scorta», «confronta il listino nuovo con quello vecchio». Un foglio molto lungo lo legge a pezzi da sé.

Può anche **crearne di nuovi** («fammi un Excel con i prodotti trovati sui portali, prezzo e link») e **aggiornarne uno**: «aggiorna i prezzi del listino con questi», «aggiungi in fondo le vendite di oggi», «metti la formula del totale in F2». Scrive sempre **una copia** («Listino aggiornato.xlsx») nel Vassoio e nella cartella di lavoro: l'originale resta com'è. Formati, colori, larghezze, filtri, grafici e macro restano; le righe nuove prendono il formato di quella sopra; i totali con le formule li ricalcola Excel quando apri il file. Ogni foglio nuovo o aggiornato chiede **Consenti / Nega**. I vecchi `.xls` e i file con password no: salvali prima come `.xlsx` senza password.

## Consumare meno
EasyIsland fa da sola il lavoro che non serve far fare all'IA, così con l'abbonamento arrivi meno ai limiti:
- **Ripresa leggera**: quando una conversazione con Claude Code è diventata pesante (oltre 60.000 token di contesto) o è ferma da più di 45 minuti, la domanda dopo riparte in una sessione nuova con le sole domande e risposte. Claude non rilegge a ogni passo tutto il lavoro fatto; se gli serve un dettaglio (un file, l'uscita di un comando) lo rilegge. Si spegne in **Impostazioni → Chat**.
- **Memoria dopo la risposta**: la chat non spende passi per ricordare. Finita la risposta, EasyIsland manda la domanda e la risposta a un modello leggero (Haiku con l'abbonamento, o il **Motore per la memoria**) e annota ciò che vale per le prossime volte. Se vuoi che ricordi qualcosa di preciso, diglielo. Si spegne in **Impostazioni → Chat → Memoria dopo la risposta**.
- **Strumenti in anticipo**: dalle parole della domanda (preventivo, PC lento, password, pagina web…) EasyIsland dice a Claude quali strumenti caricare, tutti in una volta.
- **Controllo di un PC in un passo** (`pc_check`): rete, Wi-Fi, lentezza, programmi all'avvio, errori delle ultime 24 ore, stampa, dominio, su questo PC o su un altro della rete con WinRM. Solo lettura. Chiedi per esempio «controlla perché il PC 192.168.0.240 è lento»: Claude parte dal rapporto invece di provare un comando alla volta.
- **Anteprima**: dopo un clic Claude riceve solo ciò che è cambiato nella pagina, non la pagina intera.
- **Il punto della giornata**: stato delle integrazioni e attività di To Do li raccoglie EasyIsland; il motore scrive soltanto.

## Ricette: impara con l'uso
Dopo una risposta riuscita, EasyIsland ricorda **quali strumenti** sono serviti per quel tipo di domanda. Alla domanda simile la chat va dritta agli strumenti giusti: più veloce e con meno token. In **Impostazioni → Chat → Ricette** vedi quante sono e le dimentichi con un clic.

## Risposte dirette, senza motore
Quando una domanda si risolve sempre con la stessa lettura (lo stato del PC, le tue azioni rapide, una tabella di Notion) e l'hai già fatta almeno due volte, EasyIsland risponde da solo: subito e senza token, con «⚡ Risposta diretta» sotto. Se vuoi la risposta del motore premi **⚡ Chiedi al motore** o riscrivi la domanda: da lì quel tipo di domanda va sempre al motore. Alle altre domande simili EasyIsland legge prima quei dati e li passa al motore, che fa un passo in meno. In **Impostazioni → Chat** spegni le **Risposte dirette** e nel **Registro dei turni** vedi quante risposte dirette ha dato e quanti token ha risparmiato.

Le risposte dirette valgono anche quando cambia il periodo: se hai chiesto «spese di settembre» e «spese di ottobre», a «spese di novembre» EasyIsland risponde da solo con le date di novembre. Lo stesso per mese scorso, settimana, oggi, ieri e i numeri («ticket 1234»).

## Risposte dalla memoria
Con la **Ricerca per significato** accesa (Impostazioni → Chat → Memoria), a una domanda che cerca solo un dato già annotato («quale vm ha la farmacia Falchi?», «dove sono le password di Falchi?») EasyIsland risponde da solo con le righe della memoria, così come sono scritte, sotto **📒 Dalla memoria**. Senza la ricerca per significato bastano le parole. Lo fa solo quando la riga contiene tutto ciò che hai nominato; per «perché», «come», lo stato di adesso o qualcosa da fare risponde il motore. Se vuoi la risposta del motore premi **⚡ Chiedi al motore**.

## 👍 e 👎
Sotto ogni risposta della chat ci sono **👍** e **👎**; premuto di nuovo, il voto si toglie. EasyIsland impara dai voti, sul PC e senza token:
- **👍 a una risposta dalla memoria**: alle domande simili risponde con le stesse righe.
- **👎 a una risposta dalla memoria**: quelle righe non sono più la risposta alle domande simili; premi **⚡ Chiedi al motore** per la risposta del motore.
- **👍 a una risposta del motore** su un dato già annotato: EasyIsland trova le righe della memoria che il motore ha usato e alla domanda simile risponde da solo. Così impara anche le parole diverse dalle tue note («macchine virtuali» per «VM»).
- **👎 a una risposta del motore**: viene solo contato. Se mancava qualcosa, scrivilo in una nota.

In **Impostazioni → Chat → Voti** vedi i conteggi; **Riprova** rifà tutte le domande votate sulla memoria di oggi, senza motore, e ti dice quali hanno cambiato risposta.

## Solo EasyIsland
Nel menu del motore della chat scegli **📒 Solo EasyIsland, senza motore**: per quella conversazione non parte nessun motore e non si consuma niente. Rispondono i comandi, le risposte dirette e la memoria; quando EasyIsland non ha una risposta sicura mostra le righe più vicine e **⚡ Chiedi al motore**, che manda quella sola domanda al motore. È il modo più rapido per allenarlo con 👍 e 👎. Scegli un motore nello stesso menu per tornare alle risposte del motore.

## Comandi senza motore
Gli ordini brevi non passano dal motore: «apri Teams» (se è una tua azione rapida), «pausa», «prossima canzone», «ricordami di chiamare Rossi». EasyIsland risponde subito con **▶ Esegui**: niente parte finché non premi. Se intendevi altro premi **⚡ Chiedi al motore**.

## Modalità terminale
**Impostazioni → Chat → Modalità terminale**, insieme alla **cartella di lavoro**: la chat lavora come Claude Code o opencode da terminale.
- **Claude Code** usa i tuoi strumenti, server MCP, plugin, `CLAUDE.md`, skill, regole di permesso e hook, nella cartella scelta. Ogni domanda di permesso arriva a EasyIsland.
- **opencode** lavora nella cartella scelta; «Sempre» vale per i comandi e le modifiche di cui propone la regola.
- **Gli altri motori** (API di Anthropic, OpenAI, OpenRouter, Gemini, Ollama, LM Studio) passano da opencode con lo stesso fornitore e modello.

Ogni comando compare **per intero** sulla card prima di partire.

**Impegno di Claude.** Nel menu del motore (il pulsante «Claude (abbonamento) ▾» sotto il campo) scegli quanto ragiona Claude: da **Basso** (veloce ed economico) a **Massimo**. Vale subito, anche a metà conversazione, e resta per le chat successive; **Predefinito di Claude Code** usa il suo. **Automatico** vale solo per quella conversazione: a ogni messaggio EasyIsland sceglie basso, medio o alto da cosa chiedi (una conferma come «procedi» tiene il livello di prima) e accende i sotto-agenti quando il lavoro ha parti indipendenti, per esempio più PC o più file; il pulsante mostra cosa ha scelto («automatico: alto»).

**Lavori in background.** Per i lavori lunghi Claude può far lavorare più agenti insieme, o lasciare comandi in esecuzione. Sotto la conversazione compare **In background** con ogni lavoro: **✕** chiede di fermarne uno, **Ferma tutto** li ferma tutti. Intanto puoi continuare a scrivere. Quando finiscono, Claude scrive il risultato come in una risposta normale (vedi i passi mentre lavora) e EasyIsland ti avvisa, anche da chiusa.

### ⚡ Automatica
Il pulsante ⚡ sotto il campo della chat (solo con la modalità terminale) vale **per la conversazione in corso** ed è **acceso di serie**: ogni conversazione nuova parte in Automatica. Un clic lo spegne e diventa **Manuale** (ogni azione chiede Consenti / Nega). Da acceso la chat ha il bordo ambra.
- **Claude Code**: la sua modalità automatica approva le azioni normali e blocca quelle rischiose.
- **opencode e gli altri**: passano da soli modifiche ai file, web e comandi non delicati. Restano sulla card i comandi delicati (cancellare, `git push` e `reset --hard`, installare, registro, servizi, rete, processi, codice scaricato), le cartelle fuori da quella di lavoro e gli strumenti dei connettori che cancellano.

### Libera
Un clic in più dopo Automatica porta a **Libera** (pulsante e bordo arancio; non con Antigravity). Comandi e modifiche ai file **dentro la cartella del progetto** vanno senza chiedere niente, anche cancellare, spostare, installare i pacchetti del progetto o chiudere un programma.

La sicurezza sta dopo: prima del primo comando di ogni domanda EasyIsland salva una copia della cartella (senza `node_modules`, `.git`, `target`, `dist` e simili). Se qualcosa va storto, **⟲ File** sotto la domanda rimette i file com'erano e toglie quelli creati, anche dai comandi.

Chiedono sempre, anche in Libera: pubblicare o inviare (`git push`, pubblicare pacchetti, pull request), cambiare il sistema (registro, servizi, utenti, dischi, installazioni per tutto il PC, permessi da amministratore), codice nascosto o scaricato e lanciato, cancellare o scrivere **fuori** dalla cartella, i posti di chiavi e password, gli strumenti che inviano, eliminano o pagano. Con una cartella troppo grande da copiare (oltre 300 MB o 20.000 file) valgono le regole di Automatica.

**Le modalità di Claude Code**, come in Claude Desktop: con Claude Code lo stesso pulsante passa, a ogni clic, fra **Manuale** (ogni azione chiede Consenti / Nega), **Accetta modifiche** (le modifiche ai file vanno da sole, i comandi chiedono), **Piano** (Claude legge e prepara un piano senza cambiare niente; lo approvi dalla card e poi lavora, e la chat torna a Consenti / Nega), **Automatica** e **Libera**.

**Quanto lavora la conversazione.** Accanto all'anello del contesto, sotto il campo, la chat mostra il tempo di lavoro del motore; con il mouse sopra vedi anche le risposte e i token letti e scritti.

**Il contesto lo gestisce il motore.** Con il Modello sul PC, OpenRouter, Ollama e LM Studio il motore può alleggerire da solo la conversazione: toglie le uscite lunghe che non gli servono più e riassume gli scambi vecchi. Lo vedi come passo «🧹 Contesto alleggerito».

**«Sempre» vale per tutta la conversazione**: un comando, un sito o le modifiche ai file consentiti con «Sempre» non chiedono più finché la conversazione continua, anche dopo una pausa lunga.

**Pull request.** Con la modalità terminale, se il progetto ha una pull request aperta e `gh` (la riga di comando di GitHub) è installato e collegato, accanto a **Progetto…** compare **#12 ✓** (o **✗ 2** con i controlli che non passano, **…** in corso). Un clic: **Apri la pull request** o **Correggi i controlli che non passano**, che chiede a Claude di leggere i log e correggere.

**Commenti sulle modifiche.** Nell'Anteprima, vista **Modifiche**, un clic su una riga apre un campo per un commento a Claude; **Manda alla chat** li manda tutti insieme e Claude corregge, come nel diff di Claude Desktop.

**Lavori a parte.** Claude può proporre di far partire un lavoro indipendente in una nuova conversazione (la card chiede Consenti / Nega): consentito, la conversazione si apre nella barra laterale e va avanti da sola accanto alla tua.

**Copia separata.** In **Progetto…**, **Copia separata (worktree)** crea una copia del progetto con un suo branch (`git worktree`, in `.claude\worktrees`), come Claude Desktop per ogni sessione: la chat lavora lì e non tocca i file delle altre chat. Serve git installato; la copia resta finché non la togli tu (`git worktree remove`).

La modalità che accetta tutto senza nessun controllo **non esiste** in EasyIsland, di proposito.

## La cartella di lavoro
Una cartella del PC scelta da te (in **File e schermo** o in Impostazioni → Chat) che la chat **legge senza chiedere** e in cui può spostare i file del Vassoio. Con la modalità terminale è la cartella in cui lavora. Da Telegram: `/cartella`. Dettagli in [File e schermo](17-file-e-schermo.md#cartella-di-lavoro).

## Impostazioni cambiate dalla chat
«Metti il personaggio in basso a destra», «spegni il meteo», «usa opencode come motore»: la chat legge le impostazioni e ne cambia una alla volta, con Consenti / Nega, salvando come la finestra delle Impostazioni.
