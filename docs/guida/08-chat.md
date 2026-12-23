# La chat
> sezione: Intelligenza artificiale
> in breve: Scrivere, allegare, comandi con / e @, assistenti, dettatura, cronologia, seconda opinione.

![La chat dall'isola](../media/chat.png)

## Scrivere
- Una **chat vuota** mostra un disegno tenue e lento finché non scrivi: di serie **Ezzy** che galleggia; in Impostazioni → Aspetto → Chat → **Chat vuota** puoi scegliere un'isola che gira, un mare di puntini, un cielo stellato, un'aurora, una rete di punti, lucciole, neve, pioggia leggera, bolle, gocce sull'acqua, un sistema solare, una galassia, un radar, una pioggia di codice, fili di seta, una griglia all'orizzonte, nuvole, costellazioni, un battito, vento, foglie, lanterne, **Tutti** (uno diverso a ogni nuova conversazione) o niente. Si ferma quando la chat non si vede e resta fermo se Windows riduce le animazioni. Sotto il disegno trovi le tue **ultime tre conversazioni**: un clic e riprendi da lì.
- Il campo va **su più righe**: <kbd>Invio</kbd> invia, <kbd>Shift</kbd>+<kbd>Invio</kbd> va a capo. Quello che stai scrivendo resta anche se riavvii. <kbd>↑</kbd> nel campo vuoto riprende l'ultima domanda.
- Le risposte sono in **markdown**: titoli, elenchi, tabelle, codice con **Copia**. Mentre il motore lavora vedi il ragionamento e gli strumenti usati: quello in corso si scrive da solo in fondo, con il cursore. A risposta finita i passi si raccolgono in **N passi**: un clic li apre.
- Con la Modalità terminale, **Progetto…** sotto il campo sceglie la cartella di questa chat, così legge le regole e il git del progetto; sul pulsante vedi anche il branch. Con Claude Code, sotto il campo un anello dice quanto è pieno il contesto della conversazione: dall'80 % diventa arancione ed è il momento di aprirne una nuova. Un clic sull'anello apre il riquadro **Contesto**: quanto è pieno, a quanto si compatta da solo e cosa lo occupa voce per voce (messaggi, strumenti, strumenti MCP, prompt di sistema, skill, file di memoria), con **Compatta ora**. Con OpenRouter, Ollama, LM Studio e il Modello sul PC le voci sono una stima di EasyIsland. **Cartella predefinita** usa quella delle Impostazioni. Cambiarla apre una conversazione nuova.
- **■ Ferma** interrompe la risposta in corso (e il permesso in attesa).
- **Domande con le scelte**: con Claude Code, quando la chat ha bisogno di sapere qualcosa ti mostra la domanda nella conversazione, con le risposte possibili da cliccare (e una riga sotto ciascuna che spiega). Se nessuna va bene scrivi la tua in **Altro…**; **Non ora** la salta e Claude, se serve, chiede nel testo. In modalità **Piano** il piano arriva allo stesso modo: **Procedi** per iniziare, **Continua a pianificare** per cambiarlo.
- **Mentre risponde puoi continuare a scrivere**: <kbd>Invio</kbd> mette il messaggio **in coda**, sotto la conversazione con «in attesa», e parte da solo appena la risposta finisce, uno dopo l'altro. Su ogni messaggio in coda: **Invia subito** (con Claude Code lo legge adesso senza fermarsi, con gli altri motori ferma la risposta e lo manda), **Modifica** (lo rimette nel campo) e ✕. <kbd>Ctrl</kbd>+<kbd>Invio</kbd> fa come **Invia subito**. Con il campo vuoto il pulsante resta **■ Ferma**.
- Se sali a leggere, il testo che arriva non ti riporta giù: ↓ torna in fondo.
- **Calcolatrice**: scrivi `840 + 22%` o `15% di 840` e il risultato compare subito, calcolato in locale. <kbd>Invio</kbd> lo copia, <kbd>Ctrl</kbd>+<kbd>Invio</kbd> chiede comunque alla chat.

## Sotto ogni messaggio
- **Copia**.
- **Modifica** (sulle tue domande): il testo torna nel campo e la conversazione riparte da lì.
- **↻ Rigenera** (sull'ultima risposta).
- **⑂ Dirama da qui**: una conversazione nuova che parte da quel punto; quella di prima resta intera nella cronologia.
- Con Claude Code, Modifica, Rigenera e Dirama riprendono la sua sessione proprio da quel punto, come Claude Desktop: Claude ricorda anche i file letti fin lì.
- **⟲ File** (sulle tue domande, con la modalità terminale): riporta i file che Claude Code ha cambiato da quella domanda in poi com'erano prima, e toglie quelli che ha creato. Il primo clic dice quali file, il secondo conferma. Come in Claude Desktop, quello che fanno i comandi non conta. I punti di ripristino restano anche dopo un riavvio, con la conversazione, per 30 giorni.
- **I passi si aprono**: sotto ogni passo di Claude Code, **▸ Esito** mostra cosa ha dato (l'uscita di un comando, il testo letto, un errore in rosso); i passi dei sotto-agenti compaiono sotto il loro nome («↳ Legge i PDF · …»).
- **Scrivere mentre lavora**: con Claude Code, **Invia subito** su un messaggio in coda glielo fa leggere fra un passo e l'altro, senza fermare il lavoro, come in Claude Desktop. Il messaggio compare come domanda a sé sotto quello che ha scritto fin lì, e la risposta continua sotto.
- **Più motori insieme**: in Impostazioni → Chat → **Più motori** scegli chi lavora con te. Con **+ Motore** sotto la conversazione ne fai entrare uno, anche a lavoro iniziato: un clic, si apre il suo **riquadro accanto** e il primo motore gli affida la sua parte. Puoi aggiungere anche un motore che c'è già, per esempio due Claude su due parti. Vedi tutti lavorare, fino a 9, in riquadri che si dispongono da soli a griglia, ognuno con i suoi passi, le sue richieste Consenti/Nega e il suo **Ferma**. Un clic su un riquadro e gli scrivi tu; **A tutti** manda il messaggio a ogni motore. Non si pestano i piedi: il file che uno sta modificando è chiuso agli altri finché lavora. In una finestra stretta i riquadri si impilano.
- **La chat chiama un altro motore da sola**: in Modalità terminale, quando le chiedi un lavoro di più passi (un documento, una pagina, un programma, una configurazione), il motore della conversazione ne affida una parte a un altro: la grafica, una ricerca, la verifica del risultato. Il riquadro si apre, e quando il lavoro è pronto il primo va avanti da solo. Per domande e cose brevi risponde da solo. Puoi anche chiederlo tu («la grafica falla fare ad Antigravity»). Se non scegli nulla i motori sono Claude con l'abbonamento, Antigravity e opencode, mai quelli a consumo.
- **Più lavori insieme**: anche con un motore solo, quando un lavoro si divide in pezzi indipendenti (lo stesso prodotto su più siti, più cartelle o documenti lunghi, più clienti) la chat li fa fare **nello stesso momento** a più aiutanti, fino a 6, e poi mette insieme i risultati. Gli aiutanti leggono e cercano soltanto: le modifiche le fa la chat dopo. Puoi chiederlo tu («fallo in parallelo») o lo sceglie lei. **Ferma** ferma anche loro. Anche la ricerca nei portali dei fornitori ora li interroga tutti insieme.
- **Quanto è costata**: con Claude Code, accanto ai pulsanti c'è «4 passi · 61k letti». Ogni passo rilegge la conversazione: più passi, più consumo. Passandoci sopra vedi gli strumenti usati. **⤓** vuol dire che EasyIsland ha ripreso la conversazione in leggero (vedi sotto).
- **⇄ Seconda opinione**: un altro motore rilegge l'ultima domanda e la risposta e segnala errori, mancanze o rischi (oppure «va bene»). Il suo parere arriva anche al motore principale, che può correggersi.

## Allegare
| Come | Cosa |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>K</kbd> | Il testo o l'immagine copiati |
| 📎 accanto al microfono, o `@file` e `@cartella` | Uno o più file, o cartelle intere, scelti dal PC |
| <kbd>Ctrl</kbd>+<kbd>V</kbd> nel campo | Immagini, e tutti i file e le cartelle copiati in Esplora file |
| Trascinare file o cartelle su EasyIsland | Allegati alla domanda, senza ricominciare la conversazione |
| `@appunti` | Il testo o l'immagine copiati |
| `@finestra` | La foto di una finestra aperta |
| `@vassoio` | Un file del Vassoio |
| Trascinare il **personaggio della chat** su una finestra | Quella finestra come contesto (immagine, nome dell'app, titolo). <kbd>Esc</kbd> annulla |
| **Riquadra e chiedi** | Una zona dello schermo (vedi [File e schermo](17-file-e-schermo.md)) |
| **Chiedi alla chat** negli Appunti, nel Vassoio, in Notion | L'elemento scelto |

Gli allegati compaiono **dentro il campo**, sopra il testo: 📄 un file, 📁 una cartella, 📋 un testo copiato; ✕ toglie quello che non serve. Ne puoi mettere più di uno (fino a 20) e partono tutti con la domanda. Di una cartella il motore riceve il percorso e l'elenco dei file che contiene; Claude Code e opencode possono anche aprirli.

Le **foto** allegate (png, jpg, webp, gif…) compaiono come foto nel messaggio inviato, anche quando riapri la conversazione; un clic la apre nell'Anteprima. Se il file non c'è più resta il nome.

Le immagini vanno ai modelli che le leggono, i file di testo nel messaggio, i PDF a Claude.

### File e cartelle nelle risposte
I file e le cartelle che la chat nomina nelle risposte diventano **link**: percorsi completi (`C:\…`, `\\server\…`), tra apici inversi, anche relativi alla cartella della chat, o come link; un `:riga` alla fine va bene. Diventano link solo quelli che **esistono**; uno che non c'è più resta grigio e barrato.
- **Clic**: un file che l'Anteprima sa mostrare (testo, codice, Markdown, PDF, immagini, HTML…) si apre **nell'Anteprima** accanto alla chat; gli altri, e con <kbd>Ctrl</kbd>+clic, nel loro programma. Una **cartella** 📁 si apre in Esplora file.
- **Clic destro**: **Apri** (nel suo programma), **Anteprima**, **Scarica** (una copia nella cartella Download, che si apre con il file selezionato), **Apri percorso** (Esplora file con il file selezionato), **Copia percorso**.

### Cercare nella conversazione
<kbd>Ctrl</kbd>+<kbd>F</kbd> nel campo della chat apre la ricerca sopra i messaggi: le parole trovate si colorano, <kbd>Invio</kbd> e <kbd>Maiusc</kbd>+<kbd>Invio</kbd> passano alla successiva e alla precedente, <kbd>Esc</kbd> chiude. Non conta maiuscole e accenti; se hai selezionato una parola nella chat, cerca quella.

Quando una risposta lunga (oltre mezzo minuto) finisce mentre guardi altro, compare un **avviso** con **Apri**, che ti porta a quella conversazione. Il testo che stavi scrivendo in una conversazione resta suo: lo ritrovi riaprendola, anche dopo aver riavviato EasyIsland.

### Versioni, citazioni e mappa
- **Modifica** sotto una tua domanda la riscrive e la conversazione riparte da lì, ma **la risposta di prima resta**: sotto la domanda compare **‹ 2/2 ›** e con le frecce passi da una versione all'altra. Le versioni restano anche riaprendo la conversazione dalla cronologia.
- **Chiedi su questo**: seleziona un pezzo di una risposta e clicca il pulsante che compare sopra. Il pezzo va nel campo come citazione e chiedi solo di quello («spiegami questo comando», «e se il NAS è un altro?»).
- Nelle conversazioni lunghe, a destra dei messaggi c'è una **mappa**: un segno per ogni domanda e per diagrammi, tabelle, modifiche ai file e avvisi. Passandoci sopra vedi cos'è, con un clic ci vai.

### Bentornato, scelte e screenshot segnati
- Riaprendo dalla cronologia una conversazione ferma da qualche ora, sotto l'ultimo messaggio trovi **dove eravate**: cosa è stato fatto, cosa è rimasto aperto e l'ultimo passo. **✨ Riassunto del motore** lo fa scrivere in tre righe al motore della conversazione. Sparisce quando fai la domanda successiva.
- Se EasyIsland si chiude mentre la chat risponde (il PC si spegne, un aggiornamento), all'avvio dopo compare **Risposta interrotta** con **Riprendi**: la chat controlla cosa è già stato fatto e va avanti da lì. Se spegni il PC con una chat al lavoro, Windows te lo dice prima: **Annulla** per lasciarla finire, **Arresta comunque** per spegnere.
- Quando il motore ti chiede di scegliere («lo rilancio adesso o stanotte?»), le opzioni diventano **pulsanti** sotto la risposta: un clic e la risposta parte.
- Incollato uno screenshot, il pulsante **✎** sull'allegato apre l'immagine: **Riquadro**, **Freccia** e **Penna** per segnare cosa guardare, **Oscura** per coprire password e dati. **Usa** allega la copia segnata; l'originale resta nel Vassoio.

### Modifiche ai file
In **Modalità terminale**, quando il motore cambia un file, sotto il passo vedi **cosa cambia**: le righe tolte in rosso, quelle aggiunte in verde, le parole cambiate evidenziate e in alto «+N −M». **Affiancate** mette il prima a sinistra e il dopo a destra (la scelta resta), **Copia** copia le modifiche, un clic sul nome apre il file; le righe uguali sono piegate in «⋯ N righe uguali». Con **Manuale** la stessa vista è nella richiesta di **Consenti / Nega**, così decidi sapendo cosa cambierà. Anche i confronti che il motore scrive nella risposta si vedono così.

### Come appaiono le risposte
La risposta **entra fluida**: le parole nuove compaiono con una leggera dissolvenza e la conversazione scorre morbida verso il fondo. Mentre il motore lavora, la riga sotto mostra il passo in corso con la sua **icona** (file letto, ricerca, comando, pagina…) in un anello che gira; i passi finiti hanno una **spunta** verde, quelli andati male un segno rosso.

Gli avvisi sono **riquadri colorati** con icona e titolo: **Nota** (azzurro), **Suggerimento** (verde), **Importante** (viola), **Attenzione** (arancio), **Pericolo** (rosso, per ciò che non si può annullare). Nelle **tabelle** i numeri stanno a destra e le quantità hanno una barra lunga quanto il loro peso sul valore più alto; gli stati (OK, Errore, Attivo, Sì, No, In attesa…) diventano etichette colorate; una tabella lunga tiene ferma l'intestazione mentre scorre. Con **Impostazioni → Aspetto → Animazioni** «spente» le risposte compaiono senza movimenti.

### Procedure e comandi da completare
Quando la risposta è una procedura, i passi hanno una **casella**: spunti man mano e vedi «3 di 7 fatti»; le spunte restano anche riaprendo la conversazione (su questo PC). **?** accanto a un passo scrive nel campo una domanda su quel passo; **Salva in memoria** prepara la richiesta di salvarla nella pagina di un cliente o di un argomento. In entrambi i casi completi e invii tu.

Un comando con dei valori da scegliere (IP, gateway, utente, percorso) ha i **campi sopra il codice**: scrivi i valori e il comando si completa da solo; **Copia**, **Salva** e **▶ Nel terminale** usano quello completo, e «Nel terminale» si accende solo quando tutti i campi sono pieni. Un valore scritto una volta si ripete negli altri comandi con lo stesso campo.

### Diagrammi nelle risposte
Chiedi «fammi lo schema della rete», «disegna i passaggi», «un grafico dei ticket per mese»: la risposta contiene un disegno (schemi, passaggi con scelte, scambi tra sistemi, piani nel tempo, tabelle collegate, torte e barre). Il motore può usarlo anche da solo quando spiega meglio del testo. Un clic, o **⤢**, lo ingrandisce (rotella per lo zoom, trascina per spostare, <kbd>Esc</kbd> per chiudere); **Copia** lo mette negli appunti come immagine su fondo bianco, **Salva** lo scrive in SVG, **Codice** mostra il testo da cui nasce. Si disegna sul PC, senza rete; se il testo ha un errore resta come codice.

## Suggerimenti e «Cosa so fare»
Sopra il campo compare **Puoi chiedere:** con qualche suggerimento per ciò che hai davanti: una pagina con prodotti nell'Anteprima («Leggi i prodotti», «Impara questo portale»), un modulo di accesso («Entra con Devolutions»), un portale già insegnato, due o più PDF nel Vassoio. Con la memoria accesa ci sono anche domande con **📒** sui clienti e gli argomenti che hai davanti (la pagina dell'Anteprima, i file del Vassoio, l'ultima domanda): «Cosa so di Farmacia Falchi», «VM di Farmacia Falchi». Sono solo domande a cui EasyIsland risponde da solo dalla memoria, subito e senza token, mai una già fatta nella conversazione. Un clic scrive la richiesta nel campo **senza mandarla**, con la parte da completare già selezionata; **✕** li nasconde finché non cambia la pagina. Li sceglie EasyIsland sul PC, con regole e la ricerca per significato: non costano niente. Stanno su una riga che scorre con la rotellina, le frecce ‹ › o la barra; con un menu aperto si nascondono. Si spengono in **Impostazioni → Aspetto → Chat → Suggerimenti**.

Il pulsante **?** in alto (o `/aiuto`) apre **Cosa so fare**: quello che la chat sa fare, a gruppi, con un esempio da mettere nel campo per ognuno.

## Comandi con /
Scrivi `/` e scegli dal menu (frecce, <kbd>Tab</kbd> o <kbd>Invio</kbd>). Con Claude Code il menu ha anche i suoi comandi, come in Claude Desktop (segnati ✳): `/context`, `/review`, `/model`, `/init`, i tuoi comandi di `.claude/commands`, le skill e i plugin.

| Comando | Cosa fa |
|---|---|
| `/nuova` | Nuova conversazione |
| `/aiuto` | **Cosa so fare**: esempi per gruppo da mettere nel campo (anche il pulsante **?** in alto) |
| `/portali`, `/portali …` | I [portali dei fornitori](10-anteprima.md#portali-dei-fornitori-e-preventivi) insegnati; con delle parole li cerca tutti |
| `/impara-portale` | Insegna alla chat a cercare sul portale aperto nell'Anteprima |
| `/cronologia`, `/cerca` | Conversazioni passate, anche per parole |
| `/ricorda …` | Salva una nota in memoria senza passare dal modello |
| `/memoria` | Apre la memoria |
| `/esporta` | La conversazione in Markdown nel Vassoio |
| `/compatta` | Il motore continua da un riassunto della conversazione: meno contesto e meno token (con Claude Code è il suo `/compact`) |
| `/motore` | Cambia motore per questa conversazione |
| `/oggi`, `/domani` | La giornata: attività, appuntamenti, ticket |
| `/compito …` | Affida un obiettivo a un [compito](14-compiti.md) |
| `/<azione>` | Esegue un'azione rapida per nome (es. `/backup-giornaliero`) |
| `/<abilità>` | Usa un'[abilità](14-compiti.md#abilita) |
| `/<assistente>` | Conversazione nuova con un assistente |

Un `/qualcosa` che non è un comando va al motore come testo.

**Modelli con campi**: un'azione rapida di tipo «Chiedi alla chat» con `{{cliente}}` nel testo, scelta da `/`, va nel campo invece di partire; <kbd>Tab</kbd> salta da un campo all'altro.

## Assistenti
In **Impostazioni → Chat → Istruzioni e memoria** crei assistenti con **nome, emoji, motore e istruzioni** (per esempio «Revisore SQL» o «Traduttore tecnico»). Nella chat li chiami con `/nome`: parte una conversazione nuova sul loro motore, con il chip 🤖.

## Istruzioni
**Impostazioni → Chat → Istruzioni**: un testo detto alla chat all'inizio di ogni conversazione («Rispondi breve. Sono un tecnico, i miei clienti sono piccoli uffici…»).

## Dettatura
🎤 nel campo: clic per iniziare e per finire. Con un servizio di trascrizione scelto in Impostazioni → Telegram → Vocali, registra e trascrive con quello; senza, apre la dettatura di Windows (<kbd>Win</kbd>+<kbd>H</kbd>), locale e gratuita.

## Parlare con EasyIsland
Da qualunque programma premi <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>V</kbd> e parla: EasyIsland mostra che ti ascolta e, quando fai una pausa, trascrive e manda la domanda alla chat. Puoi finire anche con **Fine** o premendo di nuovo la scorciatoia; **Annulla** (o <kbd>Esc</kbd>) butta via tutto. La risposta si legge in chat e, con **Rispondi a voce** acceso, si sente anche dagli altoparlanti; <kbd>Esc</kbd> o la scorciatoia la fermano.

Il microfono si accende **solo** quando premi la scorciatoia, mai da solo. Serve il servizio dei Vocali (Impostazioni → Telegram → Vocali); la voce che risponde c'è con OpenAI e Google AI. Scorciatoia e risposta a voce si cambiano in Impostazioni → Azioni rapide.

## Cronologia
Le conversazioni con un **Progetto** stanno raggruppate per progetto nella barra laterale: un clic sul nome chiude o apre il gruppo, **+** inizia lì una chat nuova. Le altre restano divise per data.

A sinistra della chat c'è la **barra delle conversazioni**: **Nuovo**, **Cerca** (apre e chiude il campo di ricerca) e le conversazioni di prima (fino a 100, solo su questo PC) divise per giorno. Il pulsante in alto a sinistra della chat (o <kbd>Ctrl</kbd>+<kbd>B</kbd>) la apre e la chiude; aperta, EasyIsland si allarga per farle posto. Trascinandone il bordo destro la fai più larga o più stretta (resta così); un doppio clic sul bordo la riporta com'era.

Puoi tenere **più conversazioni aperte insieme**: passando a un'altra, quella di prima non si chiude e se stava rispondendo continua. Nella barra un anello che gira indica chi sta rispondendo, un pallino una risposta arrivata mentre eri altrove, **!** una conversazione che chiede un permesso (e sopra il campo compare una riga per andarci). **Nuova chat** lascia aperta quella in corso. Oltre 8 conversazioni aperte, la meno usata e ferma si chiude da sola: resta nella cronologia.

Al passaggio del mouse, **✎** (o un doppio clic sul titolo) rinomina una conversazione: Invio salva, Esc annulla, un titolo vuoto torna alla prima domanda. 📌 la tiene tra le Fissate, ✕ la elimina. Un clic ne riapre una sul suo motore e la continui. Con Claude Code riprende la sua sessione, come Claude Desktop: tutto il contesto di prima, file letti compresi, e l'anello del contesto compare subito. Se la sessione non c'è più (Claude Code le tiene 30 giorni) o la conversazione è di prima dell'8 novembre 2026, la conversazione viene passata come testo. Con i motori via API riprende esattamente da dove era; con opencode come testo. Impostazioni → Chat → **Cronologia** la svuota o la spegne (spegnendo anche il diario della memoria).

Una domanda entra nella cronologia appena la mandi: se la risposta si interrompe (EasyIsland chiuso, un errore, **Ferma**) resta con il testo scritto fin lì e il motivo. Le password che scrivi in chat arrivano al motore come le hai scritte, ma nella cronologia e nella memoria diventano «••••••».

![La cronologia delle conversazioni](../media/chat-history.png)

## In una finestra
Trascina la voce **Chat** del menu fuori da EasyIsland e lasciala dove vuoi, oppure premi il pulsante con la freccia in alto nella chat, oppure clic destro su **Chat** → **Apri in una finestra**: la chat diventa una finestra normale di Windows, aperta ingrandita a tutto schermo, con barra delle applicazioni e Alt+Tab, da allargare e spostare dove vuoi. È la stessa chat: conversazioni, motori, permessi e Ferma restano quelli, e la voce **Chat** del menu porta avanti la finestra. Chiudendo la finestra, o con lo stesso pulsante (ora «Rimetti la chat nell'isola»), la chat torna in EasyIsland; la finestra si ricorda misura e posizione. **Pannelli.** Quando accanto alla chat apri le **conversazioni**, l'**Anteprima** o il **Terminale**, in EasyIsland e nella finestra della chat diventano **pannelli** con la loro scheda in alto: trascina una scheda accanto, sopra o sotto un altro pannello per dividere la finestra, o sulla fila delle schede di un altro per metterli uno dietro l'altro; trascina i bordi fra i pannelli per cambiarne la misura. La ✕ della scheda chiude le conversazioni, l'Anteprima o il terminale; la chat resta sempre. Isola e finestra ricordano ciascuna come li hai disposti, per ogni combinazione di pannelli aperti. Doppio clic su una scheda: il pannello prende tutto lo spazio, di nuovo per tornare. Clic destro su una scheda: **Ingrandisci il pannello**, **Annulla lo spostamento** e **Ripeti lo spostamento**, **Disposizione di partenza**, **Chiudi**.

## Modello e fast mode
Il menu del motore (il pulsante sotto il campo) è diviso in sezioni: **Motore** e **Modello** in caselle, **Impegno** in una griglia, le opzioni come interruttori; passando il mouse sul titolo di una sezione compare cosa fa. Con Claude Code, nel menu del motore: **Modello di Claude** (Fable, Opus, Sonnet, Haiku o quello delle Impostazioni) per questa conversazione, e Claude continua la stessa sessione con il modello scelto; **Fast mode** per risposte più rapide, che costa di più e richiede l'uso extra attivo sull'account Claude (se manca, la chat lo dice); **Sotto-agenti**, solo in Modalità terminale, lascia che Claude affidi pezzi del lavoro ad altri agenti in parallelo: è spento di serie perché ognuno riparte da capo e consuma molti token in più.

## Terminale
**>_** in alto nella chat apre un PowerShell tuo nella cartella del progetto, nel pannello a destra come l'Anteprima (se l'Anteprima è aperta, sotto di lei): è un terminale vero, come Terminale di Windows: colori, Tab, frecce e cronologia, Ctrl+C per fermare un comando (copia se hai selezionato del testo), Ctrl+V per incollare, editor e password. È tuo, non di Claude: quello che scrivi parte senza card. **Riavvia** ne apre uno nuovo uguale. Sotto un blocco di codice PowerShell, cmd o bash (con WSL) di una risposta, **▶ Nel terminale** lo scrive nel terminale della chat senza eseguirlo: lo controlli e premi Invio tu (se sono più righe e la shell non le sa tenere, le copia e te lo dice). **Salva** mette il codice di un blocco in un file, scegliendo dove con la finestra di Windows. Con **+** apri altri terminali, ognuno con la sua scheda: PowerShell, **Prompt dei comandi** o **WSL** (se è installato); la ✕ sulla scheda chiude quello, la ✕ a destra li chiude tutti. I link nel testo si aprono con un clic; **Ctrl+F** (o la lente) cerca in quello che il terminale ha scritto: Invio per il successivo, Maiusc+Invio per il precedente, Esc per chiudere.

## Sessioni di Claude Code fuori da EasyIsland
In fondo alla cronologia, **Claude Code fuori da EasyIsland** elenca le sessioni degli ultimi 30 giorni aperte dal terminale, da Claude Desktop o da un editor. Un clic la porta nella cronologia e la riprende qui, con tutto il contesto. Con la modalità terminale lavora nella sua cartella; senza, la conversazione arriva come testo.

## Continuare in Claude Desktop
Con Claude Code come motore, **↗** in alto nella chat apre la conversazione nell'app Claude Desktop, con tutto quello che vi siete detti, e lì la continui. Quando torni a scrivere nella chat, prima della tua domanda compaiono i messaggi scritti in Desktop, sotto la riga «Conversazione proseguita in Claude Desktop», e Claude riprende la stessa sessione. Meglio non scrivere nelle due insieme. Serve Claude Code 2.1.285 o successivo e l'accesso con l'abbonamento Claude (non con una chiave API). Nella Modalità terminale la sessione si apre nella cartella del progetto.

## Chiedere da altri posti
- Dal **campo in alto** con <kbd>Ctrl</kbd>+<kbd>Invio</kbd>.
- Da **Telegram**, con una conversazione sua (vedi [Telegram](22-telegram.md)); `/riprendi` continua lì l'ultima conversazione.
- Da un'**azione rapida** «Chiedi alla chat» o dal menu <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> sul testo selezionato.
