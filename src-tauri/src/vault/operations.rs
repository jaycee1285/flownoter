// Adapted from HelixNotes (AGPL-3.0-or-later) src-tauri/src/vault/operations.rs @ 3de414e
//
// Kept (near verbatim): exclusive no-clobber rename, case-only rename staging, atomic file
// replace, and the whole link-rewrite engine (wiki + Markdown links, code-aware, relative-path
// aware, moved-note relinking). Dropped: notebooks/notes types, quick access, icons, tags,
// daily notes, import, history, titles and heading rewriting, macOS/Windows exclusive-rename
// specializations. Changed: "vault" is any root folder the caller names; delete is
// move-to-trash only.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use walkdir::WalkDir;

/// Deleted items go here, directly under the root. Hidden, so scans and link rewrites skip it.
pub const TRASH_DIR: &str = ".flownoter-trash";

fn unique_token() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "{nanos}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

fn safe_child_name(name: &str) -> Result<&str, String> {
    let mut components = Path::new(name).components();
    if name.trim().is_empty()
        || !matches!(components.next(), Some(Component::Normal(_)))
        || components.next().is_some()
    {
        return Err("Name must not contain path separators".to_string());
    }
    Ok(name)
}

/// Canonicalize `requested` and require it to live inside `root` (and not be the root itself
/// unless `allow_root`). Symlinks that escape the root are refused.
fn inside_root(root: &Path, requested: &Path, allow_root: bool) -> Result<PathBuf, String> {
    let root = fs::canonicalize(root).map_err(|e| format!("Bad root {}: {e}", root.display()))?;
    let path = fs::canonicalize(requested)
        .map_err(|e| format!("Bad path {}: {e}", requested.display()))?;
    if !path.starts_with(&root) || (!allow_root && path == root) {
        return Err(format!("{} is outside the root folder", requested.display()));
    }
    Ok(path)
}

