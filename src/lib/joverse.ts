import { readDir, readTextFile, watch, BaseDirectory, type UnwatchFn } from '@tauri-apps/plugin-fs';
import { parse as parseYaml } from 'yaml';

export type FlowData = {
  id: string;
  kind: string;
  title: string;
  status: 'stable' | 'active' | 'researching' | 'paused' | 'retired';
  health: 'good' | 'strained' | 'painful' | 'blocked';
  summary: string;
  nodes: string[];
  related_flows: string[];
};

export type FlowNode = {
  id: string;
  type: string;
  position: { x: number; y: number };
  data: FlowData;
};

function parseFrontmatter(content: string): FlowData | null {
  const match = content.match(/^---\n([\s\S]*?)\n---/);
  if (!match) return null;

  try {
    return parseYaml(match[1]) as FlowData;
  } catch {
    return null;
  }
}

const FLOWS_PATH = 'syncthing/joverse/flows';

export async function loadFlows(): Promise<FlowNode[]> {
  const entries = await readDir(FLOWS_PATH, { baseDir: BaseDirectory.Home });
  const flows: FlowNode[] = [];

  let col = 0;
  let row = 0;
  const colWidth = 220;
  const rowHeight = 100;
  const maxCols = 3;

  for (const entry of entries) {
    if (!entry.isDirectory) continue;

    const flowMdPath = `${FLOWS_PATH}/${entry.name}/flow.md`;

    try {
      const content = await readTextFile(flowMdPath, { baseDir: BaseDirectory.Home });
      const data = parseFrontmatter(content);

      if (data && data.kind === 'flow') {
        flows.push({
          id: data.id,
          type: 'flow',
          position: { x: col * colWidth, y: row * rowHeight },
          data,
        });

        col++;
        if (col >= maxCols) {
          col = 0;
          row++;
        }
      }
    } catch {
      // Skip directories without flow.md
    }
  }

  return flows;
}

export function buildEdges(flows: FlowNode[]): Array<{ id: string; source: string; target: string }> {
  const flowIds = new Set(flows.map(f => f.id));
  const edges: Array<{ id: string; source: string; target: string }> = [];

  for (const flow of flows) {
    const related = flow.data.related_flows || [];
    for (const targetId of related) {
      if (flowIds.has(targetId)) {
        edges.push({
          id: `${flow.id}-${targetId}`,
          source: flow.id,
          target: targetId,
        });
      }
    }
  }

  return edges;
}

export async function watchFlows(onChange: () => void): Promise<UnwatchFn> {
  return watch(
    FLOWS_PATH,
    () => {
      // Editors often save via temp-file write + rename, so watching only
      // direct `flow.md` paths can miss legitimate updates.
      onChange();
    },
    {
      baseDir: BaseDirectory.Home,
      recursive: true,
      delayMs: 250,
    }
  );
}
