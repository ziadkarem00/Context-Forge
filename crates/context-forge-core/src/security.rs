use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::{ForgeError, ForgeResult};

/// Validate and canonicalize the user-selected workspace root.
/// Strips Windows verbatim prefix (`\\?\`) for clean display while keeping exact path safety checks.
pub fn validate_workspace_root(raw_root: &Path) -> ForgeResult<PathBuf> {
    if raw_root.as_os_str().is_empty() {
        return Err(ForgeError::InvalidRoot("Path is empty".into()));
    }
    let meta = fs::symlink_metadata(raw_root)
        .map_err(|e| ForgeError::InvalidRoot(format!("Cannot inspect folder: {e}")))?;
    if !meta.is_dir() {
        return Err(ForgeError::InvalidRoot(
            "Selected path is not a directory".into(),
        ));
    }
    let canonical = fs::canonicalize(raw_root)
        .map_err(|e| ForgeError::InvalidRoot(format!("Cannot canonicalize folder: {e}")))?;
    Ok(canonical)
}

/// Returns true if the given path entry is a symlink, Windows junction, or reparse point.
pub fn is_symlink_or_reparse(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

/// Strictly validate a relative path string from untrusted UI/CLI input and resolve it inside `canonical_root`.
/// Rejects absolute paths, drive prefixes, `..` traversal, NUL bytes, and symlinks/reparse points along the way.
pub fn resolve_within_root(
    canonical_root: &Path,
    rel_path: &str,
    allow_symlinks: bool,
) -> ForgeResult<PathBuf> {
    if rel_path.contains('\0') || rel_path.is_empty() {
        return Err(ForgeError::BoundaryViolation(
            "Empty or NUL-containing relative path".into(),
        ));
    }
    // Reject obvious Windows drive letters or leading slashes regardless of OS.
    if rel_path.starts_with('/')
        || rel_path.starts_with('\\')
        || (rel_path.len() >= 2 && rel_path.as_bytes()[1] == b':')
    {
        return Err(ForgeError::BoundaryViolation(format!(
            "Absolute path not allowed: {rel_path}"
        )));
    }

    let mut current = canonical_root.to_path_buf();
    for segment in rel_path.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err(ForgeError::BoundaryViolation(format!(
                "Parent traversal not allowed: {rel_path}"
            )));
        }
        let seg_path = Path::new(segment);
        for comp in seg_path.components() {
            match comp {
                Component::Normal(_) => {}
                _ => {
                    return Err(ForgeError::BoundaryViolation(format!(
                        "Invalid path component in: {rel_path}"
                    )));
                }
            }
        }
        current.push(segment);
        if !allow_symlinks && current.exists() && is_symlink_or_reparse(&current) {
            return Err(ForgeError::BoundaryViolation(format!(
                "Symlink/reparse point blocked: {rel_path}"
            )));
        }
    }

    let canonical_target =
        fs::canonicalize(&current).map_err(|e| ForgeError::io(rel_path.to_string(), e))?;

    if !is_path_inside_root(&canonical_target, canonical_root) {
        return Err(ForgeError::BoundaryViolation(format!(
            "Resolved path escapes workspace root: {rel_path}"
        )));
    }

    Ok(canonical_target)
}

/// Check whether `canonical_target` is strictly inside or equal to `canonical_root`.
pub fn is_path_inside_root(canonical_target: &Path, canonical_root: &Path) -> bool {
    let target = strip_verbatim(canonical_target);
    let root = strip_verbatim(canonical_root);
    #[cfg(windows)]
    {
        let t = target.to_string_lossy().to_lowercase();
        let r = root.to_string_lossy().to_lowercase();
        if t == r {
            return true;
        }
        let r_sep = if r.ends_with('\\') {
            r
        } else {
            format!("{r}\\")
        };
        t.starts_with(&r_sep)
    }
    #[cfg(not(windows))]
    {
        target.starts_with(&root)
    }
}

/// Normalize a path relative to `root` into POSIX forward-slash format.
pub fn to_relative_posix(root: &Path, path: &Path) -> Option<String> {
    let stripped = path.strip_prefix(root).ok()?;
    let mut parts = Vec::new();
    for comp in stripped.components() {
        if let Component::Normal(s) = comp {
            parts.push(s.to_string_lossy().into_owned());
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Strip Windows extended-length prefix (`\\?\`) for clean user display.
pub fn display_clean_path(path: &Path) -> String {
    strip_verbatim(path).to_string_lossy().into_owned()
}

fn strip_verbatim(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let s = path.to_string_lossy();
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path.to_path_buf()
}

/// Sanitize a suggested export filename so it contains no path separators or Windows reserved chars.
pub fn sanitize_filename(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}
