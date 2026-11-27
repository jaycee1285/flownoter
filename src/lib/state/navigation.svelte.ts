import { listFolder, type FolderEntry, type FolderListing } from '$lib/traversal';

export type NavigationRoot = {
  name: string;
  path: string;
};

export type CurrentNode = {
  absPath: string;
  rootName: string;
  relPath: string;
  kind: FolderEntry['kind'] | 'folder';
};

export type ActiveItem = {
  entry: FolderEntry;
  relPath: string;
} | null;

export const navigation = $state<{
  root: NavigationRoot;
  currentNode: CurrentNode;
  currentListing: FolderListing | null;
  activeItem: ActiveItem;
}>({
  root: {
    name: 'local',
    path: ''
  },
  currentNode: {
    absPath: '',
    rootName: 'local',
    relPath: '',
    kind: 'folder'
  },
  currentListing: null,
  activeItem: null
});

export function configureRoot(root: NavigationRoot): void {
  navigation.root = root;
  navigation.currentNode.rootName = root.name;
}

export async function openFolder(absPath: string, root = navigation.root): Promise<FolderListing> {
  configureRoot(root);
  const listing = await listFolder(absPath);
  setCurrentListing(listing, root);
  return listing;
}

export function setCurrentListing(listing: FolderListing, root = navigation.root): void {
  configureRoot(root);
  navigation.currentListing = listing;
  navigation.activeItem = null;
  navigation.currentNode = {
    absPath: listing.path,
    rootName: root.name,
    relPath: relPathFor(listing.path, root.path),
    kind: 'folder'
  };
}

export function activateEntry(entry: FolderEntry, root = navigation.root): void {
  configureRoot(root);
  navigation.activeItem = {
    entry,
    relPath: relPathFor(entry.absPath, root.path)
  };
  navigation.currentNode = {
    absPath: entry.absPath,
    rootName: root.name,
    relPath: relPathFor(entry.absPath, root.path),
    kind: entry.kind
  };
}

export async function openEntry(entry: FolderEntry, root = navigation.root): Promise<void> {
  if (entry.kind === 'folder') {
    await openFolder(entry.absPath, root);
    return;
  }

  activateEntry(entry, root);
}

export async function goParent(root = navigation.root): Promise<void> {
  if (navigation.currentListing?.parent) {
    await openFolder(navigation.currentListing.parent, root);
  }
}

function relPathFor(absPath: string, rootPath: string): string {
  const normalizedRoot = rootPath.replace(/\/+$/, '');
  return absPath.startsWith(normalizedRoot)
    ? absPath.slice(normalizedRoot.length).replace(/^\/+/, '')
    : '';
}