// A normal rename can replace an existing file (or an empty directory).
// Use the OS's exclusive rename primitive instead; checking exists first is racy.
#[cfg(target_os = "linux")]
fn rename_exclusive_native(src: &Path, dest: &Path) -> std::io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    unsafe extern "C" {
        fn renameat2(
            olddirfd: i32,
            oldpath: *const std::ffi::c_char,
            newdirfd: i32,
            newpath: *const std::ffi::c_char,
            flags: u32,
        ) -> i32;
    }
    let old = CString::new(src.as_os_str().as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let new = CString::new(dest.as_os_str().as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    // AT_FDCWD and RENAME_NOREPLACE
    if unsafe { renameat2(-100, old.as_ptr(), -100, new.as_ptr(), 1) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(target_os = "android")]
fn rename_exclusive_native(src: &Path, dest: &Path) -> std::io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let old = CString::new(src.as_os_str().as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let new = CString::new(dest.as_os_str().as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    // Bionic exports renameat2 only on newer Android releases; use the syscall directly.
    // ENOSYS safely rejects the move on old kernels rather than falling back to a clobbering rename.
    if unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            old.as_ptr(),
            libc::AT_FDCWD,
            new.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    } == 0
    {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn rename_exclusive_native(src: &Path, dest: &Path) -> std::io::Result<()> {
    // Other platforms: refuse an existing target, then rename (check and rename are two steps).
    if dest.symlink_metadata().is_ok() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(src, dest)
}

// Some volumes (exFAT, some FUSE mounts) have no exclusive rename and reject the request outright.
fn exclusive_rename_unsupported(error: &std::io::Error) -> bool {
    // EINVAL, ENOSYS, ENOTSUP and EOPNOTSUPP.
    const UNSUPPORTED: [i32; 3] = [22, 38, 95];
    cfg!(unix)
        && error
            .raw_os_error()
            .is_some_and(|code| UNSUPPORTED.contains(&code))
}

fn rename_after_checking(src: &Path, dest: &Path) -> std::io::Result<()> {
    if dest.symlink_metadata().is_ok() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(src, dest)
}

fn rename_exclusive(src: &Path, dest: &Path) -> std::io::Result<()> {
    match rename_exclusive_native(src, dest) {
        Err(error) if exclusive_rename_unsupported(&error) => rename_after_checking(src, dest),
        result => result,
    }
}

fn move_without_replacing(src: &Path, dest: &Path) -> Result<(), String> {
    if src == dest {
        return Ok(());
    }
    // Case-insensitive volumes resolve two differently-spelled paths to the
    // same object. Move via a unique sibling to permit a case-only rename.
    let same_object = fs::canonicalize(dest)
        .and_then(|target| fs::canonicalize(src).map(|source| source == target))
        .unwrap_or(false);
    if same_object {
        let parent = src.parent().ok_or("Item has no parent directory")?;
        let staging = loop {
            let candidate = parent.join(format!(".flownoter-rename-{}", unique_token()));
            match rename_exclusive(src, &candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            }
        };
        if let Err(error) = rename_exclusive(&staging, dest) {
            return Err(match rename_exclusive(&staging, src) {
                Ok(()) => error.to_string(),
                Err(rollback) => {
                    format!("{error}; item remains at {}: {rollback}", staging.display())
                }
            });
        }
        return Ok(());
    }
    rename_exclusive(src, dest).map_err(|error| match error.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{} already exists", dest.display()),
        _ => error.to_string(),
    })
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.starts_with('.') || n == "node_modules")
        .unwrap_or(false)
}

pub(crate) fn replace_file_atomically(path: &Path, content: &[u8]) -> Result<(), String> {
    let permissions = match fs::metadata(path) {
        Ok(metadata) => {
            let permissions = metadata.permissions();
            if permissions.readonly() {
                return Err("File is read-only".to_string());
            }
            Some(permissions)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.to_string()),
    };
    let parent = path.parent().ok_or("File has no parent directory")?;
    let mut temporary = tempfile::Builder::new()
        .prefix(".flownoter-save-")
        .tempfile_in(parent)
        .map_err(|error| error.to_string())?;
    temporary
        .write_all(content)
        .map_err(|error| error.to_string())?;
    temporary.flush().map_err(|error| error.to_string())?;
    if let Some(permissions) = permissions {
        temporary
            .as_file()
            .set_permissions(permissions)
            .map_err(|error| error.to_string())?;
    }
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    temporary.persist(path).map_err(|error| error.to_string())?;
    Ok(())
}

/// A note whose links were updated because the note they point to was renamed or moved.
#[derive(Clone, Debug, serde::Serialize)]
pub struct RewrittenNote {
    pub path: String,
    pub old_raw: String,
    pub new_raw: String,
}

/// What a rename or move changed in the notes that link to the moved ones.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct LinkRewrite {
    pub renames: Vec<LinkRename>,
    pub notes: Vec<RewrittenNote>,
}

// ---- link-rewrite engine (HelixNotes lines 1428-1920, verbatim except where noted) ----
#[derive(Clone, Debug, serde::Serialize)]

pub struct LinkRename {
    /// Vault-relative path of the note without `.md`, before and after.
    pub old_ref: String,
    pub new_ref: String,
    pub old_title: String,
    pub new_title: String,
    /// Links written with the title follow (the title changed and no other note has it).
    pub title_rules: bool,
    /// No other note has this file name, so a bare file name or top-level path means this note.
    pub file_rules: bool,
}

/// The renamed or moved notes, looked up by their old path.
pub(crate) struct LinkRenames {
    list: Vec<LinkRename>,
    by_old_ref: std::collections::HashMap<String, usize>,
}

impl LinkRenames {
    pub(crate) fn new(list: Vec<LinkRename>) -> Self {
        let by_old_ref = list
            .iter()
            .enumerate()
            .map(|(index, rename)| (rename.old_ref.to_lowercase(), index))
            .collect();
        Self { list, by_old_ref }
    }

    fn by_path(&self, reference: &str) -> Option<&LinkRename> {
        self.by_old_ref
            .get(&reference.to_lowercase())
            .map(|index| &self.list[*index])
    }
}

fn split_ref(reference: &str) -> (&str, &str) {
    reference.rsplit_once('/').unwrap_or(("", reference))
}

fn join_ref(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

/// Resolve `.` and `..` in a slash path; `None` when it climbs out of the vault.
fn normalize_link_dir(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The `../`-style prefix that leads from folder `from` to folder `to`, ending in `/` unless empty.
fn relative_link_dir(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|part| !part.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = "../".repeat(from.len() - common);
    for part in &to[common..] {
        out.push_str(part);
        out.push('/');
    }
    out
}

/// Characters a link destination without `<>` cannot hold as they are.
fn encode_link_file_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if matches!(c, '%' | ' ' | '\t' | '(' | ')' | '<' | '>' | '#') {
            out.push_str(&format!("%{:02X}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

fn encode_link_path(path: &str, angled: bool) -> String {
    if angled {
        return path.to_string();
    }
    path.split('/')
        .map(encode_link_file_name)
        .collect::<Vec<_>>()
        .join("/")
}

fn decode_link(value: &str) -> String {
    urlencoding::decode(value)
        .map(|decoded| decoded.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

/// `name` without a trailing `.md` (any capitals), and that extension as written.
fn split_md_ext(name: &str) -> (&str, &str) {
    let at = name.len().saturating_sub(3);
    if name.len() >= 3 && name.is_char_boundary(at) && name[at..].eq_ignore_ascii_case(".md") {
        name.split_at(at)
    } else {
        (name, "")
    }
}

/// The wiki link target and display after the renames, or `None` when the link is not affected.
/// The target may carry a heading or block (`Note#Part`, `Note^id`) and a `.md` extension.
fn renamed_wiki_link(
    reference: &str,
    display: Option<&str>,
    renames: &LinkRenames,
) -> Option<(String, Option<String>)> {
    let anchor_at = reference.find(['#', '^']).unwrap_or(reference.len());
    let (name, anchor) = reference.split_at(anchor_at);
    let (base, ext) = split_md_ext(name);
    let lower = base.to_lowercase();
    let (rename, next) = if let Some(rename) = renames
        .list
        .iter()
        .find(|rename| rename.title_rules && rename.old_title.to_lowercase() == lower)
    {
        (rename, rename.new_title.as_str())
    } else {
        let rename = renames.by_path(&base.replace('\\', "/"))?;
        let stem_changes = split_ref(&rename.old_ref).1 != split_ref(&rename.new_ref).1;
        // At the top of the vault the path is the bare name, as unsure as a title link.
        if rename.old_ref == rename.new_ref
            || !(rename.old_ref.contains('/') || (rename.file_rules && stem_changes))
        {
            return None;
        }
        (rename, rename.new_ref.as_str())
    };
    let follows_title =
        display == Some(rename.old_title.as_str()) && rename.old_title != rename.new_title;
    let display = if follows_title {
        Some(rename.new_title.clone())
    } else {
        display.map(str::to_string)
    };
    Some((format!("{next}{ext}{anchor}"), display))
}

/// A link destination split into what the renames look at.
struct LinkDestination<'a> {
    angled: bool,
    /// Path before any `#` part, still encoded.
    path: &'a str,
    anchor: &'a str,
}

fn link_destination(href: &str) -> Option<LinkDestination<'_>> {
    let angled = href.len() >= 2 && href.starts_with('<') && href.ends_with('>');
    let dest = if angled {
        &href[1..href.len() - 1]
    } else {
        href
    };
    let has_scheme = dest.split_once(':').is_some_and(|(scheme, _)| {
        scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
    });
    if has_scheme || dest.is_empty() || dest.starts_with('#') {
        return None;
    }
    let (path, anchor) = dest.split_at(dest.find('#').unwrap_or(dest.len()));
    Some(LinkDestination {
        angled,
        path,
        anchor,
    })
}

fn wrap_destination(angled: bool, path: String, anchor: &str) -> String {
    if angled {
        format!("<{path}{anchor}>")
    } else {
        format!("{path}{anchor}")
    }
}

/// A Markdown link destination after the renames, or `None` when it does not point at a renamed
/// note. `note_dir` is the vault-relative folder of the note holding the link. The link keeps its
/// form: relative stays relative, from the vault root stays so, and a bare name stays bare when it
/// still finds the note.
fn renamed_href(href: &str, note_dir: &str, renames: &LinkRenames) -> Option<String> {
    let LinkDestination {
        angled,
        path,
        anchor,
    } = link_destination(href)?;
    let (raw_dir, raw_file) = match path.rfind('/') {
        Some(slash) => (&path[..=slash], &path[slash + 1..]),
        None => ("", path),
    };
    let (_, ext) = split_md_ext(raw_file);
    if ext.is_empty() {
        return None;
    }
    let file = decode_link(raw_file);
    let stem = split_md_ext(&file).0;
    let dir = decode_link(raw_dir).replace('\\', "/");
    enum Form {
        Bare,
        Relative,
        Root,
    }
    let found = if dir.is_empty() {
        renames
            .by_path(&join_ref(note_dir, stem))
            .map(|rename| (rename, Form::Relative))
            .or_else(|| {
                // A bare name from another folder finds the note by its unique file name.
                renames
                    .list
                    .iter()
                    .find(|rename| {
                        let (_, old_stem) = split_ref(&rename.old_ref);
                        rename.file_rules
                            && old_stem.to_lowercase() == stem.to_lowercase()
                            && old_stem != split_ref(&rename.new_ref).1
                    })
                    .map(|rename| (rename, Form::Bare))
            })
    } else {
        let relative = (!dir.starts_with('/'))
            .then(|| normalize_link_dir(&format!("{note_dir}/{dir}")))
            .flatten()
            .and_then(|resolved| renames.by_path(&join_ref(&resolved, stem)))
            .map(|rename| (rename, Form::Relative));
        relative.or_else(|| {
            normalize_link_dir(&dir)
                .and_then(|resolved| renames.by_path(&join_ref(&resolved, stem)))
                .map(|rename| (rename, Form::Root))
        })
    };
    let (rename, form) = found?;
    if rename.old_ref == rename.new_ref {
        return None;
    }
    let (old_dir, _) = split_ref(&rename.old_ref);
    let (new_dir, new_stem) = split_ref(&rename.new_ref);
    let file = encode_link_path(&format!("{new_stem}{ext}"), angled);
    let prefix = if old_dir.to_lowercase() == new_dir.to_lowercase() {
        raw_dir.to_string()
    } else {
        match form {
            Form::Bare => String::new(),
            Form::Relative => encode_link_path(&relative_link_dir(note_dir, new_dir), angled),
            Form::Root => {
                let lead = if dir.starts_with('/') { "/" } else { "" };
                let rest = if new_dir.is_empty() {
                    String::new()
                } else {
                    format!("{}/", encode_link_path(new_dir, angled))
                };
                format!("{lead}{rest}")
            }
        }
    };
    Some(wrap_destination(angled, format!("{prefix}{file}"), anchor))
}

/// A relative link in a note that moved from `old_dir` to `new_dir`, pointed from the new folder at
/// what it reached from the old one (which may have moved too). Links that did not reach an
/// existing file, managed attachments and links from the vault root are left alone.
fn relinked_href(
    href: &str,
    old_dir: &str,
    new_dir: &str,
    renames: &LinkRenames,
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let LinkDestination {
        angled,
        path,
        anchor,
    } = link_destination(href)?;
    let decoded = decode_link(path).replace('\\', "/");
    if decoded.starts_with('/') {
        return None;
    }
    // Written from the vault root, the link still works from the new folder.
    if normalize_link_dir(&decoded).is_some_and(|root| exists(&root)) {
        return None;
    }
    let target = normalize_link_dir(&format!("{old_dir}/{decoded}"))?;
    let (base, ext) = split_md_ext(&target);
    let target = match renames.by_path(base) {
        Some(rename) if !ext.is_empty() => format!("{}{ext}", rename.new_ref),
        _ => target.clone(),
    };
    if !exists(&target) {
        return None;
    }
    let (target_dir, target_file) = split_ref(&target);
    let next = format!(
        "{}{}",
        encode_link_path(&relative_link_dir(new_dir, target_dir), angled),
        encode_link_path(target_file, angled)
    );
    let next = wrap_destination(angled, next, anchor);
    (next != href).then_some(next)
}

/// Byte ranges of `text` outside fenced code blocks and inline code, where links are links.
fn link_prose_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let content = line.trim_end_matches(['\n', '\r']);
        let trimmed = content.trim_start_matches(' ');
        let opening = (content.len() - trimmed.len() <= 3)
            .then(|| trimmed.as_bytes().first().copied())
            .flatten()
            .filter(|c| *c == b'`' || *c == b'~')
            .map(|c| (c, trimmed.bytes().take_while(|b| *b == c).count()))
            .filter(|(_, run)| *run >= 3);
        if let Some((char, length)) = fence {
            if let Some((c, run)) = opening {
                if c == char && run >= length && trimmed[run..].trim().is_empty() {
                    fence = None;
                }
            }
            continue;
        }
        if let Some((c, run)) = opening {
            if !(c == b'`' && trimmed[run..].contains('`')) {
                fence = Some((c, run));
                continue;
            }
        }
        let bytes = line.as_bytes();
        let mut from = start;
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'`' {
                i += 1;
                continue;
            }
            let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
            let mut j = i + run;
            let mut close = None;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let other = bytes[j..].iter().take_while(|b| **b == b'`').count();
                    if other == run {
                        close = Some(j + other);
                        break;
                    }
                    j += other;
                } else {
                    j += 1;
                }
            }
            match close {
                Some(end) => {
                    ranges.push((from, start + i));
                    from = start + end;
                    i = end;
                }
                None => i += run,
            }
        }
        ranges.push((from, offset));
    }
    ranges
}

fn wiki_link_pattern() -> &'static regex::Regex {
    static PATTERN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| regex::Regex::new(r"\[\[([^\[\]\n]+?)\]\]").unwrap())
}

