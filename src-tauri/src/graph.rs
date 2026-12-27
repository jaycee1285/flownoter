//! Link layer: one graph payload (nodes, edges) over a markdown tree, plus backlinks.
//!
//! Adapted from HelixNotes (AGPL-3.0-or-later) src-tauri/src/commands.rs @ 3de414e
//! (`extract_wiki_links`, `scan_graph_data` walk/skip rules). Resolution is rewritten for flownotes:
//! every node file is `node.md`, so node edges are ID-based (frontmatter `touches`,
//! `implementation_ids`, `subnodes`, `parent`); body `[[..]]` links are wikilinks and relative
//! `](x.md)` links resolve by path.
//!
//! Endpoint convention: a file that has frontmatter `id:` is a node and is addressed by that id;
//! any other file is addressed by its absolute path. Unresolved ids/paths stay as edges with
//! `resolved: false` (dangling), never errors.

use crate::vault::frontmatter::parse_frontmatter_json;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

#[derive(Serialize, Debug, Clone)]
pub struct GraphNode {
    pub id: String,
    pub path: String,
    pub title: String,
    pub kind: String,
    /// Frontmatter `repo:` (`~/repos/<x>`), when one repo IS this node. Only used to find ~/syncthing/repos/<x>/.
    pub repo: Option<String>,
    pub repo_health: Option<String>,
    pub pain_health: Option<String>,
    /// Frontmatter `health`, else the worse of repo_health/pain_health (red > yellow > green).
    pub health: Option<String>,
    /// Frontmatter `hypothesis` only (the top lines; DESIGN.md §6). John's words, never a summary.
    pub hypothesis: Option<String>,
    /// `summary`, else `purpose`: shown, marked as a summary, when there is no hypothesis.
    pub summary: Option<String>,
    /// Files in `inbox/` and `to-test/` beside node.md, excluding `*.json` ledgers and dotfiles.
    pub inbox_files: usize,
    pub to_test_files: usize,
    /// Bullet lines under `## Current` (currents have no ledger; this list is the record).
    pub current: Vec<String>,
    /// Bullet lines under `## In progress` (the to-test work in flight; a different state from Current).
    pub in_progress: Vec<String>,
    /// Trials beside node.md (trials.jsonl + conflict copies, merged by id). Counted into "to test".
    pub trials: usize,
    /// Footer `fileRef:` / `htmlRef:` / `fsRef:` lines, then `links.json` entries filed to this node.
    pub refs: Vec<NodeRef>,
    /// Frontmatter `status` verbatim (`proposed` = an agent's placement awaiting John's Apply).
    pub status: Option<String>,
}

/// One reference out of a node: a footer line, or a links.json entry (which carries a state).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct NodeRef {
    /// fileRef | htmlRef | fsRef | link
    pub kind: String,
    /// What to show: the links.json id, else the target's last path segment.
    pub label: String,
    /// As written: a URL, or a path (`~/…` or absolute; a links.json `file` is made absolute).
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The node id when the target is a node file (or a links.json id that is a node).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
}

/// `fileRef:` / `htmlRef:` / `fsRef:` footer lines in a body, in order: (kind, target).
pub fn ref_lines(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in body.lines() {
        let t = line.trim();
        for k in ["fileRef", "htmlRef", "fsRef"] {
            if let Some(rest) = t.strip_prefix(k).and_then(|r| r.strip_prefix(':')) {
                let v = rest.trim().trim_matches('`');
                if !v.is_empty() {
                    out.push((k.to_string(), v.to_string()));
                }
            }
        }
    }
    out
}

