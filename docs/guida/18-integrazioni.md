# Integrazioni
> sezione: Collegare i servizi
> in breve: Tutte le integrazioni, cosa mostrano e cosa serve per collegarle.

**Impostazioni → Integrazioni** le accende, una per tipo. Compaiono nel menu e nei riquadri della **Panoramica**. Chiavi, token e indirizzi stanno in Gestione credenziali di Windows.

![Impostazioni, pagina Integrazioni](../media/settings-integrations.png)

## Come si gestiscono
- Sono divise in gruppi (**Lavoro e clienti**, **Sviluppo e servizi**, **Questo PC**), con una ricerca e **Solo attive**.
- Ogni riga: interruttore, colore, nome e stato (Spenta, Attiva, o **Manca: chiave** quando serve una credenziale). Un clic apre spiegazione, campi, opzioni, icona e colore.
- Nel menu ogni integrazione mostra il suo **logo** o un'**emoji**, e un **colore** che il personaggio indossa quando la sua scheda è aperta.
- Si **riordinano trascinandole** nel menu o nella Panoramica; **Blocca lo spostamento** e **Ripristina l'ordine** in fondo.
- **Dal menu Start di Windows**: nella cartella **EasyIsland** dello Start ci sono la chat e ogni integrazione accesa, con la sua icona. Un clic la apre in una **finestra sua**, separata da EasyIsland, anche se EasyIsland non era aperto; le integrazioni che accendi o spegni compaiono e spariscono da sole. Si toglie in **Impostazioni → Integrazioni → Menu Start di Windows**.
- **Gruppi nel menu**, come le cartelle di un telefono: trascina un'integrazione **sopra** un'altra (la riga si illumina) e nasce un gruppo con tutte e due; scrivi subito il nome e premi <kbd>Invio</kbd>. Trascina altre integrazioni sul gruppo per aggiungerle, fuori per toglierle (o clic destro → **Togli dal gruppo**). Un clic apre o chiude il gruppo; con il pallino quando dentro c'è una novità. Clic destro sul gruppo: **Rinomina**, **Colore…** (il colore della cartella) e **Sciogli il gruppo**. Anche in Impostazioni → Integrazioni → **Gruppi del menu**. I gruppi valgono per il profilo. Nella Panoramica i riquadri restano tutti visibili, e quelli di un gruppo hanno una striscia in basso del colore della cartella.
- **In una finestra:** trascina l'integrazione fuori da EasyIsland, o premi la freccia in alto a destra della sua scheda, o clic destro → **Apri in una finestra**. La scheda va in una finestra di Windows a parte, aggiornata come in EasyIsland; la voce del menu porta avanti la finestra, e il pulsante nella finestra la rimette in EasyIsland.
- Quando un controllo passa da OK a problema, la voce prende un pallino, il personaggio suona e EasyIsland si fa vedere (secondo le notifiche). I controlli diventano tre volte più radi a batteria e si fermano in pausa.

