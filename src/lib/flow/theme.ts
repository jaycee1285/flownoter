// Theme: `~/syncthing/themes/active.json` is the source of truth (reverse-j-ui skill §2).
// Roles: accent = colors.accent (the writer already applied "explicit accent, else base0D");
// strained = base09 (orange, never the accent), pain = base08, ok = base0B;
// stages: inbox base0D, to-test base0E, current base0B. Glyph styles are ported from the
// design canvas (Graph.dc.html / Main.dc.html) unchanged except for the theme source.
import type { FNode, Health } from './data';
import { healthList } from './data';

export type Theme = {
  name: string; mode: 'dark' | 'light';
  bg: string; panel: string; surface: string; raised: string; disc: string;
  fg: string; muted: string; accent: string; onAccent: string;
  ok: string; warn: string; bad: string; inbox: string; test: string; cur: string;
};

// Fallback until active.json loads (or outside Tauri): the canvas's nord.
export const FALLBACK: Theme = {
  name: 'nord', mode: 'dark', bg: '#2E3440', panel: '#2B303B', surface: '#3B4252', raised: '#434C5E', disc: '#66707F',
  fg: '#E5E9F0', muted: '#A9B3C4', accent: '#EBCB8B', onAccent: '#2E3440', ok: '#A3BE8C', warn: '#D08770', bad: '#BF616A',
  inbox: '#81A1C1', test: '#B48EAD', cur: '#A3BE8C'
};