fn last_segment(t: &str) -> String {
    let t = t.trim_end_matches('/');
    t.rsplit('/').next().unwrap_or(t).to_string()
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    /// folder | touches | implementation | subnode | parent | md-link | wikilink | ledger
    pub kind: String,
    pub resolved: bool,
    /// Ledger entry state, verbatim from disk. Only on `ledger` edges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Serialize, Debug, Default)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    /// Every ledger entry that carries a `url` (stage JSONs and links.json): the record of handled
    /// links, so the UI can mark a URL wherever it appears (John, 2026-12-11: "so I don't re-open them").
    pub links: Vec<LedgerLink>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct LedgerLink {
    pub url: String,
    pub state: String,
    /// The node that owns the ledger (links.json: the entry's `subnode` when it is a node).
    pub node: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// inbox | to-test | archive | links
    pub ledger: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Backlink {
    pub source: String,
    pub path: String,
    pub title: String,
    pub kind: String,
}

const LEDGERS: [&str; 3] = ["inbox.json", "to-test.json", "archive.json"];
/// A node's master link list (compositor-and-utilities, oneoffs): entries with id/subnode/state/url/note.
const LINKS: &str = "links.json";
/// John's batch review record (`other/flownote-review-decisions.json`): `decisions[].decision` with
/// url/state/note, `decisions[].node`. Counts as handled links, below any real ledger (John, 2026-12-11).
const DECISIONS: &str = "flownote-review-decisions.json";

/// Wiki-link targets in `body`, in order, with `|alias`, `#heading` and `^block` removed and
/// lowercased. Clipping junk is dropped: `[[Image: ..]]`, `[[!..]]` and empty targets.
pub fn extract_wiki_links(body: &str) -> Vec<String> {
    let mut links = Vec::new();
    let bytes = body.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i + 1 < len {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            i += 2;
            let start = i;
            while i + 1 < len && !(bytes[i] == b']' && bytes[i + 1] == b']') {
                i += 1;
            }
            if i + 1 < len {
                let link_raw = &body[start..i];
                i += 2;
                let trimmed = link_raw.trim_start();
                if trimmed.starts_with('!') || trimmed.to_lowercase().starts_with("image:") {
                    continue;
                }
                let link = link_raw.split('|').next().unwrap_or(link_raw);
                // In a table cell the alias separator is written `\|`.
                let link = link.strip_suffix('\\').unwrap_or(link);
                let link = link.split('#').next().unwrap_or(link);
                let link = link.split('^').next().unwrap_or(link);
                let link = link.trim().to_lowercase();
                if !link.is_empty() {
                    links.push(link);
                }
            }
        } else {
            i += 1;
        }
    }
    links
}

/// Targets of relative markdown links `](path.md)` (fragment/query stripped, percent-decoded).
/// External URLs are skipped.
pub fn extract_md_links(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(pos) = rest.find("](") {
        rest = &rest[pos + 2..];
        let Some(end) = rest.find(')') else { break };
        let raw = rest[..end].trim().trim_start_matches('<').trim_end_matches('>');
        let raw = raw.split_whitespace().next().unwrap_or("");
        let raw = raw.split('#').next().unwrap_or("");
        let raw = raw.split('?').next().unwrap_or("");
        if raw.is_empty() || raw.contains("://") || raw.starts_with("mailto:") {
            continue;
        }
        let decoded = urlencoding::decode(raw).map(|c| c.into_owned()).unwrap_or_else(|_| raw.to_string());
        if decoded.to_lowercase().ends_with(".md") {
            out.push(decoded);
        }
    }
    out
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn skipped_name(name: &str) -> bool {
    name.starts_with('.') || name.contains(".sync-conflict-")
}

fn str_field(fm: &Value, key: &str) -> Option<String> {
    fm.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn id_list(fm: &Value, key: &str) -> Vec<String> {
    match fm.get(key) {
        Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        Some(Value::String(s)) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn worst(a: &Option<String>, b: &Option<String>) -> Option<String> {
    let rank = |s: &str| match s {
        "red" => 3,
        "yellow" => 2,
        "green" => 1,
        _ => 0,
    };
    match (a, b) {
        (Some(x), Some(y)) => Some(if rank(y) > rank(x) { y.clone() } else { x.clone() }),
        (Some(x), None) | (None, Some(x)) => Some(x.clone()),
        _ => None,
    }
}

fn stage_files(node_md: &Path, stage: &str) -> usize {
    let Some(dir) = node_md.parent() else { return 0 };
    std::fs::read_dir(dir.join(stage))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            e.path().is_file() && !n.starts_with('.') && !n.ends_with(".json")
        })
        .count()
}

/// `- **name** — …` bullets directly under `## Current`, markdown emphasis stripped.
pub fn current_lines(body: &str) -> Vec<String> {
    section_lines(body, "current")
}

/// Bullets under the first `## ` heading whose text is `name` or starts with `name` followed by a
/// space or `(` (case-insensitive): `## In progress  (to-test)` matches "in progress".
pub fn section_lines(body: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("## ") {
            let h = t[3..].trim().to_lowercase();
            inside = h == name || h.strip_prefix(name).is_some_and(|r| r.starts_with(' ') || r.starts_with('('));
            continue;
        }
        if inside && (t.starts_with("- ") || t.starts_with("* ")) {
            out.push(t[2..].replace("**", "").trim().to_string());
        }
    }
    out
}

struct Doc {
    path: PathBuf,
    /// Node id when the frontmatter has `id`.
    id: Option<String>,
    title: String,
    fm: Value,
    body: String,
}

impl Doc {
    fn endpoint(&self) -> String {
        self.id.clone().unwrap_or_else(|| self.path.to_string_lossy().to_string())
    }
}

pub fn scan_graph(root: &Path) -> Result<GraphData, String> {
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }

    let mut docs: Vec<Doc> = Vec::new();
    let mut ledgers: Vec<PathBuf> = Vec::new();
    let mut link_lists: Vec<PathBuf> = Vec::new();
    let mut decision_files: Vec<PathBuf> = Vec::new();
    for entry in WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !skipped_name(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path().to_path_buf();
        if LEDGERS.contains(&name.as_str()) {
            ledgers.push(path);
        } else if name == LINKS {
            link_lists.push(path);
        } else if name == DECISIONS {
            decision_files.push(path);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            let raw = std::fs::read_to_string(&path).unwrap_or_default();
            let fm = parse_frontmatter_json(&raw).unwrap_or(Value::Null);
            let id = str_field(&fm, "id");
            let title = str_field(&fm, "title").unwrap_or_else(|| {
                if id.is_some() && name == "node.md" {
                    path.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string())
                } else {
                    path.file_stem().map(|n| n.to_string_lossy().to_string())
                }
                .unwrap_or_default()
            });
            docs.push(Doc { path, id, title, fm, body: raw });
        }
    }

    let mut nodes = Vec::new();
    let mut node_ids: HashSet<String> = HashSet::new();
    // dir containing a node file -> node id (nearest-ancestor lookup for folder edges and ledgers)
    let mut dir_node: HashMap<PathBuf, String> = HashMap::new();
    for d in &docs {
        let Some(id) = &d.id else { continue };
        if !node_ids.insert(id.clone()) {
            continue; // duplicate id: first in walk order wins
        }
        if d.path.file_name().and_then(|n| n.to_str()) == Some("node.md") {
            if let Some(dir) = d.path.parent() {
                dir_node.insert(dir.to_path_buf(), id.clone());
            }
        }
        let is_node_md = d.path.file_name().and_then(|n| n.to_str()) == Some("node.md");
        let repo_health = str_field(&d.fm, "repo_health");
        let pain_health = str_field(&d.fm, "pain_health");
        let health = str_field(&d.fm, "health").or_else(|| worst(&repo_health, &pain_health));
        nodes.push(GraphNode {
            id: id.clone(),
            path: d.path.to_string_lossy().to_string(),
            title: d.title.clone(),
            kind: str_field(&d.fm, "kind").unwrap_or_else(|| "node".to_string()),
            repo: str_field(&d.fm, "repo"),
            repo_health,
            pain_health,
            health,
            hypothesis: str_field(&d.fm, "hypothesis").filter(|h| !h.trim().is_empty()),
            summary: str_field(&d.fm, "summary").or_else(|| str_field(&d.fm, "purpose")),
            inbox_files: if is_node_md { stage_files(&d.path, "inbox") } else { 0 },
            to_test_files: if is_node_md { stage_files(&d.path, "to-test") } else { 0 },
            current: if is_node_md { current_lines(&d.body) } else { Vec::new() },
            in_progress: if is_node_md { section_lines(&d.body, "in progress") } else { Vec::new() },
            trials: match (is_node_md, d.path.parent()) { (true, Some(dir)) => crate::trials::read_trials(dir).trials.len(), _ => 0 },
            refs: Vec::new(),
            status: str_field(&d.fm, "status"),
        });
    }

    // Lookup tables for path/wikilink resolution.
    let mut by_path: HashMap<PathBuf, String> = HashMap::new(); // abs path -> endpoint
    let mut by_name: HashMap<String, Vec<String>> = HashMap::new(); // lowercase stem/title -> endpoints
    let mut by_rel: HashMap<String, String> = HashMap::new(); // root-relative path sans .md, lowercase
    for d in &docs {
        let ep = d.endpoint();
        by_path.insert(d.path.clone(), ep.clone());
        let stem = d.path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        by_name.entry(stem).or_default().push(ep.clone());
        by_name.entry(d.title.to_lowercase()).or_default().push(ep.clone());
        if let Ok(rel) = d.path.strip_prefix(root) {
            by_rel.entry(rel.with_extension("").to_string_lossy().replace('\\', "/").to_lowercase()).or_insert(ep);
        }
    }

    let mut edges: Vec<GraphEdge> = Vec::new();
    let mut seen: HashSet<(String, String, String, Option<String>)> = HashSet::new();
    let mut push = |edges: &mut Vec<GraphEdge>, source: &str, target: String, kind: &str, resolved: bool, state: Option<String>| {
        if source == target {
            return;
        }
        if seen.insert((source.to_string(), target.clone(), kind.to_string(), state.clone())) {
            edges.push(GraphEdge { source: source.to_string(), target, kind: kind.to_string(), resolved, state });
        }
    };

    for d in &docs {
        let src = d.endpoint();

        if d.id.is_some() && node_ids.contains(&src) {
            // Folder hierarchy: nearest ancestor directory holding a different node.
            if d.path.file_name().and_then(|n| n.to_str()) == Some("node.md") {
                let mut cur = d.path.parent().and_then(|p| p.parent());
                while let Some(dir) = cur {
                    if let Some(pid) = dir_node.get(dir) {
                        push(&mut edges, pid, src.clone(), "folder", true, None);
                        break;
                    }
                    if dir == root {
                        break;
                    }
                    cur = dir.parent();
                }
            }
            for (key, kind) in [
                ("touches", "touches"),
                ("implementation_ids", "implementation"),
                ("subnodes", "subnode"),
                ("parent", "parent"),
            ] {
                for target in id_list(&d.fm, key) {
                    let resolved = node_ids.contains(&target);
                    push(&mut edges, &src, target, kind, resolved, None);
                }
            }
        }

        let dir = d.path.parent().unwrap_or(root);
        for link in extract_md_links(&d.body) {
            let abs = normalize(&dir.join(&link));
            match by_path.get(&abs) {
                Some(ep) => push(&mut edges, &src, ep.clone(), "md-link", true, None),
                None => push(&mut edges, &src, abs.to_string_lossy().to_string(), "md-link", false, None),
            }
        }

        for link in extract_wiki_links(&d.body) {
            let hit = by_rel.get(&link).cloned().or_else(|| {
                if node_ids.contains(&link) {
                    return Some(link.clone());
                }
                let mut c = by_name.get(&link).cloned().unwrap_or_default();
                c.sort();
                c.dedup();
                (c.len() == 1).then(|| c.remove(0))
            });
            match hit {
                Some(ep) => push(&mut edges, &src, ep, "wikilink", true, None),
                None => push(&mut edges, &src, link, "wikilink", false, None),
            }
        }
    }

    let mut links: Vec<LedgerLink> = Vec::new();
    // Stage ledgers: the owning node is the nearest ancestor directory with a node.md.
    for lp in &ledgers {
        let Ok(raw) = std::fs::read_to_string(lp) else { continue };
        let Ok(json) = serde_json::from_str::<Value>(&raw) else { continue };
        let mut owner = None;
        let mut cur = lp.parent();
        while let Some(dir) = cur {
            if let Some(id) = dir_node.get(dir) {
                owner = Some(id.clone());
                break;
            }
            if dir == root {
                break;
            }
            cur = dir.parent();
        }
        let Some(owner) = owner.or_else(|| str_field(&json, "node")) else { continue };
        let ledger = lp.file_name().and_then(|n| n.to_str()).unwrap_or("").trim_end_matches(".json").to_string();
        for e in json.get("entries").and_then(|v| v.as_array()).into_iter().flatten() {
            if let (Some(url), Some(state)) = (str_field(e, "url"), str_field(e, "state")) {
                links.push(LedgerLink { url, state, node: owner.clone(), id: str_field(e, "id"), note: str_field(e, "note"), ledger: ledger.clone() });
            }
            let target = str_field(e, "id").or_else(|| str_field(e, "url"));
            let (Some(target), Some(state)) = (target, str_field(e, "state")) else { continue };
            push(&mut edges, &owner, target, "ledger", true, Some(state));
        }
    }

    // References. A footer path that is a node file also becomes a `ref` edge; so does a
    // links.json entry whose id is a node. Paths resolve with `~` = home (expand_home).
    let index: HashMap<String, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id.clone(), i)).collect();
    let resolve = |t: &str| -> Option<String> {
        if t.contains("://") {
            return None;
        }
        let abs = if t.starts_with('~') { crate::expand_home(t.to_string()).ok()? } else { PathBuf::from(t) };
        by_path.get(&normalize(&abs)).filter(|ep| node_ids.contains(*ep)).cloned()
    };
    for d in &docs {
        let Some(id) = &d.id else { continue };
        let Some(&i) = index.get(id) else { continue };
        if nodes[i].path != d.path.to_string_lossy() {
            continue; // a duplicate id's second file
        }
        for (kind, target) in ref_lines(&d.body) {
            let node = resolve(&target);
            if let Some(n) = &node {
                push(&mut edges, id, n.clone(), "ref", true, None);
            }
            nodes[i].refs.push(NodeRef { label: last_segment(&target), kind, target, state: None, note: None, node });
        }
    }
    for lp in &link_lists {
        let Ok(raw) = std::fs::read_to_string(lp) else { continue };
        let Ok(json) = serde_json::from_str::<Value>(&raw) else { continue };
        let list_owner = str_field(&json, "node").filter(|n| index.contains_key(n)).or_else(|| lp.parent().and_then(|d| dir_node.get(d).cloned()));
        for e in json.get("entries").and_then(|v| v.as_array()).into_iter().flatten() {
            let owner = str_field(e, "subnode").filter(|n| index.contains_key(n)).or_else(|| list_owner.clone());
            let Some(owner) = owner else { continue };
            let i = index[&owner];
            let eid = str_field(e, "id");
            let target = match (str_field(e, "url"), str_field(e, "file")) {
                (Some(u), _) => u,
                (None, Some(f)) if f.starts_with('/') || f.starts_with('~') => f,
                (None, Some(f)) => Path::new(&nodes[i].path).parent().map(|p| p.join(&f).to_string_lossy().to_string()).unwrap_or(f),
                (None, None) => String::new(),
            };
            let node = eid.clone().filter(|x| node_ids.contains(x) && *x != owner);
            let state = str_field(e, "state");
            if let (Some(url), Some(st)) = (str_field(e, "url"), state.clone()) {
                links.push(LedgerLink { url, state: st, node: owner.clone(), id: eid.clone(), note: str_field(e, "note"), ledger: "links".into() });
            }
            if let Some(n) = &node {
                push(&mut edges, &owner, n.clone(), "ref", true, state.clone());
            }
            let label = eid.unwrap_or_else(|| last_segment(&target));
            nodes[i].refs.push(NodeRef { kind: "link".into(), label, target, state, note: str_field(e, "note"), node });
        }
    }

    for dp in &decision_files {
        let Ok(raw) = std::fs::read_to_string(dp) else { continue };
        let Ok(json) = serde_json::from_str::<Value>(&raw) else { continue };
        for row in json.get("decisions").and_then(|v| v.as_array()).into_iter().flatten() {
            let Some(d) = row.get("decision") else { continue };
            let url = str_field(d, "url").or_else(|| str_field(row, "url"));
            if let (Some(url), Some(state)) = (url, str_field(d, "state")) {
                let node = str_field(row, "node").unwrap_or_default();
                links.push(LedgerLink { url, state, node, id: str_field(d, "id"), note: str_field(d, "note"), ledger: "decisions".into() });
            }
        }
    }

    Ok(GraphData { nodes, edges, links })
}

