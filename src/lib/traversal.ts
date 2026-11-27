import { invoke } from '@tauri-apps/api/core';

export type FolderEntry = {
  name: string;
  absPath: string;
  kind: 'folder' | 'markdown' | 'file';
  hasChildren: boolean;
  /** Visible files anywhere beneath this folder (recursive). 0 for files. */
  subtreeCount: number;
  /** Subset of subtreeCount living under any `inbox/` dir. 0 for files. */
  inboxCount: number;
};

export type FolderListing = {
  path: string;
  parent: string | null;
  entries: FolderEntry[];
};

export async function listFolder(path: string): Promise<FolderListing> {
  return invoke<FolderListing>('list_folder', { path });
}
