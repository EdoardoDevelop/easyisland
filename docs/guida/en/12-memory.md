# Memory and second brain
> section: Artificial intelligence
> summary: What EasyIsland remembers, how it learns from your files and how to explore it as a graph, maps and timeline.

EasyIsland's memory is made of **Markdown files** in `%APPDATA%\EasyIsland\memoria`, which you can read and fix with any editor. It works with **every engine**. It turns off together with the history (Settings → Chat → History). Folder and file names on disk are in Italian (`memoria`, `diario`, `pagine`, `da-leggere`, `fonti`, `archivio`).

## Notes: MEMORIA.md
Things to always remember, one per line with the date: preferences, clients, people, how something is done. Rules (those with «always», «never», «must not», «prefers»…) go in front of every conversation; the other notes come only when the question is about them, so they cost few tokens.
- The chat saves them **by itself** when you say something that also holds for next time.
- You save them with `/ricorda …` in the chat, or from the **Remember…** field of the Memory window.
- Past 60 notes the oldest move to `archivio.md`, which stays searchable.
- No passwords or keys: the chat is instructed not to save them.

## The diary
`diario/YYYY-MM.md`: one line per answered question (time, engine, question, start of the answer). EasyIsland writes it **without any model**, so it costs nothing. The chat looks into it only when needed ("last time, how did we solve…?").

## Linked pages
`pagine/<name>.md`: **one page per subject** (a person, a client, a project, a concept), like a wiki:

```
# Studio Rossi
fonte: mail-rossi.eml
aggiornata: 2026-10-24
riassunto: Cliente di Torino, studio di commercialisti, referente Marco Rossi.
alias: Rossi, Studio Rossi & C.

Client since 2021, accountants, 8 workstations.
- uses: [[NAS Synology]]
- contact: [[Marco Rossi]]
- contract: [[Annual support]]
```

- `[[Title]]` links another page; a line `- relation: [[Other]]` says **how** they are related.
- `riassunto:` (summary) is one sentence on who or what it is; `alias:` the other names you call it by (acronyms, product names). They are optional: the memory engine or the chat writes them, and you can fix them by hand.
- When the chat searches the memory, it gets the pages found **plus the summary of the linked ones**: more context with few words. It also goes one step further, only along strong links: if "Studio Rossi" has "Marco Rossi" as contact, and his page says "- sede: [[Torino]]", it reaches Torino too. It searches the aliases too: asking about "UDM" finds the page "Dream Machine", and a `[[UDM]]` leads to that page.
- To save tokens, the chat first looks at a page's **card** (summary and links) and opens the whole text only when needed.
- If you ask how two things are related, the chat finds the **shortest way** between the two pages, step by step, without reading them.
- A line ending in `(dedotto)` is a link worked out by an engine, not written in a source: check it, and remove the mark if it is right.
- The field at the top searches the whole memory, like the Map: pages, notes, sources, also those shared by the group. When it finds something a small **constellation** opens with the node and its neighbours: the arrows or a click on a star move it, **Enter** or **New chat** opens a new chat that starts from that node and waits for your question, **Open in the Map** takes you to the big window.
- The chat writes them when you ask "make a page about…", and from sources (below).
- **Safe writes**: if you edit a page by hand while the agent works on it, its write is refused; it must read it again and start from your version.

