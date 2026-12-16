# Remote support
> section: Connecting services
> summary: Remote access with WinRM and SSH to work on a client's PC with the chat, and Remote Desktop Manager.

## Remote access
A **temporary** connection to a client's PC, Windows or Linux, for the chat to work on it.

### Connecting
In the **Remote access** tab: **WinRM** or **SSH**, address, port, user, password; for WinRM also "HTTPS (5986)" and "Add to TrustedHosts". A **step-by-step guide** explains how to prepare the client's PC. **Start connection** tests the connection.

- The **password** stays only in EasyIsland's memory while the connection is open; the field is cleared right away. Nothing is saved.
- **WinRM** uses Windows PowerShell; **SSH** Windows' `ssh.exe` (OpenSSH).

### With the chat
With a connection open, **🔌** and the PC's name appear in the chat header (also **Link to the chat** in the tab). From there the chat runs **commands on the client's PC**, one at a time (PowerShell on Windows, sh on Linux), **each with Allow / Deny** and the full command in the chat. Examples: "why won't the spooler start?", "how much space is on the disks?", "check the latest errors in the event log".

### Closing
**Close connection**: the chat is unlinked, the password forgotten, the address removed from TrustedHosts (with Windows' confirmation), WinRM turned off again if it was.

Common errors (TrustedHosts, access denied, PC not answering, connection refused, old OpenSSH) become clear messages saying what to do.

## Remote Desktop Manager
If you use Devolutions' **Remote Desktop Manager**, the integration brings it into EasyIsland. **RDM stays the program that connects**: EasyIsland finds the connection and asks RDM to open, edit or search it. It never reads a password.
- **Connection list** from the official `Devolutions.PowerShell` module (needs PowerShell 7.2 or later): the same data source as RDM, **Devolutions Server** and **Hub** with the user's vaults too. It's kept **encrypted** on the PC for offline use and refreshed with **Sync**.
- **Search** by name, folder or host, from the tab and EasyIsland's top field; a click opens the session in RDM.
- **Without the module**: search opens inside RDM, and you can connect to an address without saving it (RDP or SSH).
- In Settings you see the state of RDM, PowerShell 7 and the module, with the commands to copy to install them (EasyIsland never runs them).
- **In the chat**: “find Rossi's server” finds connections, folders and credentials (never passwords); “open it” asks **Allow / Deny** before opening the connection in RDM.

### Devolutions Cloud
If your entries live in a **Devolutions Cloud** (or Hub) vault that RDM's module cannot see, connect EasyIsland with an **Application identity**:
1. In Devolutions Cloud: **Administration → Application identities → Add** (one name per PC, e.g. “EasyIsland-work-PC”). Leave *Is enabled*, do not tick *Is administrator*. For the personal vault tick **Can access user vaults**; for a shared vault give the identity permissions on it.
2. Copy **Application Key** and **Application Secret** (the Secret is shown only once).
3. In **Settings → Remote Desktop Manager** choose “Devolutions Cloud: Used”, paste the workspace address (the one in the browser's address bar), Key and Secret, press **Test**, then **Sync**.

From then on the RDM tab shows **only Devolutions Cloud** (no longer the list read with the module): the search on top, below it the vaults' folders with connections, credentials and password lists, scrolling inside the tab.
- **Click an entry**: below the list (or beside it, when the tab is wide) appears everything about it: type, folder, host or address, **user**, domain, **password**, description, the rows of a password list. The password is hidden: **👁** shows it for 30 seconds, **Copy** puts it on the clipboard.
- **Every type of entry** has its own name and icon: connections (RDP, SSH, Web, VPN, iDRAC, VMware…), credentials, **OTP**, access codes, password lists, **secure notes**, email accounts, IT assets, documents. Above the entries, the filters **All · Connections · Credentials · OTP · Lists · Notes and info** show one type only; the search also understands words like "otp", "nota" or "ssh" ("otp rossi").
- **OTP**: opening the entry shows **the current code** with a bar of the seconds left, renewed by itself while the entry is open. **Copy** (or **Alt+P**) puts it on the private clipboard, emptied when it expires. Devolutions computes the code: the secret never goes through EasyIsland.
- **Secure notes, email passwords, card numbers and licences** are hidden like passwords: **👁** shows them for 30 seconds, **Copy** puts them on the private clipboard. The entry's other data (account, service, file…) is shown and copied with a click.
- **Copy password** puts it on the **clipboard**, out of the Windows history and EasyIsland's Clipboard, and **empties it after 30 seconds** (unless you copied something else meanwhile). The password never shows on screen or in the chat.
- **+ New entry** creates an entry of any type in the open folder: **credential**, **password list** (joins the folder's credentials), **OTP** (press **Read QR code** with the site's QR code on screen, even behind EasyIsland, or copied with Win+Shift+S; or paste the secret key the site shows under the QR code), **access code**, **secure note**, **email account**, **Wi-Fi**, **IT asset**, **RDP**, **SSH** and **website** connections (with their own user and password or a credential of the folder). Types are grouped into Credentials, Information and Connections; in the form **Generate** creates a strong password, the name is filled from the address if left empty and **Enter** goes to the preview. First a **preview**, then **Confirm and create**; EasyIsland reads the entry back and tells you whether data and secret match (for an OTP it computes a test code). It never deletes anything.
- **Edit** (in an entry's details) opens the same form with the current data: change name, address, user, description and also the **password** (or the OTP key, the code, the note's text). Leave the password empty and it stays as it was. The preview shows what changes (before → after), then **Confirm and save**; EasyIsland reads the entry back and checks it. For password lists and other types only name and description.
- **Delete** (in an entry's details) removes it from the vault. First you see what happens: if other connections sign in with it, EasyIsland names them; then **Confirm and delete**. It applies to everyone using that vault and cannot be undone from EasyIsland. Folders and entries that hold others are not deleted from here. The chat cannot delete entries.
- **Customer**: tie a Zammad or 3CX customer to their folder. From the RDM button of a ticket or a call of that customer, the tab opens right there.

**From the chat** you can do the same: “which credentials are in Rossi's folder?”, “details of the Password List”, “join the passwords of the Server folder into a Password List” (first the preview, then **Allow**), “create the Firewall credential in CLIENTE, user admin”. Also “add the Microsoft OTP for admin in CLIENTE” or “create the SSH connection to the router 192.168.1.1”. For a password, an OTP key or a code the **Windows credentials window** opens: you type it twice and it goes straight into the vault, never through the chat. Secure notes are created only from the card. Passwords, keys and codes never reach the chat engine.

The keys are in the Windows Credential Manager; the list of entries (no passwords) is encrypted for your user on this PC. Use a different identity per PC: regenerating the Secret disconnects the other.
