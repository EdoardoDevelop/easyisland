// Staged island states for the README screenshots, in the browser preview only:
//   /?scene=overview   (greeting, compact, overview, approval, chat, drop, actions,
//                       threecx, clipboard, media, network, meteo, agenti)
// When the scene has settled the page turns transparent and its title says
// "scene ready"; scripts/screenshots.mjs then captures just the island.

import { fillTemplate, receiveSource, toCsv } from "../src/views/custom";
import { run, scopeOf } from "../src/core/expr";
import { rdmLookFor } from "../src/views/rdm";
import { openClientCard } from "../src/views/clientcard";
import { boardSample } from "../src/views/island-layout";
import { chartSample } from "../src/island/bar";
import type { Island } from "../src/island/island";
import { State, newChatSession, type AppMenuLine, type ChatSessionState, type CustomField } from "../src/core/state";
import { Bridge, type ClientCard } from "../src/core/bridge";
import { demoGraph } from "../src/memory/demo";

/** ?foto=N (1–4): the first question of ?ricca with N photos (the 4th no longer on disk). */
function demoPhotos(): { file?: string; files?: string[] } {
  const n = Math.min(4, Number(new URLSearchParams(location.search).get("foto") ?? 0) || 0);
  if (!n) return {};
  const all = ["C:\\Users\\demo\\Desktop\\quadro-rack.jpg", "C:\\Users\\demo\\Desktop\\schermata-proxmox.png", "C:\\Users\\demo\\Desktop\\etichetta.jpg", "C:\\Users\\demo\\Desktop\\mancante.jpg", "C:\\Users\\demo\\Desktop\\note.txt"];
  const files = [...all.slice(0, n), all[4]];
  return { files };
}
import { handleHook } from "../src/island/hooks";
import { handleIntegration, handleWidget } from "../src/island/integrations";
import { Recap } from "../src/island/recap";
import { Daily } from "../src/island/daily";
import { handleMoment } from "../src/island/moments";
import { setHistoryDemo } from "../src/views/chat";
import * as Notices from "../src/notices/notices";

const CLAUDE = "integration_claude";
const wait = (ms: number) => new Promise((r) => window.setTimeout(r, ms));

const CLIENT_SECTIONS = ["Contatti", "Rete", "Server e VM", "Accessi", "Procedure", "Note"];

function mockClients() {
  const store = new Map<string, ClientCard>([
    ["farmacia falchi", {
      title: "Farmacia Falchi",
      summary: "Farmacia in centro · firewall FortiGate 60F · 4 VM Proxmox",
      aliases: ["FARMACIA FALCHI", "Falchi S.r.l."],
      client: true,
      intro: "Farmacia aperta lun–sab 08:30–19:30, referente IT Anna Bianchi.",
      sections: [
        { name: "Contatti", text: "- Anna Bianchi · anna.bianchi@falchi.example.it · +39 02 9845 1120\n- Banco Farmacia · 051 445566" },
        { name: "Rete", text: "- LAN 192.168.10.0/24 · Gateway 192.168.10.1\n- Firewall [[FortiGate 60F]] · Fibra TIM statica 203.0.113.57\n- VPN SSL + L2TP su porta 443" },
        { name: "Server e VM", text: "- Host [[Proxmox Falchi]] (192.168.10.4): FALCHI-DC (4 GB), WINFARM (20 GB), POLLER (2 GB), PBS (2 GB)" },
        { name: "Accessi", text: "- Cartella RDM: Easytech\\FARMACIA FALCHI\n- Console firewall via VPN aziendale" },
        { name: "Procedure", text: "- Backup PBS notturno alle 23:00\n- Riavvio stampante etichette [[Zebra WinFarm]]" },
        { name: "Note", text: "" },
      ],
      links: ["FortiGate 60F", "Proxmox Falchi"],
      cited_by: ["WinFarm"],
      updated: "2026-11-18",
    }],
    ["rossi srl", {
      title: "Rossi Srl",
      summary: "Cliente storica di meccanica · vecchia pagina senza sezioni fisse",
      aliases: ["Studio Rossi", "Mario Rossi"],
      client: false,
      intro: "Azienda metalmeccanica in zona industriale, server gestionale e NAS Synology per i backup.",
      sections: [
        { name: "Rete", text: "- LAN 192.168.20.0/24 · Synology 192.168.20.20" },
        { name: "Note", text: "- 2026-10-04 sostituito switch principale" },
      ],
      links: [],
      cited_by: [],
      updated: "2026-10-04",
    }],
  ]);
  const forms = new Set(["srl", "srls", "spa", "sas", "snc", "sa", "di", "e", "studio", "ditta"]);
  const norm = (s: string) => s.toLowerCase().replace(/\./g, "").split(/[^a-z0-9]+/).filter((w) => w && !forms.has(w));
  const find = (name: string): ClientCard | null => {
    const q = norm(name);
    if (!q.length) return null;
    for (const c of store.values()) {
      const names = [c.title, ...c.aliases].map(norm);
      if (names.some((n) => n.length === q.length && n.every((w, i) => w === q[i]))) return c;
      if (names.some((n) => q.every((w) => n.includes(w)))) return c;
    }
    return null;
  };
  return {
    clientCard: async (name: string) => find(name),
    clientList: async () => [...store.values()].filter((c) => c.client).map((c) => c.title),
    clientPageMake: async (name: string, extra: { aliases?: string[]; contacts?: string[]; access?: string[] } = {}) => {
      const existing = find(name);
      const card: ClientCard = existing
        ? { ...existing, client: true, sections: existing.sections.map((s) => ({ ...s })), aliases: [...existing.aliases] }
        : {
          title: name.trim(),
          summary: "",
          aliases: [],
          client: true,
          intro: "",
          sections: CLIENT_SECTIONS.map((s) => ({ name: s, text: "" })),
          links: [],
          cited_by: [],
          updated: new Date().toISOString().slice(0, 10),
        };
      for (const s of CLIENT_SECTIONS) {
        if (!card.sections.some((x) => x.name.toLowerCase() === s.toLowerCase())) {
          card.sections.push({ name: s, text: "" });
        }
      }
      const addLines = (secName: string, lines: string[] = []) => {
        const sec = card.sections.find((x) => x.name.toLowerCase() === secName.toLowerCase());
        if (!sec) return;
        for (const l of lines.map((x) => x.trim().replace(/^-\s*/, "")).filter(Boolean)) {
          if (!sec.text.toLowerCase().includes(l.toLowerCase())) {
            sec.text = sec.text ? `${sec.text}\n- ${l}` : `- ${l}`;
          }
        }
      };
      addLines("Contatti", extra.contacts);
      addLines("Accessi", extra.access);
      card.updated = new Date().toISOString().slice(0, 10);
      store.set(card.title.toLowerCase(), card);
      return card;
    },
  };
}

/** A Claude Code session at work in the Claude desktop app. */
function session(state: "working" | "approval", steps: string[]) {
  const t = State.tasks.find((x) => x.id === CLAUDE);
  if (!t) return;
  t.name = "easyisland";
  t.sessionCwd = "C:\\Users\\Edoardo\\WORK\\easyisland";
  t.sessionHost = "desktop";
  for (const s of steps) State.appendStep(CLAUDE, s);
  State.updateTask(CLAUDE, state);
}

/** «Notizie» on made-up news, as news.rs would keep them. */
function sampleNews() {
  const now = Math.floor(Date.now() / 1000);
  State.settings.news = { topics: [{ name: "Windows 11", words: [], avoid: [] }, { name: "UniFi", words: [], avoid: [] }], excluded: [] };
  State.news = [
    { id: "1", title: "Windows 11 cambia il menu del tasto destro: ora decidi tu cosa vedere", source: "IlSoftware.it", link: "https://example.com/1", at: now - 1800, found: now - 60, topic: "Windows 11" },
    { id: "2", title: "UniFi Network 9.5: arrivano le nuove regole del firewall a zone", source: "Ubiquiti Community", link: "https://example.com/2", at: now - 5 * 3600, found: now - 60, topic: "UniFi" },
    { id: "3", title: "Microsoft Edge si avvia più velocemente su Windows 11", source: "Punto Informatico", link: "https://example.com/3", at: now - 9 * 3600, found: now - 86_400, topic: "Windows 11" },
    { id: "4", title: "Windows 11, Modern Standby ancora più smart: promette meno consumo di batteria", source: "HDblog.it", link: "https://example.com/4", at: now - 30 * 3600, found: now - 86_400, topic: "Windows 11" },
  ];
  // ?look=thumbs|cards: the tab's look; ?many: enough news to scroll.
  const q = new URLSearchParams(location.search);
  const look = q.get("look");
  if (look === "thumbs" || look === "cards") State.settings.news.look = look;
  if (q.has("many")) {
    for (let i = 5; i < 25; i++) {
      State.news.push({ id: String(i), title: `Notizia di prova numero ${i} su Windows 11 e sugli aggiornamenti del mese`, source: i % 2 ? "Punto Informatico" : "HDblog.it", link: `https://example.com/${i}`, at: now - i * 3600, found: now - 86_400, topic: "Windows 11", summary: i % 3 ? "Una riga di riassunto come la dà Bing News, che può andare anche su due righe se è lunga." : undefined });
    }
  }
}

/** Transparent page, and the signal scripts/screenshots.mjs waits for. */
function frame() {
  document.documentElement.classList.add("shot");
  document.title = "scene ready";
}

