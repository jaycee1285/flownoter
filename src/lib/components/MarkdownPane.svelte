<script lang="ts">
  // A4 surface — composes the viewer (A6) and editor (A7) into one file pane,
  // replacing the ghost viewer echo. Owns load/save/dirty and mode switching.
  //
  // Modes:
  //   view — marked + extended-tables render (default; how John reads)
  //   edit — milkdown WYSIWYG (good prose feel)
  //   text — raw markdown textarea; lossless, the safe path for extended tables
  //
  // Guard: milkdown reserializes through remark-gfm and would rewrite the
  // extended-table grammar. When a file uses it, WYSIWYG Edit is disabled
  // outright (not just warned) so the UI can't break the rendered outcome;
  // Source is the only edit path for those files. The dirty/save model is
  // single-source: every mode reads and writes one `working` string.
  import { onMount, onDestroy } from 'svelte';
  import MdViewer from './MdViewer.svelte';
  import MdEditor from './MdEditor.svelte';
  import { readFile, writeFile } from '$lib/fileio';
  import { hasExtendedTables, isScratchpad, splitFrontmatter } from '$lib/markdown';
  import NodeProjection from './NodeProjection.svelte';
  import ScratchpadView from './ScratchpadView.svelte';

  let {
    path = '',
    name = '',
    kind = 'markdown',
    onExit,
    onOpenTarget,
    onPickNode,
    onOpenFile,
    showHypothesis = true
  }: {
    path?: string;
    name?: string;
    kind?: 'markdown' | 'file';
    onExit?: () => void;
    /** Node notes only: open a to-test capture (path relative to the node folder) / focus a subnode. */
    onOpenTarget?: (rel: string) => void;
    onPickNode?: (id: string) => void;
    /** Node notes only: open an absolute path (the repo's TASKBOARD / scratchpad). */
    onOpenFile?: (path: string, name: string) => void;
    showHypothesis?: boolean;
  } = $props();

  type Mode = 'view' | 'edit' | 'text';

  // Markdown gets the full Read/Edit/Text trio. Any other text file is a plain
  // Text-only editor (no render, no WYSIWYG) — a quick-fix surface for nix,
  // yaml, json, txt, shell, etc. No syntax highlighting by design.
  const isMarkdown = $derived(kind === 'markdown');

  let loaded = $state(''); // last value known on disk
  let working = $state(''); // current edited value
  let mode = $state<Mode>('view');
  let status = $state<'idle' | 'loading' | 'saving' | 'error'>('idle');
  let errorMessage = $state('');
  let editEpoch = $state(0); // bumps to remount milkdown with fresh content

  const dirty = $derived(working !== loaded);
  const extended = $derived(isMarkdown && hasExtendedTables(working));
  // WYSIWYG would corrupt extended-table grammar, so it is blocked at the UI
  // level for those files — you cannot edit your way into breaking the render.
  const editBlocked = $derived(extended);
  const editKey = $derived(`${path}:${editEpoch}`);
  // Frontmatter is held aside: Read and Edit (milkdown) see the body only; Text
  // edits the whole file. `split.front + split.body === working` always.
  const split = $derived(isMarkdown ? splitFrontmatter(working) : { front: '', body: working });
  // A node or flow file reads as a projection of the node (NodeProjection), not raw markdown.
  const isNodeFile = $derived(/(^|\/)(node|flow)\.md$/.test(path));

  // Load whenever the opened file path changes. Reset to view + clean.
  let lastLoadedPath = $state('');
  $effect(() => {
    const target = path;
    if (!target || target === lastLoadedPath) return;
    lastLoadedPath = target;
    status = 'loading';
    errorMessage = '';
    readFile(target)
      .then((text) => {
        loaded = text;
        working = text;
        // Markdown opens in Read; plain files open straight into Text.
        mode = isMarkdown ? 'view' : 'text';
        status = 'idle';
      })
      .catch((err) => {
        status = 'error';
        errorMessage = String(err);
      });
  });

  function setMode(next: Mode): void {
    // Non-markdown files are Text-only; Read/Edit have no meaning there.
    if (!isMarkdown) {
      mode = 'text';
      return;
    }
    // Edit on an extended-table file falls through to Text — never WYSIWYG.
    if (next === 'edit' && editBlocked) {
      mode = 'text';
      return;
    }
    if (next === 'edit') editEpoch += 1; // fresh milkdown seeded from `working`
    mode = next;
  }

  // Pane-level shortcuts, scoped: this component only mounts while a document
  // is open. Ctrl-R read, Ctrl-E edit, Ctrl-T text, Ctrl-S save — distinct keys
  // so save never overlaps a mode switch. preventDefault keeps WebKit's
  // reload/save/new-tab bindings out; `event.code` is layout-stable. (Alt is
  // unavailable — the compositor reserves it.)
  function onPaneKeydown(event: KeyboardEvent): void {
    if (!event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.code === 'KeyR') {
      event.preventDefault();
      setMode('view');
    } else if (event.code === 'KeyE') {
      event.preventDefault();
      setMode('edit');
    } else if (event.code === 'KeyT') {
      event.preventDefault();
      setMode('text');
    } else if (event.code === 'KeyS') {
      event.preventDefault();
      void save();
    }
  }

  onMount(() => window.addEventListener('keydown', onPaneKeydown));
  onDestroy(() => window.removeEventListener('keydown', onPaneKeydown));

  function onEditorChange(md: string): void {
    working = split.front + md;
  }

  async function save(): Promise<void> {
    if (!path || !dirty) return;
    status = 'saving';
    errorMessage = '';
    try {
      await writeFile(path, working);
      loaded = working;
      status = 'idle';
      onExit?.(); // save returns to the graph (center swaps back)
    } catch (err) {
      status = 'error';
      errorMessage = String(err);
    }
  }