## The customer page
For each customer, a memory page with fixed sections: **Contatti (contacts), Rete (network), Server e VM, Accessi (access), Procedure, Note**. It is a page like the others (an editable `.md` file), with `tipo: cliente` at the top.
- **Where it opens:** from the Ticket card (the ticket's customer), from a 3CX call, from the RDM or Devolutions folder tied to the customer, and from the top field.
- **From the card:** RDM connections, the customer's tickets, call, ask the chat with the page as context, open in Memory.
- **No page yet:** «Crea pagina cliente» writes it with the ticket's contacts and the RDM folder already in. A page written before becomes a customer page with «Rendila pagina cliente»: sections are added, nothing is removed.
- What the chat learns about the customer goes to **Note**. In **Accessi** only the name of the RDM/Devolutions folder or entry: never passwords.

## To read: teaching with files
Put articles, notes, meeting transcripts, saved mails (`.md`, `.txt`, `.html`, `.eml`, `.csv`, `.json`…) in the `da-leggere` folder, or **drag them onto the Memory window**. Then:
1. the agent reads each file;
2. writes or updates the right pages, with the file's name in `fonte:` and the links;
3. moves the file to `fonti/`, **untouched**.

It happens in the evening with the **Memory digest** or right away with **Read now**. Files that aren't text (PDF, Word) are passed with their path: Claude Code can open them.

## Remember this
Select some text in any program (a mail, a page, a chat) and press <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>M</kbd>: EasyIsland shows the **Remember** card with the text and where it came from. Fix it if needed, type in **About…** who or what it is about (optional) and press **Remember**: the AI puts it at once in the right page of the memory, linked to the others.

With nothing selected the card is empty: type it yourself, for example "Rossi prefers to be called after 3 pm". It is also in the menu on the selected text (<kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd>). It also works from the top field (*remember that …*) and from Telegram with `/ricorda …`. The shortcut is changed in Settings → Quick actions; if you'd rather it learnt in the evening, turn off **"Remember this" learns at once** in Settings → Flows → Second brain.

**Capture and ask** has **Remember** too: the text of the boxed zone (read by Windows) goes in the card.

## The second brain at work
EasyIsland keeps the pages of people and customers up to date by itself, but **writes only what you approve**:
- **after a call** answered on 3CX, EasyIsland offers **Take a note**: type two lines on what was said and they go on the caller's page;
- **when one of your Zammad tickets closes**, the problem and the solution;
- **important mails** (with the Microsoft account connected): those marked important and those from someone who already has a page.

Ten minutes later, a task proposes the lines to add and the **commitments made** ("I'll send you the quote tomorrow") as reminders in To Do: tick the ones to do and, if one is nearly right, press **Comment** and write what is wrong. On **Friday at 5 pm** comes the **weekly recap**: what the memory learnt and what is still open. Everything is switched on and off in Settings → Flows → Second brain (Take a note in Settings → Notifications → Proposals).

## The check
EasyIsland finds by itself: similar notes or notes older than six months, links to pages that don't exist, pages that are isolated, old or about the same subject. The agent adds the **contradictions** it notices and proposes the fixes in EasyIsland, **one checkbox per fix**, with the whole text: untick the ones you don't want and, if one is nearly right, press **Comment** and write what is wrong (the agent fixes it before doing it); **All** / **None** change every checkbox, at the bottom a note for all. If you don't answer right away the question stays in Settings → Flows, with the same checkboxes. It applies **only the approved ones** and **never deletes**: at most it moves a note to `archivio.md` or a page to `archivio/pagine`.

It runs on Sunday evening with the digest, if there's something to fix, or right away with **Check**.

## The evening digest
**Settings → Flows → Memory digest**: every evening at 22:30 the agent
- rereads the day's diary and proposes at most 5 things to remember (it saves only those you approve);
- reads the files in `da-leggere`;
- on Sundays runs the check.

If there's nothing to do it doesn't run and costs nothing.

## Memory engine
In **Settings → Chat and AI engines → Memory → Memory engine** you can pick an engine, a free one too, that links the memory by writing it into the files: it creates a page for every subject that comes back in several notes (a customer, a project, a person), with references to the notes, adds relations between pages ("customer of", "works with"…) and keeps every page's summary up to date, with its other names. It works by itself after the evening digest and when you press **Link with AI** in the map. It only adds: it never deletes or rewrites your notes. With a cloud engine the notes are sent to that service; with Ollama or LM Studio they stay on the PC. With **None** the map links the items by itself, from the words in common. When a note about a client or a project lands in its page, it leaves the always-on notes (it stays in the archive).

## What it remembers by itself
After each answer EasyIsland decides what to keep: **rules** («quotes always in PDF») go to the notes, **facts** about a client, a site or a project go to its page, and a note corrected or repeated moves to the archive. It doesn't keep things of the moment, version numbers or internal codes. Notes about an appointment or a job with a date move to the archive once that day has passed.

## Search by meaning
In **Settings → Chat → Memory → Search by meaning** the memory can also be searched by meaning, not only by words in common: «server» finds a note about the «NAS». The right notes reach the chat before every question and in each of its searches, so the engine takes fewer steps and asks less of what the memory already knows.

The recommended choice is **EasyIsland, on this PC**: press **Download** (about 530 MB, once, from Hugging Face) and from then on it works with no key and no network; the memory never leaves the PC. **Remove** deletes the model. When an answer used notes found by meaning, **🧠 2 by meaning** appears under it: hover to see which ones and how close they were (0 to 1). Otherwise a service: OpenAI, Gemini, OpenRouter with the chat's keys, or Ollama or LM Studio on the PC; with a cloud service the memory's lines are sent to that service.

**Link with AI** also checks the map's links: for every new or changed note the engine looks at the pages and notes it may belong to and keeps only the real ones (a shared word such as "server" or "customer" is no longer enough). The verdict stays in `collegamenti.json` beside the memory and the map uses it instead of guesses. It changes neither notes nor pages. With many notes it works in parts: press it again until it says it is done.

## The Memory window
The button with three nodes at the top (or **Settings → Chat and AI engines → Memory → Map**) opens a window of its own, maximized, with the memory drawn many ways. A note links to the pages it names, to those the AI confirmed and, until the AI has looked at it, to those it shares rare words with (a name, a device); links only guessed are dashed. Archived notes tied to nothing do not crowd the graph.

At the top, «View» picks the drawing; beside it the filters:
- **Colours by group / by kind**: groups are the subjects that go together (a customer with its people and notes), found by themselves, each with its colour and name.
- **Period**: only what is from the last month, 3 months or year.
- **Only sure links**: hides those only guessed.
- The **legend** at the bottom filters: a click hides that kind (notes, sources, days…).

**Claude Code** has a memory of its own: the notes it saves by itself while you work with it (how you want it to work, facts about projects). EasyIsland reads them, from every Claude Code account on this PC, and finds them with the memory search, the field at the top and the Map, under **Claude Code**. They are read only: Claude Code writes and fixes them. Each one carries its date and, if it says something different from EasyIsland's memory, EasyIsland's wins. A note EasyIsland already remembers doesn't show up twice: on the Map it becomes a link to that note. Those about the way you work, saved outside a project, also reach the start of every conversation. Turn them off with **Claude Code's memory** in Settings → Flows → Second brain.

With easymemory (**Settings → Sharing**) your memory is the same on all your PCs, and the top bar shows **Mine**, **Group** and **All**:
- **Sharing** (at the top, beside Overview) puts everything on one screen: on the left what is only yours, in the middle what you shared (with its state: updates by itself, change to send, written by hand), on the right your collaborators' entries. Search and filter by pages or notes; tick several entries (or press → on one) and **Share** opens the summary. At the top EasyIsland suggests what to share. A click on an entry opens it on the right: edit it and press **Save** (or Ctrl+S); if it is shared, the group gets the change by itself. **Stop sharing** (the × on the row, the ticked ones or from the panel) removes it from the group, but it stays on this PC. If the same page is also at one or more collaborators with a different text, it shows in **To fix**: you see the versions with the different lines in yellow and a merged proposal to change by hand, then you save it in your page, suggest it to the author or keep the versions apart. From a page's panel in the map, **Edit and sharing** brings you here.
- **Mine** is your memory. A page or note you shared says "shared with the group"; to share one, pick the node and press **Share…**. The **Share with the group** window opens: you see what your collaborators will read (without the lines that look like passwords), the linked pages with the ones EasyIsland suggests already ticked, and you can change the text of each one before **Confirm and share**. A text changed there stays as written and no longer follows the page, until you share it again unedited.
- In a page's panel, **In the integrations** lists the records about it (that customer's delivery notes, interventions, quotes); a click opens the integration. The chat finds them too when it searches the memory or reads the page.
- New lines added to a shared page no longer leave by themselves: the entry becomes “new lines to check”, EasyIsland tells you, and they go with **Check and send…**, which shows them. Removed lines still go by themselves.
- A page the author made **Editable by everyone** can be corrected by the collaborators with **Save for the group**: the change merges into the author's page, or stays beside it to choose when the same places changed.
- **Group** shows the entries your collaborators shared, with the author's name. They are read only: to correct one, pick it and write in **Leave a note**; the note goes to the author, who merges it with one click.
- **All** puts together your memory, the group's and Claude Code's notes; the others' things carry their name, and the same page of yours and of the group is joined by a line.
- **Without EasyIsland too:** in the easymemory panel, **My login** shows the address to **connect Claude** (Claude app or claude.ai → Settings → Connectors → Add custom connector). You sign in with user, password and code, and Claude searches, reads and writes your memory; the search on the server also finds lines that say the same thing in other words. Remove it with **Disconnect** in the connections.

