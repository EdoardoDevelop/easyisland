# Scenari d'uso

Analisi del 28/11/2026 (Edoardo: «rianalizza tutti i possibili scenari su come e cosa utilizzare EasyIsland, dobbiamo prevedere ogni possibilità»). Per ogni scenario:
- **C'è:** cosa offre oggi (vedi la guida);
- **Manca:** buchi trovati, proposte da scegliere (non fatte).

Le proposte rispettano `decisioni.md`: niente profili, niente Agent Chat, niente mini-app nelle risposte, modelli sul PC solo interni.

## Chi lo usa

### 1. Tecnico IT / assistenza clienti (il caso di Edoardo)
- **C'è:**
  - pagina cliente nella memoria;
  - 3CX con la scheda della chiamata;
  - Remote Desktop Manager e Devolutions;
  - accesso remoto e `pc_check`;
  - portali dei fornitori e preventivi;
  - integrazioni personali (DDT, registro lavori, clienti), Word e PDF da modello;
  - modalità «Davanti al cliente».
- **Manca:**
  - [ ] **Chiamata → cliente → tutto**: alla chiamata in arrivo la pagina cliente, gli ultimi interventi del registro, i ticket aperti e le password di RDM del cliente in una card sola (oggi sono pezzi separati; `idee.md` → 3CX + Zammad).
  - [ ] **Intervento completo da un comando**: «chiudi l'intervento da Rossi, 2 ore» → riga nel registro, DDT, nota nella pagina cliente, ticket chiuso. Oggi si fa con più richieste; un'abilità di serie lo renderebbe un gesto.
  - [ ] **Fine mese**: dal registro lavori, il riepilogo per cliente e il documento da fatturare (oggi a mano con la chat).
  - [ ] **Fuori sede**: dal portatile o dal telefono (Telegram) leggere la pagina cliente e il registro con il PC fisso spento; con easymemory la memoria c'è, le schede solo se condivise.

### 2. Sviluppatore con agenti di codice
- **C'è:** sessioni e permessi di Claude Code e degli altri agenti nell'isola, «Sempre» per sessione, limiti del piano, Modalità terminale, Anteprima, riepiloghi.
- **Manca:**
  - [ ] **Più sessioni in parallelo**: una vista che dice quale aspetta, quale lavora e quale ha finito, con il riassunto dell'ultimo turno (la scheda Agenti c'è; da verificare quanto regge con 5+ sessioni).
  - [ ] **Avviso a turno finito** fuori dall'isola (Telegram) quando sei lontano dal PC: c'è per i compiti, da verificare per gli agenti.

### 3. Ufficio e amministrazione
- **C'è:** Outlook classico, To Do, Teams, documenti Word e PDF, Notion, modelli con preventivi calcolati, azioni rapide, menu sul testo selezionato.
- **Manca:**
  - [ ] **Nuovo Outlook** non supportato (`decisioni.md`): ufficio con il nuovo Outlook = niente posta. L'account Microsoft via API (predisposto) è la strada.
  - [ ] **Scadenze**: integrazione di serie o modello nel catalogo per scadenze, rinnovi e contratti, con avvisi (si può fare oggi a parole, ma va proposto).

### 4. Gruppo di collaboratori (easymemory)
- **C'è:**
  - memoria personale tra i propri PC;
  - memoria condivisa voce per voce, con note all'autore;
  - catalogo con avvisi delle novità;
  - schede condivise con unione, «da sistemare», recupero e versioni;
  - inviti e uscita dal gruppo.
- **Manca:**
  - [ ] **Arrivo di un collaboratore**: un «kit del gruppo» che installa in una volta le voci del catalogo scelte dall'amministratore (oggi una per una).
  - [ ] **Uscita di un collaboratore**: le sue voci restano «autore uscito»; manca «passa le sue voci a …» per continuare a aggiornarle.
  - [ ] **Ruoli**: oggi tutti sono amministratori. Per gruppi più grandi: chi invita, chi elimina, integrazioni dove solo l'autore cambia una scheda.
  - [ ] **Avvisi di schede nuove** di un collaboratore, da accendere per integrazione.
  - [ ] **File dei campi «file»** condivisi sul server (oggi restano sul PC).

