<script lang="ts">
  import { shortcuts } from '$lib/shortcuts';

  let {
    open,
    onClose
  }: {
    open: boolean;
    onClose: () => void;
  } = $props();
</script>

{#if open}
  <div class="scrim" role="presentation">
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="shortcut-title"
      tabindex="-1"
    >
      <header>
        <h2 id="shortcut-title">Keyboard Shortcuts</h2>
        <button type="button" aria-label="Close keyboard shortcut help" onclick={onClose}>×</button>
      </header>

      <div class="shortcut-list">
        {#each shortcuts as shortcut}
          <div class="shortcut">
            <kbd>{shortcut.keys}</kbd>
            <span>{shortcut.action}</span>
            <small>{shortcut.scope}</small>
          </div>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 20;
    display: grid;
    place-items: center;
    padding: 16px;
    background: rgb(0 0 0 / 0.36);
  }

  .dialog {
    width: min(560px, 100%);
    max-height: min(640px, calc(100dvh - 32px));
    overflow: auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    background: var(--body-background-color);
    color: rgb(var(--body-text-color));
    box-shadow: 0 18px 60px rgb(0 0 0 / 0.24);
  }

  header {
    position: sticky;
    top: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 16px;
    border-bottom: 1px solid rgb(var(--color-hover-bg-strong));
    background: var(--body-background-color);
  }

  h2 {
    margin: 0;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 15px;
    letter-spacing: 0;
  }

  button {
    width: 32px;
    height: 32px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font: inherit;
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
  }

  .shortcut-list {
    display: grid;
    gap: 1px;
    padding: 10px;
  }

  .shortcut {
    display: grid;
    grid-template-columns: minmax(92px, auto) minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 10px;
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
  }

  kbd {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
  }

  span {
    min-width: 0;
    font-size: 13px;
  }

  small {
    color: rgb(var(--body-text-color));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
  }

  @media (max-width: 520px) {
    .shortcut {
      grid-template-columns: 1fr;
      gap: 4px;
    }
  }
</style>
