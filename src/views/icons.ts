// SVG paths standing in for the SF Symbols used by the macOS island.
// Drawn on a 24×24 grid so they read at the same optical size.

export const ICONS = {
  // preview — a window with a page in it (the chat's «Anteprima»)
  preview: "M3.5 5.5A1.5 1.5 0 0 1 5 4h14a1.5 1.5 0 0 1 1.5 1.5v13A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.5-1.5v-13zM3.5 8.5h17M6.5 6.2h.01M8.6 6.2h.01M8 12h8M8 15.5h5",
  // a window with an arrow leaving it — «Apri in una finestra»
  popOut: "M13 4h7v7M20 4l-8.5 8.5M17.5 14.5v4A1.5 1.5 0 0 1 16 20H5.5A1.5 1.5 0 0 1 4 18.5V8a1.5 1.5 0 0 1 1.5-1.5h4",
  // an arrow coming back into a window — «Rimetti nell'isola»
  popIn: "M20 4l-8.5 8.5M11.5 6.5v6h6M17.5 14.5v4A1.5 1.5 0 0 1 16 20H5.5A1.5 1.5 0 0 1 4 18.5V8a1.5 1.5 0 0 1 1.5-1.5h3",
  // Line icons of the chat's head (drawn with stroke 1.8, like sidebar and preview):
  // an arrow into a tray — «Esporta»
  lineExport: "M12 4v10.5M7.5 10l4.5 4.5 4.5-4.5M5 19.5h14",
  // an arrow leaving to the upper right — «Continua nell'app»
  lineOut: "M7.5 16.5 16.5 7.5M9.5 7.5h7v7",
  // an arrow down to a line — «Vai in fondo»
  lineDown: "M12 5v11.5M6.5 11 12 16.5 17.5 11M6 20h12",
  // a prompt in a window — «Terminale»
  lineTerminal: "M4.5 4.5h15a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1zM7.5 9.5l3 2.5-3 2.5M12.5 15h4",
  // minus — minimize the island as an app
  minimize: "M5 11h14v2H5z",
  // square / two squares — full screen on and off
  maximize: "M5 5h14v14H5V5zm2 2v10h10V7H7z",
  restore: "M8 4h12v12h-3v3H5V8h3V4zm2 2v2h7v7h1V6h-8zM7 10v7h8v-7H7z",
  // house.fill
  house: "M12 3.2 2.8 10.6V21h6.6v-5.4h5.2V21h6.6V10.6L12 3.2z",
  // bubble.left.fill
  bubble: "M12 3.6c-5 0-9 3.3-9 7.4 0 2.3 1.3 4.4 3.3 5.7-.2 1.2-.8 2.4-1.7 3.4 1.9-.2 3.6-.9 4.9-1.9 .8.2 1.6.3 2.5.3 5 0 9-3.3 9-7.5s-4-7.4-9-7.4z",
  // bolt.fill — quick actions
  bolt: "M13.5 2 4.5 13.5h6l-1.5 8.5 9-11.5h-6L13.5 2z",
  // Claude's asterisk-like spark — the Claude Code tab
  spark: "M11 2h2l.6 6.2 4.4-4.4 1.4 1.4-4.4 4.4L22 11v2l-6.2.6 4.4 4.4-1.4 1.4-4.4-4.4L13 22h-2l-.6-6.2-4.4 4.4-1.4-1.4 4.4-4.4L2 13v-2l6.2-.6-4.4-4.4 1.4-1.4 4.4 4.4L11 2z",
  // terminal prompt ">_" — the Agenti tab (coding agents: Claude Code, Codex, opencode…)
  terminal: "M3 5.5A2.5 2.5 0 0 1 5.5 3h13A2.5 2.5 0 0 1 21 5.5v13a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 18.5v-13zm4.2 3.3-1.4 1.4 2.8 2.8-2.8 2.8 1.4 1.4 4.2-4.2-4.2-4.2zM12 15.5v2h6v-2h-6z",
  // plus
  plus: "M11 4h2v7h7v2h-7v7h-2v-7H4v-2h7V4z",
  // book.closed with a person, drawn as a stroke — the 3CX phonebook tab
  book: "M6.5 3h11a1.5 1.5 0 0 1 1.5 1.5v15a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 19.5v-15A1.5 1.5 0 0 1 6.5 3zM12 8a2.2 2.2 0 1 1 0 4.4A2.2 2.2 0 0 1 12 8zM8.6 16.8c.6-1.7 1.9-2.6 3.4-2.6s2.8.9 3.4 2.6M3.5 7.5H5M3.5 12H5M3.5 16.5H5",
  // slider.horizontal.3 — Impostazioni (opens the settings window)
  sliders: "M3 5.2h18v1.6H3zM8 3.2a2.8 2.8 0 1 1 0 5.6 2.8 2.8 0 0 1 0-5.6zM3 11.2h18v1.6H3zM16 9.2a2.8 2.8 0 1 1 0 5.6 2.8 2.8 0 0 1 0-5.6zM3 17.2h18v1.6H3zM10 15.2a2.8 2.8 0 1 1 0 5.6 2.8 2.8 0 0 1 0-5.6z",
  // speaker.wave.2
  speakerOn: "M11 4.5 6.5 8.2H3.4v7.6h3.1L11 19.5v-15zM14.2 7.5a5.3 5.3 0 0 1 0 9 .9.9 0 0 0 .9 1.55 7.1 7.1 0 0 0 0-12.1.9.9 0 0 0-.9 1.55zM16.8 4.4a8.9 8.9 0 0 1 0 15.2.9.9 0 0 0 .92 1.55 10.7 10.7 0 0 0 0-18.3.9.9 0 0 0-.92 1.55z",
  // speaker.slash
  speakerOff: "M11 4.5 6.5 8.2H3.4v7.6h3.1L11 19.5v-15zm3.6 4.1 1.27-1.27 2.33 2.33 2.33-2.33 1.27 1.27L19.47 11l2.33 2.33-1.27 1.27-2.33-2.33-2.33 2.33-1.27-1.27L16.93 11 14.6 8.6z",
  // arrow.up.right
  arrowUpRight: "M8.5 7h8.5v8.5h-2V10.4l-7.1 7.1-1.4-1.4 7.1-7.1H8.5V7z",
  // chevron.right
  chevronRight: "M9 5.5 15.5 12 9 18.5",
  chevronLeft: "M15 5.5 8.5 12 15 18.5",
  // checkmark
  check: "M5 12.5 9.5 17 19 7.5",
  // arrow.up (send)
  arrowUp: "M12 4.5 5.5 11l1.5 1.5 4-4V19.5h2V8.5l4 4L18.5 11 12 4.5z",
  // exclamationmark
  bang: "M11 4h2v10h-2V4zm0 12.2h2v2.2h-2v-2.2z",
  // xmark
  xmark: "M6.4 5 12 10.6 17.6 5 19 6.4 13.4 12 19 17.6 17.6 19 12 13.4 6.4 19 5 17.6 10.6 12 5 6.4 6.4 5z",
  // clock.arrow.circlepath — the chat history (draw with a stroke)
  history: "M4.2 12a7.8 7.8 0 1 0 2.3-5.5M4.2 3.8v3.6h3.6M12 7.8v4.6l3 1.8",
  // The chat's sidebar: a window with its left column (stroked).
  sidebar: "M4 5h16v14H4zM9.5 5v14",
  // ellipsis
  ellipsis: "M6 10.4a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zm6 0a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zm6 0a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2z",
  // star.fill
  star: "M12 3.2l2.6 5.55 5.9.82-4.3 4.3 1.05 6.13L12 17.1l-5.25 2.9L7.8 13.87 3.5 9.57l5.9-.82L12 3.2z",
  // square.stack.fill
  stack: "M5 8h14v11.5H5V8zm1.8-3h10.4v1.6H6.8V5zm1.6-2.6h7.2V4H8.4V2.4z",
  // doc.text
  // Musica / Appunti
  play: "M8 5.2v13.6L19 12 8 5.2z",
  pause: "M6.5 5h4v14h-4V5zm7 0h4v14h-4V5z",
  stop: "M7 7h10v10H7z",
  prev: "M6 5h2v14H6V5zm3.5 7L19 5.2v13.6L9.5 12z",
  next: "M16 5h2v14h-2V5zM5 5.2 14.5 12 5 18.8V5.2z",
  // The memory map: three linked nodes (drawn as a line icon).
  memory: "M6 4.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z M18 4a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z M12 15.5a2.75 2.75 0 1 0 0 5.5 2.75 2.75 0 0 0 0-5.5z M8.4 7.5l7.2-.6 M7.2 9.3l3.6 6.6 M16.8 8.8l-3.6 7",
  trash: "M4 7h16 M9.5 7V4h5v3 M6 7l1 14h10l1-14 M10 11v6 M14 11v6",
  pencil: "M4 17.2V20h2.8l9.6-9.6-2.8-2.8L4 17.2zm15.7-9.1a1 1 0 0 0 0-1.4l-2.4-2.4a1 1 0 0 0-1.4 0l-1.6 1.6 2.8 2.8 2.6-2.6z",
  pin: "M14.6 2.8 21.2 9.4l-1.4 1.4-1-.6-3.7 3.7.3 4.1-1.4 1.4-3.6-3.6-4.6 4.6-1.3-1.3 4.6-4.6-3.6-3.6L6.9 9.5l4.1.3 3.7-3.7-.6-1 1.4-1.4z",
  copy: "M8 3h11v13h-2V5H8V3zM4.5 7h11v14h-11V7zm2 2v10h7V9h-7z",
  // Layout of the Vassoio and the work folder: tiles, or a list.
  tiles: "M4 4h7v7H4V4zm9 0h7v7h-7V4zM4 13h7v7H4v-7zm9 0h7v7h-7v-7z",
  rows: "M4 5h16v2.2H4V5zm0 5.9h16v2.2H4v-2.2zm0 5.9h16V19H4v-2.2z",
  phone: "M6.6 10.8a15.1 15.1 0 0 0 6.6 6.6l2.2-2.2a1 1 0 0 1 1-.25c1.12.37 2.33.57 3.6.57a1 1 0 0 1 1 1V20a1 1 0 0 1-1 1A17 17 0 0 1 3 4a1 1 0 0 1 1-1h3.5a1 1 0 0 1 1 1c0 1.25.2 2.45.57 3.57a1 1 0 0 1-.25 1L6.6 10.8z",
  hangup: "M12 9c-1.6 0-3.15.25-4.6.72v3.1c0 .39-.23.74-.56.9-.98.49-1.87 1.12-2.66 1.85a1 1 0 0 1-1.41-.01L.29 13.08a1 1 0 0 1 0-1.41C3.34 8.78 7.46 7 12 7s8.66 1.78 11.71 4.67a1 1 0 0 1 0 1.41l-2.48 2.48a1 1 0 0 1-1.41.01 11.3 11.3 0 0 0-2.67-1.85 1 1 0 0 1-.56-.9v-3.1A14.7 14.7 0 0 0 12 9z",
  doc: "M6.5 2.6h7l4 4v14.8h-11V2.6zm6.6 1.6v3.3h3.3l-3.3-3.3zM8.6 11h6.8v1.5H8.6V11zm0 3.4h6.8v1.5H8.6v-1.5z",
  // person.2.fill — 3CX team
  people: "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zm0 1.5c-3.6 0-6.5 1.9-6.5 4.3V19h13v-2.2c0-2.4-2.9-4.3-6.5-4.3zM16.5 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zm.7 1.6c1.9.6 3.3 1.9 3.3 3.6V19h3V16.8c0-2.2-2.4-4-6.3-4.2z",
  // arrowshape.turn.up.right.fill — transfer a call
  forward: "M13 5v4.2C6.8 9.8 4 13.6 3 19c2.4-3.4 5.4-4.8 10-4.8V19l8-7-8-7z",
  // recordingtape — voicemail (drawn with a stroke)
  voicemail: "M6.5 16.5a4 4 0 1 1 0-8 4 4 0 0 1 0 8zm11 0a4 4 0 1 1 0-8 4 4 0 0 1 0 8zM6.5 16.5h11",
  // paperplane.fill — send a chat message
  send: "M3 11.2 20.5 3.5 13 21l-2.3-7.7L3 11.2zm7.9 1.6 1.3 4.4 4.4-10.1-5.7 5.7z",
  // magnifyingglass — the search bar
  search: "M10.5 3.5a7 7 0 0 1 5.6 11.2l4.6 4.6-1.4 1.4-4.6-4.6A7 7 0 1 1 10.5 3.5zm0 2a5 5 0 1 0 0 10 5 5 0 0 0 0-10z",
  // square.grid — a program of the Start menu
  apps: "M4 4h7v7H4V4zm9 0h7v7h-7V4zM4 13h7v7H4v-7zm9 0h7v7h-7v-7z",
  /** The Notizie's looks (news.ts): a list, with thumbnails; cards are `apps`. */
  viewList: "M4 5.5h16v2H4zm0 5.5h16v2H4zm0 5.5h16v2H4z",
  viewThumbs: "M3.5 5h6v6h-6zm8.5 1.2h8.5v1.8H12zm0 2.6h6v1.5h-6zM3.5 13h6v6h-6zm8.5 1.2h8.5V16H12zm0 2.6h6v1.5h-6z",
  // phone.arrow.down.left — 3CX missed calls (drawn with a stroke)
  missed: "M3.5 7.5 10 14l4.5-4.5L20.5 15.5M20.5 10v5.5H15",
  // mic / mic.slash — mute on a call of "Questo PC" (drawn with a stroke)
  // a paper plane — sends the chat's message
  plane: "M3.4 20.4 21 12 3.4 3.6v6.6L15 12 3.4 13.8v6.6z",
  // two people — «+ Motore» in the chat
  team: "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2.5 19.5C2.5 16.2 5.4 14 9 14s6.5 2.2 6.5 5.5h-13zM17.1 19.5c0-2-.8-3.7-2.2-5 .6-.1 1.1-.2 1.7-.2 3 0 5.9 1.9 5.9 5.2h-5.4z",
  // The classic paper clip: Windows' 📎 emoji has eyes.
  clip: "M20.5 11.2l-8.6 8.6a5.6 5.6 0 0 1-7.9-7.9l8.6-8.6a3.7 3.7 0 0 1 5.3 5.3l-8.6 8.6a1.9 1.9 0 0 1-2.7-2.7l7.9-7.9",
  mic: "M12 3.5a2.8 2.8 0 0 0-2.8 2.8v5.4a2.8 2.8 0 0 0 5.6 0V6.3A2.8 2.8 0 0 0 12 3.5zM6 11.2a6 6 0 0 0 12 0M12 17.2v3.3",
  micOff: "M12 3.5a2.8 2.8 0 0 0-2.8 2.8v5.4a2.8 2.8 0 0 0 5.6 0V6.3A2.8 2.8 0 0 0 12 3.5zM6 11.2a6 6 0 0 0 12 0M12 17.2v3.3M4 4l16 16",
  // bell / bell.slash — the island's notice of an incoming call (drawn with a stroke)
  bell: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15L6 16.5zM10 20.5h4",
  bellOff: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15L6 16.5zM10 20.5h4M4 4l16 16",
  // delete.left — the keypad's backspace (drawn with a stroke)
  backspace: "M9 5.5h10.5v13H9L3.5 12 9 5.5zM12 9.5l5 5M17 9.5l-5 5",
  // Remote Desktop Manager & Devolutions Cloud (drawn with stroke 1.7)
  rdmRdp: "M3.5 5h17a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1h-17a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM9 20h6M12 17v3M7.5 9.5l3 2-3 2M12.5 13.5h4",
  rdmWeb: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3.5 12h17M12 3c2.8 2.5 4.2 5.5 4.2 9s-1.4 6.5-4.2 9c-2.8-2.5-4.2-5.5-4.2-9S9.2 5.5 12 3z",
  rdmKey: "M15.5 4.5a4 4 0 1 1-2.8 6.8L5 19v2h2.5v-2h2v-2h2l1.4-1.4",
  rdmList: "M5 6h14M5 10.5h8.5M5 15h6.5M14.5 14a2.5 2.5 0 0 1 5 0v1.5h1v4.5h-7v-4.5h1V14z",
  rdmFolder: "M3.5 6.5A1.5 1.5 0 0 1 5 5h4.5l2 2H19a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5v-11z",
  rdmVpn: "M12 3.2 19 6v5.5c0 4.5-3 8-7 9.5-4-1.5-7-5-7-9.5V6l7-2.8zM9.5 11.5a2.5 2.5 0 0 1 5 0v1.5h1v3.5h-7V13h1v-1.5z",
  rdmVnc: "M3.5 5.5h11v8h-11zM9.5 10.5h11v8h-11z",
  rdmFtp: "M4.5 6h15v4.5h-15zM4.5 13.5h15V18h-15zM7.5 8.2h.01M7.5 15.7h.01",
  eye: "M2.5 12s3.5-6 9.5-6 9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
  eyeOff: "M3 3l18 18M10.2 6.2A9.8 9.8 0 0 1 12 6c6 0 9.5 6 9.5 6a16 16 0 0 1-3.2 3.8M6.2 8.2A16 16 0 0 0 2.5 12s3.5 6 9.5 6c1.4 0 2.7-.3 3.9-.8",
  cloud: "M7 18.5h10.2a3.8 3.8 0 0 0 .6-7.5 5 5 0 0 0-9.6-1.4A3.6 3.6 0 0 0 7 18.5z",
  chevronDown: "M5.5 9 12 15.5 18.5 9",
  user: "M12 4.5a3.5 3.5 0 1 1 0 7 3.5 3.5 0 0 1 0-7zM5.5 19.5c0-3 2.9-5 6.5-5s6.5 2 6.5 5",
  refresh: "M20 12a8 8 0 0 1-13.7 5.6M4 12a8 8 0 0 1 13.7-5.6M17.5 3.5v3.6h-3.6M6.5 20.5v-3.6h3.6",
  mail: "M3.5 6.5A1.5 1.5 0 0 1 5 5h14a1.5 1.5 0 0 1 1.5 1.5v11A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5v-11zM4.5 7l7.5 5.5L19.5 7",
  download: "M12 4.5v10M7.5 10.5 12 15l4.5-4.5M4.5 19h15",
  tag: "M3.5 12.2V5.5a2 2 0 0 1 2-2h6.7a2 2 0 0 1 1.4.6l6.8 6.8a2 2 0 0 1 0 2.8l-6.3 6.3a2 2 0 0 1-2.8 0L4.1 13.6a2 2 0 0 1-.6-1.4zM8 8.2h.01",
  // A QR code: three finder squares and a few modules (OTP from the screen, dvc.ts).
  qr: "M3 3h8v8H3zm2 2v4h4V5zM6 6h2v2H6zM13 3h8v8h-8zm2 2v4h4V5zM16 6h2v2h-2zM3 13h8v8H3zm2 2v4h4v-4zM6 16h2v2H6zM13 13h3v3h-3zM18 13h3v3h-3zM13 18h3v3h-3zM18 18h3v3h-3z",
  shield: "M12 3.2 19 6v5.5c0 4.5-3 8-7 9.5-4-1.5-7-5-7-9.5V6l7-2.8z",
  keyboard: "M3.5 6.5h17A1.5 1.5 0 0 1 22 8v8a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 16V8a1.5 1.5 0 0 1 1.5-1.5zM6 10h.01M9 10h.01M12 10h.01M15 10h.01M18 10h.01M7 13.5h10",
  help: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9.4 9.2a2.6 2.6 0 1 1 4.2 2c-.9.6-1.6 1.1-1.6 2.3M12 16.8h.01",
  calendar: "M4.5 5.5h15a1.5 1.5 0 0 1 1.5 1.5v12a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 19V7a1.5 1.5 0 0 1 1.5-1.5zM8 3.5v3M16 3.5v3M3 9.5h18",
  clipboard: "M9 3.5h6v3H9zM9 5H6.5A1.5 1.5 0 0 0 5 6.5v13A1.5 1.5 0 0 0 6.5 21h11a1.5 1.5 0 0 0 1.5-1.5v-13A1.5 1.5 0 0 0 17.5 5H15M8.5 11h7M8.5 14.5h5",
  // four-point sparkle — «Automatico» in the chat's effort picker
  effortAuto: "M10.5 3 12.2 8.8 18 10.5 12.2 12.2 10.5 18 8.8 12.2 3 10.5 8.8 8.8 10.5 3zm7.5 11.5.9 2.6 2.6.9-2.6.9-.9 2.6-.9-2.6-2.6-.9 2.6-.9.9-2.6z",
} as const;