fn markdown_link_pattern() -> &'static regex::Regex {
    static PATTERN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| {
        regex::Regex::new(
            r"\[([^\[\]\n]*)\]\((<[^<>\n]*>|(?:[^\s()<>]|\([^\s()<>]*\))+)([^)\n]*)\)",
        )
        .unwrap()
    })
}

/// Where a note's own relative Markdown links are fixed after the note itself moved.
pub(crate) struct MovedFrom<'a> {
    pub old_dir: &'a str,
    pub exists: &'a dyn Fn(&str) -> bool,
}

/// `text` with its links to renamed or moved notes brought in line. A note that moved itself
/// passes `moved`, so its relative Markdown links are pointed from its new folder.
pub(crate) fn rewrite_renamed_links(
    text: &str,
    renames: &LinkRenames,
    note_dir: &str,
    moved: Option<&MovedFrom>,
) -> String {
    let mut changes: Vec<(usize, usize, String)> = Vec::new();
    for (from, to) in link_prose_ranges(text) {
        let prose = &text[from..to];
        for found in wiki_link_pattern().captures_iter(prose) {
            let whole = found.get(0).unwrap();
            let inner = &found[1];
            // In a table cell the alias separator is written `\|`, since a bare `|` ends the cell.
            let (reference, separator, display) = match inner.find('|') {
                Some(bar) if bar > 0 && inner.as_bytes()[bar - 1] == b'\\' => {
                    (&inner[..bar - 1], "\\|", Some(&inner[bar + 1..]))
                }
                Some(bar) => (&inner[..bar], "|", Some(&inner[bar + 1..])),
                None => (inner, "|", None),
            };
            let Some((next, display)) = renamed_wiki_link(reference, display, renames) else {
                continue;
            };
            let insert = match display {
                Some(display) => format!("[[{next}{separator}{display}]]"),
                None => format!("[[{next}]]"),
            };
            if insert != whole.as_str() {
                changes.push((from + whole.start(), from + whole.end(), insert));
            }
        }
        for found in markdown_link_pattern().captures_iter(prose) {
            let whole = found.get(0).unwrap();
            let (href, label) = match moved {
                Some(moved) => (
                    relinked_href(&found[2], moved.old_dir, note_dir, renames, moved.exists),
                    &found[1],
                ),
                None => {
                    let href = renamed_href(&found[2], note_dir, renames);
                    // Link text that was the old title follows the new one.
                    let label = renames
                        .list
                        .iter()
                        .find(|rename| {
                            rename.old_title == found[1] && rename.old_title != rename.new_title
                        })
                        .filter(|_| href.is_some())
                        .map_or(&found[1], |rename| rename.new_title.as_str());
                    (href, label)
                }
            };
            let Some(href) = href else {
                continue;
            };
            let insert = format!("[{label}]({href}{})", &found[3]);
            if insert != whole.as_str() {
                changes.push((from + whole.start(), from + whole.end(), insert));
            }
        }
    }
    if changes.is_empty() {
        return text.to_string();
    }
    changes.sort_by_key(|change| change.0);
    let mut result = String::with_capacity(text.len());
    let mut at = 0;
    for (start, end, insert) in changes {
        if start < at {
            continue;
        }
        result.push_str(&text[at..start]);
        result.push_str(&insert);
        at = end;
    }
    result.push_str(&text[at..]);
    result
}