## Lavoro e clienti
| Integrazione | Cosa fa | Serve |
|---|---|---|
| **[3CX](19-3cx.md)** | Telefono nel PC, chiamate, rubrica, team, chat, segreteria | Centralino 3CX V20 |
| **Zammad** | Due pagine come un helpdesk. **Elenco:** a sinistra la **ricerca** (numero, titolo, cliente) e le tue viste con i conteggi (assegnati a te, non assegnati, in ritardo…); a destra i ticket, nell'ordine che scegli, con priorità, stato, **In ritardo**, cliente, responsabile, RDM e messaggi. **Ticket:** la conversazione (cliente a sinistra, tu a destra, note interne in giallo, testo citato piegato, immagini che si ingrandiscono, allegati da salvare), il **titolo** si cambia con un clic, e sotto la risposta: **Nota interna**, **Email al cliente** (A, Cc, Oggetto, **Rispondi** o **Rispondi a tutti**; parte solo dopo **Invia** nella finestra di conferma, che mostra l'email com'è, firma compresa) o **Telefonata**, con **Risposte pronte** di Zammad, **Allega** e i **minuti** di lavoro (<kbd>Ctrl</kbd>+<kbd>Invio</kbd>). Il testo si **formatta**: grassetto, corsivo, colori, dimensione, elenchi, collegamenti, immagini incollate; quello che scrivi resta anche se chiudi. La **firma** è quella del gruppo in Zammad o la tua in HTML, scritta o incollata in **Impostazioni → Integrazioni → Zammad** insieme a dimensione e colore del testo (il tipo di carattere lo decide chi amministra Zammad). A destra **Stato** (con «in attesa fino al»), **Priorità**, **Gruppo** e **Responsabile** da salvare insieme, **Prendilo tu**, **Chiudi**, il **cliente** (email e telefono si copiano), i **tag**, i **ticket simili**, la **Cronologia** e **Unisci…**. **Nuovo ticket** in alto: scegli o crea il cliente, titolo, gruppo, priorità e primo messaggio. **💡 Consiglio IA** apre la chat con il ticket, il cliente e i ticket simili e ne tiene la risposta come consiglio del ticket, sopra i messaggi: si **aggiorna da solo** quando arrivano messaggi nuovi (o con **Aggiorna**), le versioni precedenti restano nello **Storico**, **Parlane in chat** riapre la chat con il consiglio; **Scheda cliente** e **RDM** sul cliente; avviso per un ticket nuovo da assegnare; quando un ticket viene assegnato a te, **Prepara** apre la chat con cosa sa la memoria del cliente, i ticket simili e come si sono risolti, e una bozza di risposta (mai inviata) | Indirizzo e token (permesso `ticket.agent`), anche dalla scheda: **Collega il tuo Zammad** li salva e prova subito il collegamento |
| **[Outlook](21-microsoft.md)** | Mail non lette, appuntamenti di oggi e domani, avviso prima di una riunione | Outlook classico aperto, o l'account Microsoft |
| **[Teams](21-microsoft.md#teams)** | Comandi della riunione, Partecipa dal link copiato, stato | Teams |
| **[Notion](20-notion.md)** | Attività con viste, note, pagine, mini Notion in EasyIsland, avvisi | Token di un'integrazione interna |
| **[Telegram](22-telegram.md)** | La chat nel tuo bot, compiti, permessi, file | Un bot creato con @BotFather |
| **[Accesso remoto](23-assistenza-remota.md)** | Collegamento temporaneo WinRM o SSH al PC di un cliente | Indirizzo, utente, password (solo in memoria) |
| **[Remote Desktop Manager](23-assistenza-remota.md#remote-desktop-manager)** | Cerca e apre le connessioni di RDM; con Devolutions Cloud le cartelle dei vault con tutti i tipi di voce (anche OTP e note sicure), «Copia password» negli appunti, nuove voci di ogni tipo (credenziali, liste, OTP, note, connessioni…), il cliente collegato alla sua cartella | RDM installato; per il cloud un'Application identity |
| **Cal.com** | Prenotazioni | Chiave API |

## Sviluppo e servizi
| Integrazione | Cosa fa | Serve |
|---|---|---|
| **GitHub** | Attività dei repository, pull request | Token |
| **Vercel** | Deploy | Token |
| **Stripe** | Pagamenti | Chiave in sola lettura |
| **Resend** | Email inviate | Chiave API |
| **n8n** | Esecuzioni dei flussi, errori | Indirizzo e chiave API |
| **Consumo** | Per ogni motore, separato: Claude Code (limiti del piano e token), opencode (token e costo), OpenRouter (credito, limite della chiave, spesa), Antigravity e gli altri (token delle risposte date in EasyIsland). In alto in EasyIsland un clic passa al motore successivo | Claude Code con l'accesso fatto; per OpenRouter la sua chiave |

## Questo PC
| Integrazione | Cosa mostra |
|---|---|
| **Stato del PC** | Spazio sul disco di sistema (arancione sotto il 10 %, rosso sotto il 5 %), memoria, batteria, da quanto è acceso, riavvio richiesto. **Copia info PC**: nome, utente, Windows, modello, numero di serie, IP e MAC pronti per un ticket |
| **Sicurezza** | Antivirus, età delle firme, ultima scansione, firewall, minacce rilevate |
| **Rete** | Wi-Fi o cavo, IP locale e pubblico, gateway, DNS, tutte le schede, VPN, latenza; avviso se internet non risponde. **Ping continuo** verso gateway o un indirizzo. **Modifica rete…**: DHCP o IP manuale e DNS per scheda, e la **VLAN ID** sulle schede che la prevedono (0 = nessuna; la scheda si riavvia e la rete cade per qualche secondo), con la conferma di amministratore di Windows |
| **Meteo** | Il cielo di adesso animato, umidità, vento, alba e tramonto, 12 ore e 7 giorni, avviso pioggia. Open-Meteo, gratis e senza chiave |
| **Appunti** | Cronologia di testi e immagini, solo in memoria (vedi [File e schermo](17-file-e-schermo.md#appunti)) |
| **Media** | Cosa è in riproduzione in qualsiasi app (Spotify, browser…), con copertina e comandi |

![Rete](../media/network.png)
![Meteo](../media/meteo.png)
![Media](../media/media.png)

## Le tue integrazioni
Oltre a queste, puoi crearne di tue **a parole in chat**: moduli, cruscotti, collegamenti alle API dei tuoi servizi. Vedi [Integrazioni personali](24-integrazioni-personali.md). Per controlli ripetuti (un sito per cliente, un server per sede) ci sono i [Widget](25-widget.md).
