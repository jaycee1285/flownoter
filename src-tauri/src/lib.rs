//! ferrinode - visualization layer for joverse
//!
//! Tauri backend that provides file system access to joverse data.

mod graph;
mod triage;
mod trials;
mod vault;
mod watcher;

use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderEntry {
    name: String,
    abs_path: String,
    kind: EntryKind,
    has_children: bool,
    /// Visible files anywhere beneath this folder (recursive). Lets a top-level
    /// node show the weight buried in its subtree instead of reading empty.
    subtree_count: usize,
    /// Subset of `subtree_count` living under any directory named `inbox` — the
    /// cross-node triage trigger John watches for. 0 for files.
    inbox_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum EntryKind {
    Folder,
    Markdown,
    File,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FolderListing {
    path: String,
    parent: Option<String>,
    entries: Vec<FolderEntry>,
}

#[tauri::command]
fn list_folder(path: String) -> Result<FolderListing, String> {
    let folder = expand_home(path)?;
    let metadata = fs::metadata(&folder)
        .map_err(|err| format!("Unable to read {}: {err}", folder.display()))?;

    if !metadata.is_dir() {
        return Err(format!("{} is not a folder", folder.display()));
    }

    let mut entries = Vec::new();

    for entry in fs::read_dir(&folder).map_err(|err| format!("Unable to list {}: {err}", folder.display()))? {
        let entry = entry.map_err(|err| format!("Unable to read folder entry: {err}"))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if name.starts_with('.') {
            continue;
        }

        let entry_file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let is_dir = entry_file_type.is_dir();
        let kind = if is_dir {
            EntryKind::Folder
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            EntryKind::Markdown
        } else {
            EntryKind::File
        };

        // Folders carry recursive weight (total + inbox); files carry none. The
        // entry folder itself seeds `under_inbox` when it is named "inbox".
        let (subtree_count, inbox_count) = if is_dir {
            folder_stats(&path, name == "inbox")
        } else {
            (0, 0)
        };

        entries.push(FolderEntry {
            name,
            abs_path: path_to_string(path.clone())?,
            kind,
            has_children: is_dir && folder_has_visible_children(&path),
            subtree_count,
            inbox_count,
        });
    }

    entries.sort_by(|a, b| {
        let kind_order = |kind: &EntryKind| match kind {
            EntryKind::Folder => 0,
            EntryKind::Markdown => 1,
            EntryKind::File => 2,
        };

        kind_order(&a.kind)
            .cmp(&kind_order(&b.kind))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(FolderListing {
        path: path_to_string(folder.clone())?,
        parent: folder.parent().map(|parent| path_to_string(parent.to_path_buf())).transpose()?,
        entries,
    })
}

/// Refuse to open anything larger than this so the editor can't be handed a
/// multi-megabyte file and lock up the webview.
const MAX_EDIT_BYTES: u64 = 4 * 1024 * 1024; // 4 MiB

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    let file = expand_home(path)?;
    let metadata = fs::metadata(&file)
        .map_err(|err| format!("Unable to read {}: {err}", file.display()))?;

    if !metadata.is_file() {
        return Err(format!("{} is not a file", file.display()));
    }

    if metadata.len() > MAX_EDIT_BYTES {
        return Err(format!(
            "File is too large to open ({:.1} MB; limit is {} MB)",
            metadata.len() as f64 / (1024.0 * 1024.0),
            MAX_EDIT_BYTES / (1024 * 1024)
        ));
    }

    let bytes =
        fs::read(&file).map_err(|err| format!("Unable to read {}: {err}", file.display()))?;

    // Binary guard: a NUL byte in the head is the cheap, reliable tell that this
    // isn't text. Keeps the editor from rendering garbage or choking.
    let head = &bytes[..bytes.len().min(8192)];
    if head.contains(&0) {
        return Err("File appears to be binary, not text".to_string());
    }

    String::from_utf8(bytes).map_err(|_| "File is not valid UTF-8 text".to_string())
}

#[tauri::command]
fn write_file(path: String, contents: String) -> Result<(), String> {
    let file = expand_home(path)?;

    if let Some(parent) = file.parent() {
        if !parent.exists() {
            return Err(format!("Parent folder {} does not exist", parent.display()));
        }
    }

    if file.exists() && !file.is_file() {
        return Err(format!("{} is not a file", file.display()));
    }

    fs::write(&file, contents).map_err(|err| format!("Unable to write {}: {err}", file.display()))
}

/// Full YAML frontmatter of a markdown file as JSON (arbitrary keys, arrays, nested maps).
/// `null` when the file has no (or out-of-bounds) frontmatter.
#[tauri::command]
fn read_frontmatter(path: String) -> Result<serde_json::Value, String> {
    let raw = read_file(path)?;
    Ok(vault::frontmatter::parse_frontmatter_json(&raw).unwrap_or(serde_json::Value::Null))
}

/// Rename a file or folder in place; relative links across `root` are rewritten.
#[tauri::command]
fn rename_path(root: String, path: String, new_name: String) -> Result<vault::operations::OpResult, String> {
    vault::operations::rename_path(&expand_home(root)?, &expand_home(path)?, &new_name)
}

/// Move a file or folder into an existing folder; relative links across `root` are rewritten.
#[tauri::command]
fn move_path(root: String, path: String, dest_dir: String) -> Result<vault::operations::OpResult, String> {
    vault::operations::move_path(&expand_home(root)?, &expand_home(path)?, &expand_home(dest_dir)?)
}

#[tauri::command]
fn make_dir(root: String, path: String) -> Result<String, String> {
    vault::operations::make_dir(&expand_home(root)?, &expand_home(path)?)
}

/// Whole-tree link graph: nodes (id-addressed) and typed edges, dangling ones flagged.
#[tauri::command]
fn scan_graph(root: String) -> Result<graph::GraphData, String> {
    graph::scan_graph(&expand_home(root)?)
}

/// Resolved edges pointing at a node id or file path.
#[tauri::command]
fn backlinks(root: String, id_or_path: String) -> Result<Vec<graph::Backlink>, String> {
    graph::backlinks(&expand_home(root)?, &id_or_path)
}

/// The synced theme contract, `~/syncthing/themes/active.json`, verbatim. The file is the source
/// of truth for its shape; the UI maps base16 roles itself (src/lib/flow/theme.ts).
#[tauri::command]
fn read_active_theme() -> Result<serde_json::Value, String> {
    let path = home_dir()?.join("syncthing/themes/active.json");
    let raw = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))
}

/// The flownotes tree on this platform: `~/syncthing/flownotes` (laptop HOME, or the phone's
/// shared storage). The frontend asks instead of hard-coding a path.
#[tauri::command]
fn flownotes_root() -> Result<String, String> {
    path_to_string(home_dir()?.join("syncthing/flownotes"))
}

/// Inbox triage: move one capture to to-test, archive (with a reason) or a repo scratchpad, with
/// its ledger entry (src/triage.rs). `today` is the caller's local `[M-D-YYYY]` heading.
#[tauri::command]
fn triage_capture(path: String, action: String, scratchpad: Option<String>, note: Option<String>, today: String) -> Result<triage::TriageOutcome, String> {
    let sp = match scratchpad { Some(p) => Some(expand_home(p)?), None => None };
    triage::triage(&expand_home(path)?, &action, sp.as_deref(), note.as_deref(), &today)
}

/// Proposed node: Apply (status → active) or Reject (→ archived + parent archive.json entry).
#[tauri::command]
fn decide_proposal(path: String, apply: bool, today: String) -> Result<String, String> {
    triage::decide_proposal(&expand_home(path)?, apply, &today)
}

/// A reference's web link (htmlRef, links.json url) in the desktop browser. http(s) only; the
/// phone uses AndroidChrome.openUrl instead. No plugin: one xdg-open, detached.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(format!("not a web link: {url}"));
    }
    std::process::Command::new("xdg-open").arg(&url).spawn().map(|_| ()).map_err(|e| format!("xdg-open: {e}"))
}

