<script lang="ts">
  // A7 — milkdown WYSIWYG editor. Mounts once per edit session; the parent
  // (MarkdownPane) remounts it via {#key} when a different file/initial value
  // is opened. Emits markdown changes upward; the parent owns dirty/save.
  import { onMount, onDestroy } from 'svelte';
  import { createEditor, type EditorHandle } from '$lib/editor/milkdown';

  let {
    initialMarkdown = '',
    onChange
  }: { initialMarkdown?: string; onChange?: (markdown: string) => void } = $props();

  let host = $state<HTMLElement>();
  let handle: EditorHandle | null = null;

  onMount(async () => {
    if (!host) return;
    handle = await createEditor({
      root: host,
      initialMarkdown,
      onMarkdownChange: (md) => onChange?.(md)
    });
  });

  onDestroy(() => {
    handle?.destroy();
    handle = null;
  });
</script>

<div class="editor-host" bind:this={host}></div>

<style>
  .editor-host {
    height: 100%;
    overflow: auto;
  }

  /* Milkdown mounts a .ProseMirror contenteditable inside .milkdown. Style with
     ferrinode tokens — never rely on GTK/WebKit native paint for edit state. */
  .editor-host :global(.milkdown) {
    height: 100%;
  }

  .editor-host :global(.ProseMirror) {
    min-height: 100%;
    outline: none;
    font-size: 16px;
    line-height: 1.55;
    color: rgb(var(--body-text-color));
    caret-color: rgb(var(--color-primary-600));
    padding: 4px 2px;
  }

  .editor-host :global(.ProseMirror:focus-visible) {
    outline: none;
  }

  .editor-host :global(.ProseMirror h1),
  .editor-host :global(.ProseMirror h2),
  .editor-host :global(.ProseMirror h3),
  .editor-host :global(.ProseMirror h4) {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-weight: 700;
    line-height: 1.25;
    margin: 1.2em 0 0.5em;
  }

  .editor-host :global(.ProseMirror h1) { font-size: 22px; }
  .editor-host :global(.ProseMirror h2) { font-size: 19px; }
  .editor-host :global(.ProseMirror h3) { font-size: 17px; }

  .editor-host :global(.ProseMirror p) { margin: 0 0 0.8em; }

  .editor-host :global(.ProseMirror a) {
    color: rgb(var(--color-primary-600));
    text-decoration: underline;
  }

  .editor-host :global(.ProseMirror ul),
  .editor-host :global(.ProseMirror ol) { margin: 0 0 0.8em; padding-left: 1.5em; }

  .editor-host :global(.ProseMirror blockquote) {
    margin: 0 0 0.8em;
    padding: 0.2em 0.9em;
    border-left: 3px solid rgb(var(--color-primary-400));
  }

  .editor-host :global(.ProseMirror code) {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 0.9em;
    background: rgb(var(--color-hover-bg));
    padding: 0.1em 0.35em;
    border-radius: 4px;
  }

  .editor-host :global(.ProseMirror pre) {
    background: rgb(var(--color-hover-bg));
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    padding: 12px 14px;
    margin: 0 0 0.8em;
  }

  .editor-host :global(.ProseMirror table) {
    border-collapse: collapse;
    width: 100%;
    margin: 0 0 1em;
  }

  .editor-host :global(.ProseMirror th),
  .editor-host :global(.ProseMirror td) {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    padding: 6px 10px;
  }

  .editor-host :global(.ProseMirror th) {
    background: rgb(var(--color-hover-bg));
    font-weight: 700;
  }
</style>
