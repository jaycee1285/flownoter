//! Trials: one test run against one node's hypothesis, kept as an append-only `trials.jsonl`
//! beside the node's `node.md`. Contract: `~/syncthing/templates/trials.md`.
//!
//! The file lives in Syncthing and has several writers (phone, agents, laptop), so:
//! - one JSON object per line, appended in a single write; the file is never rewritten;
//! - a line is never edited: a correction is a new line with `supersedes: <old id>`;
//! - write guard (DayLight's `dateModified`, applied to a log): read the last line's
//!   `dateModified` and the file length, build the line, check both again, and append only if
//!   neither moved; otherwise re-read and retry. Not a CRDT: a minimum bar so no casual write
//!   lands mid-run. Cross-device races still surface as Syncthing `.sync-conflict` copies;
//!   readers take the union of those copies, keyed by trial `id`.
//!
//! Lines are kept as JSON values, not a struct: unknown keys round-trip, and odd values pass
//! through verbatim (map, don't assume). Only `append_trial` validates.
//!
//! Twin implementation: `~/repos/mobilelinks/internal/harvest/trials.go` (the agent CLI and the
//! roll-up index). Keep the two in step.

use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const TRIALS_FILE: &str = "trials.jsonl";
pub const VERDICTS: [&str; 4] = ["supports", "undercuts", "neutral", "broke-usefully"];
const CONFLICT_PREFIX: &str = "trials.sync-conflict-";
const MAX_ATTEMPTS: usize = 5;

#[derive(Serialize, Debug, Default)]
pub struct TrialSet {
    /// Union of `trials.jsonl` and its `.sync-conflict` copies, first occurrence of each id wins
    /// (the main file is read first). File order otherwise.
    pub trials: Vec<Value>,
    /// `file:line` for lines that aren't a JSON object with an `id`. Reported, never fatal.
    pub bad_lines: Vec<String>,
    /// Syncthing conflict copies found beside the main file. Their lines are already merged into
    /// `trials`; the copies stay on disk until someone folds them by hand.
    pub conflict_copies: Vec<String>,
}

fn is_conflict_copy(name: &str) -> bool {
    name.starts_with(CONFLICT_PREFIX) && name.ends_with(".jsonl")
}

/// Every trials file in `node_dir`: the main file first, then conflict copies by name.
fn trial_files(node_dir: &Path) -> (PathBuf, Vec<PathBuf>) {
    let main = node_dir.join(TRIALS_FILE);
    let mut copies: Vec<PathBuf> = fs::read_dir(node_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| is_conflict_copy(&e.file_name().to_string_lossy()))
        .map(|e| e.path())
        .collect();
    copies.sort();
    (main, copies)
}

pub fn read_trials(node_dir: &Path) -> TrialSet {
    let (main, copies) = trial_files(node_dir);
    let mut set = TrialSet {
        conflict_copies: copies.iter().map(|p| p.to_string_lossy().to_string()).collect(),
        ..Default::default()
    };
    let mut seen: HashSet<String> = HashSet::new();
    for path in std::iter::once(&main).chain(copies.iter()) {
        let Ok(raw) = fs::read_to_string(path) else { continue };
        for (n, line) in raw.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let parsed = serde_json::from_str::<Value>(line).ok();
            let id = parsed.as_ref().and_then(|v| v.get("id")).and_then(|v| v.as_str()).map(str::to_string);
            match (parsed, id) {
                (Some(v @ Value::Object(_)), Some(id)) if !id.is_empty() => {
                    if seen.insert(id) {
                        set.trials.push(v);
                    }
                }
                _ => set.bad_lines.push(format!("{}:{}", path.display(), n + 1)),
            }
        }
    }
    set
}

/// What the guard compares: file length and the last line's `dateModified`.
#[derive(PartialEq, Debug)]
struct Snapshot {
    len: u64,
    last_stamp: Option<String>,
    ends_with_newline: bool,
}

fn snapshot(path: &Path) -> Snapshot {
    let raw = fs::read_to_string(path).unwrap_or_default();
    let last_stamp = raw
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| serde_json::from_str::<Value>(l).ok())
        .and_then(|v| v.get("dateModified").and_then(|s| s.as_str()).map(str::to_string));
    Snapshot { len: raw.len() as u64, last_stamp, ends_with_newline: raw.is_empty() || raw.ends_with('\n') }
}

