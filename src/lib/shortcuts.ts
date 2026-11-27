export type Shortcut = {
  keys: string;
  action: string;
  scope: string;
};

export const shortcuts: Shortcut[] = [
  { keys: 'Ctrl-H', action: 'Show or hide keyboard shortcut help', scope: 'Global' },
  { keys: 'Ctrl-W', action: 'Summon or dismiss the Jump (Walker) pane', scope: 'Global' },
  { keys: 'Esc', action: 'Back to graph / close dialogs', scope: 'Global' },
  { keys: 'Ctrl-R', action: 'Read — rendered view', scope: 'Open document' },
  { keys: 'Ctrl-E', action: 'Edit — WYSIWYG (off on extended-table files)', scope: 'Open document' },
  { keys: 'Ctrl-T', action: 'Text — raw markdown source', scope: 'Open document' },
  { keys: 'Ctrl-S', action: 'Save to disk', scope: 'Open document' },
  { keys: 'Ctrl-J', action: 'Focus and select the walker path field', scope: 'Walker' },
  { keys: 'Ctrl-Up', action: 'Open the parent folder', scope: 'Walker' },
  { keys: 'Enter', action: 'Select the active walker item', scope: 'Walker' },
  { keys: 'Ctrl-O', action: 'Open the selected folder or markdown file', scope: 'Walker' },
  { keys: 'ArrowUp / ArrowDown', action: 'Move through visible walker items', scope: 'Walker' },
  { keys: 'Ctrl-1', action: 'Collapse or expand folders group', scope: 'Walker' },
  { keys: 'Ctrl-2', action: 'Collapse or expand markdown group', scope: 'Walker' },
  { keys: 'Ctrl-3', action: 'Collapse or expand files group', scope: 'Walker' }
];
