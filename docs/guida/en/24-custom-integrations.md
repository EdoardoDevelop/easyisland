# Custom integrations
> section: Connecting services
> summary: Ask the chat for the feature you need — a form, a dashboard, a link to an API — and it becomes an entry in the island. No code to write.

## Creating one
Write in the chat what you need, for example:
- "create an integration for quotes, with client, product rows with quantity and price, 22 % VAT and total, that makes the PDF";
- "I want an interventions log with client, date, hours, type and notes, and the month's total hours";
- "make me a dashboard that reads my servers' status from the Uptime Kuma API every 10 minutes and alerts me if one is down";
- "a button that sends the form to my n8n webhook".

The chat proposes useful fields, formulas and actions, asks what isn't clear and shows you **the preview of the description** with **Allow / Deny**. Confirming, the integration appears in the island's menu with its icon. To change it just ask ("add a discount field", "make the total bold"): same preview, same confirmation.

When the chat **changes** an integration, the card says **what changes**: fields removed (and in how many saved records they were filled), type changes, a counter that restarts, new fields, a much shorter template, actions removed or with a changed script. Saved records stay, and the previous version is copied to `integrazioni\versioni`. For a small change the chat sends only the piece that changes (a field, the name, the template), not the whole description; it can also change the **id** (e.g. from `clienti-ddt` to `clienti`), and links, menu and Overview find it again.

> **Important:** a custom integration is a **description**: its actions are a fixed list. The only one holding commands is **Script**, and it always shows you what it is about to run.

![A custom integration](../media/custom.png)

## What it can have
### Fields
Text, long text, number, **amount**, date, checkbox, choice and multiple choice, email, phone, link, **file** (from the Tray or the PC, and you see it in the record: pictures, PDF, text and Word, audio and video with the player; ask the chat for «audio files only» or «only mp3 and wav» and the Tray and the Windows dialog show only those), **table of rows** (with computed columns too), **computed** (a formula), automatic **numbering** (e.g. `N-2026-0001`), **link** to another integration.
- **Link with search**: type part of any value (name, town, VAT number…) and the other integration's records that contain it appear over the form (the field takes the name of the record picked); pick one with the mouse or the arrows and <kbd>Enter</kbd>, and **the other fields fill themselves** (e.g. picking the client from "Clients" fills address and VAT number; picking a service from "Price list" gives the row its description and price). It works for any list: clients, suppliers, articles, services, vehicles. It works as a table column too. With **remember**, a new name typed by hand is added to the other integration when you save the record, together with the filled data. Just ask the chat: "when I pick the client fill address and VAT number, and remember new clients".
- **Choices from a service**: a choice can fill itself with the data of a service linked to the integration, for example the models and voices of a text-to-speech service, always up to date. Type to search the choices; a second choice can depend on the first (the voices of the chosen model) and empties when you change the first. Picking one fills other fields (e.g. the price). If the service does not answer, the saved value stays and you can type it by hand.
- **Graphic controls**: a **slider** (e.g. voice speed from 0.5 to 2), an on/off **switch**, **buttons to pick one** on a row, a coloured **bar** (e.g. disk used: amber over 80 %, red over 95 %) and a **big number** (e.g. free space). Slider, switch and buttons can **do something at once** when you change them: save the record, call the integration's service or show a notice (never a script). Beside it you see ✓ when it went well, or ✕ with the reason and the control goes back to how it was.
- **Shown only if**: a field visible only when a formula is true (e.g. "IBAN" only if payment = Bank transfer).
- **Total in the list**: summed or counted in the records list.

### Formulas
A simple language, in Italian or English: `+ - * / %`, comparisons, `and` / `or` / `not`, `if(condition; yes; no)`, `sum(quantity*price)` over rows, `avg`, `count`, `round`, `min`, `max`, dates (`today()`, `days(from; to)`, `adddays(date; 30)`, year, month), text (`upper`, `concat`, `contains`, `len`). Never code executed.

### Document template
A Markdown document with `{{fields}}`, repeated rows (`{{#rows}} … {{/rows}}`) and the date. **Document** produces it as **printable HTML**, **PDF** (A4) or Markdown, in the Tray.

**Where to save and what to call the file** you tell the chat, when you create the integration or later: "save the PDFs in `C:\Documents\DDT`", "name the file number and client", "show number and client in the list". You can use several fields together, such as `{{number}} {{client}}`. The document always goes to the Tray and also to the chosen folder, never overwriting: if the name exists it becomes `name (2).pdf`. Characters Windows does not accept in file names are removed, and `/` becomes `-`.