fn non_empty_str(obj: &Map<String, Value>, key: &str) -> bool {
    obj.get(key).and_then(|v| v.as_str()).is_some_and(|s| !s.trim().is_empty())
}

/// The id a node.md declares, if any.
fn node_md_id(node_dir: &Path) -> Result<Option<String>, String> {
    let node_md = node_dir.join("node.md");
    let raw = fs::read_to_string(&node_md).map_err(|_| format!("no node.md in {}", node_dir.display()))?;
    let fm = crate::vault::frontmatter::parse_frontmatter_json(&raw).unwrap_or(Value::Null);
    Ok(fm.get("id").and_then(|v| v.as_str()).map(str::to_string))
}

pub fn validate(trial: &Value) -> Result<(), String> {
    let obj = trial.as_object().ok_or("a trial is a JSON object")?;
    for key in ["id", "date", "node", "outcome"] {
        if !non_empty_str(obj, key) {
            return Err(format!("`{key}` is required"));
        }
    }
    let predicted_after = obj.get("predicted_after").and_then(|v| v.as_bool()).unwrap_or(false);
    if !predicted_after && !non_empty_str(obj, "predicted") {
        return Err("`predicted` is required unless `predicted_after: true`".into());
    }
    let verdict = obj.get("verdict").and_then(|v| v.as_str()).unwrap_or("");
    if !VERDICTS.contains(&verdict) {
        return Err(format!("`verdict` must be one of {}", VERDICTS.join(" | ")));
    }
    Ok(())
}

/// Append one trial to `node_dir/trials.jsonl` under the write guard. Sets `dateModified` to
/// now. Refuses an id already present in the file or its conflict copies, so a re-run append
/// is a no-op error, not a duplicate.
pub fn append_trial(node_dir: &Path, trial: Value) -> Result<Value, String> {
    validate(&trial)?;
    let mut trial = trial;
    let obj = trial.as_object_mut().unwrap();
    let id = obj["id"].as_str().unwrap().to_string();
    let node = obj["node"].as_str().unwrap().to_string();
    if let Some(declared) = node_md_id(node_dir)? {
        if declared != node {
            return Err(format!("`node: {node}` but this folder's node.md is `id: {declared}`"));
        }
    }

    let path = node_dir.join(TRIALS_FILE);
    for attempt in 0..MAX_ATTEMPTS {
        let before = snapshot(&path);
        if read_trials(node_dir).trials.iter().any(|t| t.get("id").and_then(|v| v.as_str()) == Some(&id)) {
            return Err(format!("trial `{id}` already exists"));
        }
        obj.insert("dateModified".into(), Value::String(now_iso_ms()));
        let mut line = serde_json::to_string(&*obj).map_err(|e| e.to_string())?;
        line.push('\n');
        if !before.ends_with_newline {
            line.insert(0, '\n');
        }
        if snapshot(&path) != before {
            std::thread::sleep(Duration::from_millis(50 * (attempt as u64 + 1)));
            continue;
        }
        let mut f = fs::OpenOptions::new().create(true).append(true).open(&path).map_err(|e| e.to_string())?;
        f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_all().ok();
        return Ok(trial);
    }
    Err(format!("{} kept changing during {MAX_ATTEMPTS} attempts; nothing written", path.display()))
}

/// UTC now as `YYYY-MM-DDTHH:MM:SS.mmmZ` (DayLight's `toISOString` shape).
pub fn now_iso_ms() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    iso_ms(d.as_millis() as i64)
}

