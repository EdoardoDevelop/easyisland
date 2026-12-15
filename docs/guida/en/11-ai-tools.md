# Terminal mode and tools
> section: Artificial intelligence
> summary: What the AI can do on your PC, with which permissions, and how to work like in a terminal.

## EasyIsland's tools
With **Settings → Chat → Can use the PC** on (default), engines with tools (Claude subscription, Anthropic API key, opencode, Antigravity, and the others with terminal mode) can act on the PC **through EasyIsland**:

| Area | What it can do | Asks first? |
|---|---|---|
| PC and apps | Open programs, folders and links; know the foreground app | Yes |
| Quick actions | List and run them (scripts too, reading their output) | Yes, to run |
| Status | Read PC, network, weather, mail, tickets, integrations | No |
| Clipboard | Read and fill the clipboard | Reading no, writing yes |
| Music | Player status and controls | Controls yes |
| Island | Show a notice | No |
| Files | The Tray, the working folder (read), moving files into it | Moving yes |
| Settings | Read settings, change one | Changing yes |
| Automations | List, create, turn on and off | Creating and changing yes |
| Notion | Map, search, reading, database rows; add, change, delete rows | Writing yes; deleting only after your yes in chat |
| Microsoft To Do | List, add and update tasks (classic Outlook) | Writing yes |
| Remote access | Commands on the client's PC linked to the chat | Always, one by one |
| Memory | Search, save notes, write pages, read sources, check | No (writes only to the memory, never deletes) |
| Tasks and skills | Create tasks, list them; read and save skills | Saving a skill yes |
| Custom integrations | Create, edit, read records and sources, add records, call their actions | Creating, writing and calling yes |
| Word and PDF documents | Read them; create new Word documents, also from your templates and with pictures; make their PDF with Word; merge and split PDFs | Creating, making the PDF, merging and splitting yes |
| Excel sheets | Read them; create new ones; update a copy (cells and rows at the bottom) | Creating and updating yes |

Anything that opens, runs or changes something asks **Allow / Deny** in EasyIsland, with a clear description.

**Permission levels.** Reading is always free. Actions that can be undone (adding or changing Notion rows and To Do tasks, putting files in the Tray, moving them to the work folder) also have **Always** on the card: from then on the chat does them without asking, until you take them away in **Settings → Chat → Tool permissions**. «Always» is in Telegram's buttons too. **What I did** lists every action that changed something, from the chat, Telegram or a task, with **Undo** for those that can be undone: it is in Settings → Chat and in EasyIsland (type «what I did» in the field at the top). When an action goes through without asking, EasyIsland tells you, with **Undo** one click away. Sending, deleting, opening, running and changing settings ask every time.

**For the whole job.** When you want the chat to carry a long job on by itself (filling a management program, repeating the same steps on many rows), press **For the whole job** on the first confirmation: the next requests of that question go through without asking, the delicate ones too, until the chat has finished and answered you. With the next question the confirmations come back. The tools' own limits stay: no purchases, no buttons that send or delete in programs, no passwords typed by the chat, and signing in to sites with Devolutions passwords always asks.

