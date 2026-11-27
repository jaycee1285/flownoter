//! Vault layer: bounded-YAML frontmatter and path operations (rename/move/mkdir/trash) that keep
//! relative Markdown links intact. Adapted from HelixNotes; see NOTICE.md.

pub mod frontmatter;
pub mod operations;

#[cfg(test)]
mod tests;