</script>

<section class="md-pane">
  <header class="pane-head">
    <button class="exit-btn" type="button" onclick={() => onExit?.()} title="Back to graph (Esc)">
      ← Graph
    </button>
    <div class="file-id">
      <span class="file-name">{name || 'No file open'}</span>
      {#if dirty}<span class="dirty-dot" title="Unsaved changes">●</span>{/if}
    </div>
    {#if path}
      {#if isMarkdown}
        <div class="mode-switch" role="group" aria-label="View mode">
          <button type="button" class:active={mode === 'view'} onclick={() => setMode('view')} title="Read (Ctrl-R)">Read</button>
          <button
            type="button"
            class:active={mode === 'edit'}
            disabled={editBlocked}
            title={editBlocked ? 'WYSIWYG disabled — file uses extended tables; use Text' : 'Edit (Ctrl-E)'}
            onclick={() => setMode('edit')}
          >Edit</button>
          <button type="button" class:active={mode === 'text'} onclick={() => setMode('text')} title="Text — raw markdown (Ctrl-T)">Text</button>
        </div>
      {:else}
        <span class="plain-tag" title="Plain text — no rendering or highlighting">text</span>
      {/if}
      <button class="save-btn" type="button" onclick={save} disabled={!dirty || status === 'saving'}>
        {status === 'saving' ? 'Saving…' : 'Save'}
      </button>
    {/if}
  </header>

  {#if status === 'error'}
    <p class="pane-error" role="alert">{errorMessage}</p>
  {/if}

  {#if !path}
    <p class="pane-empty">Select a file to read or edit.</p>
  {:else if status === 'loading'}
    <p class="pane-empty">Loading…</p>
  {:else}
    {#if extended}
      <p class="pane-warn">
        Extended-table grammar detected — WYSIWYG <strong>Edit</strong> is
        disabled to protect the layout.
        <button type="button" class="link-btn" onclick={() => setMode('text')}>Use Text</button>
        to edit.
      </p>
    {/if}

    <div class="pane-body" class:body-fill={mode === 'text'}>
      {#if mode === 'view' && isNodeFile}
        <NodeProjection source={working} onOpen={onOpenTarget} onPick={onPickNode} {onOpenFile} {showHypothesis} />
      {:else if mode === 'view' && isMarkdown && isScratchpad(path)}
        <ScratchpadView markdown={split.body} />
      {:else if mode === 'view' && isMarkdown && /(^|\/)(TASKBOARD|WORKGRAPH)\.md$/i.test(path)}
        <ScratchpadView markdown={split.body} board />
      {:else if mode === 'view'}
        <MdViewer markdown={split.body} />
      {:else if mode === 'edit'}
        {#key editKey}
          <MdEditor initialMarkdown={split.body} onChange={onEditorChange} />
        {/key}
      {:else}
        <textarea
          class="source-area"
          spellcheck="false"
          bind:value={working}
        ></textarea>
      {/if}
    </div>
  {/if}
</section>

<style>
  .md-pane {
    display: flex;
    flex-direction: column;
    min-height: 0;
    height: 100%;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    background: rgb(var(--color-hover-bg));
    overflow: hidden;
  }

  .pane-head {
    flex: 0 0 auto;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    border-bottom: 1px solid rgb(var(--color-hover-bg-strong));
  }

  .exit-btn {
    flex: 0 0 auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 5px 10px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .exit-btn:hover,
  .exit-btn:focus-visible {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .file-id {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    flex: 1 1 auto;
  }

  .file-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 14px;
    font-weight: 700;
    color: rgb(var(--body-text-color));
  }

  .dirty-dot {
    color: rgb(var(--color-primary-600));
    font-size: 12px;
  }

  .mode-switch {
    display: inline-flex;
    flex: 0 0 auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    overflow: hidden;
  }

  .mode-switch button {
    border: 0;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 5px 10px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .mode-switch button + button {
    border-left: 1px solid rgb(var(--color-hover-bg-strong));
  }

  .mode-switch button:hover {
    background: rgb(var(--color-hover-bg-strong));
  }

  .mode-switch button.active {
    background: rgb(var(--theme-selection-bg));
    color: rgb(var(--body-text-color));
  }

  .plain-tag {
    flex: 0 0 auto;
    padding: 4px 8px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
  }

  .save-btn {
    flex: 0 0 auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 5px 12px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .save-btn:not(:disabled):hover {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
  }

  .save-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .pane-warn,
  .pane-error,
  .pane-empty {
    flex: 0 0 auto;
    margin: 0;
    padding: 10px 12px;
    font-size: 13px;
    line-height: 1.45;
  }

  .pane-warn {
    background: rgb(var(--color-warning-500, var(--color-primary-500)) / 0.15);
    border-bottom: 1px solid rgb(var(--color-hover-bg-strong));
    color: rgb(var(--body-text-color));
  }

  .pane-error {
    color: rgb(var(--color-error-500, var(--color-primary-600)));
    background: rgb(var(--color-hover-bg));
    border-bottom: 1px solid rgb(var(--color-hover-bg-strong));
  }

  .pane-empty {
    color: rgb(var(--body-text-color));
  }

  .link-btn {
    border: 0;
    background: none;
    padding: 0;
    color: rgb(var(--color-primary-600));
    font: inherit;
    font-weight: 700;
    text-decoration: underline;
    cursor: pointer;
  }

  .pane-body {
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    padding: 14px 16px;
    background: var(--body-background-color);
  }

  /* Text mode needs the textarea to own the scroll. A flex container with a
     min-height:0 child resolves the height that a bare height:100% does not. */
  .pane-body.body-fill {
    display: flex;
    overflow: hidden;
  }

  .source-area {
    flex: 1 1 auto;
    display: block;
    width: 100%;
    min-height: 0;
    overflow: auto;
    resize: none;
    border: 0;
    outline: none;
    background: transparent;
    color: rgb(var(--body-text-color));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 14px;
    line-height: 1.55;
    tab-size: 2;
  }
  /* Phone: the pane's controls are touch targets, at least 48dp (John's gesture-bar rule). */
  @media (max-width: 700px) {
    .exit-btn, .save-btn, .mode-switch button, .link-btn { min-height: 48px; min-width: 48px; }
  }
</style>
