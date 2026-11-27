//! Filesystem watcher: debounced, coalesced `fs-changed` events for the loaded root.
//! Adapted from HelixNotes (AGPL-3.0-or-later) src-tauri/src/vault/watcher.rs @ 3de414e
//! (notify Recommended/Poll backends, change collection with hidden-path filtering, batching loop).
//! Dropped: search-index queueing, note enrichment, portal/flatpak watcher, vault validation.

use notify::event::{ModifyKind, RenameMode};
use notify::{Config, Event, EventKind, PollWatcher, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};

/// Quiet period after the last event before a batch is emitted.
const DEBOUNCE: Duration = Duration::from_millis(400);
/// A batch is flushed after this long even if events keep arriving.
const MAX_BATCH: Duration = Duration::from_secs(3);
/// Android/iOS: inotify is unreliable on shared/FUSE storage, so poll instead.
#[cfg(any(target_os = "android", target_os = "ios"))]
const POLL_INTERVAL: Duration = Duration::from_secs(5);

pub const EVENT_NAME: &str = "fs-changed";

/// Payload of the `fs-changed` Tauri event.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FsChanged {
    pub root: String,
    /// Absolute paths (files or folders), sorted, deduplicated. Removed paths are included.
    pub paths: Vec<String>,
}

enum Backend {
    #[allow(dead_code)]
    Recommended(RecommendedWatcher),
    #[allow(dead_code)]
    Poll(PollWatcher),
}

/// Keeps the watcher alive; dropping it stops watching and ends the worker thread.
pub struct RootWatcher {
    _backend: Backend,
    root: PathBuf,
}

/// Ignore: any dot-component under the root (.stversions, .stfolder, .flownoter-trash, ...),
/// `*.tmp` (includes Syncthing `~syncthing~*.tmp`), and `.sync-conflict-` files.
pub fn is_ignored(path: &Path, root: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return true;
    };
    for component in relative.components() {
        match component {
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                if name.starts_with('.') || name.contains(".sync-conflict-") {
                    return true;
                }
            }
            Component::CurDir => {}
            _ => return true,
        }
    }
    relative
        .file_name()
        .map(|n| n.to_string_lossy().ends_with(".tmp"))
        .unwrap_or(false)
}

fn collect(event: Event, root: &Path, changes: &mut BTreeSet<PathBuf>) {
    match event.kind {
        EventKind::Create(_)
        | EventKind::Remove(_)
        | EventKind::Modify(ModifyKind::Name(RenameMode::Any | RenameMode::From | RenameMode::To | RenameMode::Both | RenameMode::Other))
        | EventKind::Modify(ModifyKind::Data(_) | ModifyKind::Any | ModifyKind::Other) => {}
        _ => return, // access, metadata-only
    }
    for path in event.paths {
        if !is_ignored(&path, root) {
            changes.insert(path);
        }
    }
}

