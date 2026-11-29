// The upload canvas — port of UploadCanvasView.swift.
//
// While the sequence engine is active this canvas draws the whole island body:
// card, dashed drop frame, drop text, progress bar, the choose card, the character and
// the file being sucked in. The island's own the character is hidden for the duration,
// exactly as on macOS, because this canvas draws its own.

import { State, type QuickAction } from "../core/state";
import { fileActions } from "../views/actions";
import { character, type SoftCharacter } from "../character/character";
import { drawJarvis } from "../character/jarvis";
import { drawLogoShell, logoEyes, logoInside } from "../character/logo-anim";
import { CUBE_EYE_X, CUBE_EYE_Y, CUBE_TIP, CUBE_TURN, drawCube, onRightFace } from "../character/cube";
import { hexToRGB } from "../character/engine";
import { t } from "../core/i18n";
import {
  USC, eIn, eInOut, eOut, lerp, progressAt,
  type UploadEyeShape, type UploadFrame,
} from "./sequence";

const FONT = 'system-ui, "Segoe UI Variable Text", "Segoe UI", sans-serif';

/** Mirrors the reference `rr()`: a rounded rect, radius clamped to the box. */
function rr(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  const rad = Math.max(0, Math.min(r, w / 2, h / 2));
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, rad);
}

/** The character, turning into a box (superellipse, as in usBodyPath) as `m` → 1. */
function bodyPath(c: SoftCharacter, m: number, R: number): { path: Path2D; rx: number; ry: number } {
  const mc = Math.max(0, Math.min(m, 1));
  // At rest a touch narrower and taller than in the island (Slime: 1.18 × 0.82 R).
  const rx = R * lerp(c.size.hw * 0.967, 1.0, mc);
  const ry = R * lerp(c.size.hh * 1.025, 0.94, mc);
  const ctx = new Path2D();
  for (let i = 0; i <= 96; i++) {
    const a = (i / 96) * Math.PI * 2;
    const ca = Math.cos(a);
    const sa = Math.sin(a);
    const s = c.point(ca, sa, rx, ry);
    const bx = rx * Math.sign(ca) * Math.pow(Math.abs(ca), 2 / 5.5);
    const by = ry * Math.sign(sa) * Math.pow(Math.abs(sa), 2 / 5.5);
    const px = lerp(s.x, bx, mc);
    const py = lerp(s.y, by, mc);
    if (i === 0) ctx.moveTo(px, py);
    else ctx.lineTo(px, py);
  }
  ctx.closePath();
  return { path: ctx, rx, ry };
}

/** The theme's body colour, or the character's own. */
function themeBase(c: { color: SoftCharacter["color"] }) {
  const hex = State.settings.theme?.slimeColor;
  return hex && /^#[0-9a-f]{6}$/i.test(hex) ? hexToRGB(hex) : c.color;
}

function text(
  ctx: CanvasRenderingContext2D,
  s: string,
  x: number,
  y: number,
  font: string,
  color: string,
  align: CanvasTextAlign = "left",
) {
  ctx.font = font;
  ctx.fillStyle = color;
  ctx.textAlign = align;
  // SwiftUI's .leading / .center / .trailing anchors are vertically centred.
  ctx.textBaseline = "middle";
  ctx.fillText(s, x, y);
}

export interface UploadCanvasActions {
  /** Primary button — hand the file to the chat. */
  ask(): void;
  /** Secondary button. */
  cancel(): void;
  /** "Vassoio": the file stays there, the tray opens. */
  tray(): void;
  /** «Invia…»: to collaborators through easymemory, from the Vassoio. */
  send(): void;
  /** One of the user's file actions (a saved prompt applied to the file). */
  runAction(a: QuickAction): void;
}

/** A button on the choose card, painted on the canvas and caught by a hit area. */
interface ChooseButton {
  label: string;
  hint: string;
  x: number;
  w: number;
  style: "primary" | "secondary";
  /** File actions carry their colour as a dot before the label. */
  dot: string | null;
  run(): void;
}