/// Trials beside a node's node.md: `trials.jsonl` plus any `.sync-conflict` copies, merged by id.
#[tauri::command]
fn read_trials(dir: String) -> Result<trials::TrialSet, String> {
    Ok(trials::read_trials(&expand_home(dir)?))
}

/// Append one trial under the write guard (see trials.rs). Returns the line as written.
#[tauri::command]
fn append_trial(dir: String, trial: serde_json::Value) -> Result<serde_json::Value, String> {
    trials::append_trial(&expand_home(dir)?, trial)
}

/// "Delete" = move into `<root>/.flownoter-trash/`. Never a hard delete.
/// Returns the trash location.
#[tauri::command]
fn delete_path(root: String, path: String) -> Result<String, String> {
    vault::operations::trash_path(&expand_home(root)?, &expand_home(path)?)
}

pub(crate) fn expand_home(path: String) -> Result<PathBuf, String> {
    if path == "~" {
        return home_dir();
    }

    if let Some(rest) = path.strip_prefix("~/") {
        return Ok(home_dir()?.join(rest));
    }

    Ok(PathBuf::from(path))
}

/// Android has no HOME; Syncthing's folder lives under shared storage, so "~" means the
/// shared-storage Syncthing parent: on John's phone the synced folder is /storage/emulated/0/syncthing/syncthing, so `~/syncthing/...` must resolve there (Fokus uses the same path).
#[cfg(target_os = "android")]
fn home_dir() -> Result<PathBuf, String> {
    Ok(PathBuf::from("/storage/emulated/0/syncthing"))
}

