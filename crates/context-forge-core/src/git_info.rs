use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use crate::error::{ForgeError, ForgeResult};
use crate::model::{GitFileStatus, GitSummary};
use crate::security::resolve_within_root;

/// Detect if `canonical_root` is inside a Git repository without executing any shell or hooks.
pub fn is_git_repository(canonical_root: &Path) -> bool {
    canonical_root.join(".git").exists()
}

/// Run a strictly read-only `git` command with hooks/fsmonitor/optional-locks disabled.
/// Never invokes a shell; passes arguments directly as an array.
fn run_readonly_git(canonical_root: &Path, args: &[&str]) -> ForgeResult<String> {
    if !is_git_repository(canonical_root) {
        return Err(ForgeError::GitUnavailable(
            "No .git directory or file found in selected root".to_string(),
        ));
    }

    let mut cmd = Command::new("git");
    cmd.current_dir(canonical_root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=",
            "-c",
            "safe.directory=*",
            "--no-optional-locks",
        ])
        .args(args);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| ForgeError::GitUnavailable(format!("Failed to invoke git: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(ForgeError::GitUnavailable(format!(
            "git exited with status {}: {stderr}",
            output.status
        )));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn inspect_git_status(canonical_root: &Path) -> (GitSummary, HashMap<String, GitFileStatus>) {
    let mut file_statuses = HashMap::new();
    if !is_git_repository(canonical_root) {
        return (
            GitSummary {
                is_git_repo: false,
                branch: None,
                head_short: None,
                changed_count: 0,
                staged_count: 0,
                unstaged_count: 0,
                untracked_count: 0,
                warning: None,
            },
            file_statuses,
        );
    }

    let branch = run_readonly_git(canonical_root, &["rev-parse", "--abbrev-ref", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let head_short = run_readonly_git(canonical_root, &["rev-parse", "--short", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut staged_count = 0usize;
    let mut unstaged_count = 0usize;
    let mut untracked_count = 0usize;
    let mut warning = None;

    match run_readonly_git(
        canonical_root,
        &["status", "--porcelain=v1", "-uall", "--no-renames"],
    ) {
        Ok(stdout) => {
            for line in stdout.lines() {
                if line.len() < 4 {
                    continue;
                }
                let bytes = line.as_bytes();
                let x = bytes[0] as char;
                let y = bytes[1] as char;
                let raw_path = line[3..].trim().trim_matches('"');
                let rel_path = raw_path.replace('\\', "/");

                let status = if x == '?' && y == '?' {
                    untracked_count += 1;
                    GitFileStatus::Untracked
                } else if x != ' ' && y != ' ' {
                    staged_count += 1;
                    unstaged_count += 1;
                    GitFileStatus::StagedAndModified
                } else if x != ' ' {
                    staged_count += 1;
                    match x {
                        'A' => GitFileStatus::Added,
                        'D' => GitFileStatus::Deleted,
                        'R' => GitFileStatus::Renamed,
                        _ => GitFileStatus::Staged,
                    }
                } else {
                    unstaged_count += 1;
                    match y {
                        'D' => GitFileStatus::Deleted,
                        _ => GitFileStatus::Modified,
                    }
                };
                file_statuses.insert(rel_path, status);
            }
        }
        Err(e) => {
            warning = Some(format!("Git status unavailable: {e}"));
        }
    }

    let summary = GitSummary {
        is_git_repo: true,
        branch,
        head_short,
        changed_count: file_statuses.len(),
        staged_count,
        unstaged_count,
        untracked_count,
        warning,
    };
    (summary, file_statuses)
}

/// Produce a safe, read-only unified diff for the repo (or optionally one validated relative file).
pub fn get_readonly_diff(
    canonical_root: &Path,
    rel_path: Option<&str>,
    max_bytes: usize,
) -> ForgeResult<String> {
    let mut args = vec!["diff", "HEAD", "--no-color", "--no-ext-diff", "--unified=3"];
    let cleaned: String;
    if let Some(rel) = rel_path {
        // Validate path stays strictly inside workspace root before passing after `--`
        let _ = resolve_within_root(canonical_root, rel, false)?;
        cleaned = rel.replace('\\', "/");
        args.push("--");
        args.push(&cleaned);
    }

    // Fallback to unstaged diff if HEAD does not exist (brand-new repo with no commits yet)
    let raw = match run_readonly_git(canonical_root, &args) {
        Ok(out) => out,
        Err(_) => {
            let mut fallback = vec!["diff", "--no-color", "--no-ext-diff", "--unified=3"];
            if let Some(rel) = rel_path {
                fallback.push("--");
                fallback.push(rel);
            }
            run_readonly_git(canonical_root, &fallback)?
        }
    };

    if raw.len() > max_bytes {
        let mut end = max_bytes;
        while !raw.is_char_boundary(end) && end > 0 {
            end -= 1;
        }
        Ok(format!(
            "{}\n\n... [Diff truncated at {} bytes out of {} bytes total] ...\n",
            &raw[..end],
            end,
            raw.len()
        ))
    } else {
        Ok(raw)
    }
}