**Two versions of the same file.** If you changed the same line on two PCs before they synced, EasyIsland doesn't choose for you: it keeps yours and puts the other PC's beside it, as "<name> (da <pc>)". The Overview says so at the top, in orange, with the number of **versions to choose**; in the graph the other version has ⚠ before its name. Pick the page and decide: **Keep this one**, **Keep <pc>'s**, or **Merge** (the other's missing lines are added at the end of yours). The same goes for `MEMORIA.md` and the diary, from the window's summary. The choice reaches your other PCs by itself.

### Overview
![The memory overview](../media/memoria-panoramica.png)

The window opens on the **Overview**: the whole memory on one screen, with the real data and every piece clickable.
- At the top the numbers: if there are **versions to choose** they come first, in orange, and a click goes to the choice; then pages, notes and sources with the links; the new things of the last 7 days; the files to read; the lone notes. A click shows them in the graph (the files to read open the folder).
- On the left the **latest**: notes, pages, sources and chat days, newest on top; when the chat reads or writes the memory the line shows up at once.
- In the middle the **nucleus**: every note and page is a point, coloured by group or kind; around it the groups' arcs (a click opens Bubbles on that group) and the freshness line. Below, how many things are to fix: lone notes, pages to write, checks.
- Over the nucleus the **filters** (kinds, only sure links, colours), which apply to every view, and the week's numbers.
- On the right the **stages**: to read, sources read, pages, linked, check, with **Read now**, **Link with AI** and **Check**. The first stage with work to do is highlighted.
- Below, the **most linked pages** as chips (the full name on hover, the number is the links), the memory's **log** writing line by line and three periods to compare (last month, 3 months, always): a click picks the period for every view.
- Beside the log, **ask the memory**: a question about what is in the memory ("what do I know about Rossi?", "where did I write the NAS backup?"). The quick answers' engine (or the chat's) answers only with the lines and pages it found, with no tools and changing nothing; the pages the answer comes from light up in the nucleus and open with a click; on hover a line runs to their point. Esc turns them off. Under the field there are ready questions taken from your memory ("What changed this week?", "Which notes are alone?"…), and you can drag a chip or a page into the field to ask about it. Under each answer **Remember** saves it as a note and **Open in chat** continues in the chat, with its tools. For everything else there is the chat.
- A click on a point of the nucleus opens its **card**: summary, lines, links (clickable), **Ask**, **Open in the graph** and **Open file**. Esc closes it.
- Under the nucleus the **timeline**: drag it to see the memory as it was that day, ▶ makes it grow from the first day to today.
- Along the lines from the latest to the nucleus, dots run toward their note.

