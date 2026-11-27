// Single-file read/write for the viewer/editor path (A6/A7).
//
// Backed by Rust commands (`read_file`, `write_file`) to match the existing
// `list_folder` traversal pattern, rather than threading plugin-fs scope
// permissions through every registered root. File ops (copy/move/rename/mkdir/
// delete, A8) live separately in fileops.ts when that slice lands.

import { invoke } from '@tauri-apps/api/core';

/** Read a UTF-8 text file by absolute (or ~-prefixed) path. */
export async function readFile(path: string): Promise<string> {
  return invoke<string>('read_file', { path });
}

/** Overwrite a text file in place. The parent folder must already exist. */
export async function writeFile(path: string, contents: string): Promise<void> {
  await invoke('write_file', { path, contents });
}