Rules that never change:
- no tool runs **arbitrary commands on this PC** (that's what terminal mode is for, with a permission for each command);
- no tool **sends email**;
- no tool **deletes**, except a Notion row to its trash after your yes in chat.

You can ask in plain words: "open Outlook and the suppliers' portal", "how is the PC doing?", "run the backup", "add to To Do: call Rossi tomorrow", "how much did I spend in October?" (from Notion).

## Windows programs
The chat can also use the **PC's programs** that have no integration (a management program, a control panel, Outlook, File Explorer): it reads the window as screen readers do, with buttons, fields, checkboxes and lists, without taking pictures and **without moving your mouse** or keyboard. So it can press a button, tick a box, choose an item or fill a field while you work.
- Reading asks nothing; in **Automatic** clicks and typing go without asking; in **Manual** they ask **Allow / Deny**, and with **Always** it stops asking **in that program** until the end of the conversation. The bans below always apply.
- It never touches sign-in and password windows, never types passwords, never clicks buttons that send, delete, pay or buy, and never acts in terminals, Windows settings, remote sessions or «Run»: those are yours.
- **Programs that cannot be read** (old management programs, Java programs, windows the program draws itself): the chat **takes a picture of that window only**, even when it is behind the others, reads the text on it and clicks or types in the right spot by sending the commands straight to the window. Your mouse stays where it is and the window is not brought in front, so you keep working meanwhile. A minimized window cannot be pictured: restore it, even behind the others. The same confirmations and limits apply.
- **Dragging**: on the window's picture the chat can also drag inside that program (a slider, a row of a list, a card from one column to another, wires and nodes, a text selection), **without asking you** and, by default, without your mouse. In games and programs that follow the real mouse (Godot, Unity) it uses the real mouse for half a second: it brings the window in front, drags, and puts the mouse and the previous window back. It also drags **from one program to another**, for example files from File Explorer into a program or another folder: there it always uses the real mouse, and the two windows must be side by side and visible. It never drops anything on the recycle bin.
- **Scrolling**: it turns the wheel over a list or a page, also without asking you.
- **Real mouse and keyboard**: when a program ignores the commands sent to its window (the picture comes back the same), the chat retries with the real mouse or keyboard, which are also needed for combinations like **Ctrl+S** or **Shift+Tab**. It first waits until your hands are off for half a second, brings the window in front, acts, and puts the mouse and the previous window back. It never presses the Windows key, nor combinations that send, close or delete (Ctrl+Enter, Alt+S, Alt+F4, Shift+Delete, Delete in File Explorer).

## Word and PDF documents
The chat reads **Word documents** (`.docx`) and **PDFs**: drag them into the chat or the Tray, or say where they are ("read the contract in Documents\Rossi.pdf"). In Word files it also reads the header, tables and footer; in PDFs the text page by page. **Scans** (photos of paper) and password-protected PDFs cannot be read. The same text reaches every engine, even those that cannot open documents themselves, and the memory when you put a PDF or a Word file in "to read".

It can also **write new Word documents**:
- **from scratch:** "write me a letter to Rossi about renewing the contract, in Word";
- **from your own template:** first say "use this file as a template" (a `.docx` or `.dotx` in the Tray or on the PC). EasyIsland keeps a copy and never changes it. In the template, write in braces where the data goes: `{cliente}`, `{data}`, `{numero}`, `{corpo}` for the text, `{righe}` for the table, `{totale}`. You choose the names: `{vat number}`, `{due date}`, `{contact}`… the chat fills them with what you tell it, and tells you which ones stayed empty. Header, logo, footer and styles stay yours;
- **quotes:** the chat only passes the lines (description, quantity, price, VAT): **EasyIsland computes taxable amount, VAT and total**, never the AI, and `{numero}` becomes the year's progressive number for that template (1/2026, 2/2026…).

The document **always goes in the Tray** and in the work folder, or the folder you ask for; it never overwrites a file. With **Word installed** it also makes the **PDF** ("…and the PDF too", or "turn this Word file into PDF"). Every new document asks **Allow / Deny**.

**Pictures:** "put the logo from the Tray at the top" or "add the site photo, 8 cm wide". PNG, JPEG and GIF, at most as wide as the page.

It can also read **a whole folder** of Word files and PDFs ("analyse the quotes in the Offerte PDF folder"), faster and cheaper than extracting the text with other programs.

**Merging and splitting PDFs:** "merge these three PDFs", "first the quote, then pages 1-2 of the terms", "extract pages 3-5", "split the PDF into one file per page" or "into 1-2 and 3-end". A Word file among the ones to merge becomes PDF with Word. The originals don't change; the new files go in the Tray and the work folder. Fillable fields and bookmarks are not copied; protected PDFs cannot be merged (open them and print them with "Microsoft Print to PDF", then merge that copy).

## Excel sheets
The chat reads **Excel workbooks** (`.xlsx`, `.xlsm`) like Word files: each sheet becomes a table with the column letters and the row numbers, dates stay dates and formulas show with their result. "What is the stock worth in the Inventory file?", "find the products below minimum stock", "compare the new price list with the old one". It reads a very long sheet in pieces by itself.

It can also **create new ones** ("make me an Excel file with the products found on the portals, price and link") and **update one**: "update the prices of the list with these", "add today's sales at the bottom", "put the total formula in F2". It always writes **a copy** ("Listino aggiornato.xlsx") in the Tray and the work folder: the original stays as it is. Formats, colours, widths, filters, charts and macros stay; new rows take the format of the row above; Excel recomputes the formula totals when you open the file. Every new or updated sheet asks **Allow / Deny**. Old `.xls` files and files with a password cannot be used: save them as `.xlsx` without a password first.

## Using less
EasyIsland does by itself the work there is no need for the AI to do, so with the subscription you reach the limits less often:
- **Light resume**: when a conversation with Claude Code has grown heavy (over 60,000 tokens of context) or has been idle for more than 45 minutes, the next question starts a new session with only the questions and answers. Claude does not re-read all the work done at every step; if it needs a detail (a file, a command's output) it reads it again. Turn it off in **Settings → Chat**.
- **Memory after the answer**: the chat spends no steps on remembering. Once the answer is done, EasyIsland sends the question and the answer to a light model (Haiku with the subscription, or the **Memory engine**) and notes what is worth keeping for next time. If you want it to remember something specific, tell it. Turn it off in **Settings → Chat → Memory after the answer**.
- **Tools in advance**: from the words of the question (quote, slow PC, password, web page…) EasyIsland tells Claude which tools to load, all at once.
- **A PC checked in one step** (`pc_check`): network, Wi-Fi, slowness, startup programs, errors of the last 24 hours, printing, domain, on this PC or on another one of the network through WinRM. Read only. Ask for example "check why PC 192.168.0.240 is slow": Claude starts from the report instead of trying one command at a time.
- **Preview**: after a click Claude gets only what changed in the page, not the whole page.
- **The day's rundown**: the state of the integrations and the To Do tasks are gathered by EasyIsland; the engine only writes.

## Recipes: it learns by use
After a successful answer, EasyIsland remembers **which tools** were needed for that kind of question. On a similar question the chat goes straight to the right tools: faster and with fewer tokens. In **Settings → Chat → Recipes** you see how many there are and forget them with one click.

## Direct answers, with no engine
When a question is always solved with the same read (the PC's status, your quick actions, a Notion table) and you have asked it at least twice, EasyIsland answers by itself: at once and with no tokens, with «⚡ Direct answer» under it. For the engine's answer press **⚡ Ask the engine** or write the question again: from then on that kind of question always goes to the engine. For other similar questions EasyIsland reads that data first and hands it to the engine, which takes one step less. In **Settings → Chat** you turn **Direct answers** off, and the **Turn log** shows how many direct answers it gave and how many tokens it saved.

Direct answers also work when the period changes: if you asked «spese di settembre» and «spese di ottobre», for «spese di novembre» EasyIsland answers by itself with November's dates. The same for last month, week, today, yesterday and numbers («ticket 1234»).

## Answers from the memory
With **Search by meaning** on (Settings → Chat → Memory), to a question that only looks up something already noted («quale vm ha la farmacia Falchi?», «dove sono le password di Falchi?») EasyIsland answers by itself with the memory's lines, as they are written, under **📒 From the memory**. Without search by meaning the words are enough. It does so only when the line holds everything you named; for «why», «how», the state right now or something to do the engine answers. For the engine's answer press **⚡ Ask the engine**.

## 👍 and 👎
Under every answer of the chat there are **👍** and **👎**; pressed again, the vote goes. EasyIsland learns from the votes, on the PC and with no tokens:
- **👍 to an answer from the memory**: similar questions get the same lines.
- **👎 to an answer from the memory**: those lines are no longer the answer to similar questions; press **⚡ Ask the engine** for the engine's answer.
- **👍 to an engine's answer** about something already noted: EasyIsland finds the memory lines the engine used and answers the similar question by itself. So it also learns words that differ from your notes («virtual machines» for «VM»).
- **👎 to an engine's answer**: only counted. If something was missing, write it in a note.

**Settings → Chat → Votes** shows the counts; **Try again** asks every voted question again of today's memory, with no engine, and tells you which ones changed answer.

## Only EasyIsland
In the chat's engine menu pick **📒 Only EasyIsland, no engine**: for that conversation no engine starts and nothing is spent. Commands, direct answers and the memory answer; when EasyIsland has no sure answer it shows the closest lines and **⚡ Ask the engine**, which sends that one question to the engine. It is the quickest way to train it with 👍 and 👎. Pick an engine in the same menu to go back to the engine's answers.

## Commands with no engine
Short orders skip the engine: «apri Teams» (when it is one of your quick actions), «pausa», «prossima canzone», «ricordami di chiamare Rossi». EasyIsland answers at once with **▶ Run**: nothing starts until you press it. If you meant something else press **⚡ Ask the engine**.

## Terminal mode
**Settings → Chat → Terminal mode**, together with the **working folder**: the chat works like Claude Code or opencode in a terminal.
- **Claude Code** uses your tools, MCP servers, plugins, `CLAUDE.md`, skills, permission rules and hooks, in the chosen folder. Every permission question reaches EasyIsland.
- **opencode** works in the chosen folder; "Always" applies to the commands and changes it proposes a rule for.
- **The other engines** (Anthropic API, OpenAI, OpenRouter, Gemini, Ollama, LM Studio) go through opencode with the same provider and model.

Every command appears **in full** on the card before it runs.

**Claude's effort.** In the engine menu (the "Claude (subscription) ▾" button under the field) choose how much Claude reasons: from **Low** (fast and cheap) to **Max**. It applies at once, even mid-conversation, and stays for the next chats; **Claude Code's default** uses its own. **Automatic** applies to that conversation only: at each message EasyIsland picks low, medium or high from what you ask (a go-ahead like "proceed" keeps the level before) and turns on the sub-agents when the work has independent parts, such as several PCs or files; the button shows what it picked ("automatic: high").

**Background work.** For long jobs Claude can have several agents work at once, or leave commands running. Under the conversation **In the background** lists each job: **✕** asks to stop one, **Stop all** stops them all. Meanwhile you can keep writing. When they end, Claude writes the result as in a normal reply (you see the steps while it works) and EasyIsland tells you, even when closed.

### ⚡ Automatic
The ⚡ button under the chat field (terminal mode only) applies **to the current conversation** and is **on by default**: every new conversation starts in Automatic. A click turns it off and it becomes **Manual** (every action asks Allow / Deny). When on, the chat has an amber border.
- **Claude Code**: its automatic mode approves normal actions and blocks risky ones.
- **opencode and the others**: file changes, web and non-sensitive commands go through by themselves. Sensitive commands stay on the card (deleting, `git push` and `reset --hard`, installing, registry, services, network, processes, downloaded code), as do folders outside the working one and connector tools that delete.

### Free
One more click after Automatic brings **Free** (orange button and border; not with Antigravity). Commands and file changes **inside the project folder** go without asking anything, deleting, moving, installing the project's packages or closing a program included.

The safety comes after: before the first command of each question EasyIsland keeps a copy of the folder (without `node_modules`, `.git`, `target`, `dist` and the like). If something goes wrong, **⟲ Files** under the question puts the files back as they were and removes the ones created, by commands too.

Always asked, also in Free: publishing or sending (`git push`, publishing packages, pull requests), changing the system (registry, services, users, disks, installs for the whole PC, administrator rights), hidden or downloaded code run, deleting or writing **outside** the folder, the places of keys and passwords, tools that send, delete or pay. With a folder too big to copy (over 300 MB or 20,000 files) Automatic's rules apply.

**Claude Code's modes**, as in Claude Desktop: with Claude Code the same button goes, at each click, through **Manual** (every action asks Allow / Deny), **Accept edits** (file edits go by themselves, commands ask), **Plan** (Claude reads and prepares a plan without changing anything; you approve it on the card and then it works, and the chat goes back to Allow / Deny), **Automatic** and **Free**.

**How long the conversation worked.** Next to the context ring, under the field, the chat shows the engine's working time; with the mouse over it you also see the answers and the tokens read and written.

**The engine manages its context.** With the Model on this PC, OpenRouter, Ollama and LM Studio the engine can lighten the conversation by itself: it drops long outputs it no longer needs and summarizes old exchanges. You see it as a "🧹 Context lightened" step.

**"Always" holds for the whole conversation**: a command, a site or file edits allowed with "Always" stop asking while the conversation goes on, even after a long pause.

**Pull request.** In terminal mode, if the project has an open pull request and `gh` (GitHub's command line) is installed and signed in, **#12 ✓** shows next to **Project…** (or **✗ 2** with failing checks, **…** running). A click: **Open the pull request** or **Fix the failing checks**, which asks Claude to read the logs and fix them.

**Comments on the changes.** In the Preview, **Changes** view, a click on a line opens a field for a comment to Claude; **Send to the chat** sends them all together and Claude fixes them, as in Claude Desktop's diff.

**Separate work.** Claude can propose to start an independent piece of work in a new conversation (the card asks Allow / Deny): allowed, the conversation opens in the sidebar and goes on by itself beside yours.

**Separate copy.** In **Project…**, **Separate copy (worktree)** makes a copy of the project on a branch of its own (`git worktree`, in `.claude\worktrees`), as Claude Desktop does for each session: the chat works there and does not touch the other chats' files. It needs git installed; the copy stays until you remove it (`git worktree remove`).

The mode that accepts everything without any check **doesn't exist** in EasyIsland, on purpose.

## The working folder
A folder on the PC chosen by you (in **Files and screen** or Settings → Chat) that the chat **reads without asking** and into which it can move files from the Tray. With terminal mode it's the folder it works in. From Telegram: `/cartella`. Details in [Files and screen](17-files-and-screen.md#working-folder).

## Settings changed from the chat
"Put the character at the bottom right", "turn off the weather", "use opencode as the engine": the chat reads the settings and changes one at a time, with Allow / Deny, saving like the Settings window does.