The template can also be **real HTML** with your own design: it just has to start with a tag such as `<!doctype html>`, `<style>` or `<div>`. Field values are always escaped, and scripts and dangerous links are removed.

**Preview**: the link under the buttons opens the document with the data you typed, **without saving the record or using a number** (the counter shows the one the next record would get). The chat can do the same to try a template before telling you it is ready.

**One look for several integrations**: ask the chat for the register to "use the DDT template"; logo and pictures (`{{file:logo.png}}`) are looked for in the integration's folder, then in the one it takes the template from, then in `integrazioni\_comune`, where you can put the logo once for all.

- `{{date|lunga}}`: the date in full, "7 novembre 2026".
- `{{amount|it}}`: the number the Italian way, "1.234,5".
- `{{#se carrier}}…{{/se}}`: the text only if the field is filled (a formula works too).
- `{{^carrier}}…{{/carrier}}`: the text only if the field is empty.
- `{{file:logo.png}}`: in HTML templates, a picture placed in `%APPDATA%\EasyIsland\integrazioni\<id>\`.

### Actions (the buttons)
| Action | What it does |
|---|---|
| **Save** | Saves the record (list with search, open, duplicate, delete) |
| **Document** | The filled template, in the Tray |
| **Copy** | The text to the clipboard |
| **Ask the AI** | A question to the chat with the fields |
| **Fill with AI** | Paste a mail or a text and the AI fills the fields |
| **Link** | Opens an address with the fields |
| **Quick action** | Runs one of your actions; a script receives the record's data |
| **Script** | Runs PowerShell or Command Prompt commands: it shows them and waits for your click every time. The record's data is in the JSON file named by the `EASYISLAND_SCHEDA` variable: in PowerShell read it with `Get-Content -Raw -Encoding UTF8`, or accented letters get garbled The integration's keys arrive as `EASYISLAND_SECRET_NAME` variables, without writing them in the commands |
| **Notion** | Adds the record to a database |
| **Export CSV** | All records, for Excel |
| **Call a service** | GET/POST/PUT/PATCH/DELETE to one of your services' API, with the fields in the body; the response can fill fields and show in a message. If the service answers with a **file** (a voice in mp3, a picture, a PDF) you hear or see it in the record and save it; with a folder and a name chosen it saves by itself, never over another file |
| **Task** | Starts a [task](14-tasks.md) with the fields in the goal |
| **Notice** | A notice in the island |
| **Sequence** | Several actions in a row (e.g. save, then call the service, then make the document) |

### Data sources: dashboards
A **source** reads a service every N minutes (or when you open the tab) and shows **values** and **lists**. An **alert** is a formula on each item: when true, the island alerts you, once per item, and the first line goes to the Overview. An integration can also be **just a dashboard**, with no form.

![A dashboard](../media/custom-dati.png)

### A page of its own
When fields and buttons are not enough (a dashboard with charts, a table you can sort, a calendar, an editor), ask the chat for **a page**: HTML with its own look and scripts, shown in place of the form. The form stays under **Form**.

The look takes care of itself: every page gets the island's colours, fonts and light or dark theme, with cards, key numbers, status labels and charts already in EasyIsland's style. The chat follows the same rules whenever it creates or changes a page, so you don't need to ask.

The page is a real app and can do almost anything:
- **ask the AI** and show the answer inside itself;
- use **every tool of the chat**: memory, Notion, To Do, Word and PDF documents, PC checks, Preview…;
- **search records**, also of other integrations, handling tens of thousands;
- **open and save files** with Windows' dialogs;
- load **libraries from the internet**, read data from the web, use the **camera and microphone**.

Your confirmations stay:
- whatever changes, sends or deletes something goes through the **Allow / Deny** card in the island, as in the chat;
- deleting a record waits for your yes;
- a script still waits for your **Run**;
- the page never sees the keys, and they go only to the services written in the description.

When the chat creates or changes a page it opens it in the **Preview**, next to the chat, with your real records: it looks at it, looks for errors and tries it as you would before telling you it is ready. It does so when it uses an integration too, to show you the result. Records saved there are really saved, but deleting a record or starting a script always waits for your click in the island, where the integration opens in a window of its own. If the page or the records change elsewhere, the Preview refreshes by itself.

Every time the description changes, the previous one stays among the **Versions…** (Settings → Integrations → Made by you), where you restore it with a click.

### From a Claude artifact
The pages and small apps Claude makes for you (**artifacts**) become integrations: **Settings → Integrations → Made by you → Import an artifact…**. **EasyIsland doesn't see the ones in your claude.ai account until you download them**: it can't read your account, only the files on the PC. On claude.ai open the artifact, **⋯ → Download**, and back in EasyIsland it shows up by itself; or copy its code and use "Paste the code". EasyIsland lists the ones it finds in Downloads, Desktop, Documents, the working folder and the pages written by Claude Code. HTML pages and React apps convert, not documents, presentations and spreadsheets. For each you see what it loads, what is adapted and what won't work, the **Preview**, then name, icon and **Create the integration**: it's in the island's menu and in Start.

- An **HTML page** stays as it is; a **React component** (JSX) is compiled when it opens, with React and the libraries from the internet and the interface components remade by EasyIsland with the same look.
- The **data it saves** (as on claude.ai) goes into the integration's records: it stays, goes into the backup and, if you share it, reaches the group.
- The page's **questions to Claude** go through EasyIsland's chat engine.
- From the chat too: "turn the expenses artifact into an integration", or paste the code and ask.

### Keys
Services' keys and tokens are written as `{{secret:name}}` and entered in **Settings → Integrations → Made by you**: they go into the Credential Manager, only EasyIsland reads them at call time and **neither the island nor the chat ever sees them**.

## Records shared with collaborators
With this PC linked to easymemory, in **Settings → Sharing → Integrations** (or Integrations → Made by you) turn on **Records shared with the group**: that integration's records update on every PC of the group that has it. A collaborator installs it from the **Catalogue** and sees the same records at once.
- Without network you keep working: changes leave when it is back.
- Every record says who made it and who changed it last.
- If you and a collaborator change different fields of the same record, both are kept. If you change **the same field** differently, the record becomes **to sort out**: pick yours or theirs field by field, or fix it and save.
- Progressive numbers (counters) are unique for the group: if two PCs without network make the same number, the second takes the next one and tells you.
- **Delete** removes the record for everyone, after the confirmation; easymemory still keeps the earlier versions.
- Files of «file» fields and keys stay on each PC.
- If the group already has an integration with the same name and records, it tells you before turning on: yours will join them.
- **Shared integrations** says for each one when it last updated, what is waiting to leave and what is to sort out. It also tells you if the collaborators don't have it yet (**Publish…** puts it in the catalogue) and if it picks records from another integration that is not shared.
- **Recently deleted** (in the card and in Settings) brings back a record deleted by anyone. **Earlier versions**, inside a record, puts an earlier version in the form, to save if it suits you.
- When a collaborator publishes something in the catalogue, or a new version of what you installed, the island tells you.

## From the browser and the phone
Integrations with shared records can also be used from the **easymemory panel**, from any browser and the phone, looking as in the app: **New record**, **Saved records**, linked fields (for example the DDT's customer), preview and PDF (with the browser's «Save as PDF»). Progressive numbers stay unique for the whole group.
- In the panel, in **Catalogue**, press **Use in the browser** on the integrations you want: they appear in **Integrations**. The others stay in the app only.
- Everyone enters with their own login: the first time from EasyIsland (Settings → Sharing → Open the panel), then in **My login** they create user name, password and authenticator app.
- What needs the PC is missing in the browser: scripts, quick actions, files from the PC, «Fill from text» and the chat.

## From the chat and tasks
The chat and tasks can **read records**, **add them** (with Allow / Deny), **read sources** and **call the actions** of your integrations: "how many quotes did I make in October?", "log a 2-hour intervention for Rossi", "check the servers and tell me if anything's wrong".

## Managing them
**Settings → Integrations → Made by you**: show or hide in the menu, edit the JSON description, enter keys, delete. Files live in `%APPDATA%\EasyIsland\integrazioni` (description and records, readable).

## Limits, on purpose
- **Fixed actions**: an action does only what its kind provides; code runs only in a Script action, after you see it and click, and in the page.
- **Keys** go **only to the services written in the description** you approved.
- **No data "pushed" by services** (incoming webhooks), because that would need an open port on the PC: a source read every N minutes is used instead.
- It works with the PC on.