const hex = (v: unknown): string | null => (typeof v === 'string' && /^#?[0-9a-f]{6}$/i.test(v) ? (v.startsWith('#') ? v : '#' + v) : null);

export function hexA(h: string, a: number): string {
  const v = parseInt(h.slice(1), 16);
  return `rgba(${(v >> 16) & 255}, ${(v >> 8) & 255}, ${v & 255}, ${a})`;
}
function mix(a: string, b: string, t: number): string {
  const x = parseInt(a.slice(1), 16), y = parseInt(b.slice(1), 16);
  const ch = (s: number) => Math.round(((x >> s) & 255) * (1 - t) + ((y >> s) & 255) * t);
  return '#' + ((1 << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)).toString(16).slice(1);
}

export function themeFromActive(active: any): Theme {
  const c = active?.colors ?? {};
  const b = (k: string) => hex(c[k]) ?? hex(c[k.toLowerCase()]) ?? hex(c[k.toUpperCase().replace('BASE', 'base')]);
  const bg = hex(c.background) ?? b('base00');
  const fg = hex(c.foreground) ?? b('base05');
  if (!bg || !fg) return FALLBACK;
  const mode = active?.mode === 'light' || c.variant === 'light' ? 'light' : 'dark';
  const accent = hex(c.accent) ?? b('base0d') ?? FALLBACK.accent;
  return {
    name: String(active?.name ?? 'synced'), mode, bg, fg,
    panel: mix(bg, mode === 'dark' ? '#000000' : fg, 0.04),
    surface: hex(c.surface) ?? b('base01') ?? mix(bg, fg, 0.08),
    raised: hex(c.surfaceVariant) ?? b('base02') ?? mix(bg, fg, 0.14),
    disc: b('base03') ?? mix(bg, fg, 0.35),
    muted: b('base04') ?? mix(bg, fg, 0.6),
    accent, onAccent: bg,
    ok: b('base0b') ?? FALLBACK.ok, warn: b('base09') ?? FALLBACK.warn, bad: b('base08') ?? FALLBACK.bad,
    inbox: b('base0d') ?? FALLBACK.inbox, test: b('base0e') ?? FALLBACK.test, cur: b('base0b') ?? FALLBACK.cur
  };
}

export const hColor = (th: Theme, v: Health | null) => (v === 'pain' ? th.bad : v === 'strained' ? th.warn : th.ok);

export function discStyle(n: FNode, th: Theme, s: number, isFocus = false): string {
  const b = `left: 50%; top: 50%; box-sizing: border-box; width: ${s}px; height: ${s}px; margin: ${-s / 2}px 0 0 ${-s / 2}px; `;
  if (isFocus) return b + `border-radius: 50%; background: ${th.accent}; box-shadow: 0 0 0 ${Math.round(s * 0.2)}px ${hexA(th.accent, 0.16)};`;
  // A proposed node (not yet applied by John) is hollow and dashed: placed, not decided.
  if (n.proposed) return b + `border-radius: 50%; background: transparent; border: 2px dashed ${th.accent};`;
  if (n.k === 'implementation') return b + `border-radius: 3px; transform: rotate(45deg); background: ${th.bg}; border: 2px solid ${th.muted};`;
  if (n.k === 'flow') return b + `border-radius: 50%; background: ${th.raised}; border: 2px solid ${hexA(th.fg, 0.6)};`;
  return b + `border-radius: 50%; background: ${th.disc};`;
}

export function ringStyle(cn: FNode['c'], th: Theme, s: number, gap: number, thick: number): string {
  const tot = cn.inbox + cn.test + cn.cur;
  if (!tot) return 'display: none;';
  const o = s + 2 * gap + 2 * thick;
  const a = (cn.inbox / tot) * 360, b2 = a + (cn.test / tot) * 360;
  const grad = `conic-gradient(${th.inbox} 0deg ${a}deg, ${th.test} ${a}deg ${b2}deg, ${th.cur} ${b2}deg 360deg)`;
  const mask = `radial-gradient(circle closest-side, transparent ${o / 2 - thick - 0.6}px, #000 ${o / 2 - thick}px)`;
  return `left: 50%; top: 50%; width: ${o}px; height: ${o}px; margin: ${-o / 2}px 0 0 ${-o / 2}px; border-radius: 50%; background: ${grad}; -webkit-mask: ${mask}; mask: ${mask};`;
}

export type Pip = { style: string; letter: string; letterStyle: string; dot: string };

/** Traffic lights on the disc: top-left R = repo_health, top-right H = pain (or single health). 1/3 of the disc. */
export function pipsFor(n: FNode, th: Theme, s: number, edge: string, lift: number, letters: boolean, shrink = 0): Pip[] {
  const z = Math.max(5, Math.round(s / 3 - shrink));
  const fs = Math.max(8, Math.round(z * 1.1));
  const top = -s / 2 - lift - z - 2;
  return healthList(n).filter((x) => x.v).map((x) => {
    const right = x.axis !== 'repo';
    const w = z + (letters ? Math.round(fs * 0.7) + 2 : 0);
    const left = right ? 2 : -2 - w;
    return {
      style: `left: calc(50% + ${left.toFixed(1)}px); top: calc(50% + ${top.toFixed(1)}px); height: ${z}px;${right ? '' : ' flex-direction: row;'}`,
      letter: letters ? (right ? 'H' : 'R') : '',
      letterStyle: letters ? `font-family: 'IBM Plex Sans', system-ui, sans-serif; font-size: ${fs}px; font-weight: 600; line-height: 1; color: ${th.fg};` : 'display: none;',
      dot: `width: ${z}px; height: ${z}px; border-radius: 50%; background: ${hColor(th, x.v)}; box-shadow: 0 0 0 1.5px ${edge};`
    };
  });
}

/** Small list glyph (rail rows, relation rows, phone sheet): dots only, same left/right order. */
export function glyph(n: FNode, th: Theme, edge?: string) {
  const s = n.k === 'flow' ? 13 : 11, z = 5;
  const pips = healthList(n).filter((x) => x.v).map((x) => ({
    style: `left: calc(50% + ${x.axis === 'repo' ? -z - 1 : 1}px); top: calc(50% + ${(-s / 2 - 4.5 - z).toFixed(1)}px); width: ${z}px; height: ${z}px; border-radius: 50%; background: ${hColor(th, x.v)}; box-shadow: 0 0 0 1.5px ${edge ?? th.surface};`
  }));
  const disc = n.k === 'implementation'
    ? `left: 50%; top: 50%; box-sizing: border-box; width: ${s}px; height: ${s}px; margin: ${-s / 2}px 0 0 ${-s / 2}px; border-radius: 2px; transform: rotate(45deg) scale(0.85); background: transparent; border: 2px solid ${th.muted};`
    : discStyle(n, th, s);
  return { ring: ringStyle(n.c, th, s, 2, 2.5), disc, pips };
}

export function edgeLine(x1: number, y1: number, x2: number, y2: number, k: string, th: Theme, lit: boolean, op: number): string {
  const dx = x2 - x1, dy = y2 - y1;
  const len = Math.sqrt(dx * dx + dy * dy), deg = (Math.atan2(dy, dx) * 180) / Math.PI;
  let color: string, width = 1, style = 'solid';
  if (k === 'touches') { color = hexA(th.accent, 0.7); width = 1.5; }
  else if (k === 'implementation') { color = hexA(th.fg, 0.4); style = 'dashed'; }
  else if (k === 'md-link' || k === 'ref') { color = hexA(th.fg, 0.4); style = 'dotted'; width = 1.5; }
  else color = hexA(th.fg, 0.2);
  if (lit) { color = th.accent; width = 2; }
  return `left: ${x1.toFixed(1)}px; top: ${y1.toFixed(1)}px; width: ${len.toFixed(1)}px; height: 0; border-top: ${width}px ${style} ${color}; transform-origin: 0 0; transform: rotate(${deg.toFixed(2)}deg); opacity: ${op}; transition: opacity 0.15s;`;
}
