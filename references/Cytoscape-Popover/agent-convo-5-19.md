Then the earlier “keep node cards simple” warning mostly does **not** apply.

Your actual layout is well within Cytoscape’s comfort zone:

```txt
Main viewport:
  Cytoscape node graph

Persistent app chrome:
  Svelte side panel listing children / files for selected folder node

Transient overlays:
  1–2 Svelte popovers anchored to selected / hovered graph nodes
```

That is a clean hybrid architecture. Cytoscape handles graph interaction; Svelte handles application UI.

The important distinction:

```txt
Bad fit:
  every graph node is a rich Svelte card

Good fit:
  graph nodes stay graph nodes
  selected node drives external Svelte UI
  one or two popovers anchor to graph coordinates
```

Your version is the second one.

The state model can be very simple:

```ts
selectedNodeId: Writable<string | null>
hoveredNodeId: Writable<string | null>
pinnedPopoverNodeIds: Writable<string[]> // probably max 1–2
graphViewport: internal Cytoscape pan/zoom state
folderIndex: derived map of nodeId → child folders/files
```

Selection flow:

```txt
tap folder node
  ↓
selectedNodeId.set(node.id())
  ↓
side panel renders folder children/files
  ↓
optional popover renders node summary near graph node
```

For the side panel, do **not** position anything against the graph. It should just consume `selectedNodeId` and your indexed file tree:

```svelte
<SidePanel nodeId={$selectedNodeId} />
```

For popovers, store the node id, not just the x/y coordinate. Recompute the screen coordinate when Cytoscape pans, zooms, resizes, or when layout moves nodes:

```ts
function renderedNodePosition(id: string) {
  const node = cy.getElementById(id);
  if (!node.nonempty()) return null;
  return node.renderedPosition();
}
```

The popover store might look like:

```ts
type NodePopover = {
  nodeId: string;
  kind: 'hover' | 'pinned' | 'context';
};

export const nodePopovers = writable<NodePopover[]>([]);
```

Then the graph component can update a separate `popoverPositions` store on relevant Cytoscape events:

```ts
cy.on('pan zoom resize', updatePopoverPositions);
cy.on('position drag', 'node', updatePopoverPositions);
cy.on('layoutstop', updatePopoverPositions);
```

The side panel listing children/files is probably the real app state, not Cytoscape state. I’d structure it like this:

```ts
type VaultNode = {
  id: string;              // folder path or stable hash
  path: string;
  label: string;
  kind: 'folder' | 'file' | 'tag' | 'concept';
  parentId?: string;
  childFolderIds: string[];
  fileIds: string[];
  linkedNodeIds: string[];
};
```

Then Cytoscape gets a stripped-down projection:

```ts
const cyElements = vaultNodes.flatMap(node => [
  {
    data: {
      id: node.id,
      label: node.label,
      kind: node.kind,
      fileCount: node.fileIds.length,
      childCount: node.childFolderIds.length
    }
  },
  ...node.linkedNodeIds.map(targetId => ({
    data: {
      id: `${node.id}->${targetId}`,
      source: node.id,
      target: targetId
    }
  }))
]);
```

That keeps Cytoscape from becoming the source of truth. It receives a graph projection; Svelte stores own the vault model.

For your app, the architecture I’d use is:

```txt
filesystem / markdown index
        ↓
vaultIndex store
        ↓
derived graphElements store
        ↓
<CytoscapeGraph />
        ↓ tap / hover / context
selectedNodeId + nodePopovers stores
        ↓
<FolderSidePanel /> + <NodePopoverLayer />
```

The node graph can remain visually lightweight while the side panel carries the detailed folder/file UI. That is the right split for an Obsidian-lite vault view because most user actions happen after selection, not inside every graph node.

The only real foot-guns are:

| Issue                              | Practical fix                                                 |
| ---------------------------------- | ------------------------------------------------------------- |
| Popover drifts after pan/zoom      | Recompute from node id on `pan zoom resize`                   |
| Popover clipped by graph container | Render overlay in parent wrapper, not inside Cytoscape canvas |
| Side panel and graph disagree      | Make Svelte vault index the source of truth                   |
| Too many graph updates             | Update Cytoscape incrementally or debounce index rebuilds     |
| Layout jumps on every file change  | Preserve node positions where possible                        |
| Node id changes when file renamed  | Use stable ids or path IDs with rename handling               |
| Tiny mobile viewport gets cramped  | Use side panel as bottom sheet on small screens               |

So yes: Cytoscape can do this. More importantly, your desired division of labor is exactly the sane version:

```txt
Cytoscape = spatial index and interaction surface
Svelte = semantic UI and file/folder inspector
Popper/Floating UI = small bridge between graph coordinates and DOM overlay
```
