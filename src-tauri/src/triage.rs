//! Inbox triage (John, 2026-12-12): one inbox capture moves to one of three places, with its
//! ledger entry, in one call. Procedure: ~/syncthing/flownotes/links.md and the flownote skill
//! ("inbox captures → a repo's scratchpad"). Never deletes: the capture `.md` always lands in a
//! stage folder of the same node, and its link always stays in a JSON ledger.
//!
//! - `to-test`:    file → `to-test/`, entry → `to-test/to-test.json` (state to-test).
//! - `archive`:    file → `archive/`, entry → `archive/archive.json` (state archived, note = reason).
//! - `scratchpad`: entry text appended to a repo scratchpad (`~/syncthing/repos/<x>/scratchpad.md`,
//!                 VaultAdd's `[M-D-YYYY]` shape), file → `archive/`, entry stays in
//!                 `inbox/inbox.json` with state `scratchpad` and `file` = the scratchpad path.
//!
//! Any parent `links.json` that lists the same id or url gets the new state (and file).

use crate::vault::frontmatter::parse_frontmatter_json;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Debug, PartialEq)]
pub struct TriageOutcome {
    pub id: String,
    pub state: String,
    /// Where the capture file now lives.
    pub moved_to: String,
    /// Ledger files written (and the scratchpad, when used).
    pub wrote: Vec<String>,
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(|x| x.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty())
}

/// A stable ledger id from the url (last path segment) or the file name: lowercase, `[a-z0-9-]`.
fn slug(url: Option<&str>, file: &str) -> String {
    let base = url
        .and_then(|u| u.trim_end_matches('/').rsplit('/').next().map(str::to_string))
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| file.trim_end_matches(".md").to_string());
    let mut out = String::new();
    for c in base.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "capture".into() } else { out }
}

fn read_ledger(path: &Path, node: &str, stage: &str) -> Result<Value, String> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).map_err(|e| format!("{} does not parse ({e}); fix it first", path.display())),
        Err(_) => Ok(json!({ "node": node, "stage": stage, "generated": "", "entries": [] })),
    }
}

/// Parse-checked write through a sibling temp file (ledgers are plain files, never symlinks).
fn write_json(path: &Path, v: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    serde_json::from_str::<Value>(&text).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn entries(v: &mut Value) -> &mut Vec<Value> {
    if !v.get("entries").is_some_and(|e| e.is_array()) {
        v["entries"] = json!([]);
    }
    v["entries"].as_array_mut().unwrap()
}

/// Same rule as VaultAdd's scratchpad append: reuse today's heading when it is the last `[...]`
/// line, else add one; exactly one blank line before the entry; never rewrite existing text.
pub fn append_scratchpad_text(existing: &str, entry: &str, heading: &str) -> String {
    let last = existing.lines().rev().map(str::trim).find(|l| l.starts_with('[') && l.ends_with(']') && l.len() > 2);
    let same_day = last == Some(heading);
    let trailing = existing.len() - existing.trim_end_matches('\n').len();
    let sep = if existing.is_empty() { String::new() } else { "\n".repeat(2usize.saturating_sub(trailing)) };
    let block = if same_day { entry.to_string() } else { format!("{heading}\n\n{entry}") };
    format!("{existing}{sep}{block}\n")
}

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let mut dest = dir.join(name);
    let stem = name.trim_end_matches(".md");
    let mut n = 2;
    while dest.exists() {
        dest = dir.join(format!("{stem} ({n}).md"));
        n += 1;
    }
    dest
}