fn iso_ms(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    // civil_from_days (H. Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        sod / 3600,
        sod % 3600 / 60,
        sod % 60,
        ms.rem_euclid(1000)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node_dir(id: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("node.md"), format!("---\nid: {id}\nkind: subnode\n---\n# x\n")).unwrap();
        dir
    }

    fn trial(id: &str) -> Value {
        json!({"id": id, "date": "2026-11-18", "node": "input", "predicted": "v2 names fewer wrong",
               "outcome": "0 wrong", "verdict": "supports"})
    }

    #[test]
    fn iso_format_matches_to_iso_string() {
        assert_eq!(iso_ms(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_ms(1_769_335_200_123), "2026-01-25T10:00:00.123Z");
        assert_eq!(iso_ms(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }

    #[test]
    fn append_then_read_round_trips_and_keeps_unknown_keys() {
        let dir = node_dir("input");
        let mut t = trial("input-20261118-rules-v2");
        t["session"] = json!("2026-11-18 transcrust");
        append_trial(dir.path(), t).unwrap();
        append_trial(dir.path(), trial("input-20261118-pocket")).unwrap();
        let set = read_trials(dir.path());
        assert_eq!(set.trials.len(), 2);
        assert_eq!(set.trials[0]["session"], "2026-11-18 transcrust");
        assert!(set.trials[0]["dateModified"].as_str().unwrap().ends_with('Z'));
        assert_eq!(fs::read_to_string(dir.path().join(TRIALS_FILE)).unwrap().lines().count(), 2);
    }

    #[test]
    fn duplicate_id_is_refused() {
        let dir = node_dir("input");
        append_trial(dir.path(), trial("a")).unwrap();
        assert!(append_trial(dir.path(), trial("a")).unwrap_err().contains("already exists"));
    }

    #[test]
    fn predicted_after_may_omit_prediction_but_others_may_not() {
        let dir = node_dir("input");
        let mut t = trial("late");
        t.as_object_mut().unwrap().remove("predicted");
        assert!(append_trial(dir.path(), t.clone()).is_err());
        t["predicted_after"] = json!(true);
        append_trial(dir.path(), t).unwrap();
    }

    #[test]
    fn verdict_and_node_id_are_checked() {
        let dir = node_dir("input");
        let mut t = trial("v");
        t["verdict"] = json!("passed");
        assert!(append_trial(dir.path(), t).unwrap_err().contains("verdict"));
        let mut t = trial("w");
        t["node"] = json!("dayshade");
        assert!(append_trial(dir.path(), t).unwrap_err().contains("id: input"));
    }

    #[test]
    fn conflict_copies_merge_by_id_and_bad_lines_are_reported() {
        let dir = node_dir("input");
        append_trial(dir.path(), trial("a")).unwrap();
        let main = fs::read_to_string(dir.path().join(TRIALS_FILE)).unwrap();
        let copy = format!("{main}{}\nnot json\n", serde_json::to_string(&trial("b")).unwrap());
        fs::write(dir.path().join("trials.sync-conflict-20261118-101010-ABCDEFG.jsonl"), copy).unwrap();
        let set = read_trials(dir.path());
        let ids: Vec<&str> = set.trials.iter().map(|t| t["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(set.conflict_copies.len(), 1);
        assert_eq!(set.bad_lines.len(), 1);
        // An id living only in the conflict copy still blocks a duplicate append.
        assert!(append_trial(dir.path(), trial("b")).is_err());
    }

    /// Read-only parity check against a real (or Go-written) node folder:
    /// `FLOWNOTER_TRIALS_DIR=<node-dir> cargo test live_read_trials -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_read_trials() {
        let dir = std::env::var("FLOWNOTER_TRIALS_DIR").expect("set FLOWNOTER_TRIALS_DIR");
        let set = read_trials(Path::new(&dir));
        for t in &set.trials {
            validate(t).unwrap_or_else(|e| panic!("{}: {e}", t["id"]));
            eprintln!("LIVE {} {} {}", t["date"], t["verdict"], t["id"]);
        }
        eprintln!("LIVE trials={} bad={} conflicts={}", set.trials.len(), set.bad_lines.len(), set.conflict_copies.len());
    }

    #[test]
    fn missing_trailing_newline_is_repaired_by_appending_not_rewriting() {
        let dir = node_dir("input");
        let first = serde_json::to_string(&trial("a")).unwrap();
        fs::write(dir.path().join(TRIALS_FILE), &first).unwrap();
        append_trial(dir.path(), trial("b")).unwrap();
        let raw = fs::read_to_string(dir.path().join(TRIALS_FILE)).unwrap();
        assert!(raw.starts_with(&first));
        assert_eq!(read_trials(dir.path()).trials.len(), 2);
    }
}
