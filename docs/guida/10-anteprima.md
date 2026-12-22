# Anteprima
> sezione: Intelligenza artificiale
> in breve: File e pagine web accanto alla chat, in un browser vero: modifiche evidenziate, dimensioni da telefono, console e strumenti per la chat.

L'**Anteprima** è una finestra con le schede, come un piccolo browser, che sta accanto alla chat. Ci vedi i file su cui la chat lavora e le pagine web: il sito che stai sviluppando su `localhost`, una pagina che la chat ha appena costruito, un PDF, un CSV.

![Le modifiche di un file nell'Anteprima](../media/anteprima-modifiche.png)

## Come si apre
- **Un link in un messaggio della chat**: si apre nell'Anteprima. Con **Ctrl+clic** va invece nel browser di Windows.
- **Un file citato dalla chat** (per esempio `src/app.ts` o `C:\Progetti\sito\README.md`): è sottolineato a puntini, un clic lo apre. I percorsi relativi partono dalla cartella della chat (Impostazioni → Chat → Cartella di lavoro).
- **Dai file della chat**: quando la chat crea o modifica un file, il percorso nella risposta diventa un collegamento; un clic lo mostra nell'Anteprima con le modifiche evidenziate (tasto destro: Apri, Scarica, Apri percorso, Copia percorso). Se vuoi che l'Anteprima si apra **da sola**, accendi Impostazioni → Chat → «Apri da sola i file della chat»; se poi la chiudi, non si riapre finché non apri tu qualcosa.
- **Il pulsante con la finestra** nella testata della chat (con la Modalità terminale accesa).
- **Un server di sviluppo appena partito**: la card in EasyIsland ha il pulsante **Anteprima**. Anche **+** nell'Anteprima elenca i server in ascolto su questo PC.
- **Trascinando un file** sulla finestra, o scrivendo un indirizzo o un percorso nella barra.

In **Impostazioni → Chat → Anteprima** scegli come averla:
- **Nell'isola, a destra** (vale anche nella finestra del Launcher): un pannello a destra della chat. Trascina il bordo fra chat e Anteprima per dare più spazio all'una o all'altra, senza che la finestra cambi misura (doppio clic: larghezza di partenza); si nasconde quando EasyIsland si chiude e torna quando la riapri. C'è solo con la chat: passando a un'altra scheda sparisce. Si chiude con la **✕** in alto a destra o con il pulsante dell'Anteprima nella chat, che la apre e la chiude.
- **Finestra separata**: una finestra normale, da spostare dove vuoi, anche su un altro schermo.
- **Spenta**: link e file tornano ad aprirsi nel browser e nei loro programmi.

Per passare dall'Anteprima accanto alla chat a una finestra sua e viceversa non serve aprire le Impostazioni: c'è il pulsante in alto a destra nell'Anteprima, accanto a **+**: **⧉** la mette in una finestra, **◨** la rimette in EasyIsland accanto alla chat. Le schede restano aperte e la scelta vale anche le volte dopo.

## I file
| Tipo | Cosa vedi |
|---|---|
| Codice (ts, js, rs, py, cs, ps1, json…) | Righe numerate e colorate |
| Markdown | **Anteprima** impaginata o **Codice** |
| CSV | Una **tabella** (prime 1000 righe) o il testo |
| HTML, SVG, PDF | Nel browser, oppure il codice |
| Immagini | L'immagine; un clic per vederla a grandezza reale |

Quando la chat ha cambiato un file compare **Modifiche +7 −5**: le righe tolte in rosso, quelle aggiunte in verde, rispetto a com'era prima che la chat lo toccasse. Il file si ridisegna da solo quando cambia, anche se lo modifichi tu.

## Le pagine web
Le pagine sono in un **browser vero** (lo stesso motore di Edge), non in un'immagine.
- **← → ↻** e la barra dell'indirizzo, come in un browser; `localhost:5173` basta, senza `http://`.
- **Pannello, Desktop, Tablet, Telefono**: la pagina larga quanto l'Anteprima o alle misure di quel dispositivo, con il tocco per il telefono.
- **Adatta, 100%, Originale**: la pagina rimpicciolita finché ci sta (senza un dispositivo scelto, come su un PC), a grandezza normale, oppure un pixel della pagina per ogni pixel dello schermo.
- **Auto, ☀, ☾**: la pagina in modalità chiara o scura, per provare i due temi del tuo sito.
- **Console**: messaggi ed errori della pagina; il numero rosso sulla scheda dice quanti errori ci sono.
- **⋯**: apri nel browser o nel programma del file, mostra nella cartella, copia l'indirizzo, **Strumenti per sviluppatori** (quelli di Edge).

![Una pagina web nell'Anteprima](../media/anteprima-web.png)

## Le password dei siti
L'Anteprima può ricordare le tue password, come un browser.
- **Salvare**: entri in un sito scrivendo utente e password; quando l'accesso è riuscito, sopra la pagina compare «Salvare la password?» con **Salva**, **Mai per questo sito** e **✕**. Se la password di quell'utente è cambiata puoi scegliere **Aggiorna** o **Salva a parte**.
- **Usare**: la volta dopo, cliccando il campo dell'utente o della password, sotto compare l'elenco dei tuoi accessi per quel sito. Scegline uno (clic, oppure frecce e Invio) e i campi si compilano; a premere «Accedi» sei tu.
- **Gestire**: in **Impostazioni → Chat → Strumenti e lavoro → Password dell'Anteprima** (o dal menu **⋯ → Password salvate…**) le cerchi, copi, modifichi, elimini o ne aggiungi. Con **Nome** distingui due accessi uguali, per esempio il router `192.168.1.1` di due clienti.

Le password stanno solo in Gestione credenziali di Windows, su questo PC, e non si vedono mai a schermo: **Copia password** la mette negli appunti per 30 secondi. Ognuna è proposta solo sul suo sito. Anche la chat può entrare con una password salvata quando una pagina chiede l'accesso: te lo chiede ogni volta con **Consenti / Nega**, la password va direttamente nella pagina e la chat non la vede mai. Se invece le scrivi tu utente e password nella conversazione, li usa da solo per entrare nel sito aperto, senza chiederti conferma. Te la chiede solo se la stessa password serve su un altro sito che non hai nominato. Dopo due rifiuti si ferma e te lo dice. Se per quel sito ce ne sono più d'una, sceglie quella giusta o ti chiede quale. Non vale nelle finestre popup e nei riquadri di un altro sito. Per non usarla, spegni **Salva e suggerisci**.

## La chat usa l'Anteprima
Con gli strumenti di EasyIsland accesi, la chat può aprire una pagina o un file nell'Anteprima, leggerne il testo, fotografarla, leggere gli errori della console e provarla alle misure del telefono o in modalità scura. Così, dopo aver cambiato il tuo sito, controlla da sola che funzioni prima di dirtelo.

La chat vede la pagina come la leggono i programmi per non vedenti: titoli, testi, pulsanti e campi, ognuno con un suo riferimento. Così clicca proprio l'elemento giusto, anche quando due pulsanti hanno lo stesso testo, sa aspettare che una pagina finisca di caricare e vede le richieste di rete fallite. Quando l'Anteprima è aperta, la chat sa da sola cosa c'è dentro: non serve dirglielo.

Può anche **cliccare**, **scrivere**, premere tasti (Invio, Esc, frecce), scorrere, passare col mouse sui menu, scegliere nelle tendine e trascinare, come faresti tu. Ogni volta chiede **Consenti / Nega** in EasyIsland; con **Sempre** non lo chiede più **su quel sito**, fino alla fine della conversazione. Non scrive mai password né dati di pagamento e **non clicca mai** «Aggiungi al carrello», «Acquista», «Ordina» o «Paga», nemmeno con Sempre: quelli li fai tu.

La chat **non apre l'Anteprima da sola**: se è chiusa, le pagine che le servono si caricano dietro, senza finestra, e la chat ci lavora lo stesso. Se vuoi guardare, apri l'Anteprima e trovi le sue schede (ricaricate). Le pagine dietro che la chat non usa da 10 minuti si chiudono da sole.

Dopo ogni clic riparte appena la pagina è ferma, senza pause inutili, e se un pulsante non è ancora comparso lo aspetta un momento. Un modulo lo compila tutto insieme, poi rilegge i campi: lo invia solo se sono giusti.

Clicca come una persona: se il pulsante è coperto da qualcosa (un avviso dei cookie, una finestra), nascosto o disattivato, il clic non parte e la chat sa cosa lo copre. Legge anche le parti della pagina che vengono da un altro sito (una mappa, un modulo di pagamento, un pannello dentro la pagina).

Se un sito chiede una conferma («Eliminare?», «Lasciare la pagina?»), compare come in un browser, in una finestra sopra l'Anteprima con **OK** e **Annulla**: decidi tu, mai la chat. Con l'Anteprima chiusa, o se il sito chiede di scrivere un valore, la domanda arriva come card (sopra il campo della chat, se è aperta); senza risposta in due minuti vale Annulla. Gli avvisi semplici del sito si chiudono con OK e la chat li legge.

Può mettere **file** in un campo «Scegli file» della pagina (dal Vassoio o file che le indichi): chiede conferma ogni volta, anche con Sempre, e non tocca mai i file di chiavi e password. Inviarli resta un clic sul pulsante della pagina.

Per risparmiare, la chat legge solo quello che serve: cerca nella pagina le parole che le interessano, legge i prodotti già pronti nella pagina (nome, codice, prezzo, foto) o i dati che il sito riceve, e fa più passi in una volta sola («apri, scrivi, Invio, aspetta, leggi»). Le schermate le usa solo per controllare l'aspetto.

## Il tuo Chrome
Per i siti dove sei già collegato (gestionali web, portali con accesso, posta) la chat può usare il **tuo Chrome**, con i tuoi accessi, invece dell'Anteprima. È spento di serie: si accende in **Impostazioni → Chat → Strumenti e lavoro → Chrome del PC**.
1. Premi **Installa l'estensione**: in Chrome si apre la pagina di «Playwright Extension» di Microsoft sul Chrome Web Store; premi **Aggiungi a Chrome**.
2. Accendi **Usa il mio Chrome** e premi **Prova il collegamento**: Chrome mostra una pagina dove approvi il collegamento e scegli quali schede dare alla chat (anche nessuna).
3. Facoltativo: con **Dov'è il codice** si apre la pagina dell'estensione con il suo codice; copialo e incollalo nel campo **Codice**. Così Chrome non chiede più l'approvazione, ma la chat può usare tutto il tuo Chrome. Il codice resta in Gestione credenziali di Windows.

Poi basta chiedere, per esempio «apri il gestionale nel mio Chrome e dimmi gli ordini di oggi». La chat apre le sue schede **dietro quella che stai guardando**, legge senza chiedere, e ogni clic o scrittura chiede **Consenti / Nega** per quel sito, come nell'Anteprima. Non compra mai, e i cookie, i permessi e i download li blocca l'estensione stessa. EasyIsland parla con l'estensione solo su questo PC. Su ogni scheda che la chat usa, Chrome può mostrare una barra che dice che il browser è controllato.

## Portali dei fornitori e preventivi
Puoi insegnare alla chat i portali dei tuoi fornitori: apri il portale nell'Anteprima e chiedi «impara a cercare su questo portale». La chat fa una ricerca di prova, ti mostra cosa ha trovato (codice, prezzo, foto) e tu correggi («il prezzo giusto è il netto», «i prezzi sono IVA inclusa»). La **ricetta** resta nei tuoi dati, non nel programma: la vedi in **Impostazioni → Chat → Portali**, dove puoi eliminarla o esportarla per un altro EasyIsland.

Poi basta «cerca U7-Pro nei portali»: ogni portale si apre in una scheda dietro quella che stai guardando e i prodotti arrivano in una tabella con data e ora, senza che la chat legga le pagine. Se un portale chiede l'accesso, la chat può entrare con la voce di **Devolutions Cloud** scritta nella ricetta: utente e password vanno direttamente nella pagina, la chat non li vede, e chiede sempre conferma. Se un portale cambia e non trova più niente, la chat te lo dice e lo si riaddestra.

Le foto dei prodotti finiscono nel **Vassoio** e il preventivo si fa dal tuo modello Word: dai il costo del fornitore e il ricarico, e prezzi, IVA (anche scorporata dai prezzi IVA inclusa) e totali li calcola EasyIsland.

## Scorciatoie
| Tasti | Cosa fa |
|---|---|
| Ctrl+L | Va alla barra dell'indirizzo |
| Ctrl+R o F5 | Ricarica |
| Ctrl+T | Nuova scheda |
| Ctrl+W | Chiude la scheda |
| Ctrl+Tab | Scheda successiva |
| Alt+← / Alt+→ | Indietro / avanti |

Le scorciatoie valgono anche con il cursore dentro la pagina.

## Schede di ogni conversazione
Ogni conversazione della chat ha le sue schede, come una sessione di Claude Desktop: passando a un'altra conversazione l'Anteprima mostra le schede di quella, e tornando ritrovi le tue com'erano. Se la chat lavora in una conversazione che non stai guardando, le pagine che apre restano lì e non cambiano quella che hai davanti. Chiudendo una conversazione si chiudono anche le sue schede.

## Schede in pausa
Una scheda che non guardi da 5 minuti va **in pausa**: la pagina resta com'era, ma non usa più processore e libera memoria. Il suo nome si vede più chiaro. Quando la apri riparte da dove era; se la chat la usa, la risveglia da sola. Una pagina che sta suonando non va in pausa.

Chiusa la finestra non resta niente in esecuzione, salvo le pagine che la chat sta usando dietro (si chiudono dopo 10 minuti senza uso); le schede si riaprono uguali la volta dopo.