// ---- root-scoped driver (replaces Helix's vault-scoped one) ----

fn root_notes(root: &Path) -> impl Iterator<Item = walkdir::DirEntry> {
    WalkDir::new(root.to_path_buf())
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !is_hidden(e.path()))
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().is_file() && e.path().extension().and_then(|ext| ext.to_str()) == Some("md")
        })
}

/// Root-relative path with forward slashes and without `.md`.
fn root_ref(root: &Path, path: &Path) -> String {
    let rel = path
        .strip_prefix(root)
        .map(|r| r.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string_lossy().into_owned())
        .replace('\\', "/");
    split_md_ext(&rel).0.to_string()
}

/// How many notes under the root have each file name, ignoring capitals.
fn note_name_counts(root: &Path) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for entry in root_notes(root) {
        if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
            *counts.entry(stem.to_lowercase()).or_insert(0) += 1;
        }
    }
    counts
}

/// Rewrite the links in every note under the root after notes were renamed or moved. `moved` lists
/// notes that changed folder (new path, old root-relative folder); their own relative links are
/// fixed too. Code blocks and inline code are left as written.
fn rewrite_links_in_root(
    root: &Path,
    renames: Vec<LinkRename>,
    moved: &[(PathBuf, String)],
) -> LinkRewrite {
    let renames = LinkRenames::new(renames);
    let exists = |rel: &str| root.join(rel).is_file();
    let mut notes = Vec::new();
    for entry in root_notes(root) {
        let path = entry.path();
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let note_dir = split_ref(&root_ref(root, path)).0.to_string();
        let moved_from = moved
            .iter()
            .find(|(moved_path, _)| moved_path == path)
            .map(|(_, old_dir)| MovedFrom {
                old_dir,
                exists: &exists,
            });
        let result = rewrite_renamed_links(&content, &renames, &note_dir, moved_from.as_ref());

        if result != content {
            // Replace in one step: a plain write truncates first, so a crash or a full disk
            // could leave a note that merely links to the renamed one empty.
            if replace_file_atomically(path, result.as_bytes()).is_ok() {
                notes.push(RewrittenNote {
                    path: path.to_string_lossy().into_owned(),
                    old_raw: content,
                    new_raw: result,
                });
            }
        }
    }
    LinkRewrite {
        renames: renames.list,
        notes,
    }
}

