# AI engines
> section: Artificial intelligence
> summary: Which engine to choose, how to set it up and what each one can do.

In **Settings → Chat and AI engines** every engine has its own **card**: whether it is ready or what is missing (key, model, sign-in), how it is paid, what it can do and the chosen model. A click on a card opens that engine's key, model and options below; **Use as default** makes it the chat's engine (the card gets the green **Default** label). From the model name at the top right of the chat you pick another one just for that conversation: the menu shows only the engines that are ready.

## Comparison
| Engine | Cost | EasyIsland's tools | Notes |
|---|---|---|---|
| **Claude subscription** (through Claude Code) | Your Pro/Max plan | Yes | The default. Web search, MCP connectors, terminal mode |
| **Anthropic API key** | Pay as you go | Yes | Web search and EasyIsland's tools |
| **opencode** | Free (Zen) or the provider's | Yes | Free, local or connected providers' models, with commands and files |
| **Antigravity** (Google) | Your Google account | Yes | With its own tools |
| **Server (easymemory)** | Your subscription, on the group's server | No: the server's (memory, web) | Works with the PC off too, with tasks and Telegram |
| **OpenRouter** | Pay as you go | With terminal mode (internal) | One key for hundreds of models |
| **OpenAI** | Pay as you go | With terminal mode | |
| **Gemini** (Google AI Studio) | Pay as you go / free | With terminal mode | |
| **Model on this PC** | Free, inside EasyIsland | With terminal mode (needs the graphics card) | Nothing leaves the PC, nothing to install |
| **Ollama**, **LM Studio** | Free, on your PC | With terminal mode (internal) | Nothing leaves the network |

## Claude subscription
EasyIsland uses **Claude Code installed on the PC** (hidden, no windows) with your Pro or Max plan: no key and no extra cost, but questions count towards the plan's limits. Claude Code stays on between messages, so answers start quickly.

> **Important:** you need **Claude Code on the command line**, signed in. The Claude desktop app alone is not enough (its Claude Code uses the app's sign-in, which other programs can't use). Once:
>
> 1. in PowerShell: `irm https://claude.ai/install.ps1 | iex`
> 2. close and reopen PowerShell, type `claude` and sign in with your account;
> 3. in Settings → Chat press **Check again**: the dot turns green.

Without terminal mode, Claude Code works in an empty folder with only web search, reading web pages and reading the files you drop, plus EasyIsland's tools and the connectors you choose.

### MCP connectors
**Settings → Chat → Connectors** (subscription only): the chat can use the MCP servers you configured in Claude Code for your user (`claude mcp add --scope user …`) and those of active Claude Code plugins, choosing which. With "ask for confirmation" (default) every operation appears in the chat, under its last step, with **Allow / Deny**; turn it off only for read-only connectors. EasyIsland reads only the servers' names, never their configuration. claude.ai connectors are not available this way.

## API keys
For Anthropic, OpenRouter, OpenAI and Gemini: the key goes in its field and ends up in the **Windows Credential Manager**. The model is picked from the list with **Load models** (with the price, when the provider gives it). The answer appears as it arrives; the reasoning of models that show it stays hidden.

## opencode
You need **opencode 2** on the PC. EasyIsland starts a private opencode server only while you chat and stops it after 10 minutes. The model is written as `provider/model` (**Load models**); provider keys stay in opencode (`opencode auth login`). The model can run commands, read and modify files and search the web: every command, change or web access asks **Allow / Deny** (**Always** only for read-only commands); no answer means no.

> **Warning:** with free online models your data may be used to train the model: no client data. For that, use a local model.

## Antigravity
Install the CLI with `irm https://antigravity.google/cli/install.ps1 | iex`, then type `agy` and sign in with Google. With Antigravity's hooks installed, its commands ask Allow / Deny in EasyIsland.

As with Claude, the engine menu picks the **model** (those of your Antigravity account) and the **effort** for that conversation, apart as for Claude: each model is listed once and **Effort** shows only the levels that model has (the effort is separate from Claude's); the mode button goes from **Manual** to **Accept edits**, **Plan** and **Automatic** (like its Turbo mode: no questions about commands; for now Antigravity's own automatic mode is off, so this needs its hooks, Settings → Coding agents → Antigravity). In **Plan** Antigravity prepares the plan and shows it in a card: **Go ahead** to let it work, **Keep planning** to change it.

