# Quick actions and shortcuts
> section: Getting things done
> summary: Buttons for links, programs, scripts and AI questions; suggestions for the app in use; the menu on selected text.

![Quick actions](../media/actions.png)

## Kinds of action
**Settings → Quick actions** creates the buttons you find at the bottom of the **Overview** and in EasyIsland's **Quick actions** view:

| Kind | What it does |
|---|---|
| **Ask the chat** | Sends a saved prompt, applied to copied text, selected text or the dropped file, or the summary of **your day today or tomorrow** from the integrations (with something to add, if you like). With `{{fields}}` in the text it becomes a **template** to fill in |
| **Script** | PowerShell or Command Prompt commands, hidden, with the output in EasyIsland (with *Stop*, 5-minute timeout). Runs **only after a click**; with "Ask for confirmation" it shows the commands first |
| **Program / folder** | Starts a program with its arguments (e.g. `mstsc /v:server01`) or opens a folder |
| **Link** | Opens an address in the browser |
| **Keys** | Presses a key combination in the app in use (for the bar of the app in use) |

Each action has an **icon** (over 150 drawn in code, or **Automatic**: a link's site favicon, a program's own icon; a new link or program takes it by itself until you pick another), a **colour**, a **folder**, a **shortcut** and can be reordered with ↑ ↓. With more than 8 actions a **Search an action** field appears.

Actions also run from `/name` in the chat, from EasyIsland's top field, from [automations](16-automations.md), from the chat itself ("run the backup") and from Telegram.

## Suggestions for the app in use
At the top of the Quick actions view you get ready-made actions for the app you're using, applied to the selected text:
- **Outlook**: Summarise the mail, Write a reply;
- **Excel**: Explain this data;
- **Word**: Proofread, Make it more formal;
- **browser**: Summarise, Translate;
- **code editor**: Explain, Find bugs;
- **terminal**: Explain the error;
- **Teams**, **PDF** and any other app: Summarise, Translate, Proofread.

EasyIsland copies the selection, opens the chat with the text attached and then puts back on the clipboard what was there.

## Menu on selected text
Select some text in **any program** and press <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd>: a menu appears at the mouse with **your quick actions** that work on text, with folders as submenus. With Notion on there are also **Note in Notion** and **Task in Notion**.

### Replace
When an action rewrites the text (proofread, translate, make formal), EasyIsland shows **before and after** with **Replace**, **Regenerate**, **Copy** and **Cancel**. Replace pastes over the selection **only if** the window and the text are still the same, and keeps the **formatting** (bold, lists, Word and Outlook styles).

![Replace with before and after](../media/rewrite.png)

## Global shortcuts
| Shortcut | What it does |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Space</kbd> | Opens the search (with the Launcher, the window) |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>K</kbd> | Chat with what you copied |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>H</kbd> | Clipboard history |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | Box and ask |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd> | Selected text into the Collection, with its source |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Pending request (<kbd>N</kbd>, <kbd>Y</kbd>, <kbd>S</kbd>, <kbd>1</kbd>–<kbd>9</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Session's app to the front |
| <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> | Menu on selected text |
| Next integration, sounds on / off | To be assigned |
| Every action | Its own, if you give it one |

To change one: click the field and press the combination (<kbd>Esc</kbd> cancels, <kbd>Del</kbd> removes it). If another app already uses it, Settings tell you.

**In games the shortcuts keep quiet.** While a full-screen program is in front (a game, a video, a presentation), EasyIsland lets them go: the keys, for example <kbd>Ctrl</kbd>+<kbd>Space</kbd>, reach that program. They come back as soon as you leave full screen. To keep them there too, turn on **In full screen too** in Settings → Quick actions → Keyboard shortcuts.

## The bar of the app in use
For each program you can choose actions to show **next to the closed character** when that program is in the foreground: for example in Outlook "Reply with AI" and a Keys action to archive. Set it up in Settings → Quick actions.
