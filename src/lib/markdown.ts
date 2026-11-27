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
