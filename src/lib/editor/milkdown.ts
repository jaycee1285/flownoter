// Milkdown WYSIWYG adapter for the editor (A7), adapted from DayLight's
// milkdown-adapter.ts. Keeps only what ferrinode needs: commonmark + GFM,
// history, clipboard, a markdown change listener, and set/get markdown.
//
// Caveat that shapes the whole edit surface: milkdown's GFM serializes through
// remark-gfm, which does NOT understand marked-extended-tables grammar
// (`|||`, `^|`, multi-row headers, percent widths). A WYSIWYG round-trip will
// rewrite or drop those cells. MarkdownPane guards files that use that grammar
// toward source editing; see markdown.ts `hasExtendedTables`.

import {
  Editor,
  defaultValueCtx,
  editorViewOptionsCtx,
  rootCtx,
  editorViewCtx
} from '@milkdown/kit/core';
import { commonmark } from '@milkdown/kit/preset/commonmark';
import { gfm } from '@milkdown/kit/preset/gfm';
import { listener, listenerCtx } from '@milkdown/kit/plugin/listener';
import { history } from '@milkdown/kit/plugin/history';
import { clipboard } from '@milkdown/kit/plugin/clipboard';
import { indent } from '@milkdown/plugin-indent';
import { replaceAll } from '@milkdown/kit/utils';

export interface EditorHandle {
  /** Replace editor content with new markdown. */
  setMarkdown(markdown: string): void;
  /** Get the current markdown from the editor. */
  getMarkdown(): string;
  /** Focus the editor. */
  focus(): void;
  /** Tear down the editor instance. */
  destroy(): void;
}

export interface EditorConfig {
  /** DOM element to mount the editor into. */
  root: HTMLElement;
  /** Initial markdown content. */
  initialMarkdown: string;
  /** Called when markdown content changes. */
  onMarkdownChange?: (markdown: string) => void;
}

// Milkdown can leave zero-width spaces in serialized output; strip them so the
// dirty check and the on-disk bytes stay clean.
function normalizeMarkdown(raw: string): string {
  return raw.includes('​') ? raw.replaceAll('​', '') : raw;
}

export async function createEditor(config: EditorConfig): Promise<EditorHandle> {
  const { root, initialMarkdown, onMarkdownChange } = config;
  let currentMarkdown = initialMarkdown;

  const editor = await Editor.make()
    .config((ctx) => {
      ctx.set(rootCtx, root);
      ctx.set(defaultValueCtx, initialMarkdown);
      ctx.set(editorViewOptionsCtx, { editable: () => true });
    })
    .use(commonmark)
    .use(gfm)
    .use(indent)
    .use(listener)
    .use(history)
    .use(clipboard)
    .config((ctx) => {
      const l = ctx.get(listenerCtx);
      l.markdownUpdated((_ctx, markdown, prevMarkdown) => {
        if (markdown === prevMarkdown) return;
        const normalized = normalizeMarkdown(markdown);
        if (normalized === currentMarkdown) return;
        currentMarkdown = normalized;
        onMarkdownChange?.(normalized);
      });
    })
    .create();

  return {
    setMarkdown(markdown: string) {
      currentMarkdown = markdown;
      editor.action(replaceAll(markdown));
    },
    getMarkdown() {
      return currentMarkdown;
    },
    focus() {
      try {
        editor.action((ctx) => {
          const view = ctx.get(editorViewCtx);
          view.focus();
        });
      } catch {
        // editor view may not exist yet
      }
    },
    destroy() {
      editor.destroy();
    }
  };
}