/// Update links after items changed folder or name: `moves` pairs each moved note's old path with
/// its new one. Titles do not change, so only links written with a path follow.
fn update_links_after_moves(root: &Path, moves: &[(PathBuf, PathBuf)]) -> LinkRewrite {
    let counts = note_name_counts(root);
    let mut renames = Vec::new();
    let mut moved = Vec::new();
    for (old_path, new_path) in moves {
        let old_ref = root_ref(root, old_path);
        let new_ref = root_ref(root, new_path);
        let stem = split_ref(&new_ref).1.to_lowercase();
        let title = split_ref(&new_ref).1.to_string();
        moved.push((new_path.clone(), split_ref(&old_ref).0.to_string()));
        renames.push(LinkRename {
            file_rules: counts.get(&stem).copied().unwrap_or(0) == 1,
            old_ref,
            new_ref,
            old_title: title.clone(),
            new_title: title,
            title_rules: false,
        });
    }
    rewrite_links_in_root(root, renames, &moved)
}

/// Every note under `new_dir` with the path it had under `old_dir`.
fn notes_moved_with_dir(old_dir: &Path, new_dir: &Path) -> Vec<(PathBuf, PathBuf)> {
    WalkDir::new(new_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().is_file() && e.path().extension().and_then(|ext| ext.to_str()) == Some("md")
        })
        .filter_map(|e| {
            let suffix = e.path().strip_prefix(new_dir).ok()?;
            Some((old_dir.join(suffix), e.path().to_path_buf()))
        })
        .collect()
}

