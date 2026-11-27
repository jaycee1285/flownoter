// Adapted from HelixNotes (AGPL-3.0-or-later) src-tauri/src/vault/frontmatter.rs @ 3de414e
//
// Kept: the BoundedYaml engine (frontmatter is untrusted input) and the idea of merging into the
// existing mapping so unknown keys survive. Dropped: NoteMeta, tags/pinned/created/modified,
// title headings, previews, date parsing. Added: whole-document YAML -> JSON, and a merge that
// returns the original bytes untouched when nothing changed.

use gray_matter::engine::{Engine, YAML as UnboundedYaml};
use gray_matter::{Matter, Pod};

const MAX_FRONTMATTER_BYTES: usize = 64 * 1024;
const MAX_FRONTMATTER_ALIASES: usize = 16;
const MAX_FRONTMATTER_INDENT: usize = 200;
const MAX_FRONTMATTER_INDICATORS: usize = 32;

/// YAML frontmatter engine for notes, which are untrusted input (sync, import, shared vaults).
/// The underlying loader expands every alias by copying and recurses once per nesting level, so a
/// note of a few hundred bytes could take gigabytes or overflow the stack. Frontmatter outside
/// these bounds is treated as carrying no metadata.
pub struct BoundedYaml;

impl Engine for BoundedYaml {
    fn parse(content: &str) -> Pod {
        if frontmatter_within_bounds(content) {
            UnboundedYaml::parse(content)
        } else {
            Pod::Null
        }
    }
}

fn frontmatter_within_bounds(content: &str) -> bool {
    if content.len() > MAX_FRONTMATTER_BYTES {
        return false;
    }
    // Aliases multiply: with few of them the expansion stays small whatever they point at.
    let bytes = content.as_bytes();
    let aliases = bytes
        .iter()
        .enumerate()
        .filter(|&(index, &byte)| {
            byte == b'*'
                && (index == 0
                    || matches!(
                        bytes[index - 1],
                        b' ' | b'\t' | b'\n' | b'[' | b',' | b':' | b'-' | b'{'
                    ))
                && bytes
                    .get(index + 1)
                    .is_some_and(|next| next.is_ascii_alphanumeric() || matches!(next, b'_' | b'-'))
        })
        .count();
    if aliases > MAX_FRONTMATTER_ALIASES {
        return false;
    }
    // Block nesting deepens by indentation, or by indicators chained on one line (`- - - x`).
    content.lines().all(|line| {
        let indent = line.len() - line.trim_start_matches(' ').len();
        let mut rest = &line.as_bytes()[indent..];
        let mut indicators = 0;
        while let [b'-' | b'?' | b':', b' ' | b'\t', tail @ ..] = rest {
            indicators += 1;
            rest = tail;
            while let [b' ' | b'\t', tail @ ..] = rest {
                rest = tail;
            }
        }
        indent <= MAX_FRONTMATTER_INDENT && indicators <= MAX_FRONTMATTER_INDICATORS
    })
}

/// The whole frontmatter as JSON (arbitrary keys, arrays, nested maps). `None` when there is no
/// frontmatter, it is out of bounds, or it is not a mapping.
pub fn parse_frontmatter_json(raw: &str) -> Option<serde_json::Value> {
    let matter = Matter::<BoundedYaml>::new();
    let parsed = matter.parse(raw);
    match parsed.data?.deserialize::<serde_json::Value>() {
        Ok(value @ serde_json::Value::Object(_)) => Some(value),
        _ => None,
    }
}

/// Set top-level frontmatter keys, preserving every other key. When every update already equals
/// the current value the original text is returned byte for byte (a no-op save). Otherwise the
/// mapping is re-serialized in its original key order; unknown keys keep their values but not
/// necessarily their original formatting. Original without frontmatter gets a new block.
#[allow(dead_code)] // no command yet; kept for the editor save path
pub fn merge_frontmatter(
    original_raw: &str,
    updates: &serde_json::Map<String, serde_json::Value>,
) -> Result<String, String> {
    let matter = Matter::<BoundedYaml>::new();
    let parsed = matter.parse(original_raw);
    let has_block = !parsed.matter.trim().is_empty();

    if has_block {
        if let Some(serde_json::Value::Object(current)) = parse_frontmatter_json(original_raw) {
            if updates.iter().all(|(key, value)| current.get(key) == Some(value)) {
                return Ok(original_raw.to_string());
            }
        }
    }

    let mut mapping: serde_yaml::Mapping = if has_block {
        serde_yaml::from_str(&parsed.matter)
            .map_err(|error| format!("Unparseable frontmatter: {error}"))?
    } else {
        serde_yaml::Mapping::new()
    };
    for (key, value) in updates {
        let value = serde_yaml::to_value(value).map_err(|error| error.to_string())?;
        mapping.insert(serde_yaml::Value::String(key.clone()), value);
    }
    let yaml = serde_yaml::to_string(&serde_yaml::Value::Mapping(mapping))
        .map_err(|error| error.to_string())?;
    let body = if has_block { parsed.content } else { original_raw.to_string() };
    Ok(format!("---\n{yaml}---\n{body}"))
}
