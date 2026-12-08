# Files and screen
> section: Getting things done
> summary: Dropping files, the Tray, the working folder, Box and ask, Record, ZIP and suggestions at the right moment.

![Files and screen](../media/files.png)

## Dropping a file
Drag a file onto EasyIsland (in island mode also onto the character: it opens even when set to "only with a click"): the character becomes a box, swallows it and asks **what to do with it**: ask the chat a question, run a quick action that works on files, or, for a ZIP, **Extract…**. A dropped folder ends up as a path in the chat field.

![The character becomes a box](../media/drop.png)

## Right-click in File Explorer
Turn it on in **Settings → General → Right-click in File Explorer**: the first time Windows asks for administrator permission to trust EasyIsland's certificate. Then, right-clicking one or more files or folders, Windows 11's menu has **EasyIsland** with:
- **Ask the chat**: a new chat opens with those files already attached;
- **Send to a collaborator…** (with easymemory linked): the Tray opens with the choice of people; a folder goes as a ZIP.

## The Tray
Dropped files, screen areas, chat exports, custom integrations' documents, files from Telegram: everything goes through the **Tray**, as a list or a grid.
- Drag a file from the Tray into another app (mail, chat, folder).
- **Ask the chat** and **Open** are on the row; the **⋯** menu holds **Show in folder**, **Move to the working folder**, **Pin in the Tray** and **Remove from the Tray**. As a grid, a tile shows only **⋯**, and Ask and Open are in it too.
- **Pin in the Tray**: the file gets the pin and stays after a restart and **Empty**; the others are cleared at every start. **Unpin** puts it back with the others.
- **Send to a collaborator…** (in the **⋯** menu, or **Send…** on the card that appears when you drop a file, with EasyIsland linked to easymemory in Settings → Sharing): pick one or more people of the group, **My PCs** (to have it on your other PCs) or **The whole group**, a note if you like, and **Send**. Whoever receives it finds it in their **Tray already pinned**, with "from Edoardo" on the row and a notice in EasyIsland, even if their PC was off: it stays until they remove it. Files above 25 MB arrive after a click on **Download**. At most 200 MB per file; they stay 14 days on the group's service. In **Settings → Sharing → Files** you see received and sent ones, who already downloaded them, **Send a file…** and **Delete for everyone**. From the chat too: "send the quote to Mario". Files go through the group's server, not end-to-end encrypted.

They are copies: the originals are never touched.

## Working folder
A folder on the PC chosen by you with **Choose…** (here or in Settings → Chat). Under the Tray you browse it: double-click to enter or open, ".." to go up, **+** new folder, **▦** grid or list, the order (name A→Z or Z→A, newest or oldest; folders stay first), drag to other apps. On every item: **Ask the chat**, **Open**, and in "⋯" **Rename**, **Move…**, **To the Tray**, **Show in File Explorer**, **Copy path**, **Move to Recycle Bin…**, which asks for confirmation above the list (the Windows Recycle Bin: nothing is deleted for good).

The chat **reads it without asking** and moves Tray files into it (with confirmation); with terminal mode it's the folder it works in. From Telegram: `/cartella` shows it as buttons and sends you the files. Every path is checked: nothing gets out of the folder.

## Box and ask
<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>, or the **Box and ask** tile: the screen freezes and dims. Drag from one corner to the other to box an area and next to it you get:
- **Ask…**: type the question and <kbd>Enter</kbd>, the chat opens with the area;
- your **quick actions**;
- **Copy image**;
- **Copy text**, recognised by Windows (local OCR);
- **To the Tray**.

<kbd>Esc</kbd> or the right button cancel. Handy for getting an error window explained.

## Collection

To set aside bits taken from several apps and then have the chat work on them all together: a quote with products and prices from several suppliers, a comparison, a search.

- Select some text in any app (on a supplier's site, the line with name and price) and press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd>. EasyIsland says "In the collection: 3" and you carry on. Every item keeps its source: the program, the window title and, when you copy from Chrome or Edge, the page address.
- From **Box and ask**, **Into the collection** adds a zone of the screen: the text Windows reads plus the picture.
- In **Files and screen**, from the first item on, the Collection has a **name** and, if you want, the **fields to work out** (for example "Product, Price, Supplier"). The ✕ removes an item, **Empty** removes them all.
- **Ask the chat** attaches the whole collection. With fields, the chat works them out for every item and shows them in a table, then waits for your question ("make me the quote with a 20 % markup").

There is one collection at a time, and it stays after a restart until you empty it. The shortcut is changed in Settings → Quick actions.

## Record
In the Files and screen tab, **Record** captures:
- a **conversation** (microphone and PC audio, the other side of a call too);
- the whole **screen**;
- **a single window**, even when covered by others.

While recording, the red dot, the time and **Stop** stay next to the character, always visible. The file goes to `Videos\EasyIsland` (or the folder you choose) and to the Tray. No dependencies: it uses Windows' APIs.

## ZIP
Dropping a ZIP: **Extract…** shows what it contains and extracts it into a new folder next to the original, in Downloads or on the Desktop.

## Suggestions at the right moment
EasyIsland notices what happens on the PC and proposes the next step with one click, never covering what you're doing:
- **Download finished**: open, show in folder, to the Tray, ask the chat; for a ZIP, extract.
- **Error copied** (with Clipboard on): "Explain it".
- **Dev server started** (a new listening port from a development program): open in the browser.
- **Password or key copied** from a password manager: clear it from the clipboard after a while.

They count as alerts: "Permissions only" and "in front of a client" keep them away.

## Clipboard
The **Clipboard** integration keeps the last 30 texts and 10 images copied, plus pinned ones, **in memory only**: click to paste into the foreground app, or copy, transform (UPPERCASE, lowercase, one line, no spaces, JSON, URL), pin, delete; on images **Ask the chat**. What password managers mark as private isn't recorded. <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>H</kbd> opens it.

![Clipboard](../media/clipboard.png)