export async function runScene(island: Island, scene: string) {
  // Every scene can be driven from the console (and by the checks): `window.island`.
  (window as unknown as { island: Island; State: typeof State }).island = island;
  (window as unknown as { State: typeof State }).State = State;
  switch (scene) {
    case "greeting":
      // The launch greeting is already running: catch Slime waving.
      await wait(2100);
      break;
    case "compact":
      // ?hoverStyle=bar&revealDuration=0: the greeting folds into the compact bar.
      await wait(7000);
      break;
    case "strip": {
      // The closed island's strip: ?scene=strip&strip=approval|call|live|work|app (&compactStrip=left).
      await wait(300);
      island.collapse(true);
      const kind = new URLSearchParams(location.search).get("strip") ?? "approval";
      const now = Date.now();
      if (kind === "approval") {
        session("approval", ["Bash · npm run pack"]);
        State.pendingApproval = {
          requestId: "scene", taskId: CLAUDE, sessionId: "", tool: "Bash", command: "npm run pack", deadline: now + 94_000,
        };
        State.isPinned = true;
      } else if (kind === "call" || kind === "live") {
        State.integrations.integration_3cx = {
          loaded: true, configured: true, error: null,
          data: {
            mode: "user", connected: true, number: "101", name: "Mario Rossi",
            calls: [kind === "call"
              ? { id: "7", state: "ringing", incoming: true, name: "Cliente Srl", number: "+39 051 123456", since: now, canAnswer: true, dialog: "" }
              : { id: "5", state: "connected", incoming: false, name: "", number: "0512345678", since: now - 109_000, canAnswer: false, dialog: "" }],
          },
        };
      } else if (kind === "app") {
        // The bar of the app in use: Outlook in front, one action of the user's for it.
        State.settings.actions = [...(State.settings.actions ?? []), {
          id: "scene-crm", name: "Apri nel CRM", icon: "i:briefcase", color: "", kind: "url", target: "https://example.com",
          args: "", script: "", shell: "powershell", prompt: "", input: "none", confirm: false, hotkey: "", apps: "outlook.exe",
        }];
        State.foreground = { exe: "outlook.exe", title: "" };
      } else {
        session("working", ["Read · src/views/strip.ts", "Bash · npm run build"]);
      }
      island.showInStrip();
      await wait(1500);
      break;
    }
    case "overview":
      await wait(300);
      // ?news: with the «Notizie» box under the tiles.
      if (new URLSearchParams(location.search).has("news")) sampleNews();
      // ?gruppi: two groups in the menu, one open and one closed (core/menu-groups.ts).
      if (new URLSearchParams(location.search).has("gruppi")) {
        State.settings.menuGroups = [
          { id: "gufficio", name: "Ufficio", items: ["integration_zammad", "integration_3cx"], open: true },
          { id: "gpc", name: "PC", items: ["integration_network", "integration_clipboard", "integration_media"], open: false, color: "#a78bfa" },
        ];
        State.notify();
      }
      session("working", ["Read · src/character/slime.ts", "Edit · src/character/engine.ts", "Bash · npm run build"]);
      // Panoramica: each tile with its latest line, as the integrations write them.
      for (const [id, line] of [
        ["integration_network", "Wi-Fi Ufficio · 12 ms"], ["integration_weather", "Bologna: 14°, poco nuvoloso"],
        ["integration_zammad", "3 ticket tuoi, 1 non assegnato"], ["integration_clipboard", "8 elementi, 1 immagine"],
        ["integration_media", "Lo-fi beats — Chillhop"], ["integration_3cx", "Libero · interno 101"],
      ]) {
        const t = State.tasks.find((x) => x.id === id);
        if (t) t.steps = [line];
      }
      island.alert("overview");
      await wait(2500);
      break;
    case "files": {
      // File e schermo: drop tile, Riquadra e chiedi, the Tray, the work folder.
      // A work folder of example (the browser preview has no disk).
      const day = Date.now() - 86_400_000;
      const sample: Record<string, { name: string; dir: boolean; size: number }[]> = {
        "": [
          { name: "Clienti", dir: true, size: 0 },
          { name: "Preventivi", dir: true, size: 0 },
          { name: "note-riunione.md", dir: false, size: 3_200 },
          { name: "listino-2026.xlsx", dir: false, size: 84_000 },
        ],
        Clienti: [{ name: "Rossi Srl", dir: true, size: 0 }, { name: "contratto-rossi.pdf", dir: false, size: 512_000 }],
      };
      Bridge.workList = async (rel: string) => ({
        root: "C:\\Users\\Edoardo\\Lavoro", rel, more: false,
        entries: (sample[rel] ?? []).map((e) => ({ ...e, rel: rel ? `${rel}/${e.name}` : e.name, at: day })),
      });
      await wait(300);
      State.isPinned = true;
      island.alert("overview");
      await wait(400);
      await island.openFiles();
      // A few files in the tray (the browser preview has no inbox).
      State.inbox = [
        { name: "preventivo-ottobre.pdf", path: "C:\inbox\preventivo-ottobre.pdf", size: 248_000, at: Date.now() - 600_000, kept: true },
        { name: "schermata.png", path: "C:\inbox\schermata.png", size: 412_000, at: Date.now() - 120_000 },
        { name: "log-server.zip", path: "C:\inbox\log-server.zip", size: 1_800_000, at: Date.now() - 60_000 },
      ];
      // &fresh: a zone just put there by Riquadra e chiedi.
      if (new URLSearchParams(location.search).has("fresh")) {
        State.inbox.unshift({ name: "Schermata 14-10 16.02.png", path: "C:\inbox\Schermata.png", size: 186_000, at: Date.now() - 4_000 });
        State.trayFresh = { name: "Schermata 14-10 16.02.png", until: Date.now() + 300_000 };
      }
      State.notify();
      await wait(2000);
      break;
    }
    case "approval":
      await wait(300);
      session("approval", ["Bash · npm run pack"]);
      State.pendingApproval = {
        requestId: "scene", sessionId: "", tool: "Bash", command: "Bash · npm run pack", deadline: Date.now() + 94_000,
      };
      State.isPinned = true;
      island.alert("approval");
      await wait(2500);
      break;
    case "chat": {
      await wait(300);
      // ?ricca: a structured reply (sections, commands, a table, inline codes) as the chat draws it
      // (Edoardo's concept of 24 Nov 2026, easyisland_chat_concept.html).
      // ?passi: a turn's steps as a timeline, folded and open (Edoardo's Computer Gross search, 24 Nov 2026).
      if (new URLSearchParams(location.search).has("passi")) {
        const esito = (s: string) => "```esito\n" + s + "\n```";
        State.chatHistory = [
          { id: 1, role: "user", content: "cercami su Computer Gross un notebook windows 11 pro sui 400 euro" },
          { id: 2, role: "assistant", engine: "subscription", content: [
            "Computer Gross non è tra i portali salvati: lo cerco nella scheda già aperta dell'anteprima.",
            "> ⚙ Prepara gli strumenti",
            "> ⚙ Apre nell'Anteprima · https://frontend.computergross.it/",
            esito("Pagina aperta: Computer Gross · Home"),
            "> ⚙ Legge i prodotti della pagina · https://frontend.computergross.it/search?q=notebook%20windows%2011%20pro",
            esito("24 prodotti: Lenovo V15 G4 — 389,00 €; HP 250 G10 — 412,00 €; …"),
            "> 💭 Conviene filtrare per categoria, la ricerca mescola accessori.",
            "> ⚙ Apre nell'Anteprima · https://frontend.computergross.it/products/categories/notebook?categoryId=w_10",
            esito("Pagina aperta: Notebook"),
            "> ⚙ Esegue · `Get-Content prezzi.csv -Tail 5`",
            "```errore\nImpossibile trovare il file prezzi.csv\n```",
            "> ⚙ Cerca nella memoria · `listino Computer Gross`",
            "Sto cercando su Computer Gross i notebook più economici per capire cosa si può offrire vicino ai 400 €. Leggo la pagina della categoria.",
            "> ⚙ Legge l'Anteprima",
            esito("Notebook · 128 risultati · ordinati per prezzo"),
            "Il più vicino è il **Lenovo V15 G4** a `389,00 €` con Windows 11 Pro.",
          ].join("\n\n") },
        ];
        State.chat.streamed = "";
      } else if (new URLSearchParams(location.search).has("procedura")) {
        // ?procedura: a procedure to tick (one step already done) and commands with {{fields}} (core/md-interactive.ts).
        State.chatHistory = [
          { id: 1, role: "user", content: "come cambio l'IP di un server Windows da PowerShell?" },
          { id: 2, role: "assistant", engine: "subscription", content: [
            "## 1. Procedura",
            "",
            "- [x] Annota IP, gateway e DNS attuali",
            "- [ ] Collegati in console (non da Desktop remoto)",
            "- [ ] Togli il vecchio indirizzo",
            "- [ ] Imposta il nuovo indirizzo e il gateway",
            "- [ ] Controlla DNS e raggiungibilità",
            "",
            "## 2. Comandi",
            "",
            "```powershell",
            "Remove-NetIPAddress -InterfaceAlias \"{{Scheda|Ethernet}}\" -Confirm:$false",
            "New-NetIPAddress -InterfaceAlias \"{{Scheda|Ethernet}}\" -IPAddress {{Nuovo IP}} -PrefixLength 24 -DefaultGateway {{Gateway|192.168.10.1}}",
            "Set-DnsClientServerAddress -InterfaceAlias \"{{Scheda|Ethernet}}\" -ServerAddresses {{DNS}}",
            "```",
            "",
            "```powershell",
            "Test-NetConnection {{Nuovo IP}} -Port 3389",
            "```",
          ].join("\n") },
        ];
        State.chatSideOpen = false;
      } else if (new URLSearchParams(location.search).has("diagrammi")) {
        // ?diagrammi: answers with ```mermaid blocks drawn (core/diagram.ts): a network, steps with choices
        // (brackets without quotes, put right), an exchange, a plan, tables, and one that cannot be drawn.
        const mm = (s: string) => "```mermaid\n" + s + "\n```";
        const kinds = [
          mm('flowchart LR\n  I["Internet"] --> F["Firewall<br>192.168.10.1"]\n  F --> S["Switch core"]\n  S --> N["NAS"]\n  S --> P["Proxmox"]\n  subgraph V["VM"]\n    D["DC01"]\n    G["Gestionale"]\n  end\n  P --> V\n  S -->|VLAN 20| W["Access point"]'),
          mm('%%{init: {"theme":"forest"}}%%\nflowchart TD\n  A[Backup fallito (NAS)] --> B{Disco pieno?}\n  B -->|Sì (oltre 95%)| C[Libera spazio]\n  B -->|No| D{Credenziali valide?}\n  D -->|No| E[Rifai il login]\n  D -->|Sì| F[Controlla la rete]\n  style C fill:#ffe08a'),
          mm("sequenceDiagram\n  actor U as Utente\n  participant P as Portale\n  participant E as Entra ID\n  U->>P: Apre la pagina\n  P->>E: Chiede l'accesso\n  E-->>U: Richiede MFA\n  U->>E: Conferma\n  E-->>P: Token\n  Note over P: Sessione aperta"),
          mm("gantt\n  title Cambio server\n  dateFormat YYYY-MM-DD\n  section Preparazione\n  Backup completo :a1, 2026-12-01, 2d\n  Nuovo server :a2, after a1, 3d\n  section Passaggio\n  Migrazione VM :a3, after a2, 1d\n  Verifica :a4, after a3, 1d"),
          mm("erDiagram\n  CLIENTE ||--o{ INTERVENTO : richiede\n  INTERVENTO ||--|{ RIGA : contiene\n  CLIENTE {\n    int id PK\n    string nome\n  }\n  INTERVENTO {\n    int id PK\n    date data\n  }"),
          mm("flowchart TD\n  A --> --> B ]["),
          mm('pie title Ticket per cliente\n  "Rossi" : 18\n  "Bianchi" : 11\n  "Verdi" : 7\n  "Altri" : 4'),
          mm('xychart-beta\n  title "Ticket al mese"\n  x-axis [lug, ago, set, ott, nov]\n  y-axis "Ticket" 0 --> 60\n  bar [32, 18, 41, 55, 47]\n  line [30, 25, 35, 45, 48]'),
          // The other kinds the engines are told about (claude_cli::REPLY_FORM).
          mm("stateDiagram-v2\n  [*] --> Aperto\n  Aperto --> InCorso : assegnato\n  InCorso --> Chiuso : risolto\n  Chiuso --> [*]"),
          mm("classDiagram\n  class Cliente {\n    +nome\n    +piva\n  }\n  class Contratto\n  Cliente \"1\" --> \"*\" Contratto"),
          mm("requirementDiagram\n  requirement backup {\n    id: 1\n    text: \"Backup ogni notte\"\n    risk: high\n    verifymethod: test\n  }\n  element nas {\n    type: \"NAS\"\n  }\n  nas - satisfies -> backup"),
          mm('C4Context\n  title "Sistema clienti"\n  Person(u, "Utente")\n  System(g, "Gestionale")\n  System_Ext(m, "Posta")\n  Rel(u, g, "Usa")\n  Rel(g, m, "Invia")'),
          mm("architecture-beta\n  group rete(cloud)[Ufficio]\n  service fw(internet)[Firewall] in rete\n  service srv(server)[Server] in rete\n  service db(database)[Database] in rete\n  fw:R --> L:srv\n  srv:R --> L:db"),
          mm('block\n  columns 3\n  a["Router"] b["Switch"] c["NAS"]'),
          mm("gitGraph\n  commit\n  branch prova\n  commit\n  checkout main\n  merge prova\n  commit"),
          mm('packet\n  0-15: "Porta sorgente"\n  16-31: "Porta destinazione"\n  32-63: "Numero di sequenza"'),
          mm("timeline\n  title Migrazione\n  Dicembre : Backup : Nuovo server\n  Gennaio : Passaggio\n  Febbraio : Verifica"),
          mm("journey\n  title Apertura ticket\n  section Cliente\n    Scrive la mail: 3: Cliente\n    Riceve risposta: 5: Cliente, Tecnico"),
          mm("kanban\n  Da fare\n    t1[Backup Rossi]\n  In corso\n    t2[Firewall Bianchi]\n  Fatto\n    t3[Stampante Verdi]"),
          mm("mindmap\n  root((Rete ufficio))\n    Server\n      DC01\n      NAS\n    Client\n      PC\n      Stampanti"),
          mm("ishikawa\n  Backup lento\n    Rete\n      Switch a 100 Mb\n    Disco\n      NAS pieno\n    Software\n      Versione vecchia"),
          mm('quadrantChart\n  title "Priorità"\n  x-axis "Poco urgente" --> "Urgente"\n  y-axis "Poco importante" --> "Importante"\n  "Backup": [0.8, 0.9]\n  "Stampante": [0.6, 0.2]'),
          mm('venn-beta\n  set A["Clienti"]\n  set B["Contratti"]\n  union A,B["Attivi"]'),
          mm('radar-beta\n  axis a["Velocità"], b["Costo"], c["Sicurezza"]\n  curve x["NAS"]{4, 3, 5}\n  curve y["Cloud"]{3, 4, 4}'),
          mm("sankey\n  Internet,Firewall,100\n  Firewall,Server,60\n  Firewall,PC,40"),
          mm('treemap\n  "Disco"\n    "Documenti": 120\n    "Foto": 300\n    "Backup": 500'),
          // ```chart blocks (chart.ts): data only, drawn by Chart.js; the last one cannot be read and stays code.
          ...[
            { type: "bar", title: "Ticket per cliente", labels: ["giu", "lug", "ago", "set", "ott", "nov"], series: [{ name: "Rossi", values: [12, 18, 9, 22, 17, 25] }, { name: "Bianchi", values: [8, 6, 11, 9, 14, 10] }, { name: "Verdi", values: [3, 5, 4, 7, 6, 9] }] },
            { type: "line", title: "Spazio usato sul NAS", labels: ["1", "5", "10", "15", "20", "25", "27"], series: [{ name: "Usato", values: [61, 63, 66, 70, 74, 79, 82] }], unit: "%" },
            { type: "doughnut", title: "Ticket per categoria", labels: ["Rete", "Stampanti", "Posta", "Altro"], series: [{ name: "Ticket", values: [14, 9, 6, 4] }] },
            { type: "bar", horizontal: true, title: "Ore per tecnico", labels: ["Marco", "Luca", "Sara", "Paolo"], series: [{ name: "Ore", values: [38, 42, 29, 35] }], unit: "h" },
            { type: "bar", stacked: true, title: "Interventi e importo", labels: ["Q1", "Q2", "Q3", "Q4"], series: [{ name: "Remoto", values: [20, 24, 18, 30] }, { name: "In sede", values: [10, 8, 12, 9] }, { name: "Media", values: [15, 16, 15, 19.5], type: "line" }] },
          ].map((c) => "```chart\n" + JSON.stringify(c, null, 1) + "\n```"),
          "```chart\n{ \"type\": \"bar\", \"labels\": [1, 2\n```",
        ];
        const only = new URLSearchParams(location.search).get("diagrammi");
        State.chatHistory = [
          { id: 1, role: "user", content: "fammi lo schema della rete e dei passaggi" },
          { id: 2, role: "assistant", engine: "subscription", content: (only ? [kinds[Number(only)]] : kinds).map((x, i) => `Diagramma ${only || i}:\n\n${x}`).join("\n\n") },
        ];
        State.chatSideOpen = false;
      } else if (new URLSearchParams(location.search).has("vivace")) {
        // ?vivace: notices of the five kinds, a table with amounts and states, a long one (core/md-rich.ts).
        const tall = Array.from({ length: 16 }, (_, i) => `| PC-${String(i + 1).padStart(2, "0")} | ${["OK", "Errore", "In attesa", "OK"][i % 4]} | ${(i * 37) % 90 + 5} GB |`);
        State.chatHistory = [
          { id: 1, role: "user", content: "stato dei backup dei clienti e spazio usato" },
          { id: 2, role: "assistant", engine: "subscription", content: [
            "## 1. Backup di stanotte",
            "",
            "| Cliente | Stato | Spazio | Durata | Anno |",
            "|---|---|---|---|---|",
            "| Rossi | ✅ OK | 1.240 GB | 42 min | 2024 |",
            "| Bianchi | Errore | 380 GB | 3 min | 2023 |",
            "| Verdi | In attesa | 2.915 GB | — | 2025 |",
            "| Falchi | OK | 760 GB | 18 min | 2021 |",
            "| Talenti | Sì | 95 GB | 6 min | 2026 |",
            "",
            "> Nota: i tempi sono quelli del job di Veeam, senza la verifica.",
            "",
            "> Suggerimento: sposta il backup di Verdi alle 23:00, quando il NAS è libero.",
            "",
            "> [!IMPORTANT]",
            "> Il disco del NAS di Bianchi è al **94 %**.",
            "",
            "> Attenzione: il job di Bianchi si è fermato per spazio insufficiente.",
            "",
            "> Pericolo: `Remove-Item -Recurse` sulla cartella dei backup vecchi non si può annullare.",
            "",
            "## 2. Tutti i PC",
            "",
            "| PC | Stato | Spazio |",
            "|---|---|---|",
            ...tall,
          ].join("\n") },
        ];
        State.chatSideOpen = false;
      } else if (new URLSearchParams(location.search).has("ricca")) {
        State.chatHistory = [
          { id: 1, role: "user", content: "come cambiare ip di proxmox da shell da 192.168.0.248 a 192.168.10.20 e riepilogami gli indirizzi Imec per RDM?", ...demoPhotos() },
          { id: 2, role: "assistant", engine: "subscription", content: [
            "## 1. Cambio IP Proxmox da shell",
            "",
            "Modifica entrambi i file di rete (`/etc/network/interfaces` e `/etc/hosts`) poi riavvia il networking.",
            "",
            "```bash",
            "sed -i 's/192.168.0.248/192.168.10.20/g' /etc/network/interfaces /etc/hosts",
            "ifreload -a && systemctl restart pveproxy",
            "```",
            "",
            "- **Verifica gateway:** aggiorna anche la riga `gateway 192.168.10.1` in `vmbr0` prima di eseguire `ifreload -a`.",
            "- **Accesso Web UI:** dopo il riavvio raggiungibile su `https://192.168.10.20:8006`.",
            "",
            "## 2. Riepilogo nodi IMEC per RDM",
            "",
            "| Nodo | IP Ufficio | IP Definitivo | Note |",
            "|---|---|---|---|",
            "| Proxmox IMEC | 192.168.0.248 | `192.168.10.20` | Web UI :8006 |",
            "| HPE iLO | 192.168.0.249 | `192.168.10.21` | RDM → Clienti/IMEC |",
            "",
            "> Attenzione: dopo il cambio IP il certificato della Web UI resta quello vecchio finché non rigeneri `pvecm updatecerts`.",
          ].join("\n") },
        ];
        State.chatSideOpen = false;
      }
      // ?modifiche: steps that change files (```modifica, Rust steps::edit_block) and a ```diff in the reply (core/md-diff.ts).
      // =corso: the turn still going, the last change under the step being written.
      const modifiche = new URLSearchParams(location.search).get("modifiche");
      if (modifiche != null) {
        const change = (file: string, edits: { old: string; new: string }[], write = false) =>
          "```modifica\n" + JSON.stringify({ file, edits, write, cut: false }) + "\n```";
        const reply = [
          "Correggo lo script di backup e il file di configurazione.",
          "",
          "> ⚙ Legge · `C:\\Script\\backup.ps1`",
          "",
          "> ⚙ Modifica · `C:\\Script\\backup.ps1`",
          "",
          change("C:\\Script\\backup.ps1", [{
            old: "$dest = \"\\\\NAS\\backup\"\n$giorni = 7\nRobocopy $src $dest /MIR /R:1\nWrite-Host \"Fatto\"\n",
            new: "$dest = \"\\\\NAS-ROSSI\\backup\"\n$giorni = 14\nRobocopy $src $dest /MIR /R:3 /W:10 /LOG:C:\\Log\\backup.log\nWrite-Host \"Backup completato\"\n",
          }]),
          "",
          "```esito\nThe file C:\\Script\\backup.ps1 has been updated successfully.\n```",
          "",
          "> ⚙ Modifica · `C:\\Script\\config.json`",
          "",
          change("C:\\Script\\config.json", [
            { old: "  \"notifica\": false,\n", new: "  \"notifica\": true,\n  \"email\": \"it@rossi.it\",\n" },
            { old: "  \"compressione\": \"nessuna\"\n", new: "  \"compressione\": \"zip\"\n" },
          ]),
          "",
          "> ⚙ Scrive · `C:\\Script\\LEGGIMI.md`",
          "",
          change("C:\\Script\\LEGGIMI.md", [{ old: "", new: "# Backup Rossi\n\nOgni notte alle 2:00 verso NAS-ROSSI.\nLog in C:\\Log\\backup.log.\n" }], true),
          "",
          "Fatto. In sintesi le righe cambiate nel task pianificato:",
          "",
          "```diff",
          "--- a/task.xml",
          "+++ b/task.xml",
          "@@ -3,4 +3,4 @@",
          "   <Trigger>",
          "-    <StartBoundary>2026-11-01T01:00:00</StartBoundary>",
          "+    <StartBoundary>2026-11-01T02:00:00</StartBoundary>",
          "   </Trigger>",
          "```",
        ].join("\n");
        State.chatHistory = [{ id: 1, role: "user", content: "sistema lo script di backup di Rossi: NAS nuovo, 14 giorni, log e notifica" }];
        if (modifiche === "permesso") {
          // =permesso: «Manuale», the card asking to change a file, its lines on it.
          State.chat.sending = true;
          State.chat.streamed = "Correggo lo script di backup.\n\n> ⚙ Legge · `C:\\Script\\backup.ps1`";
          State.pendingApproval = {
            requestId: "scene", sessionId: "", tool: "Edit", command: "Edit · C:\\Script\\config.json", source: "chat", chatSid: State.chat.sid, deadline: Date.now() + 94_000,
            change: JSON.stringify({ file: "C:\\Script\\config.json", edits: [{ old: "  \"notifica\": false,\n", new: "  \"notifica\": true,\n  \"email\": \"it@rossi.it\",\n" }], write: false }),
          };
        } else if (modifiche === "corso") {
          State.chat.sending = true;
          State.chat.streamed = reply.split("\n\n> ⚙ Modifica · `C:\\Script\\config.json`")[0];
        } else State.chatHistory.push({ id: 2, role: "assistant", engine: "subscription", content: reply });
        State.chatSideOpen = false;
      }
      // ?lunga: a long conversation for the map on the right (chat-map.ts), a question with two
      // versions (‹ 1/2 ›, «Modifica») and one quoting an answer («Chiedi su questo», chat-quote.ts).
      if (new URLSearchParams(location.search).has("lunga")) {
        const filler = (n: number) => Array.from({ length: n }, (_, i) => `- **Passo ${i + 1}:** controlla il servizio e annota l'esito nel registro del cliente.`).join("\n");
        const msgs: { role: "user" | "assistant"; content: string }[] = [
          { role: "user", content: "Il backup del NAS di Rossi è fallito stanotte, perché?" },
          { role: "assistant", content: `Il disco di destinazione era **pieno**.\n\n${filler(6)}\n\n> Attenzione: il job riparte solo dopo aver liberato spazio.` },
          { role: "user", content: "Quanto spazio usano i backup dei clienti?" },
          { role: "assistant", content: "| Cliente | Spazio | Stato |\n|---|---|---|\n| Rossi | 1.240 GB | Errore |\n| Bianchi | 380 GB | OK |\n| Verdi | 2.915 GB | OK |\n\n" + filler(5) },
          { role: "user", content: "> Il disco di destinazione era pieno.\n\nQuale disco esattamente? Il volume 1 o il 2?" },
          { role: "assistant", content: `Il **volume 2** (\`/volume2/backup\`), al 99 %.\n\n${filler(5)}` },
          { role: "user", content: "Sistema lo script perché usi il volume 1" },
          { role: "assistant", content: "> ⚙ Modifica · `C:\\Script\\backup.ps1`\n\n```modifica\n" + JSON.stringify({ file: "C:\\Script\\backup.ps1", edits: [{ old: "$dest = \"\\\\NAS\\volume2\\backup\"\n", new: "$dest = \"\\\\NAS\\volume1\\backup\"\n" }], write: false }) + "\n```\n\nFatto: ora scrive sul volume 1.\n\n" + filler(4) },
          { role: "user", content: "Fammi lo schema della rete di Rossi" },
          { role: "assistant", content: "```mermaid\nflowchart TD\n  A[\"Router\"] --> B[\"Switch\"]\n  B --> C[\"NAS\"]\n  B --> D[\"Server\"]\n```\n\n" + filler(4) },
          { role: "user", content: "Riassumi cosa abbiamo fatto oggi" },
          { role: "assistant", content: filler(8) + "\n\n> Pericolo: non cancellare i backup vecchi prima della verifica." },
        ];
        let n = 0;
        State.chatHistory = msgs.map((m) => ({ id: ++n, role: m.role, content: m.content, ...(m.role === "assistant" ? { engine: "subscription" } : {}) }));
        // The third question was changed once: the first version stays as ‹ 1/2 ›.
        State.chat.alts = [{ at: 2, versions: [[{ role: "user", content: "Quanto occupa il backup di Rossi?" }, { role: "assistant", content: "Circa **1,2 TB**." }], []], shown: 1 }];
        State.chatSideOpen = false;
      }
      // ?ritorno: a conversation reopened after 5 hours (chat-recap.ts), its last answer asking
      // to pick with ```scelte buttons (md-interactive.ts choicesBlock); «Riassunto del motore» mocked.
      if (new URLSearchParams(location.search).has("ritorno")) {
        const msgs: { role: "user" | "assistant"; content: string }[] = [
          { role: "user", content: "Il backup del NAS di Rossi è fallito stanotte, perché?" },
          { role: "assistant", content: "## 1. Causa\nIl disco di destinazione era **pieno** (`/volume2`, 99 %).\n\n## 2. Cosa fare\n- [ ] Libera spazio sul volume 2\n- [ ] Rilancia il job\n- [ ] Controlla il log" },
          { role: "user", content: "Sistema lo script perché usi il volume 1" },
          { role: "assistant", content: "> ⚙ Modifica · `C:\\Script\\backup.ps1`\n\n```modifica\n" + JSON.stringify({ file: "C:\\Script\\backup.ps1", edits: [{ old: "volume2", new: "volume1" }], write: false }) + "\n```\n\n## 3. Script aggiornato\nOra scrive sul volume 1. Il job di stanotte però è ancora fallito: lo rilancio adesso o aspetto la finestra di stanotte?\n\n```scelte\nRilancialo adesso\nAspetta stanotte\nPrima controlla lo spazio sul volume 1\n```" },
        ];
        let n = 0;
        State.chatHistory = msgs.map((m) => ({ id: ++n, role: m.role, content: m.content, ...(m.role === "assistant" ? { engine: "subscription" } : {}) }));
        State.chat.recap = { since: Date.now() - 5 * 3600_000, engine: "subscription" };
        State.chatSideOpen = false;
        Bridge.chatRecap = async () => {
          await new Promise((r) => setTimeout(r, 900));
          return "**Fatto:** trovata la causa (volume 2 pieno) e corretto `backup.ps1` per usare il volume 1.\n**Ancora aperto:** il backup di stanotte va rilanciato.\n**Ultimo passo:** scegliere se rilanciarlo adesso o aspettare la finestra notturna.";
        };
      }
      // ?segna: a pasted screenshot attached, with ✎ to mark it (chat-mark.ts); file reads and the save mocked.
      if (new URLSearchParams(location.search).has("segna")) {
        const shot = async (): Promise<ArrayBuffer> => {
          const cv = document.createElement("canvas");
          cv.width = 1280;
          cv.height = 720;
          const g = cv.getContext("2d")!;
          g.fillStyle = "#f3f3f3";
          g.fillRect(0, 0, 1280, 720);
          g.fillStyle = "#0067c0";
          g.fillRect(0, 0, 1280, 48);
          g.fillStyle = "#222";
          g.font = "28px Segoe UI";
          g.fillText("Errore 0x80070005: accesso negato", 80, 160);
          g.fillText("Utente: admin   Password: ••••••••", 80, 230);
          g.fillStyle = "#c42b1c";
          g.fillRect(80, 300, 300, 60);
          const blob = await new Promise<Blob>((r) => cv.toBlob((b) => r(b!), "image/png"));
          return blob.arrayBuffer();
        };
        State.chatHistory = [];
        State.chatSideOpen = false;
        State.chatAttach = [{ name: "Immagine incollata.png", path: "C:\\Temp\\EasyIsland\\Immagine incollata.png", folder: false }];
        Bridge.fileBytes = shot;
        Bridge.fileThumb = async () => {
          const cv = document.createElement("canvas");
          cv.width = cv.height = 32;
          const g = cv.getContext("2d")!;
          g.fillStyle = "#0067c0";
          g.fillRect(0, 0, 32, 32);
          return cv.toDataURL();
        };
        Bridge.chatImageSave = async (name: string) => ({ name, path: `C:\\Temp\\EasyIsland\\${name}`, folder: false });
      }
      // ?vuota=<name>: an empty conversation with that drawing (views/chat-empty.ts; «tutti» one at random).
      const vuota = new URLSearchParams(location.search).get("vuota");
      if (vuota) {
        State.settings.chatEmptyArt = vuota;
        State.chatHistory = [];
        State.chatSideOpen = false;
      }
      // ?schede: four open conversations as tabs (chat.ts renderTabs): one answering, one answered while away.
      if (new URLSearchParams(location.search).has("schede")) {
        const mk = (q: string, a: string, extra: Partial<ChatSessionState> = {}): ChatSessionState => ({
          ...newChatSession(), history: [{ id: 1, role: "user", content: q }, { id: 2, role: "assistant", engine: "subscription", content: a }], ...extra,
        });
        State.chats = [
          mk("crea un preventivo per jacaroni per la sede in Zona Fiori", "Fatto: l'offerta è pronta in PDF e Word."),
          mk("controlla i firmware del server di Falchi", "Sto leggendo la Job Queue dell'iDRAC.", { sending: true }),
          mk("Talenti: risposta al ticket dell'archivio online", "Ecco la bozza di risposta.", { unread: true }),
          mk("come cambiare ip di proxmox da shell?", "Modifica /etc/network/interfaces e /etc/hosts, poi riavvia la rete."),
        ];
        State.chatSid = State.chats[0].sid;
        State.chatSideOpen = false;
      }
      // ?docs: the «Documenti» panel beside the chat (chat-docs.ts), on replies of a day of offers.
      if (new URLSearchParams(location.search).has("docs")) {
        const root = "C:\\Users\\Edoardo\\OneDrive - Easytech SRL\\WORK";
        (Bridge as unknown as { pathsInfo: (p: string[]) => Promise<unknown> }).pathsInfo = async (paths: string[]) =>
          paths.map((p) => ({ path: p, resolved: p, kind: /vecchia/i.test(p) ? "missing" : "file", line: null }));
        State.chatHistory = [
          { id: 1, role: "user", content: "crea un preventivo per jacaroni per la sede in Zona Fiori, un pc 13HR0067IX" },
          { id: 2, role: "assistant", engine: "subscription", content: `> ⚙ Esegue · \`genera-offerta.ps1\`\n\nFatto: ${root}\\Offerte PDF\\Offerta_PC_Lenovo_neo_50q_Web_Point_Fiori_Jacaroni_Easytech.pdf e il Word in ${root}\\Offerte Word\\Offerta_PC_Lenovo_neo_50q_Web_Point_Fiori_Jacaroni_Easytech.docx.` },
          { id: 3, role: "user", content: "vogliono 3 portatili, fai un'altra offerta" },
          { id: 4, role: "assistant", engine: "subscription", content: `Il file da allegare è questo: ${root}\\Offerte PDF\\Offerta_Notebook_Lenovo_V15_G5_Web_Point_Fiori_Jacaroni_Easytech.pdf\n\nIl DDT di ieri: \`${root}\\DDT PDF\\DDT-2026-002_TALENTI_S.p.A.pdf\`; la bozza vecchia ${root}\\Offerte PDF\\bozza vecchia.pdf non c'è più.` },
        ];
        State.chatDocsOpen = true;
        // As Edoardo uses it: the conversations hidden.
        State.chatSideOpen = false;
      }
      // ?pensa: a turn in progress, the line typing itself; =passo with a step, =testo with reply text only, =fine the turn over,
      // =corsa steps and reasoning arriving faster than the line can write them, =squadra more engines in their panes, at work; =squadra-chiede one of them asks a permission; =squadra-tre three; =squadra-fine all done.
      const pensa = new URLSearchParams(location.search).get("pensa");
      if (pensa != null) {
        State.chatHistory = [{ id: 1, role: "user", content: "Perché il backup del NAS di Rossi è fallito stanotte?" }];
        if (pensa === "fine") State.chatHistory.push({ id: 2, role: "assistant", engine: "subscription", usage: { steps: 4, read: 61200, out: 900, peak: 16800, tools: [["Read", 1], ["Bash", 1], ["memory_search", 1]], light: 74000 }, content: "Guardo i log.\n\n> ⚙ Legge · `backup.log`\n\n> ⚙ Esegue · `Get-Content nas.log -Tail 50`\n\n> ⚙ Cerca nella memoria · `NAS Rossi`\n\nIl disco di destinazione era **pieno**: alle 02:14 restavano 3 GB." });
        // =diretta: answered by the smistatore with no engine (router.rs), «Chiedi al motore» under it.
        if (pensa === "diretta") {
          State.chatHistory = [{ id: 1, role: "user", content: "Stato del computer" }, { id: 2, role: "assistant", engine: "subscription", direct: true, content: "- **Stato del PC** · livello: ok · riassunto: CPU 12 %, RAM 41 %\n- **Rete** · livello: ok · riassunto: Online, 18 ms\n- **Meteo** · riassunto: 14 °C, sereno\n\n⚡ Risposta diretta di EasyIsland, senza motore: come per «come sta il computer». Per la risposta del motore riscrivi la domanda." }];
        }
        // =comando: a short order with its «Esegui» button (commands.rs).
        if (pensa === "comando") {
          State.chatHistory = [{ id: 1, role: "user", content: "Apri Teams" }, { id: 2, role: "assistant", engine: "subscription", direct: true, content: "Posso farlo subito, senza motore: **Azione rapida «Teams»**.", command: { tool: "run_quick_action", args: { id: "a1" }, label: "Azione rapida «Teams»" } }];
        }
        // =significato: memory lines found by meaning, under the answer (memory_meaning.rs).
        if (pensa === "significato") {
          State.chatHistory = [{ id: 1, role: "user", content: "Che server ha Rossi?" }, { id: 2, role: "assistant", engine: "subscription", content: "Rossi ha un **NAS Synology DS920+** in ufficio, con il backup notturno alle 2:00.", meaning: [["[[Rossi]] NAS Synology DS920+ in ufficio, IP 192.168.1.20", 0.47], ["2026-10-02 backup notturno del NAS di Rossi alle 2:00", 0.38]], usage: { steps: 1, read: 18200, out: 120, peak: 18200, tools: [] } }];
        }
        // =solo: «Solo EasyIsland», an answer from the memory with its 👍 given (votes.rs).
        if (pensa === "solo") {
          State.chat.onlyEasy = true;
          State.chatHistory = [{ id: 1, role: "user", content: "Quale vm ha la farmacia Falchi?" }, { id: 2, role: "assistant", engine: "easyisland", direct: true, vote: 1, memory: ["[[farmacia-falchi]] VM: FALCHI-DC, FALCHI-WINFARM, FALCHI-POLLER, FALCHI-PBS."], content: "Dalla memoria:\n\n- **farmacia-falchi** — VM: FALCHI-DC, FALCHI-WINFARM, FALCHI-POLLER, FALCHI-PBS.\n\n📒 Risposta di EasyIsland dalla memoria, senza motore. Per la risposta del motore riscrivi la domanda." }];
        }
        State.chat.sending = pensa !== "fine" && pensa !== "diretta" && pensa !== "comando" && pensa !== "significato" && pensa !== "solo";
        State.chat.streamed = pensa === "passo" ? "Guardo i log.\n\n> ⚙ Legge · `backup.log`\n\n> ⚙ Esegue · `Get-Content nas.log -Tail 50`"
          : pensa === "testo" ? "Il backup si è fermato alle 02:14." : "";
        if (pensa.startsWith("squadra")) {
          const done = pensa === "squadra-fine";
          const lead = State.chat;
          lead.role = "codice";
          lead.folder = "C:\\Progetti\\gelateria";
          lead.history = [{ id: 1, role: "user", content: "Crea l'app per gli ordini della gelateria: tu il codice, la grafica falla fare ad Antigravity" }];
          lead.sending = !done;
          lead.streamed = done ? "" : "Preparo la struttura dell'app e affido la grafica.\n\n> ⚙ Scrive · `server.ts`\n\n> ⚙ Affida una parte del lavoro a un altro motore\n\nIntanto scrivo gli ordini e il carrello.\n\n> ⚙ Modifica · `ordini.ts`";
          if (done) lead.history.push({ id: 2, role: "assistant", engine: "subscription", content: "> ⚙ Scrive · `server.ts`\n\n> ⚙ Affida una parte del lavoro a un altro motore\n\nL'app è pronta: ordini e carrello in `ordini.ts`, la grafica di Antigravity è collegata e provata." });
          const mate = (engine: "antigravity" | "opencode", role: string, task: string, streamed: string, reply: string) => {
            const c = newChatSession();
            Object.assign(c, { mateOf: lead.sid, role, engineOverride: engine, folder: lead.folder, sending: !done, streamed: done ? "" : streamed });
            c.history = [{ id: 10, role: "user", content: task, from: "Claude · codice" }];
            if (done) c.history.push({ id: 11, role: "assistant", engine, content: reply });
            State.chats.push(c);
            return c;
          };
          const art = mate("antigravity", "grafica", "Disegna la schermata degli ordini in `stile.css` e `index.html`: colori da gelateria, pulsanti grandi per il tablet al banco.",
            "Parto dai colori: crema, pistacchio e amarena.\n\n> ⚙ Scrive · `stile.css`\n\nI gusti diventano schede grandi, due per riga sul tablet.\n\n> ⚙ Modifica · `index.html`",
            "> ⚙ Scrive · `stile.css`\n\n> ⚙ Modifica · `index.html`\n\nGrafica fatta: schede grandi per i gusti, totale sempre in vista. File toccati: `stile.css`, `index.html`.");
          // =squadra-sei, =squadra-nove: the grid.
          const many = pensa === "squadra-sei" ? 4 : pensa === "squadra-nove" ? 7 : 0;
          for (const role of ["test", "testi", "database", "stampa", "sicurezza", "guida", "controllo"].slice(0, many)) {
            mate("opencode", role, `Occupati della parte «${role}».`, `Comincio dalla parte ${role}.\n\n> ⚙ Legge · \`${role}.md\``, "");
          }
          if (pensa === "squadra-tre") mate("opencode", "test", "Prova gli ordini con più gusti e il resto.", "> ⚙ Esegue · `npm test`", "");
          if (pensa === "squadra-chiede") {
            State.pendingApproval = { requestId: "demo-mate", sessionId: "", tool: "Bash", command: "Bash · npm install sharp", source: "chat", chatSid: art.sid, deadline: Date.now() + 100_000 };
          }
        }
        State.isPinned = true;
        island.alert("prompt");
        await wait(1200);
        if (pensa === "corsa") {
          const flow = "Il backup si è fermato e cerco il motivo nei log della notte. Il backup si ferma alle 02:14 e il log parla di spazio esaurito. Controllo quanto resta sul disco di destinazione del NAS. Poi confronto la dimensione con quella dei giorni scorsi per capire se è cresciuta di colpo.";
          const said: string[] = [];
          for (let i = 20; i <= flow.length; i += 12) {
            State.chat.streamed = `> 💭 _${i > 240 ? "…" : ""}${flow.slice(Math.max(0, i - 240), i)}_`;
            State.notify();
            await wait(400);
          }
          for (const step of ["Legge · `backup.log`", "Esegue · `Get-PSDrive`", "Cerca nella memoria · `NAS Rossi`", "Legge · `nas.log`"]) {
            said.push(`> ⚙ ${step}`);
            State.chat.streamed = said.join("\n\n");
            State.notify();
            await wait(300);
          }
        }
        break;
      }
      // ?terminal: Modalità terminale on, the "Automatica" switch in the head (&auto: on).
      if (new URLSearchParams(location.search).has("terminal")) {
        State.settings.chatTerminal = true;
        State.chatAuto = new URLSearchParams(location.search).has("auto");
        // &context=<percent>: the context meter under the field.
        const full = new URLSearchParams(location.search).get("context");
        if (full) State.chat.context = [Math.round(2000 * Number(full)), 200000];
        // The panel on the ring: Claude Code's parts (as `get_context_usage` gives them; &stima: the estimate).
        if (full) {
          const used = Math.round(2000 * Number(full));
          const estimate = new URLSearchParams(location.search).has("stima");
          Bridge.chatContextUsage = async () => estimate
            ? { parts: [{ id: "system_prompt", name: "", tokens: 3100, kind: "used" }, { id: "system_tools", name: "", tokens: 9800, kind: "used" }, { id: "messages", name: "", tokens: Math.max(0, used - 12900), kind: "used" }], used, window: 0, compactAt: 0, estimated: true }
            : {
                parts: [
                  { id: "system_prompt", name: "System prompt", tokens: 9500, kind: "used" },
                  { id: "system_tools", name: "System tools", tokens: 18600, kind: "used" },
                  { id: "mcp_tools", name: "MCP tools", tokens: 12500, kind: "used" },
                  { id: "mcp_instructions", name: "MCP server instructions", tokens: 5900, kind: "used" },
                  { id: "skills", name: "Skills", tokens: 6500, kind: "used" },
                  { id: "memory_files", name: "Memory files", tokens: 5800, kind: "used" },
                  { id: "messages", name: "Messages", tokens: Math.max(0, used - 58800), kind: "used" },
                  { id: "mcp_tools_deferred", name: "MCP tools (deferred)", tokens: 110000, kind: "deferred" },
                  { id: "free_space", name: "Free space", tokens: 900000, kind: "free" },
                ],
                used,
                window: 1000000,
                compactAt: 400000,
              };
        }
        // &project: a project with its branch on «Progetto…».
        if (new URLSearchParams(location.search).has("project")) {
          State.chat.folder = "C:\\Progetti\\easyisland";
          Bridge.chatBranch = async () => "claude/sviluppo";
        }
        State.chatHistory = [
          { id: 1, role: "user", content: "Che file ci sono in questa cartella?" },
          { id: 2, role: "assistant", engine: "subscription", usage: { steps: 2, read: 48200, out: 310, peak: 24600, tools: [["Bash", 1]], cost: 0.0412 }, ms: 38_000, content: "> ⚙ Esegue · `Get-ChildItem`\n\nCi sono `package.json`, `src` e `README.md`." },
        ];
        State.notify();
      }
      // ?pane: the Anteprima docked in the island (its page is not there: only the frame).
      if (new URLSearchParams(location.search).has("pane")) island.setPaneOpen(true);
      // ?remote: a remote connection open, the 🔌 in the head (&linked: on).
      if (new URLSearchParams(location.search).has("remote")) {
        State.integrations.integration_remote = { loaded: true, configured: true, error: null,
          data: { connected: true, kind: "ssh", host: "10.0.0.5", os: "linux", name: "srv-gestionale", linked: new URLSearchParams(location.search).has("linked") } };
        State.notify();
      }
      // ?second: an answer, its «Seconda opinione» and the button under the last one.
      if (new URLSearchParams(location.search).has("second")) {
        State.chatHistory = [
          { id: 1, role: "user", content: "Quanti giorni di preavviso servono per disdire il contratto?" },
          { id: 2, role: "assistant", content: "Di solito **30 giorni**, con raccomandata o PEC.", engine: "subscription" },
          { id: 3, role: "assistant", content: "Manca un punto: molti contratti chiedono **60 giorni** prima della scadenza annuale. Va controllato l'articolo sulla disdetta.", reviewer: "Gemini" },
        ];
      }
      // ?long: a pasted path with no spaces in the history.
      if (new URLSearchParams(location.search).has("long")) {
        State.chatHistory = [
          { id: 1, role: "user", content: "Cos'è C:\\Users\\Edoardo\\AppData\\Local\\Packages\\Microsoft.WindowsTerminal_8wekyb3d8bbwe\\LocalState\\settings_senza_spazi.json?" },
          { id: 2, role: "assistant", content: "È il file delle impostazioni di **Windows Terminal**." },
        ];
      }
      // ?percorsi: relative paths in a reply (17 Nov 2026), found as chatpaths.rs does
      // (the folder above the chat's «…\WORK»); a missing bare one stays plain text.
      if (new URLSearchParams(location.search).has("percorsi")) {
        const found = "C:\\Users\\Edoardo\\OneDrive - Easytech SRL\\WORK\\Cardinalini\\FreePBX\\export-freepbx211-3cx.sh";
        Object.assign(Bridge, {
          pathsInfo: async (paths: string[]) => paths.map((path) => /export-freepbx211-3cx\.sh$/.test(path.replace(/[.:]+$/, ""))
            ? { path, resolved: found, kind: "file", line: null }
            : { path, resolved: path, kind: "missing", line: null }),
        });
        State.chatHistory = [
          { id: 1, role: "user", content: "Mi prepari lo script per esportare la rubrica da FreePBX?" },
          { id: 2, role: "assistant", content: "Fatto. Lo script è in `WORK\\Cardinalini\\FreePBX\\export-freepbx211-3cx.sh`.\n\nL'ho salvato anche come WORK\\Cardinalini\\FreePBX\\export-freepbx211-3cx.sh. Il vecchio WORK\\Cardinalini\\vecchio\\export.sh non c'è più.", engine: "subscription" },
        ];
      }
      // ?background: work Claude Code left running (claude_cli.rs follow), listed under the conversation.
      if (new URLSearchParams(location.search).has("background")) {
        State.chatHistory = [
          { id: 1, role: "user", content: "Analizza tutte le offerte in C:\\Users\\Edoardo\\OneDrive\\WORK\\Offerte PDF e aggiorna i clienti in memoria." },
          { id: 2, role: "assistant", content: "> ⚙ Legge · `Offerte PDF`\n\n> ⚙ Sotto-agente · `Riassumi offerte gruppo 1`\n\n> ⚙ Sotto-agente · `Riassumi offerte gruppo 2`\n\nSono 62 offerte: le leggono due agenti in parallelo. Quando finiscono aggiorno la pagina «Clienti Easytech» e ti scrivo qui." },
        ];
        // background=1: one long command, as on 17 Nov 2026 (it went under the engine's row); &coda: a message waiting too.
        State.chat.background = new URLSearchParams(location.search).get("background") === "1"
          ? [{ id: "bq1x9z", kind: "local_bash", description: "Wait for Windows setup to finish and verify VM is reachable over RDP and WinRM before continuing" }]
          : [
            { id: "a538bd76", kind: "local_agent", description: "Riassumi offerte gruppo 1" },
            { id: "a9cb7fb4", kind: "local_agent", description: "Riassumi offerte gruppo 2" },
            { id: "be7uhb2w", kind: "local_bash", description: "Estrae il testo dei PDF in una cartella temporanea" },
          ];
        if (new URLSearchParams(location.search).has("coda")) State.chat.queue = ["Quando hai finito controlla anche il backup"];
      }
      // ?nonletto: a message written into the turn while a long command runs (9 Dec 2026).
      if (new URLSearchParams(location.search).has("nonletto")) {
        State.chatHistory = [
          { id: 1, role: "user", content: "non aperti ma quelli chiusi dello stesso utente" },
          { id: 2, role: "assistant", content: "Cerco in Outlook le mail del ticket.\n\n> ⚙ Esegue · 1.064 caratteri", part: true },
          { id: 3, role: "user", content: "come fa a non essere accessibile se c'è l'integrazione?", steered: true },
        ];
        State.chat.sending = true;
        State.chat.steeredOut = [{ id: 3, text: "come fa a non essere accessibile se c'è l'integrazione?" }];
        State.chat.steerWaiting = 1;
      }
      // ?history: the sidebar with earlier conversations; three of them open:
      // the one on screen, one answering in the background, one answered while away.
      if (new URLSearchParams(location.search).has("history")) {
        const now = Date.now();
        // &progetti: conversations grouped by project.
        const progetto = new URLSearchParams(location.search).has("progetti") ? "C:\\Lavoro\\rossi-nas" : undefined;
        setHistoryDemo([
          { id: "a", title: "Come si rinnova un certificato Let's Encrypt su IIS?", engine: "subscription", updated: now - 600_000, turns: 3 },
          { id: "d", title: "Backup del NAS di Rossi fallito stanotte", engine: "subscription", updated: now - 1_800_000, turns: 2, pinned: !progetto, folder: progetto },
          { id: "b", title: "Riassumi questo PDF del preventivo per il cliente Rossi in tre punti", engine: "api", updated: now - 86_400_000, turns: 1, folder: progetto },
          { id: "c", title: "Script PowerShell per elencare le stampanti di rete", engine: "opencode", updated: now - 9 * 86_400_000, turns: 5 },
        ]);
        const busy = newChatSession();
        busy.logId = "d";
        busy.folder = progetto ?? null;
        busy.sending = true;
        busy.history = [{ id: 11, role: "user", content: "Perché il backup del NAS di Rossi è fallito stanotte?" }];
        const away = newChatSession();
        away.logId = "b";
        away.unread = true;
        away.history = [
          { id: 12, role: "user", content: "Riassumi questo PDF del preventivo per il cliente Rossi in tre punti" },
          { id: 13, role: "assistant", content: "1. **Totale** 4.820 € + IVA\n2. Consegna in 3 settimane\n3. Pagamento a 60 giorni", engine: "api" },
        ];
        State.chatHistory = [
          { id: 14, role: "user", content: "Come si rinnova un certificato Let's Encrypt su IIS?" },
          { id: 15, role: "assistant", content: "Con **win-acme**: `wacs.exe --renew` rinnova quelli in scadenza; l'operazione pianificata che crea lo fa da sola ogni giorno.", engine: "subscription" },
        ];
        State.chat.logId = "a";
        State.chats.push(busy, away);
        State.isPinned = true;
        island.alert("prompt");
        await wait(1200);
        break;
      }
      // ?window: a window the character was dropped on (window_drop.rs), with a
      // drawn thumbnail; ?pick: the character being carried, over a window.
      const params = new URLSearchParams(location.search);
      if (params.has("window")) {
        const c = document.createElement("canvas");
        c.width = 64;
        c.height = 40;
        const g = c.getContext("2d")!;
        g.fillStyle = "#f3f4f6";
        g.fillRect(0, 0, 64, 40);
        g.fillStyle = "#2563eb";
        g.fillRect(0, 0, 64, 7);
        g.fillStyle = "#9ca3af";
        for (let y = 12; y < 36; y += 6) g.fillRect(6, y, 30 + ((y * 7) % 20), 2);
        State.chatWindow = {
          appName: "Google Chrome", title: "Errore 502 Bad Gateway — portale clienti", name: "Finestra.png", path: "C:\\x\\Finestra.png",
          thumb: c.toDataURL(),
        };
      }
      if (params.has("pick")) State.windowPick = { over: "Microsoft Excel — Preventivi 2026.xlsx" };
      island.alert("prompt");
      await wait(800);
      const input = document.querySelector<HTMLInputElement>(".chat-input");
      if (input) input.value = "Ciao Slime, mi riassumi le novità di oggi?";
      await wait(1800);
      break;
    }
    case "clipboard":
    case "media": {
      // ?activeIntegrations=integration_clipboard,integration_media
      await wait(300);
      const now = Date.now();
      // A copied picture: a fake screenshot thumbnail (an error dialog on a blue desktop).
      const shot = document.createElement("canvas");
      shot.width = 96;
      shot.height = 54;
      const g = shot.getContext("2d")!;
      g.fillStyle = "#1e3a8a"; g.fillRect(0, 0, 96, 54);
      g.fillStyle = "#f3f4f6"; g.fillRect(22, 12, 52, 30);
      g.fillStyle = "#ef4444"; g.beginPath(); g.arc(32, 26, 5, 0, Math.PI * 2); g.fill();
      g.fillStyle = "#9ca3af"; g.fillRect(42, 22, 26, 3); g.fillRect(42, 28, 18, 3);
      State.integrations.integration_clipboard = {
        loaded: true, configured: true, error: null,
        data: { items: [
          { id: 4, kind: "image", preview: "", chars: 0, lines: 1, at: now - 5_000, pinned: false,
            thumb: shot.toDataURL(), width: 1280, height: 720 },
          { id: 3, preview: "https://github.com/EdoardoDevelop/easyisland/releases", chars: 52, lines: 1, at: now - 20_000, pinned: false },
          { id: 2, preview: "Via Roma 12, 40121 Bologna", chars: 26, lines: 1, at: now - 300_000, pinned: true },
          { id: 1, preview: "{\"name\":\"easyisland\",\"version\":\"0.2.0\"}", chars: 40, lines: 1, at: now - 900_000, pinned: false },
        ] },
      };
      // ?long: overlong texts, to check that nothing runs out of the card.
      if (new URLSearchParams(location.search).has("long")) {
        (State.integrations.integration_clipboard.data.items as unknown[]).unshift(
          { id: 6, preview: "C:\\Users\\Edoardo\\AppData\\Local\\Packages\\Microsoft.WindowsTerminal_8wekyb3d8bbwe\\LocalState\\settings_senza_spazi.json",
            chars: 110, lines: 1, at: now - 1_000, pinned: false },
          { id: 5, preview: "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.",
            chars: 2400, lines: 40, at: now - 2_000, pinned: false });
      }
      const song = new URLSearchParams(location.search).has("long")
        ? "Bohemian Rhapsody (Remastered 2011, versione estesa dal vivo a Wembley)" : "Bohemian Rhapsody";
      // A cover drawn here: a dusk sky over a hill (?nocover: none).
      const art = document.createElement("canvas");
      art.width = art.height = 300;
      const a = art.getContext("2d")!;
      const sky = a.createLinearGradient(0, 0, 0, 300);
      sky.addColorStop(0, "#3b1d6e"); sky.addColorStop(0.55, "#e0607e"); sky.addColorStop(1, "#f6b26b");
      a.fillStyle = sky; a.fillRect(0, 0, 300, 300);
      a.fillStyle = "#ffe8a3"; a.beginPath(); a.arc(200, 170, 46, 0, Math.PI * 2); a.fill();
      a.fillStyle = "#1c1233"; a.beginPath(); a.moveTo(0, 300); a.quadraticCurveTo(110, 170, 300, 240); a.lineTo(300, 300); a.fill();
      const cover = new URLSearchParams(location.search).has("nocover") ? null : art.toDataURL("image/jpeg", 0.85);
      State.integrations.integration_media = {
        loaded: true, configured: true, error: null,
        data: { active: true, title: song, artist: "Queen", app: "Spotify", playing: true,
          canPrev: true, canNext: true, duration: 354, position: 121, cover },
      };
      State.setFocus(scene === "clipboard" ? "integration_clipboard" : "integration_media");
      // ?summary: the ⌂ tab instead of the card.
      if (new URLSearchParams(location.search).has("summary")) State.summary = true;
      island.alert("overview");
      await wait(2500);
      break;
    }
    case "recorder": {
      // ?activeIntegrations=integration_recorder (&live: recording for 83 s). The card at the end: ?scene=moment&moment=recording.
      await wait(300);
      const live = new URLSearchParams(location.search).has("live") ? { kind: "audio", mic: true, system: true, since: Date.now() - 83_000, path: "C:/Users/x/Videos/EasyIsland/Registrazione.m4a" } : null;
      State.integrations.integration_recorder = {
        loaded: true, configured: true, error: null,
        data: { recording: !!live, live, error: null, folder: "C:/Users/x/Videos/EasyIsland" },
      };
      State.setFocus("integration_recorder");
      State.summary = false;
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "remote": {
      // ?activeIntegrations=integration_remote — the form (&guide: with the guide open);
      // &live: connected to a made-up PC (&linked: linked to the chat). The chat's 🔌: ?scene=chat&remote.
      await wait(300);
      const q = new URLSearchParams(location.search);
      State.integrations.integration_remote = {
        loaded: true, configured: true, error: null,
        data: q.has("live")
          ? { connected: true, kind: "winrm", host: "192.168.1.20", user: "PC-RECEPTION\\admin", os: "windows", name: "PC-RECEPTION",
            system: "Microsoft Windows 11 Pro 10.0.22631", since: Date.now() - 120_000, trustedAdded: true, linked: q.has("linked") }
          : q.has("error")
            ? { connected: false, error: "Collegamento a 192.168.1.20 non riuscito: accesso negato. Controlla utente (NOMEPC\\utente) e password; con un amministratore locale diverso da Administrator serve LocalAccountTokenFilterPolicy (guida)." }
            : { connected: false },
      };
      State.setFocus("integration_remote");
      State.summary = false;
      island.alert("overview");
      island.setPinned(true);
      await wait(400);
      if (q.has("guide")) document.querySelector<HTMLButtonElement>(".rm-foot .link-btn")?.click();
      await wait(1100);
      break;
    }
    case "teams": {
      // ?activeIntegrations=integration_teams (&call: in a meeting with the webcam on).
      await wait(300);
      const call = new URLSearchParams(location.search).has("call");
      State.integrations.integration_teams = {
        loaded: true, configured: true, error: null,
        data: { running: true, inCall: call, mic: call, camera: call },
      };
      const task = State.tasks.find((x) => x.id === "integration_teams");
      if (task) {
        task.steps = [call ? "In riunione · webcam accesa" : "Teams aperto, nessuna riunione"];
        task.state = call ? "working" : "idle";
      }
      State.setFocus("integration_teams");
      State.summary = false;
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "threecx": {
      // ?activeIntegrations=integration_3cx — a call ringing and one in progress.
      await wait(300);
      const now = Date.now();
      State.integrations.integration_3cx = {
        loaded: true, configured: true, error: null,
        data: {
          mode: "user", connected: true, number: "101", name: "Mario Rossi", profile: "1", missed: 3,
          profiles: [{ id: "1", name: "Disponibile" }, { id: "2", name: "Assente" }, { id: "3", name: "Non disturbare" }],
          devices: [{ id: "a", name: "App 3CX per Windows" }, { id: "b", name: "Yealink T46U" }],
          calls: [
            { id: "7", state: "ringing", incoming: true, name: "Cliente Srl", number: "+39 051 123456", since: now, canAnswer: true, dialog: "" },
            { id: "5", state: "connected", incoming: false, name: "", number: "0512345678", since: now - 95_000, canAnswer: false, dialog: "" },
          ],
          // Team, chat, voicemail and queues: the footer opens them (the PBX answers are faked below).
          team: [
            { number: "102", name: "Anna Bianchi", presence: "available", status: "Disponibile", ringingCall: null, mobile: "" },
            { number: "103", name: "Bruno Verdi", presence: "busy", status: "Disponibile", ringingCall: null, mobile: "" },
            { number: "104", name: "Carla Neri", presence: "ringing", status: "Disponibile", ringingCall: "90", mobile: "" },
            { number: "105", name: "Davide Russo", presence: "away", status: "Torno alle 15", ringingCall: null, mobile: "" },
            { number: "106", name: "Elena Gallo", presence: "dnd", status: "Non disturbare", ringingCall: null, mobile: "" },
            { number: "107", name: "Franco Costa", presence: "offline", status: "Disponibile", ringingCall: null, mobile: "" },
          ],
          unread: 2, unreadByChat: { "7": 2 }, voicemail: 1, queue: true,
        },
      };
      const ago = (min: number) => now - min * 60_000;
      const msg = (id: number, mine: boolean, from: string, text: string, min: number) =>
        ({ id, conversation: 7, mine, from, text, file: null, at: ago(min), isNew: !mine && min < 5, system: false });
      Object.assign(Bridge, {
        threecxChats: async () => [
          { id: 7, name: "Anna Bianchi", external: false, group: false, number: "102", last: "Mi richiami quando puoi?", lastAt: ago(2), lastMine: false, unread: 2 },
          { id: 8, name: "Ufficio tecnico", external: false, group: true, number: "", last: "Domani il server va giù alle 7", lastAt: ago(90), lastMine: true, unread: 0 },
          { id: 9, name: "Visitatore del sito", external: true, group: false, number: "", last: "Buongiorno, avete assistenza il sabato?", lastAt: ago(60 * 26), lastMine: false, unread: 0 },
        ],
        threecxMessages: async () => [
          msg(1, false, "Anna Bianchi", "Ciao Mario, il cliente di Bologna ha chiamato di nuovo", 30),
          msg(2, true, "Mario Rossi", "Ok, lo sento io dopo pranzo", 25),
          msg(3, false, "Anna Bianchi", "Perfetto grazie!", 4),
          msg(4, false, "Anna Bianchi", "Mi richiami quando puoi?", 2),
        ],
        threecxChatWith: async (numbers: string[]) =>
          ({ id: 7, name: "Anna Bianchi", external: false, group: false, number: numbers[0], last: "", lastAt: 0, lastMine: false, unread: 0 }),
        threecxVoicemails: async () => [
          { id: 1, name: "Cliente Srl", number: "0511234567", at: ago(40), seconds: 42, isNew: true, transcription: "Buongiorno, sono Rossi di Cliente Srl, la stampante dell'ufficio non stampa più. Mi richiamate? Grazie." },
          { id: 2, name: "", number: "3331234567", at: ago(60 * 30), seconds: 12, isNew: false, transcription: "" },
        ],
        threecxSend: async () => {}, threecxRead: async () => {}, threecxTyping: async () => {},
        threecxHistory: async (missed: boolean) => [
          { name: "Cliente Srl", number: "0511234567", kind: "missed", at: ago(12), answered: false },
          ...(missed ? [] : [
            { name: "Anna Bianchi", number: "102", kind: "outgoing", at: ago(35), answered: true },
            { name: "", number: "3331234567", kind: "received", at: ago(80), answered: true },
            { name: "Studio Verdi", number: "051987654", kind: "received", at: ago(60 * 26), answered: true },
          ]),
        ],
        threecxContacts: async () => [{ name: "Cliente Srl", company: "Cliente Srl", numbers: ["0511234567"], colleague: false }],
        ...mockClients(),
      });
      State.setFocus("integration_3cx");
      (window as unknown as { island: Island }).island = island;
      island.alert("overview");
      await wait(2500);
      break;
    }
    case "capture": {
      // "Riquadra e chiedi" over a pretend desktop: Bridge's capture calls answer
      // from here. `window.capture` tells what the overlay asked for.
      await wait(300);
      const dpr = window.devicePixelRatio || 1;
      const W = Math.round(innerWidth * dpr);
      const H = Math.round(innerHeight * dpr);
      const fake = document.createElement("canvas");
      fake.width = W;
      fake.height = H;
      const g = fake.getContext("2d")!;
      const sky = g.createLinearGradient(0, 0, W, H);
      sky.addColorStop(0, "#1e3a8a");
      sky.addColorStop(1, "#0f766e");
      g.fillStyle = sky;
      g.fillRect(0, 0, W, H);
      g.fillStyle = "#f8fafc";
      g.fillRect(W * 0.12, H * 0.14, W * 0.5, H * 0.6);
      g.fillStyle = "#0f172a";
      g.font = `${Math.round(18 * dpr)}px Segoe UI, sans-serif`;
      ["Errore 0x80070005: accesso negato", "Impossibile salvare il file di configurazione.", "Contatta l'amministratore di sistema."]
        .forEach((line, i) => g.fillText(line, W * 0.15, H * 0.24 + i * 30 * dpr));
      const log: unknown[] = [];
      (window as unknown as { capture: unknown[] }).capture = log;
      State.settings.actions = [
        { id: "a1", name: "Traduci in italiano", icon: "i:globe", color: "#22d3ee", kind: "prompt", target: "", args: "", script: "", shell: "powershell", prompt: "Traduci in italiano", input: "selection", confirm: false, hotkey: "" },
        { id: "a2", name: "Spiega l'errore", icon: "i:bug", color: "#f4505e", kind: "prompt", target: "", args: "", script: "", shell: "powershell", prompt: "Spiega questo errore e come risolverlo", input: "file", confirm: false, hotkey: "" },
      ];
      Object.assign(Bridge, {
        captureBegin: async () => ({ x: 0, y: 0, width: W, height: H }),
        captureFrame: async () => g.getImageData(0, 0, W, H).data.buffer,
        captureShow: async () => { log.push("show"); },
        captureEnd: async () => { log.push("end"); },
        captureSave: async (z: unknown) => { log.push(["save", z]); return { name: "Schermata.png", path: "C:\\inbox\\Schermata.png" }; },
        captureCopy: async (z: unknown) => { log.push(["copy", z]); },
        captureText: async (z: unknown) => { log.push(["text", z]); return "Errore 0x80070005: accesso negato\nImpossibile salvare il file di configurazione."; },
      });
      (window as unknown as { island: Island }).island = island;
      void island.captureScreen();
      await wait(400);
      break;
    }
    case "network": {
      // ?activeIntegrations=integration_network,… — an integration run as a check.
      // &form: the adapter settings open.
      Object.assign(Bridge, {
        networkAdapters: async () => [
          { index: 4, name: "Ethernet", up: true, wireless: false, virtualHost: false, dhcp: true, dnsAuto: true, main: true,
            addresses: [{ ip: "192.168.1.24", prefix: 24 }], gateway: "192.168.1.1", dns: ["192.168.1.1", "1.1.1.1"] },
          { index: 14, name: "Ethernet 2", up: true, wireless: false, virtualHost: false, dhcp: false, dnsAuto: false, main: false,
            addresses: [{ ip: "10.20.0.15", prefix: 24 }], gateway: "10.20.0.1", dns: ["10.20.0.1"] },
          { index: 27, name: "Wi-Fi", up: false, wireless: true, virtualHost: false, dhcp: true, dnsAuto: true, main: false,
            addresses: [], gateway: "", dns: [] },
        ],
        networkApply: async (c: unknown) => { (window as unknown as { applied: unknown }).applied = c; await wait(600); },
        // Ethernet has the driver's VLAN ID (as a Realtek names it), the others none.
        networkVlan: async (index: number) => (index === 4 ? { keyword: "RegVlanid", value: 0, min: 0, max: 4094 } : null),
        networkPing: async (target: string) => (target === "gateway" ? "192.168.1.1" : target),
      });
      await wait(300);
      State.widgetStatus.integration_network = {
        id: "integration_network", level: "ok", at: Math.floor(Date.now() / 1000) - 40,
        summary: "Wi-Fi Ufficio · 18 ms",
        fields: [
          { label: "Rete", value: "Wi-Fi Ufficio" },
          { label: "IP locale", value: "192.168.1.24" },
          { label: "IP pubblico", value: "203.0.113.57" },
          { label: "Gateway", value: "192.168.1.1" },
          { label: "DNS", value: "192.168.1.1, 1.1.1.1" },
          { label: "Ethernet 2", value: "10.20.0.15 · gateway 10.20.0.1" },
          { label: "vEthernet (WSL)", value: "172.28.96.1" },
          { label: "Wi-Fi", value: "Ufficio (5 GHz, 86%)" },
          { label: "VPN", value: "nessuna" },
          { label: "Latenza", value: "18 ms" },
        ],
      };
      State.setFocus("integration_network");
      island.alert("overview");
      await wait(2500);
      break;
    }
    case "notion": {
      // ?activeIntegrations=integration_notion — tasks, pinned pages, + Nota, search (Bridge mocked), the chat on a page; &views.
      const ago = (m: number) => new Date(Date.now() - m * 60_000).toISOString();
      const pages = [
        { id: "a1", title: "Piano di lancio Q4", emoji: "🚀", lastEditedAt: ago(12), url: "https://www.notion.so/a1" },
        { id: "a2", title: "Riunione clienti 14 ottobre", emoji: null, lastEditedAt: ago(55), url: "https://www.notion.so/a2" },
        { id: "a3", title: "Ticket aperti", emoji: "🎫", database: true, lastEditedAt: ago(130), url: "https://www.notion.so/a3" },
        { id: "a4", title: "Procedure di assistenza", emoji: "🛠️", lastEditedAt: ago(60 * 26), url: "https://www.notion.so/a4" },
        { id: "a5", title: "Idee EasyIsland", emoji: "💡", lastEditedAt: ago(60 * 50), url: "https://www.notion.so/a5" },
      ];
      Object.assign(Bridge, {
        notionSearch: async (q: string) => { await wait(300); return pages.filter((p) => p.title.toLowerCase().includes(q.toLowerCase())); },
        notionPageText: async () => ["Piano di lancio Q4", "# Obiettivi\n- 500 utenti\n- [ ] Homepage nuova"],
      });
      const day = (n: number) => { const d = new Date(Date.now() + n * 86_400_000); return d.toISOString().slice(0, 10); };
      const tasks = [
        { id: "t1", title: "Rinnovo certificato SSL cliente Rossi", url: "https://www.notion.so/t1", due: day(-2), canTick: true },
        { id: "t2", title: "Chiamare il fornitore per il preventivo", url: "https://www.notion.so/t2", due: day(0), canTick: true },
        { id: "t3", title: "Backup NAS ufficio", url: "https://www.notion.so/t3", due: day(1), canTick: true },
        { id: "t4", title: "Aggiornare la documentazione VPN", url: "https://www.notion.so/t4", due: day(5), canTick: true },
        { id: "t5", title: "Idee per il sito", url: "https://www.notion.so/t5", due: null, canTick: true },
      ];
      Object.assign(Bridge, {
        notionTaskDone: async () => { await wait(400); },
        notionAddTask: async () => { await wait(400); },
        notionPostpone: async () => { await wait(400); },
        notionAddNote: async () => { await wait(500); return "Inbox"; },
      });
      // The mini Notion (notionpage.ts): a page and a database, edits answered at once.
      let n = 0;
      const sp = (t: string, a: Record<string, unknown> = {}) => ({ t, ...a });
      const blk = (type: string, spans: unknown[] = [], more: Record<string, unknown> = {}) => ({ id: `b${++n}`, type, spans, hasChildren: false, ...more });
      const page = {
        kind: "page", id: "a1", title: "Piano di lancio Q4", icon: { emoji: "🚀" }, cover: "", url: "https://www.notion.so/a1", database: null, props: [],
        blocks: [
          blk("callout", [sp("Obiettivo: "), sp("500 utenti", { b: true }), sp(" entro dicembre.")], { emoji: "🎯", color: "blue_background" }),
          blk("heading_1", [sp("Obiettivi")]),
          blk("bulleted_list_item", [sp("Homepage nuova con le "), sp("schermate", { i: true })], { hasChildren: true, children: [blk("bulleted_list_item", [sp("versione inglese")])] }),
          blk("bulleted_list_item", [sp("Post su LinkedIn e "), sp("newsletter", { u: true })]),
          blk("heading_2", [sp("Da fare")]),
          blk("to_do", [sp("Preparare il video demo")], { checked: true }),
          blk("to_do", [sp("Scrivere le note di rilascio")], { checked: false }),
          blk("to_do", [sp("Contattare 10 clienti per la beta")], { checked: false }),
          blk("toggle", [sp("Dettagli tecnici")], { hasChildren: true, children: [blk("paragraph", [sp("Build firmata, aggiornamento da GitHub.")]), blk("code", [sp("npm run pack")], { lang: "shell" })] }),
          blk("quote", [sp("Semplice prima di tutto.")]),
          blk("divider"),
          blk("numbered_list_item", [sp("Beta chiusa")]),
          blk("numbered_list_item", [sp("Beta aperta")]),
          blk("numbered_list_item", [sp("Lancio")]),
          blk("child_page", [], { title: "Comunicato stampa" }),
          blk("bookmark", [], { url: "https://github.com/EdoardoDevelop", caption: "Repository" }),
          blk("paragraph", [sp("Ultimo aggiornamento con "), sp("Marco", { mention: true })]),
        ],
      };
      const status: [string, string][] = [["Da fare", "gray"], ["In corso", "blue"], ["Fatto", "green"]];
      const prioOpts: [string, string][] = [["Alta", "red"], ["Media", "yellow"], ["Bassa", "green"]];
      const cells = (title: string, st: string, pr: string, due: string, ok: boolean) => ({
        Nome: { kind: "title", text: title },
        Stato: { kind: "status", text: st, color: status.find((s) => s[0] === st)?.[1] },
        Priorità: { kind: "select", text: pr, color: prioOpts.find((s) => s[0] === pr)?.[1] },
        Scadenza: { kind: "date", text: due, date: due },
        Cliente: { kind: "rich_text", text: ["Rossi Srl", "Bianchi", "Verdi & C."][title.length % 3] },
        Fatturato: { kind: "checkbox", text: "", checked: ok },
      });
      const db = {
        kind: "database", id: "a3", title: "Ticket aperti", icon: { emoji: "🎫" }, cover: "", url: "https://www.notion.so/a3",
        columns: [
          { name: "Nome", kind: "title", options: [] }, { name: "Stato", kind: "status", options: status },
          { name: "Priorità", kind: "select", options: prioOpts }, { name: "Scadenza", kind: "date", options: [] },
          { name: "Cliente", kind: "rich_text", options: [] }, { name: "Fatturato", kind: "checkbox", options: [] },
        ],
        rows: [
          ["Stampante ufficio non stampa", "Da fare", "Alta", day(0), false],
          ["VPN lenta da casa", "In corso", "Media", day(1), false],
          ["Nuovo PC per Giulia", "In corso", "Bassa", day(4), false],
          ["Rinnovo licenze Office", "Da fare", "Media", day(9), false],
          ["Backup NAS fallito", "Fatto", "Alta", day(-1), true],
        ].map(([a, b, c, d, e], i) => ({ id: `r${i}`, url: `https://www.notion.so/r${i}`, icon: null, cover: "", cells: cells(a as string, b as string, c as string, d as string, e as boolean) })),
      };
      const rowOf = (id: string) => db.rows.find((r) => r.id === id)!;
      Object.assign(Bridge, {
        notionOpenPage: async (id: string) => {
          await wait(500);
          const r = db.rows.find((x) => x.id === id);
          if (r) {
            return { kind: "page", id, title: r.cells.Nome.text, icon: null, cover: "", url: r.url, database: "a3",
              props: Object.entries(r.cells).filter(([k]) => k !== "Nome").map(([name, cell]) => ({ name, cell })),
              blocks: [blk("paragraph", [sp("Segnalato al telefono, da richiamare.")]), blk("to_do", [sp("Controllare i driver")])] };
          }
          return id === "a1" ? page : { ...page, id, title: pages.find((p) => p.id === id)?.title ?? "Pagina", icon: { emoji: "📄" }, blocks: page.blocks.slice(1, 6) };
        },
        notionOpenDatabase: async () => { await wait(500); return db; },
        notionBlockText: async () => { await wait(250); },
        notionBlockCheck: async () => { await wait(250); },
        notionBlockAdd: async (_p: string, _a: string | null, kind: string, spans: unknown[]) => { await wait(250); return blk(kind, spans, kind === "to_do" ? { checked: false } : {}); },
        notionBlockRetype: async (_p: string, _id: string, kind: string, spans: unknown[]) => { await wait(250); return blk(kind, spans); },
        notionBlockDelete: async () => { await wait(250); },
        notionPageTitle: async () => { await wait(250); },
        notionRowSet: async (id: string, name: string, kind: string, value: unknown) => {
          await wait(250);
          const r = rowOf(id) as { cells: Record<string, Record<string, unknown>> };
          const c = r.cells[name];
          if (kind === "checkbox") c.checked = value;
          else { c.text = String(value); if (kind === "date") c.date = String(value); c.color = [...status, ...prioOpts].find((s) => s[0] === value)?.[1]; }
          return r;
        },
        notionRowAdd: async (_db: string, title: string, name?: string, _k?: string, value?: string) => {
          await wait(300);
          const r = { id: `r${++n}`, url: "", icon: null, cover: "", cells: cells(title, name === "Stato" ? value ?? "Da fare" : "Da fare", "Bassa", "", false) };
          db.rows.push(r);
          return r;
        },
        notionPageDelete: async () => { await wait(250); },
        notionImage: async () => { throw new Error("no"); },
      });
      State.settings.integrationConfig.notionPins = pages.filter((p) => ["a1", "a3", "a4", "a2"].includes(p.id))
        .map((p) => ({ id: p.id, title: p.title, emoji: p.emoji, url: p.url, database: !!p.database }));
      State.settings.integrationConfig.notionTasks = { id: "db", title: "Attività", emoji: "✅", url: "https://www.notion.so/db", database: true };
      State.settings.integrationConfig.notionInbox = new URLSearchParams(location.search).has("noinbox") ? null
        : { id: "in", title: "Inbox", emoji: "📥", url: "https://www.notion.so/in", database: false };
      await wait(300);
      // &views: three views saved in the settings, chips in the card, priority dots.
      const withViews = new URLSearchParams(location.search).has("views");
      const prio = (name: string, color: string) => [name, color];
      const data: Record<string, unknown> = { tasks, tasksSet: true };
      if (withViews) {
        State.settings.integrationConfig.notionViews = [
          { name: "Oggi", period: "today", days: 7, undated: false, filters: [], sort: "due" },
          { name: "Ufficio", period: "week", days: 7, undated: true, filters: [{ prop: "Contesto", kind: "multi_select", values: ["Ufficio"] }], sort: "priority" },
          { name: "EasyIsland", period: "all", days: 7, undated: true, filters: [], sort: "due" },
        ];
        State.settings.integrationConfig.notionView = "Ufficio";
        data.byView = {
          Oggi: tasks.slice(0, 2),
          Ufficio: [
            { ...tasks[2], priority: prio("Alta", "red") },
            { ...tasks[0], priority: prio("Media", "yellow") },
            { ...tasks[3], priority: prio("Bassa", "green") },
          ],
          EasyIsland: tasks.slice(3),
        };
      }
      State.integrations.integration_notion = { data, error: null, loaded: true, configured: true };
      State.setFocus("integration_notion");
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "rdm": {
      // ?activeIntegrations=integration_rdm — the card with made-up connections (Bridge mocked);
      // &q=rossi: a search; &nolist: no PowerShell module; &cloud / &tied; &many: long multi-vault list.
      const q = new URLSearchParams(location.search);
      const id = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, "0")}`;
      const list = [
        { id: id(1), name: "NAS Rossi", group: "Clienti\\Rossi Srl", host: "192.168.1.10", kind: "RDPConfigured", user: "ROSSI\\admin" },
        { id: id(2), name: "Server Rossi", group: "Clienti\\Rossi Srl", host: "srv01.rossi.local", kind: "RDPConfigured", user: "Administrator" },
        { id: id(3), name: "Firewall Rossi", group: "Clienti\\Rossi Srl", host: "https://192.168.1.1:8443", kind: "WebBrowser", user: "admin" },
        { id: id(4), name: "Router Bianchi", group: "Clienti\\Bianchi", host: "10.0.0.1", kind: "SSHShell", user: "root" },
        { id: id(5), name: "Gestionale", group: "Interni", host: "gest.local", kind: "RDPConfigured", user: "edoardo" },
      ];
      const nolist = q.has("nolist");
      Object.assign(Bridge, {
        rdmSearch: async (text: string) => nolist ? [] : list.filter((e) => text.toLowerCase().split(/\s+/).every((w) => `${e.name} ${e.group} ${e.host} ${e.user}`.toLowerCase().includes(w))),
        rdmOpen: async () => { await wait(200); },
        rdmRecentAdd: async () => {},
        rdmEdit: async () => {},
        rdmFilter: async () => {},
        rdmQuick: async () => {},
      });
      State.settings.integrationConfig.rdmPins = nolist ? [] : [list[4]];
      State.settings.integrationConfig.rdmRecent = nolist ? [] : [list[1], list[3]];
      // &cloud: Devolutions Cloud with a made-up vault (dvc.ts); &tied: «Farmacia Falchi» tied to its folder.
      const cloud = q.has("cloud") || q.has("tied");
      const many = q.has("many");
      if (cloud) {
        const V = "11111111-1111-4111-8111-111111111111";
        const V2 = "22222222-2222-4222-8222-222222222222";
        const vaults = many ? [{ id: V, name: "Edoardo" }, { id: V2, name: "Clienti condivisi" }] : [{ id: V, name: "Edoardo" }];
        const item = (n: number, name: string, kind: string, folder: string, extra: Partial<{ host: string; user: string; cred: string; path: string; vault: string; sub: string }> = {}) =>
          ({ id: id(100 + n), name, kind, folder, path: extra.path ?? "", host: extra.host ?? "", user: extra.user ?? "", cred: extra.cred ?? "", vault: extra.vault ?? V, sub: extra.sub ?? "" });
        const items = [
          item(1, "Easytech", "Group", "", { path: "Easytech" }),
          item(2, "FARMACIA FALCHI", "Group", "Easytech", { path: "Easytech\\FARMACIA FALCHI" }),
          item(3, "COMUNALE 1", "Group", "Easytech\\FARMACIA FALCHI", { path: "Easytech\\FARMACIA FALCHI\\COMUNALE 1" }),
          item(4, "Server farmacia", "RDPConfigured", "Easytech\\FARMACIA FALCHI", { host: "192.168.10.5", user: "FALCHI\\Administrator" }),
          item(5, "Amministratore dominio", "Credential", "Easytech\\FARMACIA FALCHI", { user: "FALCHI\\admin", cred: "Default" }),
          item(6, "Firewall", "WebBrowser", "Easytech\\FARMACIA FALCHI", { host: "https://fw.falchi.local:4444", user: "admin" }),
          item(7, "Lista Password", "Credential", "Easytech\\FARMACIA FALCHI\\COMUNALE 1", { cred: "PasswordList" }),
          item(8, "NAS", "Credential", "Easytech\\FARMACIA FALCHI\\COMUNALE 1", { host: "192.168.10.20", user: "admin", cred: "Default" }),
          item(9, "ROSSI SRL", "Group", "Easytech", { path: "Easytech\\ROSSI SRL" }),
          item(10, "VPN WireGuard", "VPN", "Easytech\\FARMACIA FALCHI", { host: "vpn.falchi.it:51820", user: "tecnico" }),
          item(11, "2FA Microsoft 365", "Credential", "Easytech\\FARMACIA FALCHI", { cred: "OTP", sub: "OTP" }),
          item(12, "Note del server", "DataEntry", "Easytech\\FARMACIA FALCHI", { sub: "SecureNote" }),
        ];
        if (many) {
          const clients = ["STUDIO BIANCHI", "OFFICINA VERDI", "HOTEL MIRAMARE", "CLINICA SAN MARCO", "LOGISTICA NORD", "BAR CENTRALE", "IMPRESA EDIL"];
          let seq = 20;
          for (const c of clients) {
            const fp = `Easytech\\${c}`;
            const slug = c.toLowerCase().replace(/\s+/g, "");
            items.push(item(seq++, c, "Group", "Easytech", { path: fp }));
            items.push(item(seq++, `Server ${c.split(" ")[1] ?? c}`, "RDPConfigured", fp, { host: `srv01.${slug}.local`, user: `${slug}\\admin` }));
            items.push(item(seq++, `Firewall ${c.split(" ")[1] ?? c}`, "SSHShell", fp, { host: `10.10.${seq % 200}.1`, user: "root" }));
            items.push(item(seq++, `Pannello Web`, "WebBrowser", fp, { host: `https://gw.${slug}.it`, user: "admin" }));
            items.push(item(seq++, `Credenziali Amministratore`, "Credential", fp, { user: `admin@${slug}.it`, cred: "Default" }));
          }
          items.push(item(seq++, "Interni", "Group", "", { path: "Interni", vault: V2 }));
          items.push(item(seq++, "Proxmox Sede", "WebBrowser", "Interni", { host: "https://pve.easytech.local:8006", user: "root@pam", vault: V2 }));
          items.push(item(seq++, "Backup NAS", "SFTP", "Interni", { host: "10.0.50.10", user: "backup", vault: V2 }));
        }
        const browse = (vault: string, path: string) => {
          const v = vaults.some((x) => x.id === vault) ? vault : V;
          const p = path.replace(/\\$/, "");
          const folders = new Map<string, { name: string; path: string; count: number }>();
          for (const e of items) {
            if (e.vault !== v) continue;
            const at = e.kind === "Group" ? e.path : e.folder;
            const rest = p ? (at.toLowerCase().startsWith(p.toLowerCase() + "\\") ? at.slice(p.length + 1) : "") : at;
            const name = rest.split("\\")[0];
            if (!name) continue;
            const f = folders.get(name) ?? { name, path: p ? `${p}\\${name}` : name, count: 0 };
            if (e.kind !== "Group") f.count++;
            folders.set(name, f);
          }
          return {
            vault: v,
            path: p,
            vaults,
            folders: [...folders.values()],
            entries: items.filter((e) => e.vault === v && e.kind !== "Group" && e.folder.toLowerCase() === p.toLowerCase()),
          };
        };
        Object.assign(Bridge, {
          dvcWarm: async () => {},
          dvcBrowse: async (vault: string, path: string) => browse(vault, path),
          dvcSearch: async (query: string, limit = 50) => {
            const words = query.toLowerCase().trim().split(/\s+/).filter(Boolean);
            if (!words.length) return [];
            return items
              .filter((e) => words.every((w) => `${e.name} ${e.folder} ${e.host} ${e.user} ${e.kind} ${e.cred} ${e.sub} ${e.sub === "SecureNote" ? "nota" : ""}`.toLowerCase().includes(w)))
              .slice(0, limit);
          },
          dvcDetails: async (_v: string, eid: string) => {
            await wait(200);
            const e = items.find((x) => x.id === eid);
            if (e?.sub === "OTP") return { name: e.name, kind: "Credential", cred: "OTP", sub: "OTP", folder: e.folder, host: "", user: "", domain: "", length: 0, description: "", rows: [], otp: true,
              fields: [{ key: "OTPQRCodeAccountName", value: "admin@falchi.it", secret: false, length: 15 }, { key: "OTPQRCodeApplicationName", value: "Microsoft", secret: false, length: 9 }] };
            if (e?.sub === "SecureNote") return { name: e.name, kind: "DataEntry", cred: "", sub: "SecureNote", folder: e.folder, host: "", user: "", domain: "", length: 0, description: "", rows: [],
              fields: [{ key: "SecureNote", value: "", secret: true, length: 80 }] };
            return e?.cred === "PasswordList"
              ? { name: e.name, kind: "Credential", cred: "PasswordList", folder: e.folder, host: "", user: "", domain: "", length: 0, description: "",
                rows: [{ name: "Router", host: "192.168.1.1", user: "admin", domain: "", length: 14, description: "" }, { name: "Stampante", host: "192.168.1.30", user: "admin", domain: "", length: 0, description: "" }] }
              : { name: e?.name ?? "", kind: e?.kind ?? "", cred: e?.cred ?? "", folder: e?.folder ?? "", host: e?.kind === "WebBrowser" ? "" : e?.host ?? "", url: e?.kind === "WebBrowser" ? e.host : "", user: e?.user ?? "", domain: "", length: e?.kind === "WebBrowser" || e?.kind === "VPN" ? 0 : 16, description: "Accesso amministrativo", rows: [] };
          },
          dvcCopyPassword: async () => { await wait(200); return 30; },
          dvcReveal: async (_v: string, _id: string, _row: number | null, field: string | null = null) => { await wait(200); return field === "SecureNote" ? "Backup notturno alle 2:00.\nNon riavviare durante la chiusura del mese." : "Fa1ch1!2026"; },
          dvcOtp: async () => { await wait(150); return { code: "482913", left: 18 }; },
          dvcCopyOtp: async () => { await wait(150); return 18; },
          dvcNewCredential: async (a: { name: string; folder: string; user: string; password: string; confirm: boolean }) => {
            await wait(300);
            if (!a.confirm) return { preview: [`Nuova credenziale «${a.name}» in «${a.folder}»`, `Utente: ${a.user}`, `Password: ${a.password.length} caratteri`], id: "", rows: [] };
            items.push(item(items.length + 1, a.name, "Credential", a.folder, { user: a.user, cred: "Default" }));
            return { preview: [], id: id(999), rows: [{ row: a.name, userOk: true, passwordOk: true }] };
          },
          dvcEditValues: async (_vault: string, eid: string) => {
            await wait(250);
            const it = items.find((x) => x.id === eid);
            if (!it) throw new Error("Voce non trovata: premi Sincronizza");
            const [dom, usr] = it.user.includes("\\") ? it.user.split("\\") : ["", it.user];
            const kind = it.kind === "Credential" ? (it.cred === "Default" ? "cred" : it.cred === "OTP" ? "otp" : "other")
              : it.kind === "RDPConfigured" ? "rdp" : it.kind === "SSHShell" ? "ssh" : it.kind === "WebBrowser" ? "web" : it.sub === "SecureNote" ? "note" : "other";
            return { kind, name: it.name, description: "", fields: { host: it.host, user: usr, domain: dom } };
          },
          dvcEditEntry: async (a: { id: string; name: string; fields: Record<string, string>; secret: string; confirm: boolean }) => {
            await wait(300);
            const it = items.find((x) => x.id === a.id);
            if (!it) throw new Error("Voce non trovata: premi Sincronizza");
            if (!a.confirm) {
              const lines = [`Modifica di «${it.name}» in «${it.folder}»`];
              if (a.name !== it.name) lines.push(`Nome: ${it.name} → ${a.name}`);
              if ((a.fields.host ?? it.host) !== it.host) lines.push(`Computer: ${it.host} → ${a.fields.host}`);
              if (a.secret) lines.push(`Nuova password: ${a.secret.length} caratteri`);
              if (lines.length === 1) throw new Error("Non hai cambiato niente.");
              return { preview: lines, id: "", rows: [] };
            }
            it.name = a.name;
            if (a.fields.host) it.host = a.fields.host;
            return { preview: [], id: a.id, rows: [{ row: a.name, userOk: true, passwordOk: true }] };
          },
          dvcDeleteEntry: async (a: { id: string; confirm: boolean }) => {
            await wait(300);
            const at = items.findIndex((x) => x.id === a.id);
            const it = items[at];
            if (!it) throw new Error("Voce non trovata: premi Sincronizza");
            if (a.confirm) { items.splice(at, 1); return { preview: [], id: a.id, rows: [] }; }
            return { preview: [`Elimino «${it.name}» da «${it.folder}»`, ...(it.kind === "Credential" ? ["Attenzione: la usano per accedere 2 voci, che resteranno senza credenziale: Server farmacia, NAS"] : []), "Sparisce per chiunque usi questo vault e da EasyIsland non si può annullare."], id: it.name, rows: [] };
          },
          dvcScanQr: async () => {
            await wait(500);
            return { link: "otpauth://totp/Portale%20Fornitori:assistenza%40esempio.it?secret=JBSWY3DPEHPK3PXP&issuer=Portale%20Fornitori", account: "assistenza@esempio.it", service: "Portale Fornitori", from: "screen" };
          },
          dvcNewEntry: async (a: { kind: string; name: string; folder: string; fields: Record<string, string>; secret: string; confirm: boolean }) => {
            await wait(300);
            if (!a.name.trim()) throw new Error("Scrivi un nome per la voce (al massimo 120 caratteri).");
            const shape: Record<string, [string, string, string]> = { otp: ["Credential", "OTP", "OTP"], code: ["Credential", "AccessCode", "AccessCode"], note: ["DataEntry", "", "SecureNote"], email: ["DataEntry", "", "EmailAccount"], wifi: ["DataEntry", "", "Wifi"], asset: ["DataEntry", "", "ITAsset"], rdp: ["RDPConfigured", "", ""], ssh: ["SSHShell", "", ""], web: ["WebBrowser", "", ""] };
            const [kind, cred, sub] = shape[a.kind] ?? ["DataEntry", "", ""];
            if (!a.confirm) {
              const f = a.fields;
              return { preview: [`Nuova voce «${a.name}» (${a.kind}) in «${a.folder}»`, ...["host", "port", "account", "service", "email", "server", "network", "user"].filter((k) => f[k]).map((k) => `${k}: ${f[k]}`), a.kind === "otp" ? "Codice di 6 cifre ogni 30 secondi (SHA1)" : `Segreto: ${a.secret.length} caratteri`], id: "", rows: [] };
            }
            items.push(item(items.length + 1, a.name, kind, a.folder, { user: a.fields.user ?? "", cred, sub, host: a.fields.host ?? "" }));
            return { preview: [], id: id(997), rows: [{ row: a.name, userOk: true, passwordOk: true }] };
          },
          dvcNewPasswordList: async (a: { name: string; folder: string; confirm: boolean }) => {
            await wait(300);
            const src = items.filter((e) => e.folder === a.folder && e.kind === "Credential" && e.cred !== "PasswordList");
            if (!a.confirm) return { preview: [`Nuova «${a.name}» in «${a.folder}» con ${src.length} righe:`, ...src.map((s) => `• ${s.name} — ${s.user}`), "Le credenziali di partenza restano dove sono."], id: "", rows: [] };
            items.push(item(items.length + 1, a.name, "Credential", a.folder, { cred: "PasswordList" }));
            return { preview: [], id: id(998), rows: src.map((s) => ({ row: s.name, userOk: true, passwordOk: true })) };
          },
        });
        if (q.has("tied")) State.settings.integrationConfig.rdmFolders = { "farmacia falchi": { vault: V, path: "Easytech\\FARMACIA FALCHI" } };
        if (many) {
          const toRef = (x: ReturnType<typeof item>) => ({ id: x.id, name: x.name, group: x.folder, host: x.host, kind: x.kind, vault: x.vault, user: x.user, cred: x.cred });
          State.settings.integrationConfig.rdmPins = [toRef(items[3]), toRef(items[4])];
          State.settings.integrationConfig.rdmRecent = [toRef(items[5]), toRef(items[9])];
        }
      }
      Object.assign(Bridge, {
        ...mockClients(),
        zammadSearch: async () => [
          { title: "#31012 VPN non si collega dallo smart working — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/12" },
          { title: "#31008 Certificato backup PBS in scadenza — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/8" },
        ],
      });
      await wait(300);
      const cloudCount = many ? 38 : 6;
      const cloudData = cloud ? { cloud: { on: true, count: cloudCount, vaults: [{ id: "v", name: "Edoardo" }], at: Math.floor(Date.now() / 1000) - 300, error: null } } : {};
      State.integrations.integration_rdm = { data: nolist ? { count: 0, exe: true, protocol: true, ...cloudData } : { count: 214, dataSource: "Ufficio", exe: true, protocol: true, ...cloudData }, error: null, loaded: true, configured: true };
      State.setFocus("integration_rdm");
      island.alert("overview");
      if (q.get("q") || q.has("tied")) {
        await wait(600);
        rdmLookFor(q.get("q") ?? "Farmacia Falchi");
      }
      await wait(1500);
      break;
    }
    case "zammad": {
      // ?activeIntegrations=integration_zammad — the card with made-up tickets (Bridge mocked);
      // &open: ticket 31012 open; &email: and «Email al cliente» chosen; &nuovo: «Nuovo ticket»;
      // &cerca=VPN: the search;
      // &vuoto: not configured yet («Collega il tuo Zammad»); &rifiuta: configured, token refused (401).
      const q = new URLSearchParams(location.search);
      const saved = { "zammad-url": !q.has("vuoto"), "zammad-token": !q.has("vuoto") } as Record<string, boolean>;
      let refused = q.has("rifiuta");
      const ago = (min: number) => new Date(Date.now() - min * 60_000).toISOString();
      const states = [
        { id: 1, name: "new", kind: "new" }, { id: 2, name: "open", kind: "open" },
        { id: 3, name: "pending reminder", kind: "pending" }, { id: 4, name: "closed", kind: "closed" },
      ];
      const priorities = [{ id: 1, name: "1 low" }, { id: 2, name: "2 normal" }, { id: 3, name: "3 high" }];
      const groups = [{ id: 1, name: "Assistenza" }, { id: 2, name: "Sistemi" }, { id: 3, name: "Amministrazione" }];
      const owners = [{ id: 1, name: "— nessuno —" }, { id: 4, name: "Edoardo" }, { id: 5, name: "Marco Verdi" }, { id: 6, name: "Sara Neri" }];
      const row = (id: number, title: string, who: string, state: number, prio: number, owner: number, min: number, articles: number, lateBy = 0) => ({
        id, number: String(31000 + id), title, who, customer: who, group: "Assistenza", state: states[state - 1].name, kind: states[state - 1].kind,
        priority: priorities[prio - 1].name, priority_id: prio, owner: owners.find((o) => o.id === owner && owner > 1)?.name ?? "", owner_id: owner,
        created: ago(min + 60), updated: ago(min), escalation_at: lateBy ? ago(lateBy) : "", articles, url: `https://help.example.it/#ticket/zoom/${id}`,
      });
      const lists: Record<string, ReturnType<typeof row>[]> = {
        my_assigned: [
          row(12, "VPN non si collega dallo smart working", "Farmacia Falchi", 2, 3, 4, 12, 4, 30),
          row(9, "Stampante etichette ferma in magazzino", "Rossi Srl", 3, 2, 4, 95, 6),
          row(7, "Nuovo utente per la segreteria", "Studio Bianchi", 2, 1, 4, 60 * 26, 2),
        ],
        all_unassigned: [
          row(14, "Posta non arriva su Outlook", "Comune di Prova", 1, 4 - 1, 1, 4, 1),
          row(13, "Rinnovo certificato SSL del sito", "Rossi Srl", 1, 2, 1, 50, 1),
        ],
        all_escalated: [],
      };
      const detail = {
        id: 12, number: "31012", title: "VPN non si collega dallo smart working", url: "https://help.example.it/#ticket/zoom/12",
        customer: "Anna Bianchi", customer_email: "anna.bianchi@falchi.example.it", customer_phone: "+39 02 9845 1120",
        customer_id: 70, org: "Farmacia Falchi", group: "Assistenza", group_id: 1, groups, kind: "open",
        escalation_at: ago(30), time_unit: 25, tags: ["VPN", "L2TP", "Urgente"],
        state_id: 2, priority_id: 3, owner_id: 4,
        created: ago(60 * 5), updated: ago(12), pending: "", states, priorities, owners, me: 4, reply_to: "anna.bianchi@falchi.example.it",
        reply_all: ["direzione@falchi.example.it", "ced@falchi.example.it"], in_reply_to: "<4@falchi.example.it>",
        articles: [
          { id: 1, from: "Anna Bianchi <anna.bianchi@falchi.example.it>", to: "assistenza@example.it", cc: "direzione@falchi.example.it",
            sender: "Customer", kind: "email", internal: false, at: ago(60 * 5), subject: "VPN",
            text: "Buongiorno,\nda stamattina il client VPN dal portatile di casa resta su «Connessione in corso» e poi va in errore 809.\n[[img:101]]\nIeri funzionava. Allego anche i log della diagnostica.\n\nGrazie,\nAnna",
            attachments: [
              { id: 101, name: "errore-vpn-809.png", size: 48200, mime: "image/png", inline: true },
              { id: 102, name: "log-connessione.txt", size: 14680, mime: "text/plain", inline: false },
              { id: 103, name: "diagnostica-rete.pdf", size: 245760, mime: "application/pdf", inline: false },
            ],
            files: ["log-connessione.txt", "diagnostica-rete.pdf"] },
          { id: 2, from: "Edoardo", to: "", cc: "", sender: "Agent", kind: "note", internal: true, at: ago(60 * 4), subject: "", time_unit: 15,
            text: "Il firewall è stato aggiornato ieri sera: probabilmente la regola L2TP è sparita. Controllo su RDM.", attachments: [], files: [] },
          { id: 3, from: "Edoardo <assistenza@example.it>", to: "anna.bianchi@falchi.example.it", cc: "", sender: "Agent", kind: "email", internal: false, at: ago(60 * 3), subject: "VPN",
            text: "Buongiorno Anna,\nstiamo verificando la configurazione del firewall. Le scrivo appena ho novità.", attachments: [], files: [] },
          { id: 4, from: "Anna Bianchi <anna.bianchi@falchi.example.it>", to: "assistenza@example.it", cc: "", sender: "Customer", kind: "email", internal: false, at: ago(12), subject: "Re: VPN",
            text: "Grazie! Mi serve entro le 15 per la riunione.\n[immagine]\n\nIl giorno 9 dic, Edoardo ha scritto:\n> Buongiorno Anna,\n> stiamo verificando la configurazione del firewall.", attachments: [], files: [] },
        ],
      };
      // Tiny real PNG generated via canvas in browser preview (pure client-side, zero network).
      const mockInlinePng = () => {
        try {
          const cv = document.createElement("canvas");
          cv.width = 320;
          cv.height = 112;
          const ctx = cv.getContext("2d");
          if (ctx) {
            ctx.fillStyle = "#161a24";
            ctx.fillRect(0, 0, 320, 112);
            ctx.fillStyle = "#232938";
            ctx.fillRect(0, 0, 320, 26);
            ctx.fillStyle = "#f4505e";
            ctx.beginPath(); ctx.arc(14, 13, 4, 0, Math.PI * 2); ctx.fill();
            ctx.fillStyle = "#e5e7eb";
            ctx.font = "600 11px Segoe UI, sans-serif";
            ctx.fillText("Connessione VPN — Errore 809", 28, 17);
            ctx.fillStyle = "#cbd5e1";
            ctx.font = "11px Consolas, monospace";
            ctx.fillText("Impossibile stabilire la connessione al server.", 14, 52);
            ctx.fillStyle = "#f59e0b";
            ctx.fillText("Porta UDP 500/4500 non raggiungibile", 14, 72);
            ctx.fillStyle = "#64748b";
            ctx.fillText("Gateway: vpn.falchi.it", 14, 92);
            return cv.toDataURL("image/png");
          }
        } catch {}
        return "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAAECAIAAAAmkwkpAAAACXBIWXMAAA7EAAAOxAGVKw4bAAAAEklEQVR42mP8z8AARAwMjIwwBgAE/gH+w9z/swAAAABJRU5ErkJggg==";
      };
      Object.assign(Bridge, {
        zammadTickets: async (view: string | null) => {
          await wait(150);
          if (!saved["zammad-url"]) throw new Error("Scrivi l'indirizzo di Zammad (https://…) in Impostazioni → Integrazioni");
          if (!saved["zammad-token"]) throw new Error("Incolla il token di accesso in Impostazioni → Integrazioni → Zammad");
          if (refused) throw new Error("Token non valido o scaduto (401)");
          const v = view && view in lists ? view : "my_assigned";
          return {
            overviews: [
              { link: "my_assigned", name: "I miei ticket assegnati", count: lists.my_assigned.length },
              { link: "all_unassigned", name: "Non assegnati e aperti", count: lists.all_unassigned.length },
              { link: "all_escalated", name: "Ticket in escalation", count: 0 },
            ],
            view: v, me: 4, tickets: lists[v],
          };
        },
        zammadTicket: async () => { await wait(150); return { ...detail }; },
        zammadSave: async (_id: number, patch: { title?: string; state_id?: number; owner_id?: number; priority_id?: number; group_id?: number; pending?: string }) => {
          await wait(280);
          if (patch.title) detail.title = patch.title;
          if (patch.state_id != null) { detail.state_id = patch.state_id; detail.kind = states.find((x) => x.id === patch.state_id)?.kind ?? "open"; }
          if (patch.owner_id != null) detail.owner_id = patch.owner_id;
          if (patch.priority_id != null) detail.priority_id = patch.priority_id;
          if (patch.group_id != null) { detail.group_id = patch.group_id; detail.group = groups.find((g) => g.id === patch.group_id)?.name ?? ""; }
          if (patch.pending != null) detail.pending = patch.pending;
          detail.updated = new Date().toISOString();
          return { ...detail };
        },
        zammadFind: async (query: string) => {
          await wait(200);
          const all = [...lists.my_assigned, ...lists.all_unassigned, row(5, "VPN lenta dopo il cambio del router", "Farmacia Falchi", 4, 2, 5, 60 * 24 * 30, 5)];
          const words = query.toLowerCase().split(/\s+/).filter(Boolean);
          return all.filter((r) => words.some((w) => `${r.number} ${r.title} ${r.who}`.toLowerCase().includes(w)));
        },
        zammadTag: async (_id: number, tag: string, remove: boolean) => {
          await wait(150);
          detail.tags = remove ? detail.tags.filter((x) => x !== tag) : [...detail.tags, tag];
          return [...detail.tags];
        },
        zammadMerge: async () => { await wait(300); return null; },
        zammadHistory: async () => {
          await wait(200);
          return [
            { at: ago(12), who: "Anna Bianchi", what: "ha aggiunto un messaggio" },
            { at: ago(60 * 3), who: "Edoardo", what: "stato: new → open" },
            { at: ago(60 * 4), who: "Edoardo", what: "ha aggiunto il tag «VPN»" },
            { at: ago(60 * 5), who: "Anna Bianchi", what: "ha creato il ticket" },
          ];
        },
        zammadTextModules: async () => {
          await wait(200);
          return [
            { id: 1, name: "Presa in carico", keywords: "presa", html: "<div>Buongiorno #{ticket.customer.firstname},</div><div>abbiamo <b>preso in carico</b> la richiesta #{ticket.number}: la ricontattiamo appena possibile.</div>", text: "Buongiorno #{ticket.customer.firstname},\nabbiamo preso in carico la richiesta #{ticket.number}: la ricontattiamo appena possibile." },
            { id: 2, name: "Chiusura", keywords: "chiudo", text: "Buongiorno, chiudiamo il ticket: se il problema si ripresenta basta rispondere a questa email." },
          ];
        },
        zammadSignatures: async () => {
          await wait(200);
          return { zammad_id: 1, zammad: "<br>Edoardo<br><b>Assistenza tecnica</b><br>", mine: await Bridge.zammadOwnSignature() ?? "" };
        },
        zammadOwnSignature: async () => localStorage.getItem("dev-firma")
          ?? '<table style="font-family:Calibri"><tbody><tr><td style="padding:0 12px 0 0;border-right:3px solid #f59e0b;font-size:15px"><b>Edoardo</b><br><span style="color:#6b7280">Assistenza tecnica</span></td><td style="padding:0 0 0 12px;font-size:12px">Tel. 02 0000 0000<br><a href="https://example.it">example.it</a></td></tr></tbody></table>',
        zammadForm: async () => { await wait(150); return { groups, priorities }; },
        zammadContacts: async (query: string) => {
          await wait(150);
          return [
            { id: 70, name: "Anna Bianchi", email: "anna.bianchi@falchi.example.it", org_name: "Farmacia Falchi" },
            { id: 71, name: "Paolo Falchi", email: "paolo@falchi.example.it", org_name: "Farmacia Falchi" },
          ].filter((c) => `${c.name} ${c.email} ${c.org_name}`.toLowerCase().includes(query.toLowerCase()));
        },
        zammadCustomerCreate: async (c: { firstname: string; lastname: string; email: string; organization: string }) => {
          await wait(200);
          return { id: 90, name: `${c.firstname} ${c.lastname}`.trim(), email: c.email, org_name: c.organization };
        },
        zammadCreate: async () => { await wait(300); return { id: 12, number: "31012" }; },
        zammadImage: async () => { await wait(120); return mockInlinePng(); },
        zammadAttachmentSave: async (_t: number, _a: number, _id: number, name: string) => {
          await wait(180);
          return `C:\\Users\\Edoardo\\Downloads\\${name}`;
        },
        zammadArticle: async (_id: number, a: { kind: string; text: string; html?: string; to?: string; cc?: string; subject?: string; time_unit?: number | null; files?: { name: string; data: string }[] }) => {
          (window as unknown as { zmSent?: unknown }).zmSent = a;
          await wait(250);
          detail.articles.push({ id: detail.articles.length + 1, from: "Edoardo", to: a.kind === "email" ? a.to ?? "" : "", cc: a.cc ?? "", sender: "Agent", kind: a.kind,
            internal: a.kind === "note", at: new Date().toISOString(), subject: a.subject ?? "", text: a.text, time_unit: a.time_unit ?? undefined,
            attachments: (a.files ?? []).map((f, i) => ({ id: 500 + i, name: f.name, size: Math.round(f.data.length * 0.75), mime: "", inline: false })), files: [] } as unknown as (typeof detail.articles)[number]);
          return { ...detail, articles: [...detail.articles] };
        },
        widgetRefresh: async () => {},
        secretPresent: async (key: string) => saved[key] ?? false,
        secretSet: async (key: string, value: string) => {
          await wait(200);
          saved[key] = !!value;
          if (key === "zammad-token") refused = false;
        },
        openZammad: async () => {},
        // &consiglio: the ticket's «Consiglio IA» with one older version (ticket_advice.rs).
        ticketAdviceGet: async (id: number) => q.has("consiglio") ? {
          id, title: detail.title, closed: false, error: "", updating: false,
          current: { at: "2026-11-04 09:40", why: "news", articles: 4, text: [
            "Novità: il cliente conferma che la stampante è in rete ma non stampa dal gestionale.", "",
            "Situazione", "La stampante della farmacia non riceve i lavori da WinFarm dopo il cambio del router; dal PC stampa la pagina di prova.", "",
            "Cosa fare", "1. Controllare che l'IP della stampante non sia cambiato (il nuovo router assegna gli indirizzi da 192.168.1.100).",
            "2. Fissare l'IP nel router o sulla stampante e aggiornare la porta in Windows.",
            "3. Come nel ticket #30871 (Comunale 2): in WinFarm reimpostare la stampante predefinita.", "",
            "Bozza di risposta", "Buongiorno, grazie della conferma. Ci colleghiamo tra poco per fissare l'indirizzo della stampante: non serve che facciate nulla.",
          ].join("\n") },
          history: [{ at: "2026-11-03 16:12", why: "chat", articles: 2,
            text: ["Situazione", "La stampante non stampa da WinFarm.", "", "Cosa fare", "1. Chiedere se stampa la pagina di prova.", "2. Controllare la coda di stampa."].join("\n") }],
        } : null,
        ticketAdviceRefresh: async () => true,
        zammadSearch: async () => [
          { title: "#31012 VPN non si collega dallo smart working — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/12" },
          { title: "#31008 Backup PBS notturno completato con avviso — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/8" },
        ],
        ...mockClients(),
      });
      State.widgetStatus.integration_zammad = q.has("vuoto") || q.has("rifiuta") ? {
        id: "integration_zammad", level: "error", at: Math.floor(Date.now() / 1000) - 40,
        summary: q.has("vuoto") ? "Scrivi l'indirizzo di Zammad (https://…) in Impostazioni → Integrazioni" : "Token non valido o scaduto (401)", fields: [],
      } : {
        id: "integration_zammad", level: "ok", at: Math.floor(Date.now() / 1000) - 40,
        summary: "2 non assegnati · 3 assegnati a te", fields: [],
      };
      State.setFocus("integration_zammad");
      State.isPinned = true;
      island.alert("overview");
      if (q.has("open") || q.has("email")) {
        await wait(1200);
        document.querySelector<HTMLElement>(".zm-row")?.click();
        await wait(400);
        if (q.has("email")) document.querySelectorAll<HTMLElement>(".zm-tab")[1]?.click();
      }
      if (q.has("nuovo")) {
        await wait(1200);
        document.querySelector<HTMLElement>(".zm-head-actions .zm-btn.primary")?.click();
      }
      if (q.get("cerca")) {
        await wait(1200);
        const input = document.querySelector<HTMLInputElement>('.zm-card [data-k="q"]');
        if (input) { input.value = q.get("cerca")!; input.dispatchEvent(new Event("input")); }
      }
      await wait(1500);
      break;
    }
    case "usage": {
      // ?activeIntegrations=integration_claude_usage — the plan in the header and on the card;
      // &stale: numbers 7 hours old, Claude Code's login expired (grey in the header);
      // the other engines below; &motore=openrouter (opencode, antigravity): that one in the header.
      await wait(300);
      const now = Math.floor(Date.now() / 1000);
      const q0 = new URLSearchParams(location.search);
      const stale = q0.has("stale");
      State.widgetStatus.integration_claude_usage = {
        id: "integration_claude_usage", level: "warn", at: now - 30,
        summary: "Piano: 5 ore 12% · settimana 83% (quasi al limite)",
        plan: { fiveHour: [12, now + 2 * 3600 + 600], sevenDay: [83, now + 3 * 86_400], at: stale ? now - 7 * 3600 : now - 30 },
        fields: [
          { label: "Piano · 5 ore", value: "12% · si azzera tra 2 h 10" },
          { label: "Piano · settimana", value: "83% · si azzera gio 9:00" },
          ...(stale ? [{ label: "Piano aggiornato", value: "7 h fa · l'accesso di Claude Code è scaduto: torna usando Claude Code nel terminale o in VS Code" }] : []),
          { label: "Ultime 5 ore", value: "1,2 M token" },
        ],
      };
      // The other engines (engine_usage.rs), as the card and the header's clicks show them.
      const st = State.widgetStatus.integration_claude_usage;
      st.engines = [
        { id: "subscription", name: "Claude Code", color: "#D97757", level: "warn", summary: st.summary, fields: st.fields, at: st.plan!.at!,
          gauge: [{ label: "5h", pct: 12, text: "12%" }, { label: "7g", pct: 83, text: "83%" }] },
        { id: "opencode", name: "opencode", color: "#F5A524", level: "ok", summary: "Oggi 336 mila token · 7 giorni 405 mila", at: now,
          fields: [{ label: "Oggi", value: "336 mila token" }, { label: "7 giorni", value: "405 mila token · 1 richiesta" }, { label: "Modelli", value: "freellmapi/auto 100%" }],
          gauge: [{ label: "oggi", pct: null, text: "336 mila" }] },
        { id: "antigravity", name: "Antigravity", color: "#4C8BF5", level: "ok", summary: "Oggi 45 mila token · 7 giorni 120 mila", at: now,
          fields: [{ label: "Oggi", value: "45 mila token · 6 chiamate" }, { label: "Fonte", value: "solo le risposte date in EasyIsland" }],
          gauge: [{ label: "oggi", pct: null, text: "45 mila" }] },
        { id: "openrouter", name: "OpenRouter", color: "#8B8FF8", level: "ok", summary: "credito $3,53 · oggi $0,00", at: now,
          fields: [{ label: "Credito", value: "$3,53 rimasti su $15,00" }, { label: "Questo mese", value: "$0,40" }],
          gauge: [{ label: "credito", pct: 76, text: "$3,53" }] },
      ];
      if (q0.get("motore")) State.settings.integrationConfig.planEngine = q0.get("motore")!;
      State.setFocus("integration_claude_usage");
      State.isPinned = true;
      island.alert("overview");
      await wait(2500);
      break;
    }
    case "meteo": {
      // ?activeIntegrations=integration_weather&sky=rain (sun, moon, fog, snow, storm…):
      // the sky on the Meteo pill; &idle shows it on the idle character instead (Claude Code focused).
      await wait(300);
      const q = new URLSearchParams(location.search);
      State.widgetStatus.integration_weather = {
        id: "integration_weather", level: "warn", at: Math.floor(Date.now() / 1000) - 60,
        summary: "Bologna: 14°, pioggia probabile a breve (80%)", sky: q.get("sky") ?? "rain",
        fields: [{ label: "Cielo", value: "pioggia" }, { label: "Pioggia (prossime 3 ore)", value: "80%" }],
        // The card's data (probes.rs forecast_of); &night for the night sky.
        forecast: {
          place: "Bologna", temp: 14.3, feels: 12, humidity: 71, wind: 9, windDir: 225,
          day: !q.has("night"), sky: q.get("sky") ?? "rain",
          text: ({ sun: "sereno", moon: "sereno", "sun-cloud": "poco nuvoloso", "moon-cloud": "poco nuvoloso", cloud: "coperto", fog: "nebbia", snow: "neve", storm: "temporale" } as Record<string, string>)[q.get("sky") ?? ""] ?? "pioggia debole",
          sunrise: "07:21", sunset: "18:40", uv: 2,
          hourly: Array.from({ length: 12 }, (_, i) => ({
            hour: String((14 + i) % 24).padStart(2, "0"), temp: 14 - i * 0.4,
            sky: ["rain", "rain", "drizzle", "cloud", "cloud", "sun-cloud", "moon-cloud", "moon", "moon", "moon", "cloud", "fog"][i],
            rain: [80, 70, 45, 20, 10, 0, 0, 0, 0, 5, 10, 15][i],
          })),
          daily: ["rain", "sun-cloud", "sun", "cloud", "storm", "snow", "fog"].map((sky, i) => ({
            date: new Date(Date.now() + i * 86400000).toISOString().slice(0, 10),
            max: [18, 20, 22, 19, 16, 6, 12][i], min: [9, 10, 11, 12, 10, -1, 6][i], sky, text: sky,
            rain: [90, 20, 0, 10, 70, 60, 5][i],
          })),
        },
      };
      if (q.has("idle")) {
        State.settings.integrationConfig.weatherOnCharacter = true;
        State.setFocus(CLAUDE);
      } else State.setFocus("integration_weather");
      State.isPinned = true;
      island.alert("overview");
      await wait(2500);
      break;
    }
    case "actions": {
      // The ⚡ tab: the user's quick actions and the suggestions for the app in front.
      await wait(300);
      const base = { args: "", script: "", shell: "powershell" as const, prompt: "", input: "clipboard" as const, confirm: true, hotkey: "", target: "" };
      State.settings.actions = [
        { ...base, id: "a1", name: "Portale clienti", icon: "i:globe", color: "#38BDF8", kind: "url", target: "https://example.com" },
        { ...base, id: "a2", name: "Desktop remoto", icon: "i:remote", color: "#A78BFA", kind: "app", target: "mstsc" },
        { ...base, id: "a3", name: "Spooler", icon: "i:printer", color: "#F5A524", kind: "script", script: "Restart-Service Spooler" },
        { ...base, id: "a4", name: "Spiega errore", icon: "i:bolt", color: "#22C55E", kind: "prompt", prompt: "Spiega questo errore", hotkey: "Ctrl+Alt+E" },
        { ...base, id: "a5", name: "Server Rossi", icon: "i:remote", color: "#A78BFA", kind: "app", target: "mstsc", folder: "i:remote Clienti" },
        { ...base, id: "a6", name: "Server Bianchi", icon: "i:remote", color: "#A78BFA", kind: "app", target: "mstsc", folder: "i:remote Clienti" },
        { ...base, id: "a7", name: "Pulizia temp", icon: "i:printer", color: "#F5A524", kind: "script", script: "cleanmgr", folder: "Manutenzione" },
      ];
      State.foreground = { exe: "outlook.exe", title: "Posta in arrivo - Outlook" };
      island.alert("actions");
      // The tab grows to fit four actions: give it time to settle.
      await wait(4000);
      break;
    }
    case "finished": {
      // The "ha finito" card with a long answer and «Continua» (try &islandHeight=440:
      // the island must keep its height while typing in the field).
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      const t = State.tasks.find((x) => x.id === CLAUDE);
      if (!t) break;
      t.name = "easyisland";
      t.sessionHost = "terminal";
      t.sessionPid = { pid: 1234, exe: "claude.exe" };
      t.lastMessage = Array.from({ length: 12 }, (_, i) =>
        `- **Punto ${i + 1}:** una riga di risposta abbastanza lunga da andare a capo nella card dell'isola.`).join("\n");
      State.updateTask(CLAUDE, "finished");
      State.setFocus(CLAUDE);
      State.isPinned = true;
      island.alert("finished");
      await wait(900);
      break;
    }
    case "rewrite": {
      // "Sostituisci": a mail paragraph selected in Outlook, before and after.
      // &loading stops on the wait; &changed on the selection that moved.
      await wait(300);
      const p = new URLSearchParams(location.search);
      State.rewrite = {
        id: "scene", label: "Più formale", prompt: "",
        original: "Ciao Marco, ti giro il preventivo, dacci un'occhiata quando puoi e fammi sapere se va bene così o se c'è da cambiare qualcosa.",
        result: p.has("loading") ? "" : "Gentile Marco,\n\nLe inoltro il preventivo richiesto. Quando avrà modo di esaminarlo, Le chiedo cortesemente di farmi sapere se è adeguato o se desidera apportare delle modifiche.\n\nCordiali saluti",
        status: p.has("loading") ? "loading" : "ready",
        message: p.has("changed") ? "La selezione è cambiata e non ho sostituito niente: selezionala di nuovo o usa «Copia»." : "",
        // &plain: a selection without formatting; &lost: formatting the model did not keep.
        formatted: !p.has("plain") && !p.has("lost"),
        lost: p.has("lost"),
      };
      State.rewrite.formattedText = State.rewrite.formatted ? State.rewrite.result : "";
      State.isPinned = true;
      island.alert("rewrite");
      await wait(900);
      break;
    }
    case "drop":
      await wait(300);
      island.alert("upload");
      await wait(2500);
      break;
    case "diff": {
      // Edits as the relay sends them (hook/src/diff.rs), through the real handler.
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      const cwd = "C:\\Users\\Edoardo\\WORK\\easyisland";
      const edit = (file: string, diff: object) => {
        const tool_input = { file_path: `${cwd}\\${file}` };
        handleHook(island, { hook_event_name: "PreToolUse", cwd, tool_name: "Edit", tool_input });
        handleHook(island, { hook_event_name: "PostToolUse", cwd, tool_name: "Edit", tool_input,
          easyisland_diff: { file: tool_input.file_path, ...diff } });
      };
      session("working", ["Read · src/views/ticker.ts"]);
      island.alert("overview");
      edit("src\\views\\ticker.ts", { added: 3, removed: 1, too_big: false, hunks: [{ old: 52, new: 52, lines: [
        " function setText(row: Row, text: string) {",
        "   if (row.text === text) return;",
        "-  row.shimmer.textContent = text;",
        "+  row.text = text;",
        "+  fill(row.shimmer, text);",
        "+  fill(row.dim, text);",
        " }",
      ] }] });
      edit("src\\core\\state.ts", { added: 2, removed: 0, too_big: false, hunks: [{ old: 0, new: 0, lines: [
        "   stepIndex: number;", "+  stepSeq?: number;", "+  lastMessage?: string | null;",
      ] }] });
      edit("src\\core\\state.ts", { added: 1, removed: 1, too_big: false, hunks: [{ old: 640, new: 642, lines: [
        "   appendStep(id: string, step: string) {", "-    t.stepIndex = 0;", "+    t.stepSeq = 0;", "   }",
      ] }] });
      edit("dist\\bundle.js", { added: 5200, removed: 4100, too_big: true, hunks: [] });
      await wait(2500);
      break;
    }
    case "documento": {
      // The chat asks to write a Word document (documents.rs): Consenti / Nega.
      await wait(300);
      handleHook(island, {
        hook_event_name: "PermissionRequest",
        easyisland_chat: true,
        request_id: "doc-1",
        tool_name: "mcp__easyisland__document_create",
        tool_input: {
          template: "Preventivo Easytech",
          title: "Preventivo Farmacia Rossi",
          values: { cliente: "Farmacia Rossi" },
          body: "Come da accordi telefonici, le inviamo il preventivo per l'assistenza.",
          rows: [{ descrizione: "Assistenza", quantita: 3, prezzo: 45 }, { descrizione: "Switch 8 porte", prezzo: 60 }],
          pdf: true,
          folder: "%USERPROFILE%\\OneDrive - Easytech SRL\\WORK\\Preventivi",
        },
      });
      break;
    }
    case "domanda": {
      // Claude Code in the chat asks with options (AskUserQuestion, claude_cli.rs on_control);
      // `&piano`: its plan (ExitPlanMode) instead; `&multi`: two questions, the second with several picks;
      // `&agy`: Antigravity's plan card (with `&chatEngine=antigravity`).
      await wait(300);
      const q = new URLSearchParams(location.search);
      const plan = q.has("piano");
      // `&agy`: Antigravity's plan after a turn in «Piano» (antigravity.rs take_plan), no request.
      if (q.has("agy")) {
        State.chat.mode = "plan";
        State.chat.plan = "# Piano\n1. Leggo il listino 2026\n2. Creo il preventivo dal modello\n3. Ne faccio il PDF";
        State.chatHistory = [{ id: 1, role: "user", content: "Prepara il preventivo per la Farmacia Rossi" }, { id: 2, role: "assistant", engine: "antigravity", content: "Ho preparato il piano: appena lo approvi, procedo." }];
        State.isPinned = true;
        island.alert("prompt");
        break;
      }
      const questions = [{
        question: "Per il preventivo della Farmacia Rossi quale listino uso?",
        header: "Listino",
        multiSelect: false,
        options: [
          { label: "Listino 2026", description: "Prezzi aggiornati a ottobre, ricarico 30 %" },
          { label: "Listino cliente", description: "Gli sconti concordati con la farmacia l'anno scorso" },
          { label: "Prezzi del portale", description: "Cerco ora i prezzi del fornitore" },
        ],
      }];
      if (q.has("multi")) {
        questions.push({
          question: "Cosa metto nel preventivo?",
          header: "Righe",
          multiSelect: true,
          options: [
            { label: "Switch 8 porte", description: "" },
            { label: "Installazione", description: "3 ore" },
            { label: "Assistenza annuale", description: "" },
          ],
        });
      }
      handleHook(island, {
        hook_event_name: "PermissionRequest",
        easyisland_chat: true,
        request_id: "ask-chat-1",
        tool_name: plan ? "ExitPlanMode" : "AskUserQuestion",
        tool_input: plan
          ? { plan: "1. Leggo il listino 2026 e i prezzi del portale\n2. Creo il preventivo dal modello «Preventivo Easytech»\n3. Ne faccio il PDF e lo metto nel Vassoio" }
          : { questions },
      });
      break;
    }
    case "pdf": {
      // The chat asks to merge PDFs (pdfpages.rs): Consenti / Nega.
      await wait(300);
      handleHook(island, {
        hook_event_name: "PermissionRequest",
        easyisland_chat: true,
        request_id: "pdf-1",
        tool_name: "mcp__easyisland__pdf_merge",
        tool_input: {
          files: ["Preventivo Farmacia Rossi.pdf", { path: "Condizioni generali.pdf", pages: "1-2" }, "Schede tecniche.docx"],
          filename: "Offerta Farmacia Rossi",
        },
      });
      break;
    }
    case "agents": {
      // Codex as the relay forwards it (hook/src/agents.rs), opencode waiting for a form (opencode_agent.rs).
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      const codex = { id: "codex", name: "Codex", color: "#10A37F" };
      const opencode = { id: "opencode", name: "opencode", color: "#FAB283" };
      const cwd = "C:\\Users\\Edoardo\\WORK\\gestionale";
      handleHook(island, { hook_event_name: "SessionStart", cwd, easyisland_agent: codex });
      handleHook(island, { hook_event_name: "UserPromptSubmit", cwd, prompt: "Correggi il calcolo dell'IVA", easyisland_agent: codex });
      handleHook(island, { hook_event_name: "PreToolUse", cwd, tool_name: "Bash", tool_input: { command: "cargo test" }, easyisland_agent: codex });
      handleHook(island, { hook_event_name: "PostToolUse", cwd, tool_name: "Patch", easyisland_agent: codex,
        easyisland_diffs: [
          { file: "src/iva.rs", added: 2, removed: 1, too_big: false, hunks: [{ old: 0, new: 0, lines: [" fn iva(x: f64) -> f64 {", "-    x * 0.20", "+    // aliquota ordinaria", "+    x * 0.22", " }"] }] },
          { file: "CHANGELOG.md", added: 1, removed: 0, too_big: false, hunks: [{ old: 0, new: 0, lines: ["+- IVA al 22%"] }] },
        ] });
      handleHook(island, { hook_event_name: "SessionStart", cwd: "C:\\Users\\Edoardo\\WORK\\sito", easyisland_agent: opencode, easyisland_host: "opencode" });
      handleHook(island, { hook_event_name: "Notification", cwd: "C:\\Users\\Edoardo\\WORK\\sito", easyisland_agent: opencode, easyisland_host: "opencode",
        easyisland_waiting: true, message: "Aspetta una risposta: Conferma della pubblicazione" });
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "agenti": {
      // The Agenti tab with two agents: Claude Code at work and opencode as
      // opencode_agent.rs forwards it, so the switch bar shows (.agent-switch).
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      session("working", ["Read · src/views/views.ts", "Edit · src/views/integrations.ts"]);
      const opencode = { id: "opencode", name: "opencode", color: "#FAB283" };
      const cwd = "C:\\Users\\Edoardo\\WORK\\gestionale";
      handleHook(island, { hook_event_name: "SessionStart", cwd, easyisland_agent: opencode, easyisland_host: "opencode" });
      handleHook(island, { hook_event_name: "UserPromptSubmit", cwd, prompt: "Aggiungi l'export in CSV",
        easyisland_agent: opencode, easyisland_host: "opencode" });
      handleHook(island, { hook_event_name: "PreToolUse", cwd, tool_name: "Read", tool_input: { file_path: `${cwd}\\src\\export.rs` },
        easyisland_agent: opencode, easyisland_host: "opencode" });
      // ?claude: the chip of Claude Code selected instead of opencode's.
      State.setFocus(new URLSearchParams(location.search).has("claude") ? CLAUDE : "agent:opencode");
      State.isPinned = true;
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "custom": {
      // An integration made from the chat (custom.rs): «Preventivi», with rows and totals.
      await wait(300);
      const field = (o: Partial<CustomField>): CustomField =>
        ({ id: "", label: "", kind: "text", options: [], required: false, default: "", help: "", columns: [], formula: "", ...o });
      State.customs = [{
        id: "preventivi", name: "Preventivi", icon: "🧾", color: "#22C55E", description: "Preventivi per i clienti", enabled: true, titleField: "cliente",
        fields: [
          field({ id: "numero", label: "Numero", kind: "counter", prefix: "PREV-{anno}-", digits: 3 }),
          field({ id: "cliente", label: "Cliente", required: true }),
          field({ id: "data", label: "Data", kind: "date", default: "oggi" }),
          field({ id: "voci", label: "Voci", kind: "rows", columns: [
            { id: "descrizione", label: "Descrizione", kind: "text", options: [] },
            { id: "quantita", label: "Quantità", kind: "number", options: [] },
            { id: "prezzo", label: "Prezzo", kind: "money", options: [] },
            { id: "totale_riga", label: "Totale", kind: "computed", options: [], formula: "quantita*prezzo" }] }),
          field({ id: "imponibile", label: "Imponibile", kind: "computed", formula: "sum(totale_riga)" }),
          field({ id: "iva", label: "IVA 22%", kind: "computed", formula: "imponibile*0,22" }),
          field({ id: "totale", label: "Totale", kind: "computed", formula: "imponibile+iva", summary: true }),
          field({ id: "pagamento", label: "Pagamento", kind: "select", options: ["Bonifico 30 gg", "Rimessa diretta"] }),
          field({ id: "urgente", label: "Urgente", kind: "checkbox" }),
          field({ id: "motivo", label: "Motivo dell'urgenza", showIf: "urgente" }),
        ],
        template: "# Preventivo per {{cliente}}\n\n| Voce | Q.tà | Prezzo |\n|---|---|---|\n{{#voci}}| {{descrizione}} | {{quantita}} | {{prezzo}} |\n{{/voci}}\n\n**Totale: {{totale}}**",
        actions: [
          { label: "Salva", kind: "save", prompt: "", url: "", quick: "", database: "", format: "" },
          { label: "Crea il documento", kind: "document", prompt: "", url: "", quick: "", database: "", format: "html" },
          { label: "Compila da una mail", kind: "fill", prompt: "", url: "", quick: "", database: "", format: "" },
          { label: "Esporta CSV", kind: "export", prompt: "", url: "", quick: "", database: "", format: "" },
          { label: "Chiedi un testo d'accompagnamento", kind: "ai", prompt: "Scrivi una mail breve per mandare il preventivo a {{cliente}} (totale {{totale}}).", url: "", quick: "", database: "", format: "" },
        ],
      }];
      // ?dati: a dashboard of data from a service, with an alert (sources in custom.rs).
      State.customs.push({
        id: "server", name: "Server dei clienti", icon: "🖥️", color: "#0EA5E9", description: "Stato e spazio libero", enabled: true, titleField: "",
        fields: [], template: "", actions: [], secrets: ["token"],
        sources: [{ id: "stato", label: "Stato", url: "https://status.esempio.it/api", every: 5, items: "servers", title: "name", subtitle: "client",
          value: "disk", values: { "In linea": "summary.online", "Spenti": "summary.offline" }, alert: "disk > 90 o non online", alertText: "{{name}} ({{client}}): disco {{disk}}%" }],
      });
      const notices: unknown[] = [];
      receiveSource(State.customs[1], "stato", { at: "10:30", data: { summary: { online: 2, offline: 1 }, servers: [
        { name: "SRV-01", client: "Rossi Srl", disk: 71, online: true },
        { name: "SRV-02", client: "Bianchi Spa", disk: 94, online: true },
        { name: "NAS", client: "Studio Verdi", disk: 40, online: false }] } }, (n) => notices.push(n));
      // &collegato: «Cliente» searched in «Clienti» and the rows' service in «Listino», each filling
      // the fields next to it (link with fill, custom-link.ts). The browser has no records: some here.
      if (new URLSearchParams(location.search).has("collegato")) {
        const prev = State.customs[0];
        prev.fields = prev.fields.flatMap((f) => f.id === "cliente"
          ? [field({ id: "cliente", label: "Cliente", kind: "link", source: "clienti", remember: true, required: true,
            fill: { indirizzo: "indirizzo", piva: "piva", recapito: "{{cap}} {{citta}}" } }),
          field({ id: "indirizzo", label: "Indirizzo" }), field({ id: "piva", label: "Partita IVA" }), field({ id: "recapito", label: "CAP e città" })]
          : [f]);
        const voci = prev.fields.find((f) => f.id === "voci")!;
        voci.columns[0] = { id: "descrizione", label: "Servizio", kind: "link", options: [], source: "listino", remember: true, fill: { prezzo: "prezzo" } };
        State.customs.push(
          { id: "clienti", name: "Clienti", icon: "👥", color: "#A78BFA", description: "Anagrafica", enabled: true, titleField: "ragione",
            fields: [field({ id: "ragione", label: "Ragione sociale" }), field({ id: "indirizzo", label: "Indirizzo" }), field({ id: "cap", label: "CAP" }),
              field({ id: "citta", label: "Città" }), field({ id: "piva", label: "Partita IVA" })], template: "", actions: [] },
          { id: "listino", name: "Listino servizi", icon: "🏷️", color: "#F59E0B", description: "Servizi e prezzi", enabled: true, titleField: "servizio",
            fields: [field({ id: "servizio", label: "Servizio" }), field({ id: "prezzo", label: "Prezzo", kind: "money" })], template: "", actions: [] });
        const rec = (values: Record<string, unknown>, i: number) => ({ id: `r${i}`, created: "2026-11-01 09:00", updated: "2026-11-01 09:00", values });
        const sample: Record<string, Record<string, unknown>[]> = {
          clienti: [
            { ragione: "Farmacia Falchi", indirizzo: "Via Roma 12", cap: "57123", citta: "Livorno", piva: "01234567890" },
            { ragione: "Farmacia Comunale 1", indirizzo: "Piazza Cavour 3", cap: "56125", citta: "Pisa", piva: "09876543210" },
            { ragione: "Studio Rossi", indirizzo: "Via Garibaldi 8", cap: "50123", citta: "Firenze", piva: "05555555555" },
          ],
          listino: [{ servizio: "Intervento tecnico (ora)", prezzo: 45 }, { servizio: "Uscita in sede", prezzo: 30 }, { servizio: "Assistenza remota (ora)", prezzo: 40 }],
        };
        Bridge.customRecords = async (id: string) => (sample[id] ?? []).map(rec);
        // Saves kept here (window.savedRecords), to see what «remember» adds to Clienti and Listino.
        const saved: { id: string; values: Record<string, unknown> }[] = [];
        (window as unknown as { savedRecords: unknown }).savedRecords = saved;
        Bridge.customRecordSave = async (id: string, _record: string, values: Record<string, unknown>) => {
          saved.push({ id, values });
          (sample[id] ??= []).push(values);
          return rec({ ...values, ...(id === "preventivi" ? { numero: "PREV-2026-001" } : {}) }, saved.length);
        };
      }
      // &media: a service that answers with an audio file (an http action, its player and
      // «Salva»), and a file field with a picture (file-viewer.ts). Bytes made here.
      if (new URLSearchParams(location.search).has("media")) {
        State.customs.push({
          id: "voce", name: "Messaggi vocali", icon: "🔊", color: "#F472B6", description: "Testo in voce", enabled: true, titleField: "testo",
          fields: [field({ id: "testo", label: "Testo", kind: "textarea", default: "Buongiorno, la chiamo per l'appuntamento di domani." }),
            field({ id: "foto", label: "Immagine", kind: "file", default: "C:\\Users\\Me\\Pictures\\logo.png" })],
          template: "", secrets: ["openrouter"],
          actions: [{ label: "Genera la voce", kind: "http", method: "POST", url: "https://openrouter.ai/api/v1/audio", prompt: "", quick: "", database: "", format: "", filename: "{{testo}}" }],
        });
        const wav = () => {
          const rate = 8000, n = rate;
          const b = new DataView(new ArrayBuffer(44 + n));
          const s = (o: number, t: string) => [...t].forEach((ch, i) => b.setUint8(o + i, ch.charCodeAt(0)));
          s(0, "RIFF"); b.setUint32(4, 36 + n, true); s(8, "WAVEfmt "); b.setUint32(16, 16, true); b.setUint16(20, 1, true); b.setUint16(22, 1, true);
          b.setUint32(24, rate, true); b.setUint32(28, rate, true); b.setUint16(32, 1, true); b.setUint16(34, 8, true); s(36, "data"); b.setUint32(40, n, true);
          for (let i = 0; i < n; i++) b.setUint8(44 + i, 128 + Math.round(60 * Math.sin((i / rate) * 2 * Math.PI * 440)));
          return b.buffer;
        };
        const png = async () => {
          const cv = document.createElement("canvas");
          cv.width = 320; cv.height = 160;
          const g = cv.getContext("2d")!;
          g.fillStyle = "#F472B6"; g.fillRect(0, 0, 320, 160);
          g.fillStyle = "#fff"; g.font = "bold 32px sans-serif"; g.fillText("Logo", 110, 92);
          const blob = await new Promise<Blob>((done) => cv.toBlob((x) => done(x!), "image/png"));
          return blob.arrayBuffer();
        };
        Bridge.fileBytes = async (path: string) => (path.endsWith(".png") ? png() : wav());
        Bridge.customHttp = async () => ({ status: 200, ok: true, file: "C:\\Temp\\EasyIsland\\risposte\\risposta-1a2b.wav", data: { file: "C:\\Temp\\EasyIsland\\risposte\\risposta-1a2b.wav", type: "audio/wav", size: 8044 } });
        Bridge.customKeep = async (_path: string, filename: string) => `C:\\Users\\Me\\WORK\\Audio TTS\\${filename.slice(0, 40) || "risposta"}.wav`;
      }
      // &opzioni: «Motore» and «Voce» chosen from a source of the integration itself
      // (optionsFrom, custom-options.ts), the voice depending on the model, the price filled.
      if (new URLSearchParams(location.search).has("opzioni")) {
        State.customs.push({
          id: "ttspeak", name: "TTSpeak", icon: "🗣️", color: "#38BDF8", description: "Testo in voce", enabled: true, titleField: "testo",
          fields: [field({ id: "modello", label: "Motore", kind: "select", optionsFrom: { source: "motori", value: "id", label: "name" }, fill: { prezzo: "pricing.prompt", nota: "{{name}} ({{id}})" } }),
            field({ id: "voce", label: "Voce", kind: "select", optionsFrom: { source: "motori", match: { id: "{{modello}}" }, list: "supported_voices" } }),
            field({ id: "prezzo", label: "Prezzo per token" }), field({ id: "nota", label: "Motore scelto" }),
            field({ id: "testo", label: "Testo", kind: "textarea" })],
          template: "", actions: [],
          sources: [{ id: "motori", label: "Motori", url: "https://openrouter.ai/api/v1/models?output_modalities=speech", every: 0, items: "data" }],
        });
        const voices = Array.from({ length: 97 }, (_, i) => `voce-${String(i + 1).padStart(2, "0")}`);
        const data = { data: [
          { id: "openai/gpt-4o-mini-tts", name: "GPT-4o mini TTS", pricing: { prompt: "0.0000006" }, supported_voices: ["alloy", "echo", "fable", "nova", "shimmer"] },
          { id: "google/gemini-2.5-flash-tts", name: "Gemini 2.5 Flash TTS", pricing: { prompt: "0.0000005" }, supported_voices: [{ id: "Kore", name: "Kore" }, { id: "Puck", name: "Puck" }] },
          { id: "esempio/molte-voci", name: "Molte voci", pricing: { prompt: "0.000001" }, supported_voices: voices },
        ] };
        const before = Bridge.customFetch;
        Bridge.customFetch = async (id: string, source: string) => (id === "ttspeak" ? { status: 200, ok: true, data } : before(id, source));
      }
      // &controlli: the graphic controls (17 Nov 2026), a slider and a switch with an
      // http action (&errore: the service says no, the value goes back), segmented, a bar, a number.
      if (new URLSearchParams(location.search).has("controlli")) {
        State.customs.push({
          id: "sala", name: "Sala riunioni", icon: "🎛️", color: "#38BDF8", description: "Luci, audio e stato della sala", enabled: true,
          fields: [
            field({ id: "luci", label: "Luci accese", kind: "switch", default: "true", onChange: "Applica" }),
            field({ id: "volume", label: "Volume", kind: "slider", min: 0, max: 100, step: 5, unit: "%", default: "40", onChange: "Applica" }),
            field({ id: "velocita", label: "Velocità voce", kind: "slider", min: 0.5, max: 2, step: 0.05, unit: "x", default: "1.05" }),
            field({ id: "modo", label: "Modo", kind: "segmented", options: ["Auto", "Presentazione", "Video", "Spento"], default: "Auto", onChange: "Applica" }),
            field({ id: "usato", label: "Disco usato (GB)", kind: "number", default: "412" }),
            field({ id: "disco", label: "Disco", kind: "progress", formula: "usato/500*100", unit: "%", warn: 80, bad: 95 }),
            field({ id: "libero", label: "Spazio libero", kind: "stat", formula: "500-usato", unit: "GB", warn: 100, bad: 50 }),
          ],
          template: "", actions: [{ label: "Applica", kind: "http", method: "POST", url: "https://sala.example.com/api", body: "{\"luci\": {{luci}}, \"volume\": {{volume}}, \"modo\": \"{{modo}}\"}" }],
        } as unknown as (typeof State.customs)[number]);
        const fails = new URLSearchParams(location.search).has("errore");
        Bridge.customHttp = async () => (fails ? { status: 503, ok: false, data: "servizio non raggiungibile" } : { status: 200, ok: true, data: { ok: true } });
      }
      // &pagina: an integration with its own page (custom-page.ts, 27 Nov 2026): a small
      // stock list drawn by its scripts, records read and saved through easyisland.…
      if (new URLSearchParams(location.search).has("pagina")) {
        const bridge = (await import("../src-tauri/src/custom_page_bridge.js?raw")).default;
        const ui = (await import("../src-tauri/src/custom_page_ui.css?raw")).default;
        // The libraries put inside the page: a sandboxed srcdoc frame may not load from localhost (the app serves /lib/… itself).
        const libs: Record<string, string> = {};
        for (const name of ["chart.js", "preact.js"]) libs[name] = await fetch(`/lib/${name}`).then((r) => r.text());
        (window as unknown as { eiPageDev: (p: string) => string }).eiPageDev = (p: string) =>
          `<!doctype html><meta charset="utf-8"><style id="ei-ui">${ui}</style><script>${bridge}</script>${p.replace(/<script src="\/lib\/([\w.-]+)"><\/script>/g, (all, n: string) => (libs[n] ? `<script>${libs[n]}</script>` : all))}`;
        const page = `<style>
  .add{display:grid;grid-template-columns:1fr 90px auto;gap:8px;align-items:end}
  .who{display:flex;align-items:center;gap:8px;min-width:0}
  .bar{width:120px}
</style>
<div class="ei-toolbar"><h2>Scorte</h2><span class="ei-badge info" id="count"></span></div>
<div class="ei-grid">
  <div class="ei-stat"><span>Articoli</span><b id="s-art">–</b></div>
  <div class="ei-stat"><span>Pezzi in totale</span><b id="s-pz">–</b></div>
  <div class="ei-stat"><span>Scorta bassa</span><b id="s-low">–</b><em id="s-low-n"></em></div>
</div>
<div class="ei-card ei-section">
  <h3>Nuovo articolo</h3>
  <form class="add" id="f">
    <div class="ei-field"><label for="n">Articolo</label><input id="n" placeholder="Es. Toner HP 26A" required></div>
    <div class="ei-field"><label for="q">Pezzi</label><input id="q" type="number" min="0" value="1"></div>
    <button class="primary">Aggiungi</button>
  </form>
</div>
<div class="ei-section ei-table"><table><thead><tr><th>Articolo</th><th>Stato</th><th class="num">Pezzi</th><th>Livello</th></tr></thead><tbody id="list"></tbody></table></div>
<div class="ei-card ei-section"><h3>Pezzi per articolo</h3><div class="ei-chart"><canvas id="chart"></canvas></div></div>
<script src="/lib/chart.js"></script>
<script>
  const $ = (id) => document.getElementById(id);
  const fmt = (n) => n.toLocaleString("it-IT");
  async function draw() {
    const rs = await easyisland.records();
    const qty = (r) => +r.values.pezzi || 0;
    const max = Math.max(1, ...rs.map(qty));
    const low = rs.filter((r) => qty(r) < 5);
    $("count").textContent = rs.length + " articoli";
    $("s-art").textContent = fmt(rs.length);
    $("s-pz").textContent = fmt(rs.reduce((a, r) => a + qty(r), 0));
    $("s-low").textContent = fmt(low.length);
    $("s-low-n").textContent = low.length ? "da riordinare" : "tutto a posto";
    $("s-low-n").className = low.length ? "down" : "up";
    $("list").innerHTML = "";
    for (const r of rs) {
      const q = qty(r), state = q < 5 ? "bad" : q < 10 ? "warn" : "ok";
      const tr = document.createElement("tr");
      tr.innerHTML = '<td><span class="who"><span class="ei-dot"></span><span class="ei-truncate"></span></span></td><td><span class="ei-badge"></span></td><td class="num"></td><td><div class="ei-progress bar"><i></i></div></td>';
      tr.querySelector(".ei-dot").classList.add(state);
      tr.querySelector(".ei-truncate").textContent = r.values.articolo;
      const b = tr.querySelector(".ei-badge"); b.classList.add(state); b.textContent = { ok: "Disponibile", warn: "In esaurimento", bad: "Scorta bassa" }[state];
      tr.querySelector(".num").textContent = fmt(q);
      const p = tr.querySelector(".ei-progress"); p.classList.add(state); p.firstChild.style.width = (q / max * 100) + "%";
      $("list").append(tr);
    }
    window.pezzi?.destroy();
    window.pezzi = new Chart($("chart"), {
      type: "bar",
      data: { labels: rs.map((r) => r.values.articolo), datasets: [{ label: "Pezzi", data: rs.map(qty) }] },
      options: { plugins: { legend: { display: false } } },
    });
  }
  $("f").onsubmit = async (e) => {
    e.preventDefault();
    const articolo = $("n").value.trim();
    const pezzi = +$("q").value || 0;
    if (!articolo) return;
    await easyisland.save({ articolo, pezzi });
    $("n").value = ""; $("q").value = "1"; $("n").focus();
    easyisland.notice(pezzi < 5 ? articolo + ": scorta bassa" : articolo + " aggiunto");
  };
  easyisland.on("records", draw);
  draw();
</script>`;
        State.customs.push({
          id: "magazzino", name: "Magazzino", icon: "📦", color: "#22C55E", description: "Scorte", enabled: true, titleField: "articolo",
          fields: [field({ id: "articolo", label: "Articolo" }), field({ id: "pezzi", label: "Pezzi", kind: "number" })],
          template: "", actions: [], page,
        } as unknown as (typeof State.customs)[number]);
        const stock: Record<string, unknown>[] = [{ articolo: "Toner HP 26A", pezzi: 12 }, { articolo: "Cavo HDMI 2 m", pezzi: 3 }, { articolo: "SSD 1 TB", pezzi: 7 }];
        Bridge.customRecords = async () => stock.map((values, i) => ({ id: `m${i}`, created: "", updated: "", values }));
        Bridge.customRecordSave = async (_id: string, _r: string, values: Record<string, unknown>) => {
          stock.push(values);
          return { id: `m${stock.length}`, created: "", updated: "", values };
        };
      }
      // For the checks of scripts/ (fillTemplate, toCsv, formulas, the alerts said).
      (window as unknown as { customKit: unknown }).customKit = { fillTemplate, toCsv, run, scopeOf, notices, custom: State.customs[0] };
      State.loadIntegrationTasks();
      const q = new URLSearchParams(location.search);
      State.setFocus(q.has("pagina") ? "custom:magazzino" : q.has("controlli") ? "custom:sala" : q.has("opzioni") ? "custom:ttspeak" : q.has("media") ? "custom:voce" : q.has("dati") ? "custom:server" : "custom:preventivi");
      State.isPinned = true;
      island.alert("overview");
      await wait(1500);
      break;
    }
    case "avvisi": {
      // The notices' window (notices.ts, 17 Nov 2026): the island open on the
      // overview stays there; the toasts come aside (in the preview, in a corner).
      State.settings.noticesPlace = "isola";
      State.isPinned = true;
      island.alert("overview");
      await wait(600);
      island.showUpdate("1.0.52", "1.0.51");
      handleMoment({ alert: (v: Parameters<typeof island.alert>[0]) => island.alert(v), collapse: () => {}, holdOpen: () => {}, toast: (m) => island.toastMoment(m) }, { kind: "download", name: "Offerta Rossi.pdf", path: "C:/Users/Edoardo/Downloads/Offerta Rossi.pdf", size: 245000 });
      Notices.push({ key: "finished:x", icon: "✅", title: "EasyIsland ha finito.", level: "ok", open: () => {} });
      Notices.push({ key: "error:y", icon: "⛔", title: "Sito clienti si è fermato con un errore.", level: "error", open: () => {} });
      await wait(800);
      break;
    }
    case "compiti": {
      // A task of EasyIsland at work (tasks.rs), as its hook payloads reach the
      // island: the plan's steps in the Agenti tab. ?ask: its question card.
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      const task = { easyisland_agent: { id: "compiti", name: "Compiti", color: "#0EA5E9" }, easyisland_host: "compiti",
        session_id: "task-1", cwd: "Resoconto mensile Rossi" };
      handleHook(island, { hook_event_name: "SessionStart", ...task });
      handleHook(island, { hook_event_name: "UserPromptSubmit", prompt: "Resoconto mensile Rossi", ...task });
      for (const step of ["Piano: 4 passi", "Letti i 12 ticket di settembre", "Bozza del resoconto in Notion"]) {
        handleHook(island, { hook_event_name: "PreToolUse", tool_name: "Compito", tool_input: { step }, ...task });
        handleHook(island, { hook_event_name: "PostToolUse", tool_name: "Compito", tool_input: { step }, ...task });
      }
      if (new URLSearchParams(location.search).has("proposte")) {
        // &proposte: the memory check's corrections, a checkbox and a comment each (proposals.ts).
        handleHook(island, { hook_event_name: "PermissionRequest", request_id: "ask-2", tool_name: "AskUserQuestion", ...task,
          tool_input: { questions: [{ question: "Ho trovato tre cose da sistemare nella memoria. Quali faccio?", header: "Compito", options: [], multiSelect: false,
            items: [
              "Unire «Farmacia Falchi» e «Farmacie Falchi»: sono lo stesso cliente, tengo il testo più recente e i collegamenti di tutte e due.",
              "Correggere «Proxmox»: la nota del 12/10 dice che il server è a Pisa, quella del 28/10 a Livorno; tengo Livorno.",
              "Archiviare la nota «chiamare Rossi per il preventivo» del 3/9: il preventivo è stato inviato il 10/9.",
            ] }] } });
      } else if (new URLSearchParams(location.search).has("ask")) {
        handleHook(island, { hook_event_name: "PermissionRequest", request_id: "ask-1", tool_name: "AskUserQuestion", ...task,
          tool_input: { questions: [{ question: "Includo anche le ore di ottobre fatturate a parte?", header: "Compito",
            options: [{ label: "Sì", description: "" }, { label: "No", description: "" }], multiSelect: false }] } });
      } else {
        State.setFocus("agent:compiti");
        State.isPinned = true;
        island.alert("overview");
      }
      await wait(1500);
      break;
    }
    case "moment": {
      // A proposal at the right moment (src/island/moments.ts), through the real
      // handler: ?moment=download (default), error, port, server, card, tray, recording, call, ticket,
      // sito (a site's confirm in the Anteprima); &chat: with the chat open (the question goes above its field).
      await wait(300);
      const inChat = new URLSearchParams(location.search).has("chat");
      if (inChat) {
        island.alert("prompt");
        await wait(600);
      }
      const host = { alert: (v: never) => island.alert(v), collapse: () => island.collapse(), holdOpen: (on: boolean) => island.setPinned(on) };
      const which = new URLSearchParams(location.search).get("moment") ?? "download";
      const events: Record<string, unknown> = {
        download: { kind: "download", name: "Fattura-ottobre-2026.pdf", path: "C:\\Users\\Edoardo\\Downloads\\Fattura-ottobre-2026.pdf", size: 248_320 },
        zip: { kind: "download", name: "progetto.zip", path: "C:\\Users\\Edoardo\\Downloads\\progetto.zip", size: 18_400_000 },
        tray: { kind: "tray", name: "report-test.html", path: "C:\\x\\report-test.html", size: 12_800 },
        error: { kind: "error", error: "python", summary: "ZeroDivisionError: division by zero", port: null, holder: null,
          text: "Traceback (most recent call last):\n  File \"app.py\", line 3, in <module>\n    1/0\nZeroDivisionError: division by zero" },
        port: { kind: "error", error: "port", summary: "Error: listen EADDRINUSE: address already in use :::3000", port: 3000,
          holder: { name: "node.exe", pid: 18244 }, text: "Error: listen EADDRINUSE: address already in use :::3000\n    at Server.setupListenHandle (node:net:1872:16)" },
        server: { kind: "server", port: 5173, url: "http://localhost:5173/", process: "node.exe" },
        recording: { kind: "recording", name: "Registrazione 2026-10-16 15.30.12.m4a", path: "C:/x/Registrazione.m4a", size: 1_240_000, seconds: 312 },
        call: { kind: "call", name: "Mario Rossi", number: "+39 02 1234567", incoming: true, seconds: 252 },
        ticket: { kind: "ticket", id: 342, title: "#10342 Stampante dell'ufficio non stampa — Rossi Srl", url: "https://help.example.it/#ticket/zoom/342" },
        interrotta: { kind: "interrupted", id: "c1", title: "Aggiorna il firmware del server", more: 0 },
        sito: { kind: "card", id: "card2", title: "Il sito chiede una conferma", text: "192.168.0.214 (Anteprima): «You are about to execute a server control action. Are you sure you want to continue?»", level: "warn", buttons: ["OK", "Annulla"] },
        card: { kind: "card", id: "card1", title: "Build finita: 3 test falliti", text: "Vuoi che li corregga adesso o preferisci guardarli tu?", level: "warn", buttons: ["Correggi", "Li guardo io"] },
      };
      handleMoment(host, events[which] ?? events.download);
      // It waits for the greeting to end (moments.ts): ready once it is on screen.
      for (let i = 0; i < 40 && State.view !== "moment" && !inChat; i++) await wait(250);
      await wait(1500);
      break;
    }
    case "daily":
      // The morning card (?evening: the end-of-day one, ?news: with the news), on made-up numbers.
      if (new URLSearchParams(location.search).has("news")) sampleNews();
      await wait(300);
      await Daily.open(island, new URLSearchParams(location.search).has("evening") ? "evening" : "morning");
      // ?ai: with the engine's summary (giornata.rs); ?ai=ask: an engine chosen, nothing written yet.
      if (new URLSearchParams(location.search).get("ai") === "ask" && Daily.summary) {
        State.settings.dailyAi = "chat";
        Daily.version++;
        State.notify();
      } else if (new URLSearchParams(location.search).has("ai") && Daily.summary) {
        Daily.summary.ai = { which: Daily.summary.which, day: "", error: "", busy: false,
          text: "**Oggi** hai 3 attività in Notion, la più urgente è *Preventivo Rossi* (scade alle 12).\n\n- 10:30 chiamata con Bianchi (Outlook)\n- 2 ticket Zammad aperti, uno nuovo da stamattina\n- Meteo: pioggia dal pomeriggio, 14°" };
        Daily.version++;
        State.notify();
      }
      await wait(1500);
      break;
    case "search": {
      // The field at the top with ?q=… typed (rossi by default): memory, past chats and Zammad made up.
      Object.assign(Bridge, {
        // The made-up memory of the Map, so that typing in the preview works.
        memoryGraph: async () => demoGraph(),
        memoryNodeBrief: async (id: string): Promise<[string, string] | null> => {
          const n = demoGraph().nodes.find((x) => x.id === id);
          return n ? [n.label, n.text] : null;
        },
        memoryFind: async (query: string) => demoGraph().nodes
          .filter((n) => n.kind === "page" || n.kind === "note")
          .filter((n) => `${n.label} ${n.text}`.toLowerCase().includes(query.toLowerCase()))
          .sort((a, b) => Number(b.kind === "page") - Number(a.kind === "page"))
          .slice(0, 8)
          .map((n) => ({ id: n.id, title: n.label, gist: n.kind === "page" ? n.text.split("\n")[0] : "", kind: n.kind as "page" | "note", origin: "" })),
        chatHistorySearch: async () => [{ id: "c1", title: "Backup del NAS di Rossi", engine: "subscription", updated: Date.now() - 86_400_000, turns: 6 }],
        // A quick answer (quick_answer.rs) to a question: ?q=quali vm ha la farmacia falchi&ai shows one written by a model.
        // ?q=come cambiare ip a proxmox: a procedure, the section of a page, with `code`.
        quickAnswer: async (question: string) => /^come\b/i.test(question) && /proxmox/i.test(question)
          ? { text: "Cambiare l'IP del Proxmox (host fisico, nodo singolo)\nFarlo dalla console locale: cambiando l'IP si chiudono SSH e la Shell web.\n1. Backup: `cp /etc/network/interfaces /etc/network/interfaces.bak-ip`\n2. `/etc/network/interfaces`, blocco `vmbr0`: `address NUOVOIP/24` e `gateway GW`\n3. Applica: `ifreload -a` (oppure riavvio).", lines: [], sources: ["Proxmox"], by: "Potion", node: "p:proxmox" }
          : /\b(vm|macchine)\b/i.test(question) && /falchi/i.test(question)
          ? (new URLSearchParams(location.search).has("ai")
            ? { text: "La Farmacia Falchi ha quattro VM: FALCHI-DC (4 GB), WINFARM (20 GB), POLLER (2 GB) e PBS (2 GB, IP 192.168.0.221).", lines: ["Farmacia Falchi: VM FALCHI-DC 4 GB, WINFARM 20 GB, POLLER (Centreon) 2 GB, PBS 2 GB", "2026-11-14: PBS ha IP 192.168.0.221"], sources: ["Farmacia Falchi", "nota"], by: "OpenRouter · openai/gpt-5.6-luna-pro" }
            : { text: "Farmacia Falchi: VM FALCHI-DC 4 GB, WINFARM 20 GB, POLLER (Centreon) 2 GB, PBS 2 GB\n2026-11-14: PBS ha IP 192.168.0.221", lines: ["Farmacia Falchi: VM FALCHI-DC 4 GB, WINFARM 20 GB, POLLER (Centreon) 2 GB, PBS 2 GB", "2026-11-14: PBS ha IP 192.168.0.221"], sources: ["Farmacia Falchi", "nota"], by: "Potion" })
          : null,
        zammadSearch: async () => [
          { title: "#10342 Stampante dell'ufficio ferma — Rossi Srl", url: "https://help.example.com/#ticket/zoom/342" },
          { title: "#10298 VPN che cade la sera — Rossi Srl", url: "https://help.example.com/#ticket/zoom/298" },
        ],
        // RDM with Devolutions Cloud and the 3CX phonebook (search.ts).
        dvcSearch: async () => [
          { id: "g1", name: "ROSSI SRL", kind: "Group", folder: "Easytech", path: "Easytech\\ROSSI SRL", host: "", user: "", cred: "", vault: "v" },
          { id: "r1", name: "Server Rossi", kind: "RDPConfigured", folder: "Easytech\\ROSSI SRL", path: "", host: "192.168.10.5", user: "", cred: "", vault: "v" },
          { id: "d1", name: "Admin NAS Rossi", kind: "Credential", folder: "Easytech\\ROSSI SRL", path: "", host: "192.168.10.20", user: "admin", cred: "Default", vault: "v" },
        ],
        threecxContacts: async () => [{ name: "Mario Rossi", company: "Rossi Srl", numbers: ["+39 0583 123456"], colleague: false }],
        // The PC (pcfind.rs): files of the index and Recent, open windows (?q=outlook, ?q=bluetooth).
        pcFiles: async (query: string) => [
          { name: "Preventivo Rossi 2026.docx", path: "C:\\Users\\demo\\Documents\\Preventivo Rossi 2026.docx", folder: "C:\\Users\\demo\\Documents", dir: false, recent: true },
          { name: "Rossi", path: "C:\\Users\\demo\\Documents\\Clienti\\Rossi", folder: "C:\\Users\\demo\\Documents\\Clienti", dir: true, recent: false },
          { name: "Fattura Rossi 118.pdf", path: "C:\\Users\\demo\\Downloads\\Fattura Rossi 118.pdf", folder: "C:\\Users\\demo\\Downloads", dir: false, recent: false },
        ].filter((f) => f.name.toLowerCase().includes(query.toLowerCase().split(" ")[0] ?? "")),
        pcWindows: async () => [
          { id: 1, appName: "Microsoft Outlook", title: "Posta in arrivo - mario@rossi.it - Outlook" },
          { id: 2, appName: "Esplora file", title: "Rossi" },
        ],
        ...mockClients(),
      });
      State.integrations.integration_rdm = { data: { count: 0, exe: true, protocol: true, cloud: { on: true, count: 3 } }, error: null, loaded: true, configured: true };
      State.settings.activeIntegrations = [...State.settings.activeIntegrations, "integration_zammad", "integration_rdm", "integration_3cx"];
      const pSearch = new URLSearchParams(location.search);
      await wait(300);
      if (pSearch.has("only")) {
        (island as unknown as { fsm: { forceHidden(): void } }).fsm.forceHidden();
        await wait(100);
        await island.onHotkey("open");
      } else {
        island.setView("overview");
        // Out of the greeting, or it closes the island a moment later.
        (island as unknown as { fsm: { forceHome(): void } }).fsm.forceHome();
        island.setPinned(true);
      }
      await wait(400);
      const field = document.querySelector<HTMLInputElement>(".search-input");
      const query = pSearch.get("q");
      if (field && query !== "") {
        field.value = query ?? "rossi";
        field.dispatchEvent(new Event("input"));
      }
      // The memory, the chats and Zammad are asked 400 ms after the last key.
      await wait(1200);
      break;
    }
    case "done": {
      // «Cosa ho fatto» on a made-up log; ?alone: the card of something done without a click.
      const now = Date.now();
      const log = [
        { id: "a", at: now - 4 * 60_000, tool: "todo_add", what: "Aggiunta «Richiamare Rossi per il preventivo» a Attività, scadenza domani.", task: "", alone: true, undo: { kind: "todoRemove" }, undone: false },
        { id: "b", at: now - 50 * 60_000, tool: "notion_update_row", what: "Riga «Server Bianchi» aggiornata: Stato → Fatto.", task: "Controllo dei server", alone: true, undo: { kind: "notionRestore" }, undone: false },
        { id: "c", at: now - 3 * 3600_000, tool: "notion_add_row", what: "Riga «Ticket 4512 — stampante» aggiunta a Interventi.", task: "", alone: false, undo: { kind: "notionTrash" }, undone: true },
        { id: "d", at: now - 26 * 3600_000, tool: "run_quick_action", what: "Azione «Apri gestionale» eseguita.", task: "", alone: false, undone: false },
      ];
      Object.assign(Bridge, {
        didList: async () => log,
        didUndo: async (id: string) => { const d = log.find((x) => x.id === id); if (d) d.undone = true; },
      });
      await wait(300);
      if (new URLSearchParams(location.search).has("alone")) {
        island.showNotice({ title: "Fatto senza chiedere", text: log[0].what, level: "ok", url: "", did: "a" });
      } else {
        island.setView("done");
        island.setPinned(true);
      }
      await wait(1200);
      break;
    }
    case "remember": {
      // «Ricorda questo» on a selection from Outlook; ?empty: nothing selected, the card to type in.
      Object.assign(Bridge, {
        memoryRemember: async () => ({ file: "Ricorda.md", learning: true }),
      });
      await wait(300);
      const q = new URLSearchParams(location.search);
      if (q.has("empty")) island.openRemember("");
      else if (q.has("call")) island.noteCall({ name: "Mario Rossi", number: "+39 02 1234567", incoming: true, seconds: 252 });
      else island.openRemember("Rossi vuole il preventivo per 3 switch UniFi entro venerdì; chiamarlo dopo le 15, la mattina è in cantiere.", "OUTLOOK.EXE", "Re: preventivo switch — Rossi Impianti", "");
      await wait(1200);
      break;
    }
    case "talk": {
      // «Parla»: the microphone on while you speak; ?hearing: the words being transcribed.
      Object.assign(Bridge, { talkToggle: async () => true, talkCancel: async () => undefined });
      await wait(300);
      await island.toggleTalk();
      const q = new URLSearchParams(location.search);
      if (State.talk) {
        State.talk.level = 0.55;
        State.talk.spoke = true;
        if (q.has("hearing")) State.talk.state = "hearing";
        State.notify();
      }
      await wait(1200);
      break;
    }
    case "isola": {
      // The island built from a JSON, step 1 (island-layout.ts): a shutdown button at the
      // foot of the menu, one in the header, a tab «PC» (?board opens it, ?draft shows it as a card's draft).
      const pc = { id: "pc", name: "PC", icon: "i:monitor", buttons: [
        { id: "wifi", label: "Wi-Fi", icon: "i:wifi", color: "#38bdf8", action: { kind: "windows" as const, page: "wifi" } },
        { id: "bt", label: "Bluetooth", icon: "i:network", color: "#818cf8", action: { kind: "windows" as const, page: "bluetooth" } },
        { id: "stampanti", label: "Stampanti", icon: "i:printer", action: { kind: "windows" as const, page: "printers" } },
        { id: "taskmgr", label: "Gestione attività", icon: "i:chart", color: "#34d399", action: { kind: "system" as const, what: "taskmgr" } },
        { id: "cestino", label: "Cestino", icon: "i:trash", action: { kind: "system" as const, what: "recycle-open" } },
        { id: "riavvia", label: "Riavvia", icon: "i:refresh", color: "#f5a524", action: { kind: "system" as const, what: "restart" } },
      ] };
      const layout = {
        buttons: [
          { id: "spegni", label: "Spegni il PC", icon: "i:power", color: "#f4505e", zone: "menu-bottom" as const, action: { kind: "system" as const, what: "shutdown" } },
          { id: "blocca", label: "Blocca", icon: "i:lock", zone: "menu-bottom" as const, action: { kind: "system" as const, what: "lock" } },
          { id: "posta", label: "Posta", icon: "i:mail", color: "#38bdf8", zone: "header" as const, action: { kind: "url" as const, url: "https://outlook.office.com" } },
        ],
        tabs: [pc, {
          // Step 2: blocks read from sources (?tab=app or ?tab=stato).
          id: "app", name: "App", icon: "i:widgets", buttons: [],
          blocks: [{ id: "tutte", kind: "grid" as const, source: { kind: "apps" as const }, search: true }],
        }, {
          id: "stato", name: "Stato", icon: "i:chart", buttons: [],
          blocks: [
            { id: "cpu", kind: "value" as const, what: "cpu" },
            { id: "ram", kind: "value" as const, what: "ram" },
            { id: "disco", kind: "value" as const, what: "disk", title: "Disco C:" },
            { id: "ip", kind: "value" as const, what: "ip" },
            { id: "finestre", kind: "list" as const, title: "Finestre aperte", source: { kind: "windows" as const } },
            { id: "nota", kind: "text" as const, text: "Le finestre si rileggono a ogni apertura della scheda." },
          ],
        }],
      };
      boardSample("apps", ["Calcolatrice", "Excel", "Esplora file", "Microsoft Edge", "Outlook", "Paint", "PowerShell", "Teams", "Terminale", "Visual Studio Code", "Word", "Blocco note"]
        .map((name, i) => ({ name, icon: ["i:calculator", "i:table", "i:folder", "i:globe", "i:mail", "i:palette", "i:terminal", "i:users", "i:terminal", "i:code", "i:file", "i:note"][i] })));
      boardSample("windows", [{ name: "Preventivo 2026.docx", sub: "Word" }, { name: "Posta in arrivo", sub: "Outlook" }, { name: "EasyIsland — HANDOFF.md", sub: "Visual Studio Code" }]);
      State.barSys = { cpu: 23, ram: { percent: 61, used: 19.5e9, total: 32e9 }, disks: { C: { free: 212e9, total: 1000e9 } }, net: { down: 1200, up: 300, wifi: true, ip: "192.168.1.20" } };
      const q = new URLSearchParams(location.search);
      // Step 3 (?moved): Chat and the tab «App» first, Notizie and the memory's button hidden, sound before the rest.
      if (q.has("moved")) {
        Object.assign(layout, {
          menu: { order: ["chat", "tab:app"], hidden: ["news"] },
          header: { order: ["sound", "own"], hidden: ["memory"] },
        });
      }
      // The Panoramica from the JSON (?ov): GitHub first, Vercel hidden, GitHub's card and the CPU as blocks on top.
      if (q.has("ov")) {
        Object.assign(layout, {
          overview: {
            order: ["block:stato", "tiles", "block:github"],
            hidden: ["tile:integration_vercel"],
            tiles: ["integration_github"],
            blocks: [
              { id: "stato", kind: "value" as const, what: "cpu" },
              { id: "github", kind: "piece" as const, piece: "integration" as const, integration: "integration_github", title: "GitHub" },
            ],
          },
        });
      }
      // Second round (?more): the new sources and the charts in a tab «Altro», the island's foot.
      if (q.has("more")) {
        layout.tabs.push({
          id: "altro", name: "Altro", icon: "i:bolt", buttons: [],
          blocks: [
            { id: "g-cpu", kind: "chart" as const, what: "cpu" },
            { id: "g-net", kind: "chart" as const, what: "net", title: "Rete" },
            { id: "recenti", kind: "list" as const, title: "File recenti", source: { kind: "recent" as const }, limit: 4 },
            { id: "code", kind: "grid" as const, title: "Progetti di VS Code", source: { kind: "vscode" as const } },
            { id: "clienti", kind: "list" as const, title: "Clienti", source: { kind: "records" as const, integration: "clienti" }, search: true },
          ],
        } as never);
        Object.assign(layout, { footer: {
          left: [{ id: "cattura", label: "Cattura", icon: "i:camera", action: { kind: "view", view: "files" } }, { what: "ip" }],
          center: [{ what: "cpu" }, { what: "ram" }, { what: "disk", drive: "C" }],
          right: [{ what: "battery" }, { id: "blocca-f", label: "Blocca", icon: "i:lock", action: { kind: "system", what: "lock" } }],
        } });
        boardSample("recent", [{ name: "Preventivo Rossi.docx", sub: "C:\\Users\\me\\Documents", icon: "i:file" }, { name: "Listino 2026.xlsx", sub: "C:\\Users\\me\\Desktop", icon: "i:file" }, { name: "Foto cantiere.jpg", sub: "C:\\Users\\me\\Pictures", icon: "i:file" }]);
        boardSample("vscode", [{ name: "EasyIsland_0.2.0", icon: "i:code" }, { name: "agentchat", icon: "i:code" }, { name: "sito", icon: "i:code" }]);
        boardSample("records", [{ name: "Rossi Impianti srl", sub: "22 nov" }, { name: "Bianchi & figli", sub: "20 nov" }, { name: "Studio Verdi", sub: "18 nov" }]);
        chartSample("cpu", Array.from({ length: 150 }, (_, i) => 18 + 12 * Math.sin(i / 9) + (i % 7) * 2 + (i > 120 ? 25 : 0)));
        chartSample("net", Array.from({ length: 150 }, (_, i) => 800 + 600 * Math.abs(Math.sin(i / 5)) + (i % 11) * 90));
      }
      // The look (?look, ?look=caldo): the island's style, each piece's look, conditions and thresholds (island-look.ts).
      if (q.has("look")) {
        const warm = q.get("look") === "caldo";
        const hot = { above: 50, color: "#f5a524" };
        layout.tabs.unshift({
          id: "stile", name: "Cruscotto", icon: "i:chart", color: warm ? "#f59e0b" : "#a78bfa", columns: 3, size: "l",
          buttons: [
            { id: "s-wifi", label: "Wi-Fi", icon: "i:wifi", color: "#38bdf8", action: { kind: "windows", page: "wifi" } },
            { id: "s-task", label: "Attività", icon: "i:chart", color: "#34d399", shape: "square", action: { kind: "system", what: "taskmgr" } },
            { id: "s-spegni", label: "Spegni", icon: "i:power", color: "#f4505e", bg: "#3b0d12", action: { kind: "system", what: "shutdown" } },
          ],
          blocks: [
            { id: "titolo", kind: "text", text: warm ? "Buongiorno" : "Stato del PC", size: "xl", align: "center", width: "full" },
            { id: "v-cpu", kind: "value", what: "cpu", width: "third", size: "l", levels: [{ what: "cpu", above: 80, color: "#f4505e" }, { what: "cpu", ...hot }] },
            { id: "v-ram", kind: "value", what: "ram", width: "third", size: "l", levels: [{ what: "ram", above: 80, color: "#f4505e" }, { what: "ram", ...hot }] },
            { id: "v-disk", kind: "value", what: "disk", width: "third", size: "l", title: "Disco C:", color: "#34d399" },
            { id: "g-cpu", kind: "chart", what: "cpu", width: "half", height: 90, line: "bars", minutes: 2, title: "Processore, 2 minuti" },
            { id: "g-ram", kind: "chart", what: "ram", width: "half", height: 90, line: "area", color: "#f472b6", title: "Memoria" },
            { id: "sera", kind: "text", text: "Questo testo si vede solo dalle 18 alle 8.", when: { hours: "18:00-08:00" }, bg: "#1e293b", italic: true },
            { id: "giorno", kind: "text", text: "Questo testo si vede solo dalle 8 alle 18 (when.hours), con bordo e angoli suoi.", when: { hours: "08:00-18:00" }, border: "#a78bfa", radius: 16 },
            { id: "lista", kind: "list", title: "Finestre aperte", title_color: "#a78bfa", source: { kind: "windows" }, height: 90, size: "s" },
          ],
        } as never);
        Object.assign(layout, {
          style: warm
            ? { background: "#2a1d12", background2: "#120c08", gradient: "down", accent: "#f59e0b", text: "#fdf1e2", dim: "#c7ab8e", radius: 6, font: "mono", card_radius: 4, border: "#f59e0b", border_width: 1, spacing: "compact", menu_background: "#3a2818" }
            : { background: "#141a3a", background2: "#2a1240", gradient: "diagonal", opacity: 0.97, accent: "#a78bfa", radius: 26, card_radius: 18, glow: "#7c3aed", text_size: 1, font: "segoe", spacing: "wide", footer_background: "#1e1b4b" },
          footer: {
            left: [
              { id: "f-blocca", label: "Blocca", icon: "i:lock", show: "both", shape: "pill", bg: "#312e81", action: { kind: "system", what: "lock" } },
              { id: "f-sera", label: "Notte", icon: "i:moon", when: { hours: "20:00-06:00" }, action: { kind: "system", what: "sleep" } },
            ],
            center: [
              { what: "cpu", label: "CPU", levels: [{ above: 80, color: "#f4505e" }, hot] },
              { what: "ram", label: "RAM", levels: [{ above: 80, color: "#f4505e" }, hot] },
              { what: "disk", drive: "C", label: "C:" },
            ],
            right: [{ id: "f-cpu", label: "Gestione attività", icon: "i:chart", size: "l", levels: [{ what: "cpu", above: 50, color: "#f4505e" }], action: { kind: "system", what: "taskmgr" } }],
          },
        });
        // &nascondi: the footer's values only outside the Panoramica (when.not_view, Edoardo 24 Nov 2026).
        if (q.has("nascondi")) {
          for (const it of (layout as unknown as { footer: { center: Record<string, unknown>[] } }).footer.center) it.when = { not_view: ["oggi"] };
        }
        Object.assign(layout.buttons[0], { shape: "circle", bg: "#4c0519" });
        Object.assign(layout.buttons[2], { show: "both", shape: "pill" });
        State.barSys = { ...State.barSys, cpu: 38, ram: { percent: 67, used: 21e9, total: 32e9 }, gpu: 12 };
        chartSample("cpu", Array.from({ length: 150 }, (_, i) => 18 + 12 * Math.sin(i / 9) + (i % 7) * 2 + (i > 120 ? 25 : 0)));
        chartSample("ram", Array.from({ length: 150 }, (_, i) => 55 + 8 * Math.sin(i / 23) + (i > 100 ? 6 : 0)));
        // ?look&ov: the Panoramica with values side by side (width) on top.
        if (q.has("ov")) {
          Object.assign(layout, { overview: {
            order: ["block:o-cpu", "block:o-ram", "block:o-gpu", "tiles"],
            blocks: [
              { id: "o-cpu", kind: "value", what: "cpu", width: "third", levels: [{ what: "cpu", above: 30, color: "#f5a524" }] },
              { id: "o-ram", kind: "value", what: "ram", width: "third" },
              { id: "o-gpu", kind: "value", what: "gpu", width: "third", color: "#34d399" },
            ],
          } });
        }
        // ?look&quattro: four charts in a row, a quarter each (the laptop's Panoramica, 24 Nov 2026).
        if (q.has("quattro")) {
          chartSample("gpu", Array.from({ length: 150 }, (_, i) => 8 + 6 * Math.sin(i / 5) + (i % 11)));
          chartSample("net", Array.from({ length: 150 }, (_, i) => (i % 17 < 3 ? 4e6 : 2e5) + (i % 5) * 1e5));
          Object.assign(layout, { overview: {
            order: ["block:q-cpu", "block:q-ram", "block:q-gpu", "block:q-net", "tiles"],
            blocks: [
              { id: "q-cpu", kind: "chart", what: "cpu", width: "quarter", height: 70, minutes: 3, title: "CPU" },
              { id: "q-ram", kind: "chart", what: "ram", width: "quarter", height: 70, minutes: 3, line: "line", color: "#a78bfa", title: "RAM" },
              { id: "q-gpu", kind: "chart", what: "gpu", width: "quarter", height: 70, minutes: 3, title: "GPU" },
              { id: "q-net", kind: "chart", what: "net", width: "quarter", height: 70, minutes: 3, line: "bars", color: "#38bdf8", title: "Rete" },
            ],
          } });
        }
      }
      if (q.has("draft")) {
        State.pendingApproval = { requestId: "r", sessionId: "", tool: "EasyIsland", command: "", source: "chat", layoutDraft: layout };
      } else State.islandLayout = layout;
      await wait(300);
      if (q.has("board") || q.has("tab") || (q.has("look") && !q.has("ov"))) {
        State.boardTab = q.get("tab") || (q.has("look") ? "stile" : "pc");
        island.setView("board");
      } else island.setView("overview");
      island.setPinned(true);
      await wait(1200);
      break;
    }
    case "news": {
      // «Notizie» on made-up news (?ask: the user keeps turning UniFi down).
      sampleNews();
      if (new URLSearchParams(location.search).has("ask")) State.newsTaste = { UniFi: -3 };
      await wait(300);
      island.setView("news");
      island.setPinned(true);
      await wait(1200);
      break;
    }
    case "barcard": {
      // A card of the fixed bar's system elements (?card=clock|volume|mic|brightness|battery|net),
      // on made-up values as barsys.rs would send them.
      State.settings.fixedBarItems = [
        { id: "sys:clock", uid: "a", area: "end", show: "both" },
        { id: "sys:clock", uid: "b", area: "end", show: "value", opts: { tz: "America/New_York" } },
        // ?card=folder:folder#f (&list): a folder of the bar with a few elements.
        {
          id: "folder", uid: "f", area: "end", show: "icon", name: "Strumenti", icon: "i:wrench",
          opts: { layout: new URLSearchParams(location.search).has("list") ? "list" : "grid", iconSize: 28 },
          children: [
            { id: "sys:explorer", uid: "e", area: "end" }, { id: "sys:showdesktop", uid: "d", area: "end" },
            { id: "sys:winsettings", uid: "s", area: "end" }, { id: "sys:taskview", uid: "t", area: "end" }, { id: "sys:clock", uid: "c", area: "end" },
          ],
        },
      ];
      State.barSys = {
        volume: { level: 0.42, muted: false, device: "Altoparlanti (Realtek High Definition Audio)" },
        mic: { level: 0.8, muted: true, device: "Microfono (Logitech BRIO)" },
        brightness: 70,
        battery: { percent: 64, plugged: false, charging: false, minutes: 185, saver: false },
        net: { down: 1_234_567, up: 45_000, wifi: true, name: "Wi-Fi", link: 866_700_000, ip: "192.168.1.23" },
      };
      State.barCard = new URLSearchParams(location.search).get("card") ?? "clock";
      // ?card=appmenu: the window title's card, on a made-up classic menu.
      if (State.barCard === "appmenu") {
        const line = (label: string, n: number | null, more: Partial<AppMenuLine> = {}): AppMenuLine =>
          ({ label, enabled: true, checked: false, sep: false, line: n, items: [], ...more });
        const sep = line("", null, { sep: true });
        State.barWindow = { exe: "notepad.exe", name: "Blocco note", title: "Senza titolo" };
        State.appMenu = [
          line("&File", null, { items: [line("&Nuovo\tCtrl+N", 1), line("&Apri…\tCtrl+O", 2), line("&Salva\tCtrl+S", 3), sep, line("&Esci", 4)] }),
          line("&Modifica", null, { items: [line("&Annulla\tCtrl+Z", 5, { enabled: false }), sep, line("Taglia\tCtrl+X", 6), line("&Copia\tCtrl+C", 7)] }),
          line("&Visualizza", null, { items: [line("&Barra di stato", 8, { checked: true }), line("A capo automatico", 9)] }),
          sep,
          line("Finestra", null, { items: [line("&Ripristina", 10, { enabled: false }), line("R&iduci a icona", 11), line("&Chiudi\tALT+F4", 12)] }),
        ];
      }
      await wait(300);
      // ?pop: as an island come out of the bar, under an element at x = 300.
      if (new URLSearchParams(location.search).has("pop")) island.openFromBarAt("barcard", 300);
      else island.setView("barcard");
      island.setPinned(true);
      await wait(1200);
      break;
    }
    case "recap":
      // Last week's recap, on the made-up week of src/island/recap.ts.
      await wait(300);
      await Recap.open(island);
      await wait(1500);
      break;
    case "stop":
      // A finished session whose last message is long and has markdown in it,
      // through the real Stop handler (?scene=finished is the card on its own).
      await wait(300);
      session("working", ["Edit · src/views/views.ts"]);
      handleHook(island, { hook_event_name: "Stop", cwd: "C:\\Users\\Edoardo\\WORK\\easyisland",
        easyisland_last_message: "Il commit `37fd214` è fatto e la versione con il diff è **installata**. L'app è ripartita alle 21:39 e il relay installato è identico a quello appena compilato. Non ho fatto il push.\n\nPer provarlo su questa sessione ho creato `prova-diff.txt` e poi l'ho modificato." });
      await wait(1500);
      break;
    case "permission":
      // Not a screenshot: a real PermissionRequest through the hook handler while
      // the island shows another tab, to check the card shows, stays and returns.
      // The island is left on window.island to drive the rest by hand.
      await wait(300);
      (window as unknown as { island: Island }).island = island;
      session("working", ["Read · src/island/hooks.ts"]);
      island.alert("actions");
      await wait(600);
      handleHook(island, {
        hook_event_name: "PermissionRequest", request_id: "scene", session_id: "s",
        cwd: "C:\\Users\\Edoardo\\WORK\\easyisland", tool_name: "Bash",
        tool_input: { command: "npm run pack" },
        permission_suggestions: [
          { type: "addRules", rules: [{ toolName: "Bash", ruleContent: "npm run pack:*" }], behavior: "allow", destination: "localSettings" },
        ],
      });
      return;
    case "cliente": {
      // Scheda cliente (?name=Farmacia Falchi | ?name=Rossi Srl | ?name=Nuovo Studio)
      const q = new URLSearchParams(location.search);
      const name = q.get("name") ?? "Farmacia Falchi";
      State.settings.activeIntegrations = [...new Set([...State.settings.activeIntegrations, "integration_zammad", "integration_rdm", "integration_3cx"])];
      State.settings.integrationConfig.rdmFolders = { "farmacia falchi": { vault: "v", path: "Easytech\\FARMACIA FALCHI" } };
      Object.assign(Bridge, {
        ...mockClients(),
        zammadSearch: async () => [
          { title: "#31012 VPN non si collega dallo smart working — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/12" },
          { title: "#31008 Backup PBS notturno completato con avviso — Farmacia Falchi", url: "https://help.example.it/#ticket/zoom/8" },
        ],
      });
      await wait(300);
      island.alert("overview");
      await wait(450);
      openClientCard(name, {
        contactName: q.get("contact") ?? (name === "Nuovo Studio" ? "Marco Neri" : undefined),
        email: q.get("email") ?? (name === "Nuovo Studio" ? "marco@nuovostudio.it" : undefined),
        phone: q.get("phone") ?? (name === "Nuovo Studio" ? "+39 051 998877" : undefined),
        source: "zammad",
      });
      await wait(700);
      break;
    }
    case "fuzz":
      // Not a screenshot: hundreds of random agent events, clicks and malformed
      // integration data (?seed=7&steps=600). Every exception is reported by
      // scripts/smoke.mjs; at the end every session must be back at rest.
      await wait(300);
      await fuzz(island);
      break;
    default:
      return;
  }
  frame();
}