const BTN_FONT = `500 12.5px ${FONT}`;
const BTN_Y = 113;
const BTN_H = 26;

export class UploadCanvas {
  /** Wrapper holding the canvas and the invisible choose buttons. */
  readonly el: HTMLElement;

  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D | null;
  private overlay: HTMLElement;
  private sizedFor = 0;
  private actions: UploadCanvasActions;
  private buttons: ChooseButton[] = [];
  private buttonsKey: string | null = null;
  /** Which page of file actions "Altre…" has stepped to. */
  private page = 0;

  constructor(actions: UploadCanvasActions) {
    this.actions = actions;
    this.canvas = document.createElement("canvas");
    this.canvas.id = "upload-canvas";

    // Invisible hit areas over the buttons, rebuilt with the layout. The labels
    // are painted on the canvas; these only catch the click.
    this.overlay = document.createElement("div");
    this.overlay.id = "upload-overlay";

    this.el = document.createElement("div");
    this.el.id = "upload-layer";
    this.el.append(this.canvas, this.overlay);

    this.ctx = this.canvas.getContext("2d");
  }

  /** `wallTime` in seconds drives the marching dashes, like the macOS timeline. */
  draw(f: UploadFrame, wallTime: number) {
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    if (this.sizedFor !== dpr) {
      this.sizedFor = dpr;
      this.canvas.width = Math.round(USC.W * dpr);
      this.canvas.height = Math.round(USC.ISL_H * dpr);
      this.canvas.style.width = `${USC.W}px`;
      this.canvas.style.height = `${USC.ISL_H}px`;
    }
    const ctx = this.ctx;
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, USC.W, USC.ISL_H);

    this.drawScene(ctx, f, wallTime);