A click on a point, a line or a chip opens the Graph on that thing; **← Overview** brings you back. The other views all stay, in the menus beside it.

### Graph
![The memory graph](../media/memoria-grafo.png)

Every page, note, source and chat day is a star, joined to the others by its links. The most linked stars are bigger, the most recent brighter; each group has a cloud of its colour with its name, readable from afar. Coming closer, the pages' names appear, then the notes'. Click a star: its links light up, with sparks running along them, and on the right you see its text and the list of links.
- **Double click a star**: only it and what is near it (two steps) stay; double click the background to see everything again.
- **How is it linked to…** (in the panel): then click another star and the shortest path between the two lights up, step by step on the right too.
- **Notes without links** wear a red ring and are listed in the overview: **Link with AI** sorts them out.

### 3D graph
The same graph in space, like a globe of stars. Drag to turn it (it keeps spinning a little when you let go), wheel to come closer, double click to see everything. Far stars are fainter; click one and the globe turns to bring it in front of you.

### Galaxy
Each group is a galaxy of its colour, with its pages in the core and its notes along spiral arms; what is in no group are the scattered stars. New notes twinkle for a moment; a search lights the trail between the stars found.

### Neural network
The memory as neurons gathered by subject. When the chat reads or writes the memory, or a change arrives from another of your PCs, pulses of light leave the centre for what they touch and run on to the neighbours: you see the memory "think" while they work. Click a neuron to send one yourself. At rest nothing moves.

### Bubbles
One bubble per group, as big as what it holds, with its pages (bigger) and notes inside.

### Rings
Concentric rings: the memory in the middle, around it the pages, as wide as the notes they gather, outside the notes of each page. It shows at a glance which subjects weigh most.

### Mind map
![The mind map](../media/memoria-mappa.png)

One subject in the middle and what grows from it, up to three rings: each branch has its colour and grows from the centre. Click a branch to bring it to the middle.

### Concept map
![The concept map](../media/memoria-concetti.png)

Pages in layers, top to bottom, with arrows that name the relation ("uses", "contact", "contract"…). Pages mentioned but not yet written are dashed.

### Treemap
Groups and top pages in tiles as big as their weight in the memory.

### Matrix
A grid with the top pages on rows and columns: hover a cell to read how they are linked.

### Health
At a glance how many pages are written, how many notes are unlinked and need linking, and the main subjects.

### River
Subjects over time: each group is a coloured stream as wide as how much was written about it each week (last six months). You see when a customer or a project became hot. Wheel to zoom on time.

### Where it comes from
On the left where the memory comes from (chat, your other PCs, tickets, mail, calls, Telegram, files read), on the right the pages it ends up in, joined by flows as wide as the links. Hover a flow for the numbers.

### Timeline
![The memory timeline](../media/memoria-timeline.png)

The memory over time, in lanes: notes, pages, sources and chat. At the top a wave shows how many questions you asked each day. Mouse wheel to zoom in time (from years to hours), drag to move.

### In the window
- **Search the memory…**: lights up what matches; <kbd>Enter</kbd> goes to the first.
- **To read (n)**: opens the folder; **Read now** and **Check** start the tasks right away.
- **Drag files** onto the window: they go to `da-leggere`.
- **Remember…**: a new note.
- Panel on the right: statistics, waiting files, check results, or the chosen item with **Open the file**.
- Wheel to zoom, drag to move, double-click to see everything.
- It refreshes by itself when the agent writes to the memory.
