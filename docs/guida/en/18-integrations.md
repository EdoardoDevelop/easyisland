# Integrations
> section: Connecting services
> summary: Every integration, what it shows and what it needs to connect.

**Settings → Integrations** turns them on, one per kind. They appear in the menu and in the **Overview** tiles. Keys, tokens and addresses live in the Windows Credential Manager.

![Settings, Integrations page](../media/settings-integrations.png)

## Managing them
- They're split into groups (**Work and clients**, **Development and services**, **This PC**), with a search and **Active only**.
- Each row: switch, colour, name and state (Off, Active, or **Missing: key** when a credential is needed). A click opens the explanation, fields, options, icon and colour.
- In the menu each integration shows its **logo** or an **emoji**, and a **colour** the character wears when its tab is open.
- **Reorder them by dragging** in the menu or the Overview; **Lock moving** and **Reset order** at the bottom.
- **From the Windows Start menu**: the **EasyIsland** folder in Start holds the chat and every integration that is on, with its icon. A click opens it in a **window of its own**, apart from EasyIsland, even if EasyIsland was not running; integrations you turn on or off appear and disappear by themselves. Turn it off in **Settings → Integrations → Windows Start menu**.
- **Groups in the menu**, like a phone's folders: drag an integration **onto** another (the row lights up) and a group of the two is made; type its name right away and press <kbd>Enter</kbd>. Drag more integrations onto the group to add them, out of it to remove them (or right-click → **Remove from the group**). A click opens or closes the group; it shows a dot when something inside has news. Right-click on the group: **Rename**, **Colour…** (the folder's colour) and **Ungroup**. Also in Settings → Integrations → **Menu groups**. Groups belong to the profile. In the Overview every tile stays in sight, and those in a group have a strip along the bottom in the folder's colour.
- **In a window:** drag the integration out , or press the arrow at the top right of its card, or right-click → **Open in a window**. The card goes into a separate Windows window, updated as in EasyIsland; the menu entry brings the window forward, and the button in the window puts it back in EasyIsland.
- When a check goes from OK to a problem, the entry gets a dot, the character makes a sound and EasyIsland shows up (following the notifications). Checks become three times rarer on battery and stop when paused.

## Work and clients
| Integration | What it does | Needs |
|---|---|---|
| **[3CX](19-3cx.md)** | Phone on the PC, calls, contacts, team, chat, voicemail | 3CX V20 phone system |
| **Zammad** | Two pages, like a helpdesk. **List:** on the left the **search** (number, title, customer) and your views with their counts (assigned to you, unassigned, overdue…); on the right the tickets, in the order you choose, with priority, state, **Overdue**, customer, owner, RDM and messages. **Ticket:** the conversation (customer on the left, you on the right, internal notes in yellow, quoted text folded, images that enlarge, attachments to save), the **title** changes with a click, and below the reply: **Internal note**, **Email to customer** (To, Cc, Subject, **Reply** or **Reply all**; sent only after **Send** in the confirmation window, which shows the email as it is, signature included) or **Phone call**, with Zammad's **Text modules**, **Attach** and the **minutes** of work (<kbd>Ctrl</kbd>+<kbd>Enter</kbd>). The text can be **formatted**: bold, italic, colours, size, lists, links, pasted pictures; what you write stays even if you close. The **signature** is the group's in Zammad or your own in HTML, written or pasted in **Settings → Integrations → Zammad** together with the size and colour of the text (the font is set by whoever runs Zammad). On the right **State** (with “pending until”), **Priority**, **Group** and **Owner** saved together, **Take it**, **Close**, the **customer** (email and phone can be copied), the **tags**, **similar tickets**, the **History** and **Merge…**. **New ticket** at the top: choose or create the customer, title, group, priority and first message. **💡 AI advice** opens the chat with the ticket, the customer and the similar tickets and keeps its answer as the ticket's advice, above the messages: it **updates by itself** when new messages arrive (or with **Update**), older versions stay in the **History**, **Talk about it in the chat** reopens the chat with the advice; **Customer card** and **RDM** on the customer; alert on a new ticket to assign; when a ticket is assigned to you, **Prepare** opens the chat with what the memory knows of the customer, similar tickets and how they were solved, and a draft reply (never sent) | Address and token (`ticket.agent` permission), also from the card: **Connect your Zammad** saves them and tries the connection at once |
| **[Outlook](21-microsoft.md)** | Unread mail, today's and tomorrow's appointments, alert before a meeting | Classic Outlook open, or the Microsoft account |
| **[Teams](21-microsoft.md#teams)** | Meeting controls, Join from the copied link, presence | Teams |
| **[Notion](20-notion.md)** | Tasks with views, notes, pages, mini Notion in EasyIsland, alerts | An internal integration's token |
| **[Telegram](22-telegram.md)** | The chat in your bot, tasks, permissions, files | A bot created with @BotFather |
| **[Remote access](23-remote-support.md)** | Temporary WinRM or SSH connection to a client's PC | Address, user, password (in memory only) |
| **[Remote Desktop Manager](23-remote-support.md#remote-desktop-manager)** | Finds and opens RDM connections; with Devolutions Cloud the vaults' folders with every type of entry (OTP and secure notes too), “Copy password” to the clipboard, new entries of every type (credentials, lists, OTP, notes, connections…), the customer tied to their folder | RDM installed; for the cloud an Application identity |
| **Cal.com** | Bookings | API key |

## Development and services
| Integration | What it does | Needs |
|---|---|---|
| **GitHub** | Repository activity, pull requests | Token |
| **Vercel** | Deployments | Token |
| **Stripe** | Payments | Read-only key |
| **Resend** | Sent emails | API key |
| **n8n** | Workflow executions, errors | Address and API key |
| **Usage** | For each engine, apart: Claude Code (plan limits and tokens), opencode (tokens and cost), OpenRouter (credit, key limit, spending), Antigravity and the others (tokens of the answers given in EasyIsland). At the top, a click moves to the next engine | Claude Code signed in; for OpenRouter its key |

## This PC
| Integration | What it shows |
|---|---|
| **PC status** | System disk space (orange under 10 %, red under 5 %), memory, battery, uptime, restart required. **Copy PC info**: name, user, Windows, model, serial number, IP and MAC ready for a ticket |
| **Security** | Antivirus, signature age, last scan, firewall, threats found |
| **Network** | Wi-Fi or cable, local and public IP, gateway, DNS, every adapter, VPNs, latency; alert if the internet doesn't answer. **Continuous ping** to the gateway or an address. **Change network…**: DHCP or manual IP and DNS per adapter, and the **VLAN ID** on the adapters that have it (0 = none; the adapter restarts and the network drops for a few seconds), with Windows' administrator confirmation |
| **Weather** | The current sky animated, humidity, wind, sunrise and sunset, 12 hours and 7 days, rain alert. Open-Meteo, free and keyless |
| **Clipboard** | History of texts and images, in memory only (see [Files and screen](17-files-and-screen.md#clipboard)) |
| **Media** | What's playing in any app (Spotify, browser…), with cover and controls |

![Network](../media/network.png)
![Weather](../media/meteo.png)
![Media](../media/media.png)

## Your own integrations
Besides these, you can create your own **in plain words in the chat**: forms, dashboards, links to your services' APIs. See [Custom integrations](24-custom-integrations.md). For repeated checks (a site per client, a server per office) there are [Widgets](25-widgets.md).