/** Line glyphs (draw with a 1.6 stroke) for the integrations with no brand logo,
 *  in the Windows 11 look where the classic one shows their emoji (markIcon in dom.ts). */
export const LINE_ICONS: Record<string, string> = {
  integration_network: "M2.5 9a14 14 0 0 1 19 0M5.5 12.3a9.5 9.5 0 0 1 13 0M8.6 15.5a5 5 0 0 1 6.8 0M12 19h.01",
  integration_weather: "M8 2.8v1.5M3.3 7.5H1.8M4.7 4.2l1 1M11.3 4.2l-1 1M5 10.8A3.4 3.4 0 1 1 11.4 6.6M7 20h10a3.8 3.8 0 0 0 .4-7.6 5 5 0 0 0-9.6 1.4A3.1 3.1 0 0 0 7 20z",
  integration_clipboard: "M9 3.5h6v3H9zM9 5H6.5A1.5 1.5 0 0 0 5 6.5v13A1.5 1.5 0 0 0 6.5 21h11a1.5 1.5 0 0 0 1.5-1.5v-13A1.5 1.5 0 0 0 17.5 5H15M8.5 11h7M8.5 14.5h5",
  integration_media: "M9 18V5.5l10-2V16M9 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z",
  integration_claude_usage: "M4 20h16M7 16.5V11M12 16.5V5.5M17 16.5V13",
  integration_rdm: "M3.5 4.5h17v11h-17zM9 20h6M12 15.5V20",
  integration_teams: "M9 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM3.5 19.5c0-3 2.5-5 5.5-5s5.5 2 5.5 5M16 11a2.5 2.5 0 1 0 0-5M17.5 14.6c1.8.5 3 2.1 3 4.4",
  integration_recorder: "M12 20.5a8.5 8.5 0 1 0 0-17 8.5 8.5 0 0 0 0 17zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
  integration_system: "M7 7h10v10H7zM10 10h4v4h-4zM9.5 3.5V7M14.5 3.5V7M9.5 17v3.5M14.5 17v3.5M3.5 9.5H7M3.5 14.5H7M17 9.5h3.5M17 14.5h3.5",
  integration_security: "M12 3l7.5 3v5.5c0 4.5-3.2 8-7.5 9.5-4.3-1.5-7.5-5-7.5-9.5V6L12 3zM9 12l2.2 2.2L15.5 10",
  integration_telegram: "M21 4 3 11l6.5 2.5L18 7l-6.5 7.5 6 5.5L21 4z",
  integration_remote: "M3.5 4.5h17v11h-17zM9 20h6M12 15.5V20M9.5 10h5M12.5 8l2 2-2 2",
};

/** The menu's sections drawn as lines (1.6 stroke) for the Windows 11 look (rail.ts). */
export const LINE_SECTIONS = {
  house: "M4 10.5 12 4l8 6.5V20h-5.5v-5.5h-5V20H4z",
  bubble: "M5 5h14a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 19 17h-8l-4.5 3.5V17H5a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 5 5z",
  bolt: "M13.5 2.5 5 13.5h6l-1 8 8.5-11h-6z",
  stack: "M8 3.5h6.5l4 4V17H8zM14.5 3.5v4h4M5 7v13.5h10",
  terminal: "M4.5 4.5h15a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1zM7.5 9.5l3 2.5-3 2.5M12.5 15h4",
};