/** A small seeded generator, so a failing run can be replayed with its seed. */
function rng(seed: number) {
  let x = seed >>> 0 || 1;
  return () => {
    x ^= x << 13; x >>>= 0;
    x ^= x >>> 17;
    x ^= x << 5; x >>>= 0;
    return x / 4294967296;
  };
}

async function fuzz(island: Island) {
  const q = new URLSearchParams(location.search);
  const seed = Number(q.get("seed") ?? 7);
  const steps = Number(q.get("steps") ?? 600);
  const r = rng(seed);
  const pick = <T,>(a: readonly T[]): T => a[Math.floor(r() * a.length)];
  const junk = () => pick<unknown>([undefined, null, "", 0, 42, "x".repeat(5000), "à€😀\u0000", {}, [], { a: { b: [1, null] } }, true]);
  const maybe = <T,>(v: T): T => (r() < 0.12 ? junk() : v) as T;
  const agents = [
    undefined,
    { id: "codex", name: "Codex", color: "#10A37F" },
    { id: "opencode", name: "opencode", color: "#FAB283" },
    { id: "antigravity", name: "Antigravity", color: "#4C8BF5" },
  ];
  const events = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "Notification",
    "Stop", "StopFailure", "PermissionRequest", "SubagentStart", "SubagentStop", "PreCompact", "SessionEnd"];
  const tools = ["Bash", "Edit", "Write", "Read", "Grep", "WebFetch", "AskUserQuestion", "ExitPlanMode", "TodoWrite", "mcp__x__y", "Patch"];
  const views = ["overview", "prompt", "actions", "files", "approval", "ask", "finished", "note", "empty", "moment", "daily"] as const;
  const cwds = ["C:\\Users\\Edoardo\\WORK\\easyisland", "C:\\progetti\\gestionale", "/home/x/y", ""];
  const ids = State.tasks.map((t) => t.id);
  const errors: string[] = [];
  const step = async (i: number) => {
    const roll = r();
    if (roll < 0.55) {
      const tool = pick(tools);
      const input = tool === "AskUserQuestion"
        ? { questions: maybe([{ question: "Quale?", header: "H", multiSelect: r() < 0.5, options: [{ label: "A" }, { label: "B" }] }]) }
        : tool === "ExitPlanMode" ? { plan: maybe("1. uno\n2. due") }
        : tool === "TodoWrite" ? { todos: maybe([{ content: "a", status: pick(["pending", "in_progress", "completed"]) }]) }
        : { command: maybe("npm run build"), file_path: maybe("C:\\x\\a.ts"), old_string: maybe("a"), new_string: maybe("b") };
      handleHook(island, {
        hook_event_name: pick(events),
        session_id: maybe(pick(["s1", "s2", "s3"])),
        request_id: maybe(`r${i}`),
        cwd: maybe(pick(cwds)),
        tool_name: maybe(tool),
        tool_input: maybe(input),
        message: maybe(pick(["Claude is waiting for your input", "Rate limit reached", "Vuoi continuare?", "Claude needs your permission to use Bash"])),
        notification_type: maybe(pick(["idle_prompt", "permission_prompt", undefined])),
        prompt: maybe("Correggi il bug"),
        easyisland_last_message: maybe("**Fatto.** `ok`"),
        easyisland_agent: maybe(pick(agents)),
        permission_suggestions: maybe([{ type: "addRules", rules: [{ toolName: tool, ruleContent: "x:*" }], behavior: "allow", destination: "session" }]),
        easyisland_diff: maybe({ file: "C:\\x\\a.ts", added: 3, removed: 1, hunks: [{ old: 1, new: 1, lines: ["-a", "+b"] }] }),
        permission_mode: maybe(pick(["default", "plan", "acceptEdits", "bypassPermissions"])),
      } as never);
    } else if (roll < 0.68) {
      handleIntegration(island, {
        id: pick(ids),
        error: r() < 0.2 ? "rete giù" : null,
        data: maybe({
          calls: maybe([{ id: "1", state: pick(["ringing", "connected", "x"]), incoming: true, name: maybe("Cliente"), number: maybe("051"), since: Date.now() }]),
          connected: maybe(true), unread: maybe(2), items: maybe([{ title: maybe("t") }]), active: maybe(true), title: maybe("Brano"),
        }) as never,
        event: r() < 0.2 ? { success: r() < 0.5, label: "evento", detail: maybe("dettaglio") } : null,
      });
    } else if (roll < 0.78) {
      const id = pick(ids);
      handleWidget(island, {
        id, level: pick(["ok", "warn", "error"] as const), summary: maybe("riassunto"), fields: maybe([{ label: "a", value: "b" }]),
        at: Math.floor(Date.now() / 1000), sky: maybe(pick(["sun", "rain", "storm", "nonsense"])),
        forecast: id === "integration_weather"
          ? maybe({ place: "X", temp: maybe(10), day: maybe(true), sky: maybe("rain"), text: "pioggia",
            hourly: maybe([{ hour: "10", temp: 1, sky: "sun", rain: 5 }]), daily: maybe([{ date: "2026-10-13", min: 1, max: 9, sky: "rain", text: "p", rain: 50 }]) })
          : undefined,
        plan: maybe({ fiveHour: [50, 0] as [number, number] }),
      });
    } else if (roll < 0.9) {
      // A click on something on screen.
      const buttons = [...document.querySelectorAll<HTMLElement>("#island button, #rail .rail-item, #island .summary-row")]
        .filter((b) => b.offsetParent);
      if (buttons.length) pick(buttons).click();
    } else {
      const a = r();
      if (a < 0.3) island.alert(pick(views));
      else if (a < 0.5) island.collapse(r() < 0.5);
      else if (a < 0.7) island.setView(pick(views));
      else if (a < 0.8) State.setFocus(pick(ids));
      else if (a < 0.9) island.showInStrip();
      else {
        // A proposal of moments.rs, its fields sometimes junk.
        const host = { alert: (v: never) => island.alert(v), collapse: () => island.collapse(), holdOpen: (on: boolean) => island.setPinned(on) };
        handleMoment(host, maybe({
          kind: maybe(pick(["download", "tray", "error", "server", "card", "card-expired", "nope"])),
          id: maybe(pick(["card1", "card2"])), name: maybe("a.pdf"), path: maybe("C:\\x\\a.pdf"), size: maybe(1234),
          summary: maybe("Error: x"), text: maybe("Traceback (most recent call last):\nX: y"), port: maybe(pick([3000, 0, 70000])),
          holder: maybe({ name: maybe("node.exe"), pid: maybe(1) }), process: maybe("node.exe"), url: maybe("http://localhost:1/"),
          title: maybe("Titolo"), level: maybe(pick(["ok", "warn", "x"])), buttons: maybe(["A", junk(), "C", "D"]),
        }));
      }
    }
  };
  for (let i = 0; i < steps; i++) {
    try {
      await step(i);
    } catch (e) {
      errors.push(`passo ${i}: ${(e as Error)?.stack ?? e}`);
    }
    if (i % 10 === 0) await wait(16);
  }
  // Every session ends its turn: after the "finito" pause all must be at rest.
  if (State.pendingApproval) island.settleApproval(State.pendingApproval);
  for (const t of State.sessionTasks) {
    const agent = t.id === CLAUDE ? undefined : { id: t.id.slice("agent:".length), name: t.agentName ?? "x", color: t.color };
    handleHook(island, { hook_event_name: "Stop", cwd: "C:\\x", easyisland_agent: agent } as never);
  }
  await wait(5600);
  const busy = State.sessionTasks.filter((t) => !["idle", "sleeping", "finished"].includes(t.state));
  if (busy.length) errors.push(`sessioni non a riposo: ${busy.map((t) => `${t.id}=${t.state}`).join(", ")}`);
  const box = document.getElementById("island")!.getBoundingClientRect();
  if (!Number.isFinite(box.width) || !Number.isFinite(box.height)) errors.push("misure dell'isola non valide");
  for (const e of errors) console.error(`fuzz (seed ${seed}): ${e}`);
  (window as unknown as { fuzzReport: unknown }).fuzzReport = { seed, steps, errors: errors.length };
}
