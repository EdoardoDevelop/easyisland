# Guida di EasyIsland
> in breve: Tutto quello che EasyIsland sa fare, pagina per pagina: dall'installazione all'agente personale che lavora da solo.

EasyIsland è un'**app di Windows** per gli agenti AI: una finestra che aspetta nell'area di notifica e si fa avanti quando un agente ha bisogno di te. Se la preferisci sempre sullo schermo, diventa un'**isola** in cima allo schermo con un piccolo personaggio animato. Da lì tieni d'occhio gli agenti di programmazione (Claude Code, Codex, opencode, Antigravity), approvi i loro permessi con un clic, chatti con il motore AI che preferisci, telefoni con 3CX, lanci le tue azioni rapide e segui i tuoi servizi. Dalla versione 1.0.0 è anche un **agente personale**: porta avanti dei compiti da solo, ricorda quello che conta e lo organizza in un secondo cervello che puoi esplorare.

![La finestra di EasyIsland sulla Panoramica](../media/overview.png)

## A chi serve
- A chi **programma con un agente AI** e non vuole tenere d'occhio il terminale: permessi, domande, modifiche ai file e fine del lavoro arrivano a EasyIsland.
- A chi **lavora con i clienti** (tecnici, consulenti, piccoli uffici): ticket, centralino 3CX, Outlook, Teams, accesso remoto, Remote Desktop Manager e Notion in un posto solo.
- A chi vuole un **assistente AI sul proprio PC** che usi davvero i suoi strumenti, con il controllo su ogni azione.

## Cosa trovi nella guida
| Parte | Pagine |
|---|---|
| **Per iniziare** | [Installazione](02-installazione.md), [Primi passi](03-primi-passi.md), [La finestra e l'isola](04-isola.md) |
| **Personalizzare** | [Aspetto e modalità Isola](05-aspetto.md), [Notifiche](06-notifiche.md) |
| **Agenti di programmazione** | [Agenti di codice](07-agenti.md) |
| **Intelligenza artificiale** | [La chat](08-chat.md), [Motori AI](09-motori.md), [Modalità terminale e strumenti](11-strumenti-ai.md), [Memoria e secondo cervello](12-memoria.md), [Notizie](13-notizie.md), [Compiti, Battito e Abilità](14-compiti.md) |
| **Fare le cose** | [Azioni rapide e scorciatoie](15-azioni.md), [Automazioni](16-automazioni.md), [File e schermo](17-file-e-schermo.md) |
| **Collegare i servizi** | [Integrazioni](18-integrazioni.md), [3CX](19-3cx.md), [Notion](20-notion.md), [Microsoft: Outlook, Teams, To Do](21-microsoft.md), [Telegram](22-telegram.md), [Assistenza remota](23-assistenza-remota.md), [Integrazioni personali](24-integrazioni-personali.md), [Widget](25-widget.md) |
| **Riferimento** | [Impostazioni, pagina per pagina](26-impostazioni.md), [Privacy e sicurezza](27-privacy.md), [Riga di comando e script](28-riga-di-comando.md), [Problemi e soluzioni](29-problemi.md), [Per sviluppatori](30-sviluppo.md) |

## Requisiti
- **Windows 10 o 11** a 64 bit. WebView2, che disegna l'interfaccia, è già incluso in Windows.
- Per la chat con l'abbonamento Claude: **Claude Code da riga di comando** con il login fatto (vedi [Motori AI](09-motori.md)).
- Tutto il resto è facoltativo: ogni integrazione chiede solo quello che le serve.

## Principi
EasyIsland è costruita su poche regole che valgono ovunque:
- **Niente si fa senza di te.** Permessi, email, eliminazioni, installazioni: sempre un clic tuo. Le eccezioni sono le modalità «Automatica» e «Libera» della chat, che scegli tu: in Libera comandi e file nella cartella del progetto vanno da soli e «⟲ File» li rimette com'erano; pubblicare, inviare e toccare il sistema chiedono sempre.
- **Nessuna telemetria.** Le richieste di rete vanno solo ai servizi che configuri tu, più il controllo degli aggiornamenti su GitHub, che si può spegnere.
- **Segreti al sicuro.** Chiavi, token e password stanno in **Gestione credenziali di Windows**, mai su disco o nell'interfaccia.
- **Non blocca mai gli agenti.** Se EasyIsland non risponde, gli agenti continuano nel terminale come se non ci fosse.
- **Leggera.** Chiusa non disegna nulla: CPU vicina allo zero.

> **Nota:** EasyIsland è open source con licenza MIT. Il codice è su [GitHub](https://github.com/EdoardoDevelop/easyisland).
