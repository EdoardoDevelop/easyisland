# Preview
> section: Artificial intelligence
> summary: Files and web pages next to the chat, in a real browser: highlighted changes, phone sizes, console and tools for the chat.

The **Preview** is a window with tabs, like a small browser, next to the chat. It shows the files the chat works on and web pages: the site you are building on `localhost`, a page the chat has just made, a PDF, a CSV.

![A file's changes in the Preview](../media/anteprima-modifiche.png)

## How it opens
- **A link in a chat message**: it opens in the Preview. **Ctrl+click** sends it to the Windows browser instead.
- **A file the chat mentions** (for example `src/app.ts` or `C:\Projects\site\README.md`): it is underlined with dots, a click opens it. Relative paths start from the chat's folder (Settings → Chat → Work folder).
- **From the chat's files**: when the chat creates or changes a file, its path in the reply becomes a link; a click shows it in the Preview with the changes highlighted (right click: Open, Download, Open location, Copy path). If you want the Preview to open **by itself**, turn on Settings → Chat → "Open the chat's files by itself"; if you then close it, it does not open again until you open something.
- **The window button** in the chat's header (with terminal mode on).
- **A development server that just started**: the card in EasyIsland has a **Preview** button. **+** in the Preview also lists the servers listening on this PC.
- **Dropping a file** on the window, or typing an address or a path in the bar.

In **Settings → Chat → Preview** you choose how to have it:
- **In the island, on the right** (also in the Launcher's window): a panel to the right of the chat. Drag the edge between chat and Preview to give more room to one or the other, without the window changing size (double click: starting width); it hides when EasyIsland closes and comes back when you reopen it. It is there only with the chat: switching to another tab hides it. The **✕** at the top right closes it, and so does the chat's Preview button, which opens and closes it.
- **Separate window**: a normal window you move wherever you like, even to another screen.

To switch between the Preview beside the chat and a window of its own you don't need the Settings: the button at the top right of the Preview, next to **+**, does it: **⧉** puts it in a window, **◨** puts it back in EasyIsland beside the chat. The tabs stay open and the choice holds for the next times too.
- **Off**: links and files go back to the browser and their programs.

## Files
| Type | What you see |
|---|---|
| Code (ts, js, rs, py, cs, ps1, json…) | Numbered, coloured lines |
| Markdown | Laid-out **Preview** or **Code** |
| CSV | A **table** (first 1000 rows) or the text |
| HTML, SVG, PDF | In the browser, or the code |
| Images | The image; a click shows it at full size |

When the chat changed a file, **Changes +7 −5** appears: removed lines in red, added ones in green, compared with the file before the chat touched it. The file is drawn again by itself when it changes, even when you edit it.

## Web pages
Pages are in a **real browser** (Edge's engine), not a picture.
- **← → ↻** and the address bar, as in a browser; `localhost:5173` is enough, without `http://`.
- **Panel, Desktop, Tablet, Phone**: the page as wide as the Preview or at that device's size, with touch for the phone.
- **Fit, 100%, Original**: the page shrunk until it fits (with no device chosen, as on a PC), at normal size, or one page pixel for each screen pixel.
- **Auto, ☀, ☾**: the page in light or dark mode, to try both themes of your site.
- **Console**: the page's messages and errors; the red number on the tab says how many errors there are.
- **⋯**: open in the browser or in the file's program, show in the folder, copy the address, **Developer tools** (Edge's).

![A web page in the Preview](../media/anteprima-web.png)

## Site passwords
The Preview can remember your passwords, like a browser.
- **Save**: sign in to a site typing user and password; once you are in, “Save the password?” appears above the page with **Save**, **Never for this site** and **✕**. If that user's password has changed you can choose **Update** or **Save separately**.
- **Use**: next time, click the user or password field and the list of your logins for that site appears under it. Pick one (click, or arrows and Enter) and the fields are filled in; pressing “Sign in” is up to you.
- **Manage**: in **Settings → Chat → Tools and workspace → Preview passwords** (or from the menu **⋯ → Saved passwords…**) you can search, copy, edit, delete or add them. **Name** tells two identical logins apart, for example the router `192.168.1.1` of two customers.

Passwords stay only in Windows Credential Manager, on this PC, and are never shown on screen: **Copy password** puts one on the clipboard for 30 seconds. Each is offered only on its own site. The chat can also sign in with a saved password when a page asks for it: it asks you every time with **Allow / Deny**, the password goes straight into the page and the chat never sees it. If instead you write the user and password in the conversation, it uses them on its own to sign in to the open site, without asking you. It asks only if the same password is needed on another site you have not named. After two refusals it stops and tells you. If there are several for that site, it picks the right one or asks you which. Popup windows and frames of another site are not covered. To stop using it, turn off **Save and suggest**.

## The chat uses the Preview
With EasyIsland's tools on, the chat can open a page or a file in the Preview, read its text, take a screenshot, read the console errors and try it at phone size or in dark mode. So after changing your site it checks by itself that it works before telling you.

The chat sees the page the way screen readers read it: headings, texts, buttons and fields, each with its own reference. So it clicks exactly the right element, even when two buttons have the same text, it can wait for a page to finish loading and it sees the failed network requests. When the Preview is open, the chat knows by itself what is in it: you do not need to tell it.

It can also **click**, **type**, press keys (Enter, Esc, arrows), scroll, hover over menus, pick in drop-downs and drag, as you would. Every time it asks **Allow / Deny** in EasyIsland; with **Always** it no longer asks **on that site**, until the end of the conversation. It never types passwords or payment details and **never clicks** “Add to cart”, “Buy”, “Order” or “Pay”, not even with Always: those are yours.

The chat **does not open the Preview by itself**: when it is closed, the pages it needs load behind, without a window, and the chat works on them anyway. To watch, open the Preview and you find its tabs (loaded again). Pages behind that the chat has not used for 10 minutes close by themselves.

After each click it goes on as soon as the page is still, with no needless pauses, and if a button has not appeared yet it waits a moment for it. It fills in a form all at once, then reads the fields back: it sends it only if they are right.

It clicks like a person: when the button is covered by something (a cookie notice, a window), hidden or disabled, the click is not made and the chat knows what covers it. It also reads the parts of a page that come from another site (a map, a payment form, a panel inside the page).

When a site asks for a confirmation (“Delete?”, “Leave the page?”), it appears as in a browser, in a window over the Anteprima with **OK** and **Cancel**: you decide, never the chat. With the Anteprima closed, or when the site asks you to type a value, the question comes as a card (above the chat's field, if it is open); with no answer in two minutes it is Cancel. The site's plain alerts are closed with OK and the chat reads them.

It can put **files** in a page's “Choose file” field (from the Tray or files you name): it asks every time, even with Always, and never touches key and password files. Sending them is still a click on the page's button.

To save tokens, the chat reads only what it needs: it looks for the words it wants in the page, reads the products already in the page (name, code, price, photos) or the data the site receives, and takes several steps at once (“open, type, Enter, wait, read”). It uses screenshots only to check how things look.

## Your Chrome
For sites where you are already signed in (web management programs, portals with a login, mail) the chat can use **your Chrome**, with your sign-ins, instead of the Preview. It is off by default: turn it on in **Settings → Chat → Tools and workspace → This PC's Chrome**.
1. Press **Install the extension**: Chrome opens Microsoft's «Playwright Extension» page on the Chrome Web Store; press **Add to Chrome**.
2. Turn on **Use my Chrome** and press **Test the connection**: Chrome shows a page where you approve the connection and choose which tabs to give the chat (none is fine too).
3. Optional: **Where is the code** opens the extension's page with its code; copy it and paste it in the **Code** field. Chrome then stops asking for approval, but the chat can use all of your Chrome. The code stays in Windows Credential Manager.

Then just ask, for example "open the management program in my Chrome and tell me today's orders". The chat opens its tabs **behind the one you are looking at**, reads without asking, and every click or typing asks **Allow / Deny** for that site, as in the Preview. It never buys, and cookies, permissions and downloads are blocked by the extension itself. EasyIsland talks to the extension only on this PC. On each tab the chat uses, Chrome may show a bar saying the browser is being controlled.

## Suppliers' portals and quotes
You can teach the chat your suppliers' portals: open the portal in the Preview and ask “learn to search this portal”. The chat runs a test search, shows you what it found (code, price, photos) and you correct it (“the right price is the net one”, “prices include VAT”). The **recipe** stays in your data, not in the program: you see it in **Settings → Chat → Portals**, where you can delete it or export it for another EasyIsland.

Then just say “search U7-Pro in the portals”: each portal opens in a tab behind the one you are looking at and the products come in a table with date and time, without the chat reading the pages. If a portal asks for a login, the chat can sign in with the **Devolutions Cloud** entry written in the recipe: user and password go straight into the page, the chat does not see them, and it always asks first. If a portal changes and finds nothing any more, the chat tells you and you teach it again.

Product photos go to the **Tray** and the quote is made from your Word template: give the supplier's cost and the markup, and EasyIsland works out prices, VAT (also taken out of prices that include it) and totals.

## Shortcuts
| Keys | What it does |
|---|---|
| Ctrl+L | Goes to the address bar |
| Ctrl+R or F5 | Reload |
| Ctrl+T | New tab |
| Ctrl+W | Closes the tab |
| Ctrl+Tab | Next tab |
| Alt+← / Alt+→ | Back / forward |

The shortcuts work with the cursor inside the page too.

## Tabs of each conversation
Each chat conversation has its own tabs, like a Claude Desktop session: switching to another conversation, the Preview shows that one's tabs, and coming back you find yours as they were. If the chat works in a conversation you are not looking at, the pages it opens stay there and do not change the one in front of you. Closing a conversation closes its tabs too.

## Paused tabs
A tab you have not looked at for 5 minutes is **paused**: the page stays as it was, but uses no processor and frees memory. Its name looks lighter. When you open it, it carries on where it was; if the chat uses it, it wakes it up by itself. A page playing sound is never paused.

Once the window is closed nothing keeps running, except the pages the chat is using behind (they close after 10 minutes unused); the tabs come back the same the next time.