    // Every new file starts again from the first page of actions.
    if (f.chooseAlpha <= 0 && this.page !== 0) {
      this.page = 0;
      this.buttonsKey = null;
    }
    // The buttons only exist once the choose card has faded in.
    this.overlay.style.display = f.chooseAlpha > 0.5 ? "block" : "none";
  }

  // ── Scene ─────────────────────────────────────────────────────────────────

  private drawScene(ctx: CanvasRenderingContext2D, f: UploadFrame, wallTime: number) {
    // Island background.
    ctx.fillStyle = "#000000";
    ctx.fillRect(0, 0, USC.W, USC.ISL_H);

    // Card.
    ctx.save();
    rr(ctx, USC.CARD_X, USC.CARD_Y, USC.CARD_W, USC.CARD_H, USC.CARD_R);
    ctx.clip();
    ctx.fillStyle = "#0D0E10";
    ctx.fillRect(USC.CARD_X, USC.CARD_Y, USC.CARD_W, USC.CARD_H);

    // Green glow, fanning up from the bottom edge of the card.
    if (f.greenWash > 0) {
      const gx = USC.CARD_X + USC.CARD_W / 2;
      const gy = USC.CARD_Y + USC.CARD_H;
      const g = ctx.createRadialGradient(gx, gy, 0, gx, gy, USC.CARD_H * 1.5);
      g.addColorStop(0, `rgba(40,212,130,${f.greenWash * 0.9})`);
      g.addColorStop(0.55, `rgba(40,212,130,${f.greenWash * 0.3})`);
      g.addColorStop(1, "rgba(40,212,130,0)");
      ctx.fillStyle = g;
      ctx.fillRect(USC.CARD_X, USC.CARD_Y, USC.CARD_W, USC.CARD_H);
    }
    ctx.restore();

    // Dashed border, marching left to right at ~20 pt/s.
    if (f.zoneAlpha > 0) {
      ctx.save();
      ctx.globalAlpha = f.zoneAlpha;
      ctx.strokeStyle = f.zoneOver ? "rgba(52,212,153,0.55)" : "rgba(255,255,255,0.14)";
      ctx.lineWidth = 1.5;
      ctx.setLineDash([6, 5]);
      ctx.lineDashOffset = -wallTime * 20;
      rr(ctx, USC.CARD_X + 0.75, USC.CARD_Y + 0.75, USC.CARD_W - 1.5, USC.CARD_H - 1.5, USC.CARD_R - 0.5);
      ctx.stroke();
      ctx.restore();
    }

    if (f.zoneAlpha > 0 && f.textAlpha > 0) this.drawDropText(ctx, f);
    if (f.barAlpha > 0 || f.barReveal > 0) this.drawProgressBar(ctx, f);
    if (f.chooseAlpha > 0) this.drawChoose(ctx, f);

    this.drawCharacter(ctx, f);
    if (f.fileVisible) this.drawFile(ctx, f);
  }

  // ── Drop zone text and chips ──────────────────────────────────────────────

  private drawDropText(ctx: CanvasRenderingContext2D, f: UploadFrame) {
    ctx.save();
    ctx.globalAlpha = f.textAlpha;
    text(ctx, t("Rilascia qui i tuoi file"), USC.TEXT_X, USC.TEXT_Y - 4, `500 13px ${FONT}`, "#D5D7DB");

    let cx = USC.TEXT_X;
    for (const chip of ["PDF", t("Immagini"), t("Codice"), t("Documenti")]) {
      // The macOS port measures chips the same rough way, so the row lines up.
      const w = chip.length * 6.5 + 16;
      ctx.fillStyle = "rgba(255,255,255,0.07)";
      rr(ctx, cx, USC.TEXT_Y + 9, w, 18, 9);
      ctx.fill();
      text(ctx, chip, cx + 8, USC.TEXT_Y + 18, `500 11px ${FONT}`, "#B9BDC4");
      cx += w + 6;
    }
    ctx.restore();
  }

  // ── Progress bar ──────────────────────────────────────────────────────────

  private drawProgressBar(ctx: CanvasRenderingContext2D, f: UploadFrame) {
    ctx.save();
    ctx.globalAlpha = Math.max(f.barAlpha, 0.001);

    const x0 = USC.BAR_X0;
    const x1 = USC.BAR_X1;
    const by = USC.BAR_Y;
    const barLen = (x1 - x0) * f.barReveal;

    const name = State.droppedFile?.name ?? "file";
    text(ctx, t("Caricamento di {name}", { name }), x0, by - 30, `500 12.5px ${FONT}`, "#A9ADB5");

    if (f.check > 0) {
      ctx.save();
      ctx.translate(x1 - 8, by - 30);
      ctx.scale(f.check, f.check);
      ctx.beginPath();
      ctx.arc(0, 0, 8, 0, Math.PI * 2);
      ctx.fillStyle = "#34D399";
      ctx.fill();
      ctx.beginPath();
      ctx.moveTo(-3.6, 0.2);
      ctx.lineTo(-1, 2.8);
      ctx.lineTo(3.8, -2.6);
      ctx.strokeStyle = "#07130E";
      ctx.lineWidth = 2;
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      ctx.stroke();
      ctx.restore();
    } else {
      text(ctx, `${Math.round(f.progress * 100)} %`, x1, by - 30, `500 12.5px ${FONT}`, "#A9ADB5", "right");
    }

    // Track.
    if (barLen > 0) {
      ctx.fillStyle = "rgba(255,255,255,0.08)";
      rr(ctx, x0, by - 3, barLen, 6, 3);
      ctx.fill();
    }

    // Fill.
    const fx = lerp(x0, x1, f.progress);
    if (fx > x0 + 1) {
      const flashGreen = `rgb(${Math.round(lerp(52, 110, f.flash))},${Math.round(
        lerp(211, 231, f.flash),
      )},${Math.round(lerp(153, 183, f.flash))})`;
      const g = ctx.createLinearGradient(x0, 0, fx, 0);
      g.addColorStop(0, "#1FA87A");
      g.addColorStop(1, flashGreen);
      ctx.fillStyle = g;
      rr(ctx, x0, by - 3, fx - x0, 6, 3);
      ctx.fill();
    }

    // Glow trail, its length driven by how fast the bar is moving.
    if (f.progress > 0.01 && f.progress < 1) {
      const v =
        (progressAt(f.t + 0.01, USC.T_PROG_START, f.progEnd) -
          progressAt(f.t, USC.T_PROG_START, f.progEnd)) / 0.01;
      const tl = Math.max(8, Math.min(34, 8 + v * 40));
      const g = ctx.createLinearGradient(fx - tl, 0, fx, 0);
      g.addColorStop(0, "rgba(52,212,153,0)");
      g.addColorStop(1, "rgba(110,231,183,0.6)");
      ctx.save();
      ctx.filter = "blur(3px)";
      ctx.fillStyle = g;
      rr(ctx, fx - tl, by - 4, tl, 8, 4);
      ctx.fill();
      ctx.restore();
    }
    ctx.restore();
  }

  // ── Choose card ───────────────────────────────────────────────────────────

  private drawChoose(ctx: CanvasRenderingContext2D, f: UploadFrame) {
    ctx.save();
    ctx.globalAlpha = f.chooseAlpha;
    ctx.translate(0, (1 - f.chooseAlpha) * 4);

    const name = State.droppedFile?.name ?? "file";
    text(ctx, t("{name} è pronto.", { name }), 114, 80, `600 14px ${FONT}`, "#F5F6F8");
    text(ctx, "Cosa vuoi farne?", 114, 100, `400 12.5px ${FONT}`, "#9398A1");

    const cy = BTN_Y + BTN_H / 2;
    for (const b of this.layoutChoose(ctx)) {
      ctx.fillStyle = b.style === "primary" ? "#F5F6F8" : "rgba(255,255,255,0.09)";
      rr(ctx, b.x, BTN_Y, b.w, BTN_H, BTN_H / 2);
      ctx.fill();
      const ink = b.style === "primary" ? "#0B0C0E" : "#F1F2F4";
      if (b.dot) {
        ctx.beginPath();
        ctx.arc(b.x + 15, cy, 3.5, 0, Math.PI * 2);
        ctx.fillStyle = b.dot;
        ctx.fill();
        text(ctx, b.label, b.x + 6 + b.w / 2, cy, BTN_FONT, ink, "center");
      } else {
        text(ctx, b.label, b.x + b.w / 2, cy, BTN_FONT, ink, "center");
      }
    }
    ctx.restore();
  }

  /**
   * "Fai una domanda", the user's file actions, "Annulla". Without file actions
   * the two buttons keep the reference sizes; with them every button is sized
   * to its label; actions that do not fit on one row are split into pages
   * that "Altre…" steps through.
   */
  private layoutChoose(ctx: CanvasRenderingContext2D): ChooseButton[] {
    const list = fileActions();
    const linked = !!State.settings.easymemoryUrl;
    const key = JSON.stringify([linked, list.map((a) => [a.id, a.name, a.color, a.prompt])]);
    if (key === this.buttonsKey) return this.buttons;
    this.buttonsKey = key;

    const ask = { label: t("Fai una domanda"), hint: t("Fai una domanda su questo file"), run: this.actions.ask };
    const cancel = { label: t("Annulla"), hint: t("Annulla"), run: this.actions.cancel };
    const tray = { label: t("Vassoio"), hint: t("Tieni il file nel vassoio"), run: this.actions.tray };
    // With easymemory linked: to collaborators, from the Vassoio's send box.
    const send = { label: t("Invia…"), hint: t("Invia a un collaboratore"), run: this.actions.send };
    const out: ChooseButton[] = [];

    {
      ctx.font = BTN_FONT;
      const pad = 14;
      const gap = 8;
      const right = USC.CARD_X + USC.CARD_W - 14;
      const width = (s: string, extra = 0) => Math.ceil(ctx.measureText(s).width) + pad * 2 + extra;
      const fit = (s: string, max: number) => {
        if (ctx.measureText(s).width <= max) return s;
        while (s.length > 1 && ctx.measureText(`${s}…`).width > max) s = s.slice(0, -1);
        return `${s.trimEnd()}…`;
      };

      const items = list.map((a) => {
        const label = fit(a.name || t("Senza nome"), 130);

        return { a, label, w: width(label, 12) };
      });
      const askW = width(ask.label);
      const cancelW = width(cancel.label);
      const trayW = width(tray.label);
      const sendW = linked ? width(send.label) + gap : 0;
      const more = {
        label: t("Altre…"),
        hint: t("Altre azioni sul file"),
        run: () => {
          this.page++;
          this.buttonsKey = null;
        },
      };
      const moreW = width(more.label);

      // Split the actions into pages that fit the row; with more than one page,
      // "Altre…" steps through them.
      const room = (withMore: boolean) =>
        right - 114 - askW - gap - sendW - trayW - gap - cancelW - (withMore ? moreW + gap : 0);
      const pages: (typeof items)[] = [];
      const all = items.reduce((s, it) => s + it.w + gap, 0);
      if (all <= room(false)) {
        pages.push(items);
      } else {
        let cur: typeof items = [];
        let used = 0;
        for (const it of items) {
          if (cur.length > 0 && used + it.w + gap > room(true)) {
            pages.push(cur);
            cur = [];
            used = 0;
          }
          cur.push(it);
          used += it.w + gap;
        }
        pages.push(cur);
      }
      const page = pages[this.page % pages.length];

      let x = 114;
      out.push({ ...ask, x, w: askW, style: "primary", dot: null });
      x += askW + gap;
      for (const { a, label, w } of page) {
        const dot = /^#[0-9a-f]{6}$/i.test(a.color) ? a.color : "#8e939c";
        out.push({
          label, hint: a.prompt || a.name, x, w, style: "secondary", dot,
          run: () => this.actions.runAction(a),
        });
        x += w + gap;
      }
      if (pages.length > 1) {
        out.push({ ...more, x, w: moreW, style: "secondary", dot: null });
        x += moreW + gap;
      }
      if (linked) {
        out.push({ ...send, x, w: sendW - gap, style: "secondary", dot: null });
        x += sendW;
      }
      out.push({ ...tray, x, w: trayW, style: "secondary", dot: null });
      x += trayW + gap;
      out.push({ ...cancel, x, w: cancelW, style: "secondary", dot: null });
    }

    this.buttons = out;
    this.overlay.replaceChildren(...out.map((b) => {
      const el = document.createElement("button");
      el.className = "upload-hit";
      el.title = b.hint;
      el.setAttribute("aria-label", b.label);
      el.style.left = `${b.x}px`;
      el.style.top = `${BTN_Y}px`;
      el.style.width = `${b.w}px`;
      el.style.height = `${BTN_H}px`;
      el.addEventListener("click", b.run);
      return el;
    }));
    return out;
  }

  // ── the character ─────────────────────────────────────────────────────────────────

  private drawCharacter(ctx: CanvasRenderingContext2D, f: UploadFrame) {
    const R = f.d / 2 / 1.04;
    const mc = Math.max(0, Math.min(f.morph, 1));

    ctx.save();
    ctx.translate(f.x, f.y + f.hop);
    ctx.rotate(f.tilt);
    ctx.scale(f.sx, f.sy);

    const c = character();
    if (c.kind === "cube") {
      // Already a box: the slot opens in the top face, the eyes look out of the side.
      const s = R * 1.02;
      const look = { slot: f.mouth * mc, turn: f.lookX * CUBE_TURN, tip: -f.lookY * CUBE_TIP };
      drawCube(ctx, s, look);
      onRightFace(ctx, s, (side) => {
        ctx.fillStyle = "#16171A";
        ctx.strokeStyle = "#16171A";
        const ew = R * 0.22;
        const eh = R * (0.5 - 0.14 * mc);
        const lim = side / 2 - ew;
        for (const sd of [-1, 1]) {
          ctx.save();
          ctx.translate(
            Math.max(-lim, Math.min(lim, sd * side * 0.2 + f.lookX * side * CUBE_EYE_X * 0.6)),
            Math.max(-lim, Math.min(lim, f.lookY * side * CUBE_EYE_Y * 0.6 - side * 0.04)),
          );
          if (f.eye === "pill") {
            // The cube's square-cornered eyes.
            ctx.fillStyle = "#16171A";
            ctx.fillRect(-ew * 0.31, -eh / 2, ew * 0.62, eh);
          } else {
            drawEye(ctx, f.eye, ew, eh);
          }
          ctx.restore();
        }
      }, look);
      ctx.restore();
      return;
    }

    if (c.kind === "logo") {
      // The logo opens a white mouth under its eyes and takes the file in.
      const size = R * 2.3;
      drawLogoShell(ctx, size);
      const room = logoInside(size);
      const mh = f.mouth * R * mc * 0.8;
      if (mh > 0.3) {
        const mw = room.hw * 0.8;
        ctx.beginPath();
        ctx.roundRect(room.x - mw / 2, room.y + room.hh * 0.5 - mh / 2, mw, mh, Math.min(mw, mh) / 2);
        ctx.fillStyle = "rgba(255,255,255,0.88)";
        ctx.fill();
      }
      ctx.fillStyle = "#ffffff";
      ctx.strokeStyle = "#ffffff";
      for (const e of logoEyes(size)) {
        ctx.save();
        ctx.translate(e.x + f.lookX * room.hw * 0.3, e.y + f.lookY * room.hh * 0.3 - mh * 0.25);
        if (f.eye === "pill") {
          ctx.beginPath();
          ctx.ellipse(0, 0, e.rx, e.ry * (1 - 0.3 * mc), 0, 0, Math.PI * 2);
          ctx.fill();
        } else {
          drawEye(ctx, f.eye, e.rx * 1.3, e.ry * 2);
        }
        ctx.restore();
      }
      ctx.restore();
      return;
    }

    if (c.kind === "hud") {
      // Jarvis takes the file into its core: the rings close in as it swallows.
      ctx.restore();
      ctx.save();
      ctx.translate(f.x, f.y + f.hop);
      drawJarvis(ctx, 0, 0, R * (1 - 0.25 * mc), { base: themeBase(c), col: c.color, tint: 0, state: mc > 0.3 ? "working" : "idle", gazeX: f.lookX, gazeY: -f.lookY });
      ctx.restore();
      return;
    }
    const { path: body, rx, ry } = bodyPath(c, f.morph, R);
    const look = { palette: c.palette(themeBase(c)), gloss: 1 - mc * 0.6 };
    c.drawBody(ctx, body, rx, ry, look);

    // The body path is reused as a clip for everything drawn inside it.
    ctx.save();
    ctx.clip(body);

    // Top rim, once the character is box-shaped enough to have one.
    if (mc > 0.3) {
      const a = Math.max(0, Math.min(1, (mc - 0.3) / 0.7));
      ctx.beginPath();
      ctx.moveTo(-rx * 0.72, -ry + 0.9);
      ctx.lineTo(rx * 0.72, -ry + 0.9);
      ctx.strokeStyle = `rgba(255,255,255,${0.6 * a})`;
      ctx.lineWidth = 1.2;
      ctx.lineCap = "round";
      ctx.stroke();
    }

    // Mouth hole.
    const mh = f.mouth * R * mc;
    if (mh > 0.3) {
      const mw = 2 * rx - 0.24 * R;
      const mx = -mw / 2;
      const my = -ry + 0.1 * R;
      const g = ctx.createLinearGradient(0, my, 0, my + mh);
      g.addColorStop(0, "#030304");
      g.addColorStop(1, "#101114");
      ctx.fillStyle = g;
      rr(ctx, mx, my, mw, mh, Math.min(mw / 2, mh / 2));
      ctx.fill();
      if (mh > 4) {
        const r = Math.min(mw / 2, mh / 2);
        ctx.beginPath();
        ctx.moveTo(mx + r, my + mh + 0.5);
        ctx.lineTo(mx + mw - r, my + mh + 0.5);
        ctx.strokeStyle = "rgba(255,255,255,0.55)";
        ctx.lineWidth = 1;
        ctx.lineCap = "round";
        ctx.stroke();
      }
    }

    // Eyes.
    // From the character's face (as the engine places it, a little smaller) to
    // the box's eyes, low and wide apart.
    const er = R * (c.face.eyeRadius * 0.85 - 0.02 * mc);
    const ey = lerp(Math.sin(c.face.eyeDrop) * 0.95 * ry, R * 0.3, mc);
    const sp = lerp(Math.sin(c.face.eyeSpread) * 0.95 * rx, R * 0.34, mc);
    const lx = f.lookX * R * (0.3 - 0.08 * mc);
    const ly = f.lookY * R * (0.16 - 0.09 * mc);
    for (const sd of [-1, 1]) {
      ctx.save();
      ctx.translate(sd * sp + lx, ey + ly);
      if (f.eye === "pill") c.drawEye(ctx, er, 1, INK);
      else drawEye(ctx, f.eye, er * 1.5, er * 2.6);
      ctx.restore();
    }

    ctx.restore(); // body clip
    ctx.restore(); // transform
  }

  // ── The file, and the suction ─────────────────────────────────────────────

  private drawFile(ctx: CanvasRenderingContext2D, f: UploadFrame) {
    const cx = f.cursorX;
    const cy = f.cursorY + 14;

    if (f.suck <= 0) {
      ctx.save();
      ctx.globalAlpha = 0.92;
      drawDoc(ctx, cx, cy, 1, 1);
      ctx.restore();
      return;
    }

    const m = f.mouthRect;
    const W0 = 34;
    const H0 = 42;
    const p = eIn(f.suck);
    const topY = lerp(cy - H0 / 2, m.y - 2, eInOut(f.suck));
    const hs = lerp(1.08, 0.55, eInOut(f.suck));
    const Hh = H0 * hs;
    const sc = lerp(1, 0.55, p);
    const q = eOut(f.suck);
    const fCx = lerp(cx, m.x + m.w / 2, eOut(f.suck));
    const wob = Math.sin(f.suck * Math.PI * 2) * 0.1 * (1 - p);
    const clipY = m.y + m.h * 0.5;

    // The sheet is drawn as 28 horizontal strips, each narrowed towards the
    // mouth, so the page appears to funnel in. Everything below the mouth line
    // is clipped away — that is what makes it look swallowed.
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, USC.W, clipY);
    ctx.clip();

    for (let i = 0; i < 28; i++) {
      const v0 = i / 28;
      const wsc = lerp(1, lerp(0.92, (0.22 * m.w) / W0, Math.pow(v0, 1.2)), q) * sc;
      const yy = topY + v0 * Hh;
      const hh = Hh / 28 + 0.6;

      ctx.save();
      ctx.translate(fCx, yy);
      ctx.rotate(wob);
      ctx.beginPath();
      ctx.rect((-W0 * wsc) / 2, 0, W0 * wsc, hh);
      ctx.clip();
      ctx.translate(-fCx, -yy);
      drawDoc(ctx, fCx, topY + Hh / 2, wsc, hs);
      ctx.restore();
    }
    ctx.restore();

    // Green crumbs pulled in with the file.
    for (let i = 0; i < 4; i++) {
      const a = (i / 4) * Math.PI * 2 + 0.6;
      const k = Math.max(0, Math.min(1, (f.suck - i * 0.08) / 0.7));
      if (k <= 0 || k >= 1) continue;
      const sx0 = cx + Math.cos(a) * 24;
      const sy0 = cy + Math.sin(a) * 24;
      const ex = m.x + m.w / 2;
      const ey = m.y + m.h * 0.3;
      const kk = Math.pow(k, 0.7);
      const px = lerp(sx0, ex, kk);
      const py = lerp(sy0, ey, kk) - Math.sin(Math.PI * k) * 6;
      const rad = 2.2 * (1 - k * 0.5);
      ctx.beginPath();
      ctx.arc(px, py, rad, 0, Math.PI * 2);
      ctx.fillStyle = `rgba(52,212,153,${1 - k})`;
      ctx.fill();
    }
  }
}