### 5. Titolare in movimento / più PC
- **C'è:** Telegram (chat, permessi, file, vocali, compiti), portatile con la stessa memoria, Launcher, backup e trasferimento.
- **Manca:**
  - [ ] **Le integrazioni dal telefono**: oggi solo via chat di Telegram. Con le pagine nel browser della VPS (`idee.md` → Integrazioni eseguite sulla VPS) diventerebbero usabili ovunque.
  - [ ] **Impostazioni tra i propri PC**: il backup le porta a mano; easymemory potrebbe tenerle uguali, come la memoria personale, chiavi escluse.

## Momenti della giornata
- **Accensione:**
  - c'è: Battito, compiti a orario, automazioni all'avvio;
  - manca: le «Proposte dalle abitudini» sono tolte (29/11), quindi il punto della giornata resta un'automazione da creare a parole: va suggerito al primo avvio.
- **Durante il lavoro:** card che arrivano da sole, suggerimenti per l'app in uso, campo unico, Vassoio.
- **Chiamata in arrivo:** vedi Tecnico IT.
- **Concentrazione:** «Non disturbare» nel menu dell'area di notifica.
- **Davanti al cliente / schermo condiviso:**
  - c'è: la modalità;
  - manca: [ ] che si accenda da sola quando parte una condivisione dello schermo di Teams o di una presentazione (da verificare se si può rilevare senza permessi in più).
- **Fine giornata:** riordino della memoria la sera. Manca:
  - [ ] riepilogo di cosa è stato fatto: «Cosa ho fatto», interventi del registro, posta lasciata, compiti di domani.

## Situazioni speciali
- **Senza internet:**
  - c'è: Modello sul PC, memoria e integrazioni locali; easymemory recupera dopo;
  - manca: [ ] un segno chiaro nell'isola che si è senza rete e che le cose partiranno dopo (oggi lo dice solo Impostazioni → Condivisione).
- **Piano Claude esaurito:**
  - c'è: limiti visibili, altri motori;
  - manca: [ ] passaggio proposto a un altro motore quando il limite arriva, con un clic.
- **PC nuovo o reinstallato:**
  - c'è: backup e trasferimento; easymemory riporta la memoria;
  - manca: [ ] un percorso guidato «nuovo PC» (collega easymemory → memoria → catalogo installato prima → chiavi da reinserire).
- **PC perso o rubato:**
  - c'è: «Scollega» da un altro PC;
  - manca: [ ] una pagina del pannello o della guida con cosa fare: scollegare, cambiare le chiavi dei servizi (restano in Gestione credenziali di quel PC), revocare il bot di Telegram.
- **Errore o servizio giù:** log, guida «Problemi», avvisi delle fonti delle integrazioni. Manca:
  - [ ] la segnalazione di un problema con il log allegato, pronta da mandare, con conferma.
- **Più utenti Windows sullo stesso PC:** da verificare: dati in `%APPDATA%` per utente, quindi separati. L'hook degli agenti è per utente?
- **Privacy:** niente telemetria, chiavi in Gestione credenziali, «Cosa ho fatto» con Annulla. Manca:
  - [ ] «Esporta tutti i miei dati» (memoria, integrazioni, schede, impostazioni) in un ZIP, per uscire o cambiare PC.

## Cosa si crea con EasyIsland
- **Integrazioni** (moduli, cruscotti, pagine come app, schede condivise). In arrivo: artefatti di Claude convertiti (HANDOFF → Da fare). Idea: esecuzione sulla VPS.
- **Automazioni e compiti:** a parole o con la finestra Flussi.
- **Abilità e ricette:** procedure insegnate.
- **Isola da JSON:** schede, panoramica, piede, aspetto.
- **Manca:** [ ] una **galleria di esempi** nel catalogo o di serie, una per mestiere (assistenza IT, ufficio, magazzino), da installare e adattare. Oggi si parte dalla pagina bianca.

## Priorità proposte (da scegliere)
1. Chiamata → cliente → tutto; intervento completo da un comando (il lavoro quotidiano di Edoardo).
2. Segno «senza rete» nell'isola; passaggio di motore a piano esaurito.
3. Kit del gruppo e passaggio delle voci di chi esce.
4. Percorso «nuovo PC» e pagina «PC perso».
5. Galleria di esempi per mestiere.
6. Esporta tutti i miei dati.