/// Resolved edges pointing at `id_or_path` (a node id, or an absolute/root-relative file path),
/// excluding folder/ledger structure. One row per (source, kind).
pub fn backlinks(root: &Path, id_or_path: &str) -> Result<Vec<Backlink>, String> {
    let graph = scan_graph(root)?;
    let mut target = id_or_path.to_string();
    if !graph.nodes.iter().any(|n| n.id == target) {
        let p = Path::new(id_or_path);
        let abs = normalize(&if p.is_absolute() { p.to_path_buf() } else { root.join(p) });
        let abs_s = abs.to_string_lossy().to_string();
        target = graph.nodes.iter().find(|n| n.path == abs_s).map(|n| n.id.clone()).unwrap_or(abs_s);
    }
    let by_id: HashMap<&str, &GraphNode> = graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut out: Vec<Backlink> = Vec::new();
    for e in graph.edges.iter().filter(|e| e.resolved && e.target == target && e.kind != "folder" && e.kind != "ledger") {
        let (path, title) = match by_id.get(e.source.as_str()) {
            Some(n) => (n.path.clone(), n.title.clone()),
            None => (
                e.source.clone(),
                Path::new(&e.source).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
            ),
        };
        let b = Backlink { source: e.source.clone(), path, title, kind: e.kind.clone() };
        if !out.contains(&b) {
            out.push(b);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flownotes")
    }

    fn has(g: &GraphData, s: &str, t: &str, kind: &str, resolved: bool) -> bool {
        g.edges.iter().any(|e| e.source == s && e.target == t && e.kind == kind && e.resolved == resolved)
    }

    #[test]
    fn current_lines_read_only_the_current_section() {
        let body = "# X\n\n## Current\n- **sartwc** — repo green / pain green — daily\n- labwc\n\n## In progress\n- **nope**\n";
        assert_eq!(current_lines(body), ["sartwc — repo green / pain green — daily", "labwc"]);
        assert!(current_lines("## Currently\n- no\n").is_empty());
        let ip = "## Current\n- a\n## In progress  (to-test)\n- **mopvox** — on-device → `~/repos/mopvox`\n";
        assert_eq!(section_lines(ip, "in progress"), ["mopvox — on-device → `~/repos/mopvox`"]);
    }

    #[test]
    fn input_node_carries_hypothesis_and_stage_counts() {
        let g = scan_graph(&fixtures()).unwrap();
        let input = g.nodes.iter().find(|n| n.id == "input").unwrap();
        assert!(input.hypothesis.as_deref().is_some_and(|h| !h.is_empty()));
        assert!(input.inbox_files >= 1, "fixture inbox has capture.md");
    }

    #[test]
    fn wikilink_extraction_ignores_junk() {
        assert_eq!(extract_wiki_links("[[Home|start]] [[Deep/Note#p\\|x]]"), ["home", "deep/note"]);
        assert!(extract_wiki_links("[[Image: License]] [[!x]] [[]] [[  ]]").is_empty());
    }

    #[test]
    fn synced_theme_touches() {
        let g = scan_graph(&fixtures()).unwrap();
        for t in ["fokus", "daylight", "dayshade"] {
            assert!(has(&g, "synced-theme", t, "touches", true), "{t}");
        }
        for t in ["colorblendr", "base16changer", "ferrinode"] {
            assert!(has(&g, "synced-theme", t, "touches", false), "{t}");
        }
    }

    #[test]
    fn daylight_dayshade_fokus_edges() {
        let g = scan_graph(&fixtures()).unwrap();
        assert!(has(&g, "daylight", "dayshade", "touches", true));
        assert!(has(&g, "daylight", "fokus", "touches", true));
        assert!(has(&g, "daylight", "synced-theme", "touches", true));
        assert!(has(&g, "dayshade", "daylight", "touches", true));
        assert!(has(&g, "fokus", "daylight", "touches", true));
    }

    #[test]
    fn swiftype_touches_input_and_mindframe_implementation() {
        let g = scan_graph(&fixtures()).unwrap();
        // The kiddo fixture is a real family node: gitignored, so absent in a fresh clone.
        if fixtures().join("personal-development/kiddo/swiftype/node.md").exists() {
            assert!(has(&g, "swiftype", "input", "touches", true));
        } else {
            eprintln!("skip swiftype assertion: kiddo fixture not present (gitignored)");
        }
        assert!(has(&g, "mindframe", "daylight", "implementation", true));
        assert!(has(&g, "compositor-and-utilities", "input", "subnode", true));
        assert!(has(&g, "compositor-and-utilities", "input", "folder", true));
        let input = g.nodes.iter().find(|n| n.id == "input").unwrap();
        assert_eq!(input.repo_health.as_deref(), Some("green"));
        assert_eq!(input.kind, "subnode");
    }

    #[test]
    fn md_links_resolve_by_path() {
        let g = scan_graph(&fixtures()).unwrap();
        assert!(has(&g, "dayshade", "daylight", "md-link", true));
        assert!(has(&g, "dayshade", "input", "md-link", true));
    }

    #[test]
    fn image_wikilinks_make_no_edge_but_real_ones_do() {
        let g = scan_graph(&fixtures()).unwrap();
        assert!(!g.edges.iter().any(|e| e.kind == "wikilink" && e.target.contains("image")));
        assert!(!g.edges.iter().any(|e| e.kind == "wikilink" && e.target.is_empty()));
        let cap = fixtures().join("compergonomics/compositor-and-utilities/input/inbox/capture.md");
        let cap = cap.to_string_lossy().to_string();
        assert!(has(&g, &cap, "input", "wikilink", true));
        assert!(has(&g, &cap, "input", "md-link", true));
        assert!(g.edges.iter().any(|e| e.source == cap && e.kind == "md-link" && !e.resolved));
    }

    #[test]
    fn ledger_state_passes_through() {
        let g = scan_graph(&fixtures()).unwrap();
        let state = |t: &str| {
            g.edges.iter().find(|e| e.kind == "ledger" && e.source == "input" && e.target == t).unwrap().state.clone()
        };
        assert_eq!(state("ormus-voice").as_deref(), Some("inbox"));
        assert_eq!(state("odd-one").as_deref(), Some("inbox-rationale-omitted"));
        assert_eq!(state("old-model").as_deref(), Some("archived"));
        assert_eq!(state("gone").as_deref(), Some("delete"));
    }

    #[test]
    fn backlinks_of_daylight() {
        let b = backlinks(&fixtures(), "daylight").unwrap();
        let sources: HashSet<&str> = b.iter().map(|x| x.source.as_str()).collect();
        for s in ["dayshade", "fokus", "synced-theme", "mindframe"] {
            assert!(sources.contains(s), "{s} missing from {sources:?}");
        }
        let by_path = backlinks(&fixtures(), "personal-development/mindframe/implementations/daylight/node.md").unwrap();
        assert_eq!(by_path.len(), b.len());
    }

    #[test]
    fn footer_refs_parse() {
        let body = "x\nfileRef: ~/repos/a/README.md\n  htmlRef: https://github.com/o/r\nfsRef: `/tmp/x`\nfileRefs: no\n";
        assert_eq!(
            ref_lines(body),
            vec![
                ("fileRef".to_string(), "~/repos/a/README.md".to_string()),
                ("htmlRef".to_string(), "https://github.com/o/r".to_string()),
                ("fsRef".to_string(), "/tmp/x".to_string()),
            ]
        );
    }

    /// Read-only scan of the live tree. `cargo test live_scan -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_scan() {
        let root = PathBuf::from(std::env::var("HOME").unwrap()).join("syncthing/flownotes");
        let g = scan_graph(&root).unwrap();
        let mut by: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
        for e in &g.edges {
            let c = by.entry(e.kind.clone()).or_default();
            c.0 += 1;
            if !e.resolved {
                c.1 += 1;
            }
        }
        eprintln!("LIVE nodes={} edges={} dangling={}", g.nodes.len(), g.edges.len(), g.edges.iter().filter(|e| !e.resolved).count());
        for (k, (n, d)) in by {
            eprintln!("LIVE kind={k} total={n} dangling={d}");
        }
        // FLOWNOTER_GRAPH_DUMP=/path.json writes the scan, for design fixtures.
        if let Ok(out) = std::env::var("FLOWNOTER_GRAPH_DUMP") {
            std::fs::write(&out, serde_json::to_string_pretty(&g).unwrap()).unwrap();
            eprintln!("LIVE dumped to {out}");
        }
    }
}