/// Notes affected by moving `src` to `dest` (already moved on disk).
fn moved_notes(src: &Path, dest: &Path) -> Vec<(PathBuf, PathBuf)> {
    if dest.is_dir() {
        notes_moved_with_dir(src, dest)
    } else if dest.extension().and_then(|e| e.to_str()) == Some("md") {
        vec![(src.to_path_buf(), dest.to_path_buf())]
    } else {
        Vec::new()
    }
}

// ---- public operations ----

#[derive(Clone, Debug, serde::Serialize)]
pub struct OpResult {
    /// New absolute path of the item.
    pub path: String,
    pub links: LinkRewrite,
}

/// Rename a file or folder in place; links to every `.md` under it are rewritten across `root`.
pub fn rename_path(root: &Path, path: &Path, new_name: &str) -> Result<OpResult, String> {
    let src = inside_root(root, path, false)?;
    let dest = src
        .parent()
        .ok_or("Item has no parent")?
        .join(safe_child_name(new_name)?);
    relocate(root, &src, &dest)
}

/// Move a file or folder into an existing folder under `root`.
pub fn move_path(root: &Path, path: &Path, dest_dir: &Path) -> Result<OpResult, String> {
    let src = inside_root(root, path, false)?;
    let dir = inside_root(root, dest_dir, true)?;
    if !dir.is_dir() {
        return Err("Destination is not a folder".to_string());
    }
    if dir.starts_with(&src) {
        return Err("Cannot move a folder into itself or its descendants".to_string());
    }
    let name = src.file_name().ok_or("Item has no name")?;
    relocate(root, &src, &dir.join(name))
}

