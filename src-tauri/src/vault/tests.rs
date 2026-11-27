//! Tests against real flownotes node.md files copied (read-only) into tests/fixtures/flownotes.

use super::frontmatter::{merge_frontmatter, parse_frontmatter_json};
use super::operations::{make_dir, move_path, rename_path, trash_path, TRASH_DIR};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flownotes")
}

fn read(rel: &str) -> String {
    fs::read_to_string(fixtures().join(rel)).unwrap()
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn bar_parses_traffic_lights() {
    let fm = parse_frontmatter_json(&read("compergonomics/compositor-and-utilities/bar/node.md")).unwrap();
    assert_eq!(fm["id"], "bar");
    assert_eq!(fm["kind"], "subnode");
    assert_eq!(fm["flow"], "compergonomics");
    assert_eq!(fm["parent"], "compositor-and-utilities");
    assert_eq!(fm["repo_health"], "green");
    assert_eq!(fm["pain_health"], "green");
    assert_eq!(fm["status"], "converged");
    assert_eq!(fm["surfaces_pressure"], json!(false));
    assert_eq!(fm["last_touched"], "2026-06-09");
}

#[test]
fn kiddo_older_schema_parses_health_and_implementation_ids() {
    // The kiddo fixture is a real family node: gitignored, so absent in a fresh clone.
    if !fixtures().join("personal-development/kiddo/node.md").exists() {
        eprintln!("skip: kiddo fixture not present (gitignored)");
        return;
    }
    let fm = parse_frontmatter_json(&read("personal-development/kiddo/node.md")).unwrap();
    assert_eq!(fm["health"], "good");
    assert_eq!(fm["flow_id"], "personal-development");
    assert_eq!(fm["implementation_ids"], json!(["youchat"]));
    assert_eq!(fm["inbox_counts"], json!({}));
    assert!(fm["staleness_risks"].as_array().unwrap().len() >= 2);
}

#[test]
fn daylight_parses_touches_array() {
    let fm = parse_frontmatter_json(&read(
        "personal-development/mindframe/implementations/daylight/node.md",
    ))
    .unwrap();
    assert_eq!(fm["kind"], "implementation");
    assert_eq!(fm["touches"], json!(["synced-theme", "dayshade", "fokus"]));
    assert_eq!(fm["repo"], "~/repos/DayLight");
}

#[test]
fn noop_save_preserves_bytes_and_changes_keep_unknown_keys() {
    for rel in [
        "personal-development/kiddo/node.md",
        "compergonomics/compositor-and-utilities/bar/node.md",
        "personal-development/mindframe/implementations/daylight/node.md",
    ] {
        if !fixtures().join(rel).exists() {
            continue; // the kiddo fixture is gitignored (private family node)
        }
        let raw = read(rel);
        let current = parse_frontmatter_json(&raw).unwrap();
        // Setting a key to its current value is a no-op: identical bytes.
        let mut same = serde_json::Map::new();
        let (key, value) = current.as_object().unwrap().iter().next().unwrap();
        same.insert(key.clone(), value.clone());
        assert_eq!(merge_frontmatter(&raw, &same).unwrap(), raw, "{rel}");
        assert_eq!(merge_frontmatter(&raw, &serde_json::Map::new()).unwrap(), raw);

        // A real change keeps every other key's value and the body.
        let mut change = serde_json::Map::new();
        change.insert("status".into(), json!("changed"));
        let out = merge_frontmatter(&raw, &change).unwrap();
        let after = parse_frontmatter_json(&out).unwrap();
        for (k, v) in current.as_object().unwrap() {
            if k != "status" {
                assert_eq!(&after[k], v, "{rel}: {k}");
            }
        }
        assert_eq!(after["status"], "changed");
        assert!(out.ends_with(raw.split("\n---\n").last().unwrap()) || out.contains("# "));
    }
}

#[test]
fn rename_rewrites_relative_node_md_link() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("flownotes");
    copy_tree(&fixtures(), &root);
    let daylight = root.join("personal-development/mindframe/implementations/daylight/node.md");
    assert!(fs::read_to_string(&daylight)
        .unwrap()
        .contains("](../../../../Android/dayshade/node.md)"));

    let result = rename_path(&root, &root.join("Android/dayshade"), "dayshade-voice").unwrap();
    assert!(root.join("Android/dayshade-voice/node.md").is_file());
    assert!(!root.join("Android/dayshade").exists());
    assert!(!result.links.notes.is_empty());

    let after = fs::read_to_string(&daylight).unwrap();
    assert!(after.contains("](../../../../Android/dayshade-voice/node.md)"), "{after}");
    // Sibling link from fokus (`../dayshade/node.md`) follows too.
    let fokus = fs::read_to_string(root.join("Android/fokus/node.md")).unwrap();
    assert!(fokus.contains("](../dayshade-voice/node.md)"), "{fokus}");

    // Move: the moved note's own relative links are re-pointed.
    make_dir(&root, &root.join("Android/archive")).unwrap();
    move_path(&root, &root.join("Android/dayshade-voice"), &root.join("Android/archive")).unwrap();
    let after = fs::read_to_string(&daylight).unwrap();
    assert!(after.contains("](../../../../Android/archive/dayshade-voice/node.md)"), "{after}");
    let moved = fs::read_to_string(root.join("Android/archive/dayshade-voice/node.md")).unwrap();
    assert!(moved.contains("](../../../personal-development/mindframe/implementations/daylight/node.md)"), "{moved}");
}

#[test]
fn delete_is_a_trash_move_and_stays_inside_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("flownotes");
    copy_tree(&fixtures(), &root);
    let trashed = trash_path(&root, &root.join("Android/fokus")).unwrap();
    assert!(!root.join("Android/fokus").exists());
    assert!(Path::new(&trashed).join("node.md").is_file());
    assert!(trashed.contains(TRASH_DIR));
    // Outside the root is refused.
    assert!(trash_path(&root, tmp.path()).is_err());
    assert!(rename_path(&root, &root, "x").is_err());
}