// ── Eye shapes ──────────────────────────────────────────────────────────────

const INK = "#0E0F12";

function drawEye(ctx: CanvasRenderingContext2D, shape: UploadEyeShape, w: number, h: number) {
  switch (shape) {
    case "pill":
      ctx.fillStyle = INK;
      rr(ctx, -w / 2, -h / 2, w, h, w / 2);
      ctx.fill();
      break;

    case "cup": {
      // Flat top, semicircular bottom.
      const hh = h * 0.55;
      ctx.beginPath();
      ctx.moveTo(-w / 2, -hh / 2);
      ctx.lineTo(w / 2, -hh / 2);
      ctx.lineTo(w / 2, hh / 2 - w / 2);
      ctx.arc(0, hh / 2 - w / 2, w / 2, 0, Math.PI, false);
      ctx.closePath();
      ctx.fillStyle = INK;
      ctx.fill();
      break;
    }

    case "content":
      ctx.beginPath();
      ctx.arc(0, -h * 0.12, w * 0.85, Math.PI * 0.15, Math.PI * 0.85, false);
      ctx.strokeStyle = INK;
      ctx.lineWidth = w * 0.5;
      ctx.lineCap = "round";
      ctx.stroke();
      break;
  }
}

// ── Document icon ───────────────────────────────────────────────────────────