fn relocate(root: &Path, src: &Path, dest: &Path) -> Result<OpResult, String> {
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    move_without_replacing(src, dest)?;
    let links = if dest == src {
        LinkRewrite::default()
    } else {
        update_links_after_moves(&root, &moved_notes(src, dest))
    };
    Ok(OpResult {
        path: dest.to_string_lossy().into_owned(),
        links,
    })
}

/// Create a folder (and missing parents) under `root`. Errors if it already exists.
pub fn make_dir(root: &Path, path: &Path) -> Result<String, String> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Path must not contain `..`".to_string());
    }
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    // The target does not exist yet: validate its first existing ancestor.
    let mut ancestor = path;
    while !ancestor.exists() {
        ancestor = ancestor.parent().ok_or("Path has no existing ancestor")?;
    }
    inside_root(root, ancestor, true)?;
    fs::create_dir_all(path).map_err(|e| format!("Unable to create {}: {e}", path.display()))?;
    Ok(path.to_string_lossy().into_owned())
}

/// "Delete": move into `<root>/.flownoter-trash/<token>_<name>`. Never hard-deletes.
/// Links pointing at trashed notes are left as written (they are now dangling, which is the truth).
pub fn trash_path(root: &Path, path: &Path) -> Result<String, String> {
    let src = inside_root(root, path, false)?;
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let trash = root.join(TRASH_DIR);
    if src.starts_with(&trash) {
        return Err("Item is already in the trash".to_string());
    }
    fs::create_dir_all(&trash).map_err(|e| e.to_string())?;
    let name = src.file_name().ok_or("Item has no name")?.to_string_lossy();
    let dest = trash.join(format!("{}_{name}", unique_token()));
    move_without_replacing(&src, &dest)?;
    Ok(dest.to_string_lossy().into_owned())
}