#[cfg(not(target_os = "android"))]
fn home_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_string())
}

/// Recursively count visible (non-dotfile) files beneath `dir`. `inbox` is the
/// subset under any directory named "inbox" in the subtree; `under_inbox`
/// carries that state down the walk. Skips hidden entries to match the listing
/// filter. Best-effort: unreadable subdirs contribute 0 rather than erroring.
fn folder_stats(dir: &Path, under_inbox: bool) -> (usize, usize) {
    let Ok(read) = fs::read_dir(dir) else {
        return (0, 0);
    };

    let mut total = 0;
    let mut inbox = 0;

    for entry in read.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }

        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            let (sub_total, sub_inbox) = folder_stats(&entry.path(), under_inbox || name == "inbox");
            total += sub_total;
            inbox += sub_inbox;
        } else {
            total += 1;
            if under_inbox {
                inbox += 1;
            }
        }
    }

    (total, inbox)
}

fn folder_has_visible_children(path: &PathBuf) -> bool {
    fs::read_dir(path)
        .map(|mut entries| {
            entries.any(|entry| {
                let Ok(entry) = entry else {
                    return false;
                };

                !entry.file_name().to_string_lossy().starts_with('.')
            })
        })
        .unwrap_or(false)
}

fn path_to_string(path: PathBuf) -> Result<String, String> {
    path.into_os_string()
        .into_string()
        .map_err(|_| "Path is not valid UTF-8".to_string())
}

/// Android has no console in John's loop (no logcat): a startup failure is written where he can find
/// it. syncthing/ reaches the laptop once storage access is granted; Download/ works before that.
#[cfg(target_os = "android")]
fn write_crash(msg: &str) {
    for p in ["/storage/emulated/0/syncthing/syncthing/flownoter-crash.txt", "/storage/emulated/0/Download/flownoter-crash.txt"] {
        let _ = std::fs::write(p, msg);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "android")]
    std::panic::set_hook(Box::new(|info| {
        write_crash(&format!("flownoter Rust panic\n{info}\n\n{}", std::backtrace::Backtrace::force_capture()));
    }));
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .manage(watcher::WatcherState::default())
        .invoke_handler(tauri::generate_handler![
            list_folder,
            read_file,
            write_file,
            read_frontmatter,
            rename_path,
            move_path,
            make_dir,
            delete_path,
            scan_graph,
            backlinks,
            read_trials,
            append_trial,
            read_active_theme,
            flownotes_root,
            open_url,
            triage_capture,
            decide_proposal,
            watcher::watch_root,
            watcher::unwatch_root
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        #[cfg(target_os = "android")]
        write_crash(&format!("flownoter: tauri run failed\n{e:?}"));
        panic!("error while running tauri application: {e:?}");
    }
}