/// Start watching `root`; `emit` is called once per coalesced batch on the worker thread.
pub fn start_with<F>(root: PathBuf, emit: F) -> Result<RootWatcher, String>
where
    F: Fn(FsChanged) + Send + 'static,
{
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    let (tx, rx) = mpsc::channel();

    #[cfg(any(target_os = "android", target_os = "ios"))]
    let backend = {
        let mut w = PollWatcher::new(tx, Config::default().with_poll_interval(POLL_INTERVAL))
            .map_err(|e| e.to_string())?;
        w.watch(&root, RecursiveMode::Recursive).map_err(|e| e.to_string())?;
        Backend::Poll(w)
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let backend = {
        let mut w = RecommendedWatcher::new(tx, Config::default()).map_err(|e| e.to_string())?;
        w.watch(&root, RecursiveMode::Recursive).map_err(|e| e.to_string())?;
        Backend::Recommended(w)
    };

    let worker_root = root.clone();
    std::thread::spawn(move || {
        let mut changes: BTreeSet<PathBuf> = BTreeSet::new();
        let mut batch_start: Option<Instant> = None;
        loop {
            let next = if changes.is_empty() {
                rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected)
            } else {
                rx.recv_timeout(DEBOUNCE)
            };
            match next {
                Ok(Ok(event)) => {
                    let before = changes.len();
                    collect(event, &worker_root, &mut changes);
                    if before == 0 && !changes.is_empty() {
                        batch_start = Some(Instant::now());
                    }
                    let overdue = batch_start.map_or(false, |s| s.elapsed() >= MAX_BATCH);
                    if !overdue {
                        continue;
                    }
                }
                Ok(Err(error)) => {
                    eprintln!("flownoter watcher error: {error}");
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
            if changes.is_empty() {
                continue;
            }
            let paths = std::mem::take(&mut changes)
                .into_iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            batch_start = None;
            emit(FsChanged { root: worker_root.to_string_lossy().to_string(), paths });
        }
    });

    Ok(RootWatcher { _backend: backend, root })
}

#[derive(Default)]
pub struct WatcherState(Mutex<Option<RootWatcher>>);

/// Start watching `root` (replacing any previous watcher). Idempotent for the same root.
#[tauri::command]
pub fn watch_root(app: AppHandle, state: State<WatcherState>, root: String) -> Result<(), String> {
    let root = crate::expand_home(root)?;
    let mut slot = state.0.lock().map_err(|_| "watcher state poisoned".to_string())?;
    if slot.as_ref().is_some_and(|w| w.root == root) {
        return Ok(());
    }
    *slot = None; // drop the old watcher first
    *slot = Some(start_with(root, move |payload| {
        let _ = app.emit(EVENT_NAME, payload);
    })?);
    Ok(())
}

#[tauri::command]
pub fn unwatch_root(state: State<WatcherState>) -> Result<(), String> {
    *state.0.lock().map_err(|_| "watcher state poisoned".to_string())? = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::mpsc::Receiver;

    fn watch(root: &Path) -> (RootWatcher, Receiver<FsChanged>) {
        let (tx, rx) = mpsc::channel();
        let w = start_with(root.to_path_buf(), move |p| {
            let _ = tx.send(p);
        })
        .unwrap();
        std::thread::sleep(Duration::from_millis(200)); // let inotify arm
        (w, rx)
    }

    #[test]
    fn ignore_rules() {
        let r = Path::new("/r");
        for p in [
            "/r/.stversions/a.md",
            "/r/.stfolder",
            "/r/.flownoter-trash/x.md",
            "/r/a/~syncthing~b.md.tmp",
            "/r/a/b.tmp",
            "/r/a/b.sync-conflict-20260101-000000-ABC.md",
        ] {
            assert!(is_ignored(Path::new(p), r), "{p}");
        }
        assert!(!is_ignored(Path::new("/r/a/node.md"), r));
    }

    #[test]
    fn write_and_rename_coalesce_into_one_event_and_ignored_paths_are_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir(root.join(".stversions")).unwrap();
        let (_w, rx) = watch(&root);

        fs::write(root.join(".stversions/old.md"), "x").unwrap();
        fs::write(root.join("a.sync-conflict-20260101-000000-ABC.md"), "x").unwrap();
        fs::write(root.join("~syncthing~a.md.tmp"), "x").unwrap();
        fs::write(root.join("a.md"), "one").unwrap();
        fs::rename(root.join("a.md"), root.join("b.md")).unwrap();

        let event = rx.recv_timeout(Duration::from_secs(5)).expect("one event");
        assert_eq!(event.root, root.to_string_lossy());
        assert!(event.paths.iter().any(|p| p.ends_with("/b.md")), "{:?}", event.paths);
        assert!(
            event.paths.iter().all(|p| p.ends_with("/a.md") || p.ends_with("/b.md")),
            "ignored path leaked: {:?}",
            event.paths
        );
        // No second event for the same burst.
        assert!(rx.recv_timeout(Duration::from_millis(1200)).is_err());
    }

    #[test]
    fn only_ignored_writes_emit_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir(root.join(".stversions")).unwrap();
        let (_w, rx) = watch(&root);
        fs::write(root.join(".stversions/v.md"), "x").unwrap();
        fs::write(root.join("n.sync-conflict-1.md"), "x").unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(1200)).is_err());
    }
}