/// `action`: to-test | archive | scratchpad. `scratchpad` needs `scratchpad_path`; `archive` takes
/// its reason in `note`. `today`: the `[M-D-YYYY]` heading (the caller's local date).
pub fn triage(capture: &Path, action: &str, scratchpad_path: Option<&Path>, note: Option<&str>, today: &str) -> Result<TriageOutcome, String> {
    let inbox_dir = capture.parent().ok_or("capture has no folder")?;
    if inbox_dir.file_name().and_then(|n| n.to_str()) != Some("inbox") {
        return Err(format!("{} is not in an inbox/ folder", capture.display()));
    }
    let node_dir = inbox_dir.parent().ok_or("inbox has no node folder")?;
    let node_md = ["node.md", "flow.md", "implementation.md"].iter().map(|n| node_dir.join(n)).find(|p| p.is_file());
    let node_id = node_md
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| parse_frontmatter_json(&raw))
        .and_then(|fm| s(&fm, "id"))
        .ok_or_else(|| format!("no node id beside {}", inbox_dir.display()))?;
    let raw = fs::read_to_string(capture).map_err(|e| format!("cannot read capture: {e}"))?;
    let fm = parse_frontmatter_json(&raw).unwrap_or(Value::Null);
    let url = s(&fm, "url");
    let name = capture.file_name().and_then(|n| n.to_str()).ok_or("bad file name")?.to_string();

    // The existing inbox entry (matched by url, else by file), or a new one.
    let inbox_json = inbox_dir.join("inbox.json");
    let mut inbox = read_ledger(&inbox_json, &node_id, "inbox")?;
    let idx = entries(&mut inbox).iter().position(|e| {
        (url.is_some() && s(e, "url") == url) || s(e, "file").is_some_and(|f| f.ends_with(&name))
    });
    let mut entry = match idx {
        Some(i) => entries(&mut inbox).remove(i),
        None => json!({ "id": slug(url.as_deref(), &name), "subnode": node_id, "state": "inbox" }),
    };
    let id = s(&entry, "id").unwrap_or_else(|| slug(url.as_deref(), &name));
    if let (Some(u), Value::Object(m)) = (&url, &mut entry) {
        m.entry("url").or_insert(json!(u));
    }
    let add_note = |entry: &mut Value, text: &str| {
        let old = s(entry, "note").unwrap_or_default();
        entry["note"] = json!(if old.is_empty() { text.to_string() } else { format!("{old} {text}") });
    };
    let mut wrote = Vec::new();

    let (state, stage_dir, moved_to) = match action {
        "to-test" => {
            let dest = unique_dest(&node_dir.join("to-test"), &name);
            entry["state"] = json!("to-test");
            entry["file"] = json!(format!("to-test/{}", dest.file_name().unwrap().to_string_lossy()));
            if let Some(n) = note { add_note(&mut entry, n); }
            ("to-test", "to-test", dest)
        }
        "archive" => {
            let reason = note.map(str::trim).filter(|n| !n.is_empty()).ok_or("archive needs a reason")?;
            let dest = unique_dest(&node_dir.join("archive"), &name);
            entry["state"] = json!("archived");
            if let Value::Object(m) = &mut entry { for k in ["repo", "pain", "file"] { m.remove(k); } }
            add_note(&mut entry, &format!("Archived {today}: {reason}"));
            ("archived", "archive", dest)
        }
        "scratchpad" => {
            let sp = scratchpad_path.ok_or("scratchpad needs a target")?;
            let sp_dir = sp.parent().ok_or("bad scratchpad path")?;
            let repo = sp_dir.file_name().and_then(|n| n.to_str()).unwrap_or("repo").to_string();
            if sp_dir.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) != Some("repos") || sp.file_name().and_then(|n| n.to_str()) != Some("scratchpad.md") {
                return Err(format!("{} is not a ~/syncthing/repos/<repo>/scratchpad.md", sp.display()));
            }
            // URL, John's note, then the source's own About (VaultAdd's entry shape).
            let lines: Vec<String> = [url.clone(), s(&fm, "note").or_else(|| note.map(str::to_string)), s(&fm, "about").or_else(|| s(&fm, "description"))]
                .into_iter().flatten().filter(|x| !x.is_empty()).collect();
            if lines.is_empty() { return Err("capture has no url, note or about to file".into()); }
            let existing = fs::read_to_string(sp).unwrap_or_default();
            fs::create_dir_all(sp_dir).map_err(|e| e.to_string())?;
            fs::write(sp, append_scratchpad_text(&existing, &lines.join("\n"), today)).map_err(|e| e.to_string())?;
            wrote.push(sp.display().to_string());
            let dest = unique_dest(&node_dir.join("archive"), &name);
            entry["state"] = json!("scratchpad");
            entry["file"] = json!(sp.display().to_string());
            add_note(&mut entry, &format!("moved to {repo} scratchpad {today}"));
            ("scratchpad", "inbox", dest)
        }
        other => return Err(format!("unknown action {other}")),
    };

    // Ledger first (so a failed write leaves the file where it was), then the file move.
    if stage_dir == "inbox" {
        entries(&mut inbox).push(entry.clone());
    } else {
        let lp = node_dir.join(stage_dir).join(format!("{stage_dir}.json"));
        let mut l = read_ledger(&lp, &node_id, stage_dir)?;
        if entries(&mut l).iter().any(|e| s(e, "id").as_deref() == Some(&id)) {
            return Err(format!("{} already has an entry {id}", lp.display()));
        }
        entries(&mut l).push(entry.clone());
        write_json(&lp, &l)?;
        wrote.push(lp.display().to_string());
    }
    write_json(&inbox_json, &inbox)?;
    wrote.push(inbox_json.display().to_string());
    fs::create_dir_all(moved_to.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::rename(capture, &moved_to).map_err(|e| format!("move failed: {e}"))?;

    // Parent roll-ups that already list this link follow its new state.
    let mut cur = node_dir.parent();
    while let Some(dir) = cur {
        let lj = dir.join("links.json");
        if lj.is_file() {
            if let Ok(mut l) = read_ledger(&lj, "", "links") {
                let mut hit = false;
                for e in entries(&mut l).iter_mut() {
                    if s(e, "id").as_deref() == Some(&id) || (url.is_some() && s(e, "url") == url) {
                        e["state"] = json!(state);
                        if let Some(f) = entry.get("file") { e["file"] = f.clone(); }
                        hit = true;
                    }
                }
                if hit { write_json(&lj, &l)?; wrote.push(lj.display().to_string()); }
            }
        }
        if dir.join("flow.md").is_file() || dir.file_name().and_then(|n| n.to_str()) == Some("flownotes") { break; }
        cur = dir.parent();
    }
    Ok(TriageOutcome { id, state: state.to_string(), moved_to: moved_to.display().to_string(), wrote })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("n/inbox")).unwrap();
        fs::write(d.path().join("n/node.md"), "---\nid: n1\nkind: node\n---\n").unwrap();
        fs::write(d.path().join("n/inbox/Cap.md"), "---\ntitle: Cap\nurl: https://github.com/o/r\nabout: A thing\n---\nbody\n").unwrap();
        d
    }

    #[test]
    fn archive_moves_file_and_ledger() {
        let d = node();
        let o = triage(&d.path().join("n/inbox/Cap.md"), "archive", None, Some("off-topic"), "[12-12-2026]").unwrap();
        assert_eq!(o.state, "archived");
        assert!(d.path().join("n/archive/Cap.md").is_file());
        assert!(!d.path().join("n/inbox/Cap.md").exists());
        let a: Value = serde_json::from_str(&fs::read_to_string(d.path().join("n/archive/archive.json")).unwrap()).unwrap();
        assert_eq!(a["entries"][0]["id"], "r");
        assert_eq!(a["entries"][0]["state"], "archived");
        assert!(a["entries"][0]["note"].as_str().unwrap().contains("off-topic"));
    }

    #[test]
    fn archive_needs_reason() {
        let d = node();
        assert!(triage(&d.path().join("n/inbox/Cap.md"), "archive", None, None, "[12-12-2026]").is_err());
        assert!(d.path().join("n/inbox/Cap.md").is_file());
    }

    #[test]
    fn scratchpad_appends_and_keeps_inbox_entry() {
        let d = node();
        let sp = d.path().join("repos/x/scratchpad.md");
        fs::create_dir_all(sp.parent().unwrap()).unwrap();
        fs::write(&sp, "[Ideas]\nold\n").unwrap();
        let o = triage(&d.path().join("n/inbox/Cap.md"), "scratchpad", Some(&sp), None, "[12-12-2026]").unwrap();
        assert_eq!(o.state, "scratchpad");
        assert_eq!(fs::read_to_string(&sp).unwrap(), "[Ideas]\nold\n\n[12-12-2026]\n\nhttps://github.com/o/r\nA thing\n");
        assert!(d.path().join("n/archive/Cap.md").is_file());
        let i: Value = serde_json::from_str(&fs::read_to_string(d.path().join("n/inbox/inbox.json")).unwrap()).unwrap();
        assert_eq!(i["entries"][0]["state"], "scratchpad");
        assert_eq!(i["entries"][0]["file"], sp.display().to_string());
    }

    #[test]
    fn scratchpad_rejects_non_repo_path() {
        let d = node();
        let bad = d.path().join("n/scratchpad.md");
        assert!(triage(&d.path().join("n/inbox/Cap.md"), "scratchpad", Some(&bad), None, "[12-12-2026]").is_err());
        assert!(d.path().join("n/inbox/Cap.md").is_file());
    }

    #[test]
    fn same_day_heading_reused() {
        assert_eq!(append_scratchpad_text("[12-12-2026]\n\na\n", "b", "[12-12-2026]"), "[12-12-2026]\n\na\n\nb\n");
        assert_eq!(append_scratchpad_text("", "b", "[12-12-2026]"), "[12-12-2026]\n\nb\n");
    }
}
