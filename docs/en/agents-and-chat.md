# Agents, hooks and chat

English version of [agenti.md](../agenti.md) and [chat.md](../chat.md). Where they
disagree, the Italian files are the reference.

## The relay (`hook/`)
- `easyisland-hook.exe` receives Claude Code's hooks and passes them to the app over a
  named pipe that only the user who started the app can open. If the app does not
  answer within the timeout, it exits with 0: **an agent is never blocked.** The
  decision timeout is 108 s (`DECISION_TIMEOUT` in `pipe.rs`).
- Other subcommands: `notify …` (a message from any script), `type <pid>` (writes the
  "Continue" text into a session's console), `statusline` (Claude Code's status line,
  forwarding only the plan limits, then running the user's previous status line),
  `mcp` (EasyIsland's tools as an MCP server).
- **"Always"**: first the rule Claude Code proposes; if it proposes none, a
  **session** rule on what is being approved (the exact command, a `WebFetch` domain,
  all file edits, or the tool by name). Never for questions, plans or multi-line
  commands.
- The relay truncates every string to 2,000 characters and drops `tool_response` and
  `transcript_path`; what is needed whole (the diff of changes, the last message, test
  results) is computed in the relay first (`hook/src/diff.rs`, `testrun.rs`).

## Other agents
- `easyisland-hook <Event> --agent codex|cursor|copilot|opencode|antigravity`
  (`hook/src/agents.rs`) translates their events into Claude Code's shape.
- Hooks are installed by `src-tauri/src/hooks.rs`, always with a dated backup, a diff
  and the user's confirmation, into each agent's own file (`~/.claude/settings.json`,
  `~/.codex/hooks.json`, `~/.cursor/hooks.json`,
  `~/.copilot/hooks/easyisland.json`, Antigravity's `~/.gemini/config/hooks.json`).
  Gemini CLI was dropped (Dec 2026, replaced by Antigravity): the relay exits at once for `--agent gemini`.
- **Cursor and Copilot are observe-only:** never permission hooks, because there an
  unreadable answer or an error blocks the tool.
- **opencode 2:** `src-tauri/src/opencode_agent.rs` follows opencode's background
  service (address from `opencode service status`, password kept in memory only),
  translates its events, and answers permissions and questions from the island. Off by
  default (`opencodeWatch`). **opencode 1.x** gets a plugin instead
  (`~/.config/opencode/plugins/easyisland.js`, source in
  `src-tauri/src/opencode-plugin.js`).

## In the island
- Sessions become `AgentTask`s (`src/island/hooks.ts`). Claude Code shows up only when
  its hooks are installed; otherwise opencode if it is followed.
- After `Stop` a session is "finished" and, 5 s later, at rest. If `Stop` never comes
  the character returns to its colour after Claude Code's idle notification or 5
  minutes without events; a pending permission keeps its colour.
- At the end of an answer, if the session's app is in the foreground there is no sound
  or card; otherwise the island opens on the "finished" card, with the last message in
  markdown and **Continue** (the text goes into the session's terminal, VS Code
  extension or opencode service).
- **Ask this session** questions a read-only fork of a Claude Code session
  (`claude -p --resume <id> --fork-session`, read tools only); the real session is
  untouched.
- A permission card can be folded with **Later** or Esc; the request keeps waiting up
  to the relay's limit and the card shows the time left.
- **Weekly and daily recaps** (`recap.rs`, `daily.rs`) keep only counts, the agent's
  id and the project folder's name, never commands or content.
- **EasyIsland's tools in Claude Code**: `claude mcp add --scope user easyisland …`,
  run only after the user confirms and after a dated copy of `~/.claude.json`.

## Chat engines
- The default engine is `settings.chatEngine`; the menu in the chat picks one for the
  current conversation only. Engines: Claude through Claude Code (`claude_cli.rs`,
  the user's subscription), Anthropic's API (`claude.rs`), OpenRouter, OpenAI, Gemini,
  Ollama and LM Studio (`openai.rs`, OpenAI-compatible streaming, no tools), opencode
  (`opencode.rs`).
- One turn is `chat_turn` in `lib.rs`: `chat_send` uses it for the island, `telegram.rs`
  for its own conversation. The streamed text goes to a callback, not straight to the
  island.
- **Telegram** (`telegram.rs`): the chat in a Telegram chat through the user's own bot
  (BotFather token in Credential Manager), long polling only, one chat linked with a
  6-digit code. Engine and model chosen there (`/motore`, `/modello`) apply to that
  conversation only. In terminal mode every permission is an Allow / Deny message with
  buttons in Telegram (`EASYISLAND_CHANNEL=telegram` for Claude Code's hook,
  `Options::telegram` for opencode). Messages sent while the app was closed are dropped.
  Telegram's own "Automatica" (`/automatica` or the settings, `telegramAuto`) answers
  every permission yes at once, except deleting (`asks_anyway` in `telegram.rs`).
- **Settings from the agents** (`agent_settings.rs`): `get_settings` (read-only) and
  `set_setting` (Allow / Deny) cover only the entries in `ENTRIES`: chat engine and models,
  integrations on/off, the island's look and behaviour, recaps. Never secrets, tools,
  terminal mode, connectors or Telegram's "Automatica".
- **EasyIsland's tools for opencode too**: with `agentTools` on, the private opencode
  server gets `easyisland-hook mcp` as a local MCP server through
  `OPENCODE_CONFIG_CONTENT` (opencode 2 shape: `mcp.servers.<name>` =
  `{type: "local", command: [...]}`); read-only tools are allowed in the session's
  rules, the others ask Allow / Deny. The instructions ride in front of the first message.
- **Work folder** (`workdir.rs`, `settings.chatFolder`): one folder of the PC browsed in
  "Files and screen", by the chat (`list_work_folder`, `move_to_work_folder`, readable
  without asking) and from Telegram (`/cartella`). Every path is checked to stay inside
  it; deleting goes to the Recycle Bin and only from the user's click.
- **History**: `chats.json` in `%LOCALAPPDATA%\EasyIsland`, up to 100 conversations,
  without the bytes of attached files, with passwords masked (`redact.rs`). Nothing leaves the PC.
  A question is saved as soon as it is sent. With Claude Code each conversation keeps its
  session id: reopened, it resumes that session (as Claude Desktop does), and Edit,
  Regenerate and Branch resume it at that answer (`--resume-session-at`, `--fork-session`).
  Sessions started in the terminal or Claude Desktop show at the bottom and can be taken in.
- **opencode as an engine:** a private `opencode serve` on a free port with a random
  password and `EASYISLAND_INTERNAL`, stopped after 10 minutes without messages. One
  session per chat, with rules: `*` = ask, reading and searching allowed, `.env` and
  `question` denied. Permissions go to the island's card; no answer means reject.
  opencode 2 events used: `session.text.delta`, `session.tool.*`, `permission.asked`
  (`action`, `resources`, `save`); the answer is
  `POST /api/session/{id}/permission/{rid}/reply` with `{"decision"}`.
- **Connectors (MCP)**: with the subscription, the MCP servers configured in Claude
  Code (and those of enabled plugins) can be chosen; by default every call
  asks Allow / Deny in the island.

## Terminal mode (`chatTerminal`, `chatFolder`)
The chat can do what Claude Code or opencode do in a terminal, in a folder the user
chooses.
- **Claude Code**: no tool restrictions, the user's MCP servers, plugins, `CLAUDE.md`,
  skills, permission rules and hooks; every permission question goes to the island.
- **opencode**: the session works in the chosen folder; "Always" applies to whatever
  rule opencode proposes.
- **Other engines** have no tools of their own: in terminal mode they run through
  opencode with the same provider and model. Their API keys go from Credential
  Manager into the private server's environment only — never on disk.
- **Claude Code like Claude Desktop** (1.0.34): modes Allow / Deny, Accept edits, Plan and
  Automatic on one button; "Always" kept for the session; Claude Code's slash commands in the
  "/" menu; model and fast mode per conversation; each step's output and sub-agents' steps;
  the task list; messages written mid-turn join the turn; ⟲ Files restore points on disk
  (`checkpoints.rs`); separate copy (git worktree); pull request and checks with `gh`;
  comments on the lines of «Changes»; `chat_start` for separate work; a PowerShell terminal
  of the user's (`terminal.rs`); `/compatta` and the context ring. Details in `docs/chat.md`.
- **⚡ Automatic** (chat header button, terminal mode only, for the current
  conversation only):
  - **Claude Code:** `--permission-mode auto`: Claude Code's own check approves normal
    actions and blocks risky ones.
  - **opencode and the other engines:** answered "once" without a card when `auto_ok`
    allows it: file edits, the web, commands that are not delicate, and connector
    (MCP) tools that do not delete or send. Still on the card: delicate commands
    (`delicate()`: deleting, `git push`/`reset --hard`, installing, the registry,
    services, network, processes, code from a string or the web, `$(…)` and
    backticks), folders outside the working one, and connector tools whose name says
    they delete, archive, send, post, message or share (`mcp_delicate()`).
  - `bypassPermissions` is excluded: it would accept everything with no check.

## Claude using the PC
- `easyisland-hook mcp` (`hook/src/mcp.rs`) is a stdio MCP server with EasyIsland's
  tools; each call goes to the app over the named pipe and is run by
  `src-tauri/src/agent.rs`. Only read-only tools are pre-allowed; everything else asks
  Allow / Deny.
- **Never** add to this server a tool that runs arbitrary commands on this PC, sends
  email or deletes. Exceptions chosen by the maintainer: `notion_delete_row` (after a
  yes in the chat) and `remote_run`, which runs commands only on the remote PC opened in
  "Accesso remoto" (WinRM or SSH, nothing remembered) and linked to the chat, each one
  with Allow / Deny. The only way to run something on this PC is `run_quick_action`,
  i.e. an action the user created. Real commands are run only by terminal mode, with
  Allow / Deny.

## Antigravity (Google)

- **Agent:** hooks in `~/.gemini/config/hooks.json` (an `"easyisland"` group of its own;
  CLI, IDE and app share it). `hook/src/agents.rs` turns its camelCase payloads into
  Claude Code's; `run_command`, `call_mcp_tool` and `ask_permission` ask Allow / Deny in
  the island. The relay always prints an answer Antigravity accepts: with no answer it
  is `allow`, so Antigravity's own policy decides and the agent never waits on us.
- **Chat engine** (`antigravity.rs`): `agy -p … --output-format stream-json`, the
  conversation resumed with `--conversation`. Permissions come through the same hooks
  (`EASYISLAND_AGY_CHAT`). Install: `irm https://antigravity.google/cli/install.ps1 | iex`,
  then `agy` to sign in with Google.
- **EasyIsland's tools in Antigravity:** Settings → Chat → Antigravity adds the
  `easyisland` MCP server with `agy mcp add` (a dated copy of
  `~/.gemini/config/mcp_config.json` first, then a click on Confirm). Read-only tools are
  approved by the relay without asking.

## Notion for every engine

`notion_tools.rs` gives every engine with tools EasyIsland's own Notion connection:
`notion_search`, `notion_read`, `notion_query`, `notion_add_row`, `notion_update_row`, `notion_delete_row` (moves the row to Notion's trash, only after the user says yes in the chat).
The database is found in the local map (`notion_map.rs`) and every value is checked
against its properties before writing, so a row cannot end up outside its database.
Reading runs freely; adding and changing ask Allow / Deny; nothing deletes.
The Anthropic API engine (`claude.rs`) gets the same tools too: the list lives in
`hook/src/tool_list.rs`, shared by the relay and the app, and the app runs the
`tool_use` loop itself. The OpenAI-compatible engines still have no tools.

## Second opinion (`second.rs`)

Under the last answer, in the island and on Telegram, "⇄ Second opinion" lets another
engine review the last question and answer: one turn of its own, without EasyIsland's
tools, stoppable. Its text is shown as its own message and goes in front of the next
question to the main engine. No automatic dialogue between engines.

## Several engines in one conversation (`team.rs`, `chat-panes.ts`, 15 December 2026)
"+ Engine" adds another engine in a pane of its own (up to 4): a whole conversation with its
own steps, permissions and Stop, in the same folder, told what the others did. The file one is
changing is refused to the others while it works (not shell commands). In Terminal mode the
first engine may call another by itself (`team_call`, `team_wait`); which ones is a setting.

## Chat comfort and memory (`memory.rs`, 21 October 2026)
- Conversations bar on the left (Ctrl+B), its right edge dragged to widen it; several conversations open at once, each with its own engine and Stop. **In a window** (`src/island/popout.ts`): the chat or an integration's card dragged out of the island, or its arrow button, becomes a normal window the island draws into (`window.open` of a blank page, `popout_window` in `lib.rs`); the docked Preview follows the chat there.
- Multi-line field (Enter sends, Shift+Enter new line, the draft survives a restart), ↑ recalls the last question, Ctrl+V or a drop adds a file to a conversation going on, Copy / Edit / ↻ Regenerate under the messages (`chat_rewind`), `/` commands (also every quick action), history search and 📌, Markdown export to the Tray, per-profile Instructions, `/riprendi` on Telegram.
- Memory in `%APPDATA%\EasyIsland\memoria`: `MEMORIA.md` (short notes, in front of each new conversation, at most 4,000 characters) and `diario/YYYY-MM.md` (one line per answered question, written by the app with no tokens). The chat reads more with `memory_search` and saves with `memory_note`; `/ricorda` saves without a model. Off together with the history.
- Second brain (`brain.rs`): linked pages in `memoria/pagine` (`[[Title]]`, `- relation: [[Other]]`), versioned writes refused if the file changed since it was read, a `da-leggere` inbox the agent turns into pages (sources moved to `fonti`), a check that proposes fixes and only archives, never deletes. The Memory window (Settings → Chat → Memory → Map, or the three-node button in the island's header; `src/memory/`) draws it as a graph, mind map, concept map and timeline on Canvas 2D. With Claude Code's notes its bar picks This PC, Claude Code or All (`memory_graph` with `source`).
- Ideas from other chat apps (22 October 2026): an `@` menu (clipboard, a window's picture, a Tray file), saved prompts with `{{fields}}` (Tab goes to the next), ⑂ branch from an answer, Assistants (engine + instructions, picked with `/name`), 🎤 dictation (Telegram's voice service, or Windows' Win+H).

## Tasks (`tasks.rs`)
- A task is a goal EasyIsland carries on by itself: the chat's engine makes a plan (`task_plan`), marks its steps (`task_step`), asks the user when it needs to (`task_ask`, the island's question card) and closes it with a result (`task_done`). One at a time, in turns of `chat_turn` with `Channel::Task`, within the turns and minutes allowed in Settings → Tasks.
- Files in `%APPDATA%\EasyIsland\compiti` (`<id>.json` and a readable `<id>.md` log). They start now, at a time, every day or on weekdays; from Settings → Tasks, `/compito` in the chat and on Telegram, `task_create` from the chat, or the automations' "Start a task" step.
- On the island a task is a session of the "Compiti" agent in the Overview. Same tools and permissions as the chat: sending, deleting and approving always need a click.
- Each task has its own engine and model, and helper engines: the leading engine can hand a piece of the work to one of them with `task_delegate` (a separate turn, same tools and permissions).

## Skills (`skills.rs`)
- Procedures the user writes once, as .md files in `%APPDATA%\EasyIsland\abilita` (header: name, description, preferred engine, tools; then the instructions). Their names and descriptions go in front of a new conversation; the engine reads one with `skill_read` when it fits. `skill_save` creates one from the chat (with Allow / Deny). Each skill is also a `/command` in the chat. Settings → Tasks → Skills.

## Heartbeat
- One task with `heartbeat: true` runs every N minutes (Settings → Tasks → Heartbeat). Its goal gets the "- " lines of `%APPDATA%\EasyIsland\BATTITO.md`; with no lines it is skipped without calling any engine. With nothing to report the engine closes it with `task_done` and `quiet: true`: no card, no message.
- Tasks also repeat every N minutes (`every:N`, from 15) or every week (`weekly:D:HH:MM`), and at the end of a task the engine may offer to save the procedure as a skill (`skill_save`, with Allow / Deny).

## Tasks on Telegram, memory digest
- While a task works, its permissions are asked on the island and, when Telegram is linked, also there (never "Automatica"); the first answer wins and the other request goes away. A task's question goes to Telegram too, with a button per option or `/rispondi …`. Skills work as `/name …` commands on Telegram.
- Memory digest (Settings → Tasks): every evening at 22:30 a task rereads today's chat diary and suggests at most 5 things to remember; only the approved ones go into `MEMORIA.md`. With an empty diary it does not run.

## Personal integrations (`custom.rs`)
- Ask the chat "create an integration for quotes…": it writes a description, never code — fields (text, numbers, money, dates, check boxes, choices, table rows, computed values), a Markdown document template and actions (save, document, copy, ask the chat, link, quick action, Notion). The island draws it with its form and saved records. `custom_create` / `custom_update` ask Allow / Deny with the description as the preview. Settings → Integrations → Made by you.
- They can also call the user's services (`http` actions, only to the hosts written in the approved description, keys kept in the Credential Manager as `{{secret:name}}` and read by Rust only), show data read every N minutes from a service with alerts (`sources`), use real formulas (`src/core/expr.ts`: conditions, text, dates, sums over rows — never eval), start a task, show a notice, chain actions, and take a file from the Tray. The chat and tasks use them through `custom_fetch` and `custom_call`. No incoming webhooks (no open port), by design; the only action holding code is `script`, shown and confirmed at every press, its record data in a JSON file (`EASYISLAND_SCHEDA`), never in its text.
