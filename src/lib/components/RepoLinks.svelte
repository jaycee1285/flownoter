<script lang="ts">
  // "Taskboard" / "Scratchpad" buttons for a node with `repo: ~/repos/<x>` (John, 2026-11-27 repos
  // format): they open ~/syncthing/repos/<x>/TASKBOARD.md and scratchpad.md in the note pane. A
  // button shows only when its file exists (list_folder on the repo's syncthing folder; on Android
  // `~` already maps to the phone's synced folder). Placement is reverse-J: below the read-only
  // band, right-aligned, >= 48dp on the phone.
  import { listFolder } from '$lib/traversal';
  import { repoName } from '$lib/markdown';

  // A node with no repo (doghouse) keeps its scratchpad beside node.md (John, 2026-12-10); `nodeDir`
  // and `label` cover that case. No taskboard there: boards belong to repos.
  let { repo, nodeDir = '', label = '', onOpen }: { repo?: string | null; nodeDir?: string; label?: string; onOpen?: (path: string, name: string) => void } = $props();

  const name = $derived(repoName(repo) || label);
  const dir = $derived(repoName(repo) ? `~/syncthing/repos/${repoName(repo)}` : nodeDir);
  let have = $state<{ taskboard: string | null; scratchpad: string | null; workgraph?: boolean }>({ taskboard: null, scratchpad: null });

  $effect(() => {
    const d = dir;
    have = { taskboard: null, scratchpad: null };
    if (!d) return;
    let live = true;
    listFolder(d)
      .then((l) => {
        if (!live) return;
        const f = (n: string) => l.entries.find((e) => e.kind !== 'folder' && e.name === n)?.absPath ?? null;
        // WORKGRAPH.md (rare) is an accepted alternative to TASKBOARD.md and wins when both exist.
        const wg = f('WORKGRAPH.md');
        const isRepo = !!repoName(repo);
        have = { taskboard: isRepo ? wg ?? f('TASKBOARD.md') : null, scratchpad: f('scratchpad.md'), workgraph: isRepo && !!wg };
      })
      .catch(() => {}); // no folder yet: no buttons
    return () => { live = false; };
  });
</script>

{#if have.taskboard || have.scratchpad}
  <div class="repo-links" aria-label="Repo notes for {name}">
    {#if have.taskboard}<button type="button" class="rl" onclick={() => onOpen?.(have.taskboard!, have.workgraph ? `${name} · WORKGRAPH` : `${name} · TASKBOARD`)}>{have.workgraph ? 'Workgraph' : 'Taskboard'}</button>{/if}
    {#if have.scratchpad}<button type="button" class="rl" onclick={() => onOpen?.(have.scratchpad!, `${name} · scratchpad`)}>Scratchpad</button>{/if}
  </div>
{/if}

<style>
  .repo-links { display: flex; justify-content: flex-end; gap: 8px; }
  .rl { appearance: none; border: 1px solid var(--line); border-radius: 8px; background: var(--surface); color: var(--fg); font-family: 'IBM Plex Sans', system-ui, sans-serif; font-size: 12px; font-weight: 600; padding: 4px 12px; min-height: 32px; cursor: pointer; }
  .rl:hover { background: var(--raised, var(--surface)); }
  .rl:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  @media (max-width: 700px) { .rl { min-height: 48px; min-width: 48px; font-size: 14px; } }
</style>