/**
 * The generic sheet with a folded corner. macOS swaps in the real file icon from
 * NSWorkspace; Windows has no equivalent reachable from the webview, so this is
 * the shape in every case — it is the same fallback the Swift draws.
 */
function drawDoc(ctx: CanvasRenderingContext2D, cx: number, cy: number, wsc: number, hsc: number) {
  const w = 34 * wsc;
  const h = 42 * hsc;
  const x = cx - w / 2;
  const y = cy - h / 2;
  const fold = 8 * Math.min(wsc, hsc);

  ctx.save();
  ctx.shadowColor = "rgba(0,0,0,0.45)";
  ctx.shadowBlur = 8;
  ctx.shadowOffsetY = 3;
  ctx.beginPath();
  ctx.moveTo(x + 2, y);
  ctx.lineTo(x + w - fold, y);
  ctx.lineTo(x + w, y + fold);
  ctx.lineTo(x + w, y + h - 2);
  ctx.quadraticCurveTo(x + w, y + h, x + w - 2, y + h);
  ctx.lineTo(x + 2, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - 2);
  ctx.lineTo(x, y + 2);
  ctx.quadraticCurveTo(x, y, x + 2, y);
  ctx.closePath();
  ctx.fillStyle = "#F4F4F6";
  ctx.fill();
  ctx.restore();

  ctx.beginPath();
  ctx.moveTo(x + w - fold, y);
  ctx.lineTo(x + w - fold, y + fold);
  ctx.lineTo(x + w, y + fold);
  ctx.closePath();
  ctx.fillStyle = "#D5D6DB";
  ctx.fill();

  ctx.fillStyle = "#3B82F5";
  rr(ctx, x + w * 0.18, y + h * 0.58, w * 0.64, h * 0.16, 2);
  ctx.fill();
}
