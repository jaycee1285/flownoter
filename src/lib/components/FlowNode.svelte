<script lang="ts">
  import { Handle, Position } from '@xyflow/svelte';

  type FlowData = {
    id: string;
    title: string;
    status: string;
    health: string;
  };

  let { data }: { data: FlowData } = $props();

  const healthClasses: Record<string, string> = {
    good: 'health-good',
    strained: 'health-strained',
    painful: 'health-painful',
    blocked: 'health-blocked',
  };

  const statusLabels: Record<string, string> = {
    active: 'Active',
    stable: 'Stable',
    researching: 'Researching',
    paused: 'Paused',
    retired: 'Retired',
  };

  let healthClass = $derived(healthClasses[data.health] || 'health-unknown');
  let statusLabel = $derived(statusLabels[data.status] || data.status);
</script>

<div class="flow-node">
  <div class="health-indicator {healthClass}"></div>
  <div class="content">
    <div class="title">{data.title}</div>
    <div class="status">{statusLabel}</div>
  </div>
</div>

<Handle type="source" position={Position.Right} />
<Handle type="target" position={Position.Left} />

<style>
  .flow-node {
    display: flex;
    align-items: stretch;
    min-width: 140px;
    gap: var(--space-1);
  }

  .health-indicator {
    width: 4px;
    border-radius: 2px;
    margin: calc(-1 * var(--space-2)) 0;
    margin-left: calc(-1 * var(--space-2));
  }

  .health-indicator.health-good {
    background: var(--health-good);
  }

  .health-indicator.health-strained {
    background: var(--health-strained);
  }

  .health-indicator.health-painful {
    background: var(--health-painful);
  }

  .health-indicator.health-blocked {
    background: var(--health-blocked);
  }

  .health-indicator.health-unknown {
    background: var(--health-unknown);
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-family: var(--font-mono);
    font-weight: 600;
    font-size: var(--text-base);
    color: rgb(var(--body-text-color));
  }

  .status {
    font-size: var(--text-xs);
    color: rgb(var(--body-text-muted));
  }
</style>