## Server (easymemory)
If EasyIsland is linked to easymemory (Settings → Sharing), the chat can send questions to the **agent on the group's server**: it works with **your** account (Claude Code, Codex or Antigravity, linked once in the easymemory panel → **Agent**), reads all your personal memory and the shared one, and searches the web. It does not see the PC's files and programs: small text attachments come with the question, the others do not.

**Continue on the server**: a conversation begun with another engine (Claude Code on the PC, for instance) moves to the server's agent from the engine menu → **☁ Continue on the server**. A copy opens on the Server engine, starting from everything said so far; with Claude Code the server resumes its session, files read and steps included. You go on from there, from the panel (**Open in the panel**) or from your phone, even with the PC off; the original stays as it was. The server does not see the PC's files.

In the panel, page **Agent**, you find the same conversations and also:
- **Tasks**: instructions the agent runs by itself at a fixed time or every few hours, also with the PC off; you create them there or by asking in chat ("every Monday at 8 check…").
- **Services**: the APIs you use (tickets, monitoring, automations), with their key encrypted on the server. The agent reads them when you ask; it writes only where you turned on "Allow writes" for that service, and never deletes.
- **Alerts**: a service checked every few minutes; when the value you pick changes you get a Telegram message, or the agent reads the news and does what you wrote ("tell me when a new ticket arrives and whether it is urgent").
- **Your PC**: when needed, the agent can ask to use an EasyIsland tool on your PC while it is on (PC status, programs, documents, quick actions…). The island shows **Agent on the server** with **Allow** and **Deny**: nothing happens without the click. For reads only you can pick **Allow reads for an hour**.
- **Mode, effort and model**: as in the PC's chat. The mode button (Manual, Accept edits, Plan, Automatic) and the engine menu (engine on the server, effort, model) work here and in the panel too. In **Plan** the agent prepares the plan and waits for **Proceed**.
- **Commands on the server**: with Claude Code the agent can run commands in the conversation's folder on the server, each only after your yes (in the panel, in the island or answering "yes" on Telegram).
- **Telegram**: a bot of your own, for the server only (made with @BotFather), that answers from the phone and sends you the tasks' results. It is not EasyIsland's bot on the PC, which stays as it is.

## Model on this PC
An AI model that runs **inside EasyIsland**, with nothing to install and nothing leaving the PC. In the **Model on this PC** card:
- at the top EasyIsland tells you which **graphics card** you have and how much memory it has; the model that suits your PC is labelled **Recommended for this PC**, and the ones too big or slow say so;
- **Download** gets the model (and, the first time, the llama.cpp engine, 37 MB); every file is checked before use. You can also use a **GGUF** file you already have;
- if the PC has an AI processor (AMD **NPU**, Ryzen AI 300 and 400) there is also **Qwen 3.5 4B (NPU)**: it reads long texts much faster than the integrated graphics card and uses little power. The first time it also downloads its engine, [FastFlowLM](https://github.com/ROCm/FastFlowLM) (67 MB); if the NPU driver is old, EasyIsland says so;
- **Test the speed** tells how many tokens per second it writes and whether it works on the graphics card (from 15 up the chat flows);
- **Graphics card**: on, the model works on the card (NVIDIA, AMD or Intel); off, only on the processor;
- **Answers from the memory**: when EasyIsland answers from the memory, the model writes the answer from the lines found; the lines stay under it, and if the model names something that is not there only the lines show.

The model starts when needed and stops by itself after 5 minutes with no questions, freeing memory and graphics card. The one on the NPU takes about half a minute to start, so it stays on for 15 minutes. With **terminal mode** it runs commands and modifies files on its own, after your permission and with no external programs, when it runs on the graphics card or the NPU.

## Ollama and LM Studio
With **terminal mode**, like the Model on this PC and OpenRouter, they use EasyIsland's internal terminal: commands and files after your permission, without opencode. It needs a model that can use tools.
Models on your PC or another one on the network: no key, just the address (empty = the default one).

## Several engines together
- **Second opinion** under every answer: another engine acts as reviewer.
- In **tasks** you choose an engine per task and **helper engines** to delegate parts of the work to (see [Tasks](14-tasks.md)).
- **Skills** can state their preferred engine.
- **Telegram** has its own engine and model, chosen with `/motore` and `/modello`.
