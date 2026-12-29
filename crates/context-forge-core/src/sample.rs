use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{ForgeError, ForgeResult};

/// Create a completely synthetic sample repository (`atlas-notes`) for onboarding, demos, and testing.
/// Contains zero personal files or real secrets.
pub fn create_sample_repository(base_dir: &Path) -> ForgeResult<PathBuf> {
    let root = base_dir.join("atlas-notes-sample");
    if root.exists() {
        let _ = fs::remove_dir_all(&root);
    }
    fs::create_dir_all(&root).map_err(|e| ForgeError::io(root.display().to_string(), e))?;

    let write = |rel: &str, content: &str| -> ForgeResult<()> {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| ForgeError::io(parent.display().to_string(), e))?;
        }
        fs::write(&p, content).map_err(|e| ForgeError::io(p.display().to_string(), e))
    };

    write(
        ".gitignore",
        "*.log\n!logs/important.log\ntarget/\nnode_modules/\n.env\n",
    )?;

    write(
        "Cargo.toml",
        r#"[package]
name = "atlas-notes"
version = "0.2.0"
edition = "2024"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
"#,
    )?;

    write(
        "README.md",
        "# Atlas Notes (Synthetic Sample Repository)\n\nA small offline note-indexing engine used to demonstrate **Context Forge**.\n\n## Example Markdown Fence Inside Code\n\n```rust\nfn hello() {\n    println!(\"hello from nested fence\");\n}\n```\n\nNotice how Context Forge automatically picks a longer outer fence (```` ```` ````) so Markdown stays valid.\n",
    )?;

    write(
        "src/main.rs",
        r##"mod index;
mod model;
mod parser;

fn main() {
    let note = parser::parse_note("# Roadmap\n\nShip offline search v1.\n#rust #desktop");
    let mut store = index::NoteIndex::new();
    store.insert(note);
    println!("Indexed {} note(s)", store.len());
}
"##,
    )?;

    write(
        "src/model.rs",
        r#"use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
}
"#,
    )?;

    write(
        "src/parser.rs",
        r#"use crate::model::Note;

/// Parse a markdown note and extract inline `#hashtags`.
pub fn parse_note(raw: &str) -> Note {
    let mut lines = raw.lines();
    let title = lines
        .next()
        .unwrap_or("Untitled")
        .trim_start_matches('#')
        .trim()
        .to_string();
    let body = raw.to_string();
    let tags = raw
        .split_whitespace()
        .filter(|w| w.starts_with('#') && w.len() > 1)
        .map(|w| w.trim_start_matches('#').to_lowercase())
        .collect();

    Note {
        id: format!("note-{}", title.len()),
        title,
        body,
        tags,
    }
}
"#,
    )?;

    write(
        "src/index.rs",
        r#"use std::collections::BTreeMap;
use crate::model::Note;

#[derive(Default)]
pub struct NoteIndex {
    items: BTreeMap<String, Note>,
}

impl NoteIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, note: Note) {
        self.items.insert(note.id.clone(), note);
    }

    pub fn search(&self, query: &str) -> Vec<&Note> {
        let q = query.to_lowercase();
        self.items
            .values()
            .filter(|n| n.title.to_lowercase().contains(&q) || n.body.to_lowercase().contains(&q))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
}
"#,
    )?;

    write(
        "tests/parser_test.rs",
        r##"#[test]
fn parses_title_and_tags() {
    let sample = "# Sprint Notes\nCheck budget #rust #local";
    assert!(sample.contains("Sprint Notes"));
    assert!(sample.contains("#rust"));
}
"##,
    )?;

    write(
        "web/src/api.ts",
        r#"export interface NoteDTO {
  id: string;
  title: string;
  tags: string[];
}

// Synthetic placeholder key demonstrating automatic redaction (NOT a real secret!)
export const DEMO_CONFIG = {
  endpoint: 'http://127.0.0.1:4040/api/notes',
  apiKey: 'sk-synthetic000000000000000000000000demo',
  templateLiteral: '<note><title>XML & Escaping Test</title></note>',
};

export function formatTitle(note: NoteDTO): string {
  return `${note.title} [${note.tags.join(', ')}]`;
}
"#,
    )?;

    write(
        "scripts/export_summary.py",
        r#"def summarize_notes(notes: list[dict]) -> dict:
    """Return simple counts for a list of synthetic note records."""
    return {
        "count": len(notes),
        "titles": [n.get("title", "Untitled") for n in notes],
    }
"#,
    )?;

    write(
        "docs/architecture.md",
        "# Architecture\n\n- `src/` holds the Rust indexing engine.\n- `web/` holds the TypeScript viewer client.\n- `scripts/` holds offline helper scripts.\n",
    )?;

    write(
        "docs/notes-café.md",
        "# Unicode Filename Check\n\nThis file tests Unicode paths like `café` and UTF-8 symbols: — → ✓.\n",
    )?;

    write(
        ".env.example",
        "# Safe example template (included by default)\nATLAS_PORT=4040\nATLAS_API_KEY=your_api_key_here\n",
    )?;

    // Excluded secret fixture (synthetic)
    write(
        ".env",
        "ATLAS_API_KEY=sk-synthetic111111111111111111111111secret\nDATABASE_URL=postgres://demo:s3cretPass@localhost:5432/atlas\n",
    )?;

    // Ignored log & negated important log
    write("debug.log", "ignored log line\n")?;
    write(
        "logs/important.log",
        "kept via negation rule in .gitignore\n",
    )?;

    // Excluded dependency & minified bundle
    write("node_modules/fake-pkg/index.js", "module.exports = {};\n")?;
    write("web/dist/app.min.js", "console.log('minified');\n")?;

    // Excluded binary fixture
    let bin_path = root.join("assets/icon.bin");
    fs::create_dir_all(bin_path.parent().unwrap()).map_err(|e| ForgeError::io("assets", e))?;
    fs::write(
        &bin_path,
        [0x89u8, 0x50, 0x4E, 0x47, 0x00, 0x01, 0x02, 0x03],
    )
    .map_err(|e| ForgeError::io(bin_path.display().to_string(), e))?;

    // Best-effort local synthetic git repo with one modified file so Git features shine out of the box
    let _ = init_sample_git(&root);

    Ok(root)
}

fn init_sample_git(root: &Path) -> ForgeResult<()> {
    let run = |args: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.current_dir(root)
            .env("GIT_AUTHOR_NAME", "Atlas Sample")
            .env("GIT_AUTHOR_EMAIL", "sample@example.invalid")
            .env("GIT_COMMITTER_NAME", "Atlas Sample")
            .env("GIT_COMMITTER_EMAIL", "sample@example.invalid")
            .args(args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        cmd.output().ok()
    };

    if run(&["init", "-b", "main"]).is_none() {
        return Ok(());
    }
    run(&["add", "."]);
    run(&["commit", "-m", "Initial synthetic sample commit"]);

    // Make one clean working tree edit so "Changed Files" & read-only diff work immediately
    let index_path = root.join("src/index.rs");
    if let Ok(mut text) = fs::read_to_string(&index_path) {
        text.push_str(
            "\n    pub fn is_empty(&self) -> bool {\n        self.items.is_empty()\n    }\n",
        );
        let _ = fs::write(&index_path, text);
    }

    Ok(())
}
