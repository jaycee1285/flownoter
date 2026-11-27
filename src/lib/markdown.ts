// Schema-blind markdown rendering for the viewer (A6).
//
// The viewer renders with `marked` + `marked-extended-tables`, the local
// grammar addition John relies on (colspan `|||`, rowspan `^|`, multi-row
// headers, percent column widths). The extended-table grammar only survives a
// `marked` render pipeline — a WYSIWYG round-trip (milkdown) would rewrite it —
// which is why view mode is the marked path and source mode is the lossless
// edit path for files that use it.
//
// marked is on v17, matching DayLight (shared-lib parity, DayLight as the
// version reference). marked-extended-tables declares peer `>=3 <16`, but that
// is the maintainer's stated test ceiling, not a real failure boundary: the
// colspan/rowspan/multi-row/percent grammar is a superset of GFM tables on
// marked's stable extension API, measured PASS on marked 15, 16, and 17. If a
// future major lands, re-run the four cases before assuming breakage — don't
// pin on the declared range alone.

import { Marked } from 'marked';
import extendedTables from 'marked-extended-tables';

const marked = new Marked({ gfm: true, breaks: false });
marked.use(extendedTables());

const FRONTMATTER = /^---\r?\n[\s\S]*?\r?\n---[ \t]*(?:\r?\n|$)/;

/**
 * Split a leading YAML frontmatter block off a markdown source. `front` keeps the
 * delimiters and trailing newline byte-for-byte, so `front + body === source`.
 * Neither marked nor milkdown understands frontmatter (marked renders it as an <hr>
 * plus a setext heading; milkdown would re-save it as one), so both get `body` only.
 */
export function splitFrontmatter(source: string): { front: string; body: string } {
  const m = source.match(FRONTMATTER);
  return m ? { front: m[0], body: source.slice(m[0].length) } : { front: '', body: source };
}

/** Render markdown source to HTML for the read-only viewer. */
export function renderMarkdown(source: string): string {
  return marked.parse(source, { async: false }) as string;
}

// Detects the marked-extended-tables grammar so the surface can steer files
// that use it toward source editing instead of a lossy WYSIWYG round-trip:
//   - `|||`  trailing pipe-group  → colspan
//   - `^|`   caret before a pipe  → rowspan
//   - `|-NN%-|` / `|- NN% -|`     → percent column width in a delimiter row
const COLSPAN = /\|\s*\|\s*\|/;
const ROWSPAN = /\^\s*\|/;
const PERCENT_WIDTH = /\|\s*:?-+\s*\d+%\s*-+/;

/** True when the source uses extended-table grammar that WYSIWYG would mangle. */
export function hasExtendedTables(source: string): boolean {
  return COLSPAN.test(source) || ROWSPAN.test(source) || PERCENT_WIDTH.test(source);
}

/** The repo folder name from a node's `repo:` value (`~/repos/x`, `~/repos/x/`, or bare `x`). */
export function repoName(repo: string | null | undefined): string {
  const v = (repo ?? '').trim().replace(/^["'`]|["'`]$/g, '').replace(/\/+$/, '');
  if (!v || v.includes('<')) return ''; // empty or an unfilled template placeholder
  return v.replace(/^.*\//, '');
}

/** A scratchpad file (scratchpad.md, scratchpad-foo.md): `[Heading]` lines start collapsible groups. */
export const isScratchpad = (path: string): boolean => /(^|\/)scratchpad[^/]*\.md$/i.test(path);

export type ScratchGroup = { title: string; body: string; links: number };

/**
 * Split a scratchpad body into a preamble and `[Heading]` groups. A group is a line that is only
 * `[Heading]` and runs until the next such line. Fenced code is skipped so a `[x]` inside a fence
 * doesn't split. Links = markdown links plus bare http(s) URLs in the group.
 */
export function splitScratchpad(body: string): { pre: string; groups: ScratchGroup[] } {
  const pre: string[] = [];
  const groups: { title: string; lines: string[] }[] = [];
  let fence = false;
  for (const line of body.split(/\r?\n/)) {
    if (/^\s*(```|~~~)/.test(line)) fence = !fence;
    const h = !fence && line.match(/^\s*\[([^\]\n]+)\]\s*$/);
    if (h) groups.push({ title: h[1].trim(), lines: [] });
    else (groups.length ? groups[groups.length - 1].lines : pre).push(line);
  }
  const count = (t: string) => {
    const stripped = t.replace(/\[[^\]]*\]\([^)\s]+[^)]*\)/g, '\u0001'); // [text](url): one link
    return (stripped.match(/\u0001|https?:\/\/[^\s<>)]+/g) ?? []).length;
  };
  return {
    pre: pre.join('\n'),
    groups: groups.map((g) => { const body = g.lines.join('\n'); return { title: g.title, body, links: count(body) }; })
  };
}
