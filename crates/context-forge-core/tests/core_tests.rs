use std::fs;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;

use context_forge_core::budget::{compute_budget_breakdown, plan_split_bundles};
use context_forge_core::encoding::{DecodedText, decode_bytes_safely};
use context_forge_core::exporter::{
    build_export_artifact, escape_xml, safe_markdown_fence, save_artifact_atomic,
    save_split_bundles,
};
use context_forge_core::git_info::get_readonly_diff;
use context_forge_core::model::{
    ContentMode, ExportConfig, ExportFormat, OrderingStrategy, ScanOptions, TokenizerMode,
    TruncationMode,
};
use context_forge_core::sample::create_sample_repository;
use context_forge_core::scanner::{scan_workspace, search_file_contents};
use context_forge_core::secrets::redact_text;
use context_forge_core::security::{
    resolve_within_root, sanitize_filename, validate_workspace_root,
};
use context_forge_core::settings::{load_settings_from_path, save_settings_to_path};
use context_forge_core::tokenizer::count_tokens;

fn write_file(root: &std::path::Path, rel: &str, bytes: &[u8]) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, bytes).unwrap();
}

#[test]
fn scanner_respects_nested_gitignore_and_negation() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    write_file(root, ".gitignore", b"*.log\n!keep.log\nbuild_out/\n");
    write_file(root, "sub/.gitignore", b"*.tmp\n!sub_keep.log\n");
    write_file(root, "debug.log", b"ignored");
    write_file(root, "keep.log", b"kept by root negation");
    write_file(root, "sub/other.log", b"ignored by parent");
    write_file(root, "sub/sub_keep.log", b"kept by nested negation");
    write_file(root, "sub/scratch.tmp", b"ignored by nested");
    write_file(root, "build_out/app.js", b"ignored dir");
    write_file(root, "src/main.rs", b"fn main() {}\n");

    let report = scan_workspace(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();

    let eligible: Vec<&str> = report.files.iter().map(|f| f.rel_path.as_str()).collect();
    assert!(eligible.contains(&"src/main.rs"));
    assert!(eligible.contains(&"keep.log"));
    assert!(eligible.contains(&"sub/sub_keep.log"));
    assert!(!eligible.contains(&"debug.log"));
    assert!(!eligible.contains(&"sub/other.log"));
    assert!(!eligible.contains(&"sub/scratch.tmp"));
    assert!(!eligible.contains(&"build_out/app.js"));

    // Verify exclusion reasons are recorded
    let ex_map: std::collections::HashMap<_, _> = report
        .excluded
        .iter()
        .map(|e| (e.rel_path.as_str(), e.exclusion.as_ref().unwrap()))
        .collect();
    assert!(
        ex_map["debug.log"]
            .rule_source
            .as_deref()
            .unwrap()
            .contains(".gitignore")
    );
    assert!(
        ex_map["sub/scratch.tmp"]
            .rule_source
            .as_deref()
            .unwrap()
            .contains("sub/.gitignore")
    );
}

#[test]
fn scanner_handles_unicode_empty_binary_and_utf16() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    write_file(root, "empty.txt", b"");
    write_file(root, "docs/café-notes.md", "héllo wörld ✓\n".as_bytes());
    write_file(root, "raw.dat", &[0x89, 0x50, 0x4E, 0x47, 0x00, 0x01, 0x02]);
    // UTF-16 LE BOM + "hi"
    write_file(root, "utf16.txt", &[0xFF, 0xFE, b'h', 0x00, b'i', 0x00]);
    // UTF-32 LE BOM (unsupported)
    write_file(root, "utf32.txt", &[0xFF, 0xFE, 0x00, 0x00, b'a', 0, 0, 0]);
    // Synthetic secret file excluded by default
    write_file(
        root,
        ".env",
        b"API_KEY=sk-synthetic12345678901234567890123456\n",
    );
    write_file(root, ".env.example", b"API_KEY=your_api_key_here\n");

    let report = scan_workspace(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let eligible: Vec<&str> = report.files.iter().map(|f| f.rel_path.as_str()).collect();
    assert!(eligible.contains(&"empty.txt"));
    assert!(eligible.contains(&"docs/café-notes.md"));
    assert!(eligible.contains(&"utf16.txt"));
    assert!(eligible.contains(&".env.example"));
    assert!(!eligible.contains(&"raw.dat"));
    assert!(!eligible.contains(&"utf32.txt"));
    assert!(!eligible.contains(&".env"));

    assert!(matches!(
        decode_bytes_safely(&[0xFF, 0xFE, b'h', 0x00, b'i', 0x00]),
        DecodedText::Text { encoding, .. } if encoding == "utf-16le"
    ));
}

#[test]
fn root_boundary_rejects_traversal_and_absolute_paths() {
    let tmp = TempDir::new().unwrap();
    let canonical = validate_workspace_root(tmp.path()).unwrap();
    write_file(tmp.path(), "ok.txt", b"hello");

    assert!(resolve_within_root(&canonical, "ok.txt", false).is_ok());
    assert!(resolve_within_root(&canonical, "../outside.txt", false).is_err());
    assert!(resolve_within_root(&canonical, "sub/../../outside.txt", false).is_err());
    assert!(resolve_within_root(&canonical, "/etc/passwd", false).is_err());
    assert!(resolve_within_root(&canonical, r"C:\Windows\System32\cmd.exe", false).is_err());
    assert!(resolve_within_root(&canonical, "ok.txt\0.png", false).is_err());
    assert_eq!(
        sanitize_filename(r"my:repo/name*?", "fallback"),
        "my_repo_name__"
    );
}

#[test]
fn redaction_catches_synthetic_secrets_and_skips_placeholders() {
    let sample = concat!(
        "const aws = \"AKIAIOSFODNN7EXAMPLE\";\n",
        "const gh = \"ghp_0123456789abcdef0123456789abcdef0123\";\n",
        "const openai = \"sk-synthetic000000000000000000000000demo\";\n",
        "const safePlaceholder = \"your_api_key_here\";\n",
        "const api_key = \"REPLACE_ME_EXAMPLE_VALUE\";\n",
        "const db = \"postgres://user:superSecret99@db.local:5432/app\";\n",
    );

    let (redacted, findings) = redact_text("src/config.ts", sample);
    assert!(!redacted.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(!redacted.contains("ghp_0123456789abcdef0123456789abcdef0123"));
    assert!(!redacted.contains("sk-synthetic000000000000000000000000demo"));
    assert!(!redacted.contains("superSecret99"));
    assert!(redacted.contains("[REDACTED:AWS_ACCESS_KEY]"));
    assert!(redacted.contains("[REDACTED:GITHUB_TOKEN]"));
    assert!(redacted.contains("[REDACTED:API_KEY]"));
    assert!(redacted.contains("[REDACTED:CONNECTION_SECRET]"));
    assert!(redacted.contains("your_api_key_here"));
    assert!(redacted.contains("REPLACE_ME_EXAMPLE_VALUE"));
    assert!(findings.len() >= 4);

    // Ensure no finding ever contains the original raw secret
    let findings_json = serde_json::to_string(&findings).unwrap();
    assert!(!findings_json.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(!findings_json.contains("superSecret99"));
}

#[test]
fn export_formats_escaping_determinism_and_truncation() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    write_file(
        root,
        "README.md",
        b"# Title\n```rust\nfn x() {}\n```\n````\nnested\n````\n",
    );
    write_file(
        root,
        "src/xml_edge.txt",
        b"<tag attr=\"1\">A & B 'quote'</tag>\nconst key = \"sk-synthetic000000000000000000000000demo\";\n",
    );
    write_file(
        root,
        "src/long.txt",
        (1..=120)
            .map(|i| format!("line {i:03} content"))
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    );

    let report = scan_workspace(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let selected: Vec<String> = report.files.iter().map(|f| f.rel_path.clone()).collect();

    // Dynamic Markdown fence must exceed 4 backticks
    assert_eq!(safe_markdown_fence("````\ncode\n````"), "`````");
    assert_eq!(safe_markdown_fence("no backticks"), "```");
    assert_eq!(escape_xml("<a&\"'>"), "&lt;a&amp;&quot;&apos;&gt;");

    // Markdown determinism
    let cfg_md = ExportConfig {
        format: ExportFormat::Markdown,
        task_instruction: "Review parser safety.".into(),
        ..ExportConfig::default()
    };
    let a1 = build_export_artifact(root, &report, &selected, &cfg_md).unwrap();
    let a2 = build_export_artifact(root, &report, &selected, &cfg_md).unwrap();
    assert_eq!(a1.content, a2.content);
    assert_eq!(a1.content_sha256, a2.content_sha256);
    assert!(a1.content.contains("`````markdown"));
    assert!(a1.content.contains("[REDACTED:API_KEY]"));
    assert!(
        !a1.content
            .contains("sk-synthetic000000000000000000000000demo")
    );

    // XML validity checks
    let cfg_xml = ExportConfig {
        format: ExportFormat::Xml,
        ..ExportConfig::default()
    };
    let xml = build_export_artifact(root, &report, &selected, &cfg_xml).unwrap();
    assert!(
        xml.content
            .starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
    );
    assert!(
        xml.content
            .contains("&lt;tag attr=&quot;1&quot;&gt;A &amp; B &apos;quote&apos;&lt;/tag&gt;")
    );

    // JSON parses strictly as valid JSON with expected schema version
    let cfg_json = ExportConfig {
        format: ExportFormat::Json,
        content_mode: ContentMode::TreeAndContents,
        ..ExportConfig::default()
    };
    let json = build_export_artifact(root, &report, &selected, &cfg_json).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json.content).unwrap();
    assert_eq!(parsed["schemaVersion"], 1);
    assert_eq!(parsed["redactionEnabled"], true);
    assert_eq!(parsed["files"].as_array().unwrap().len(), 3);

    // Explicit line truncation leaves visible marker
    let cfg_trunc = ExportConfig {
        format: ExportFormat::PlainText,
        truncation_mode: TruncationMode::PerFileLines,
        max_lines_per_file: 20,
        ..ExportConfig::default()
    };
    let trunc = build_export_artifact(root, &report, &selected, &cfg_trunc).unwrap();
    assert!(trunc.content.contains("TRUNCATED: src/long.txt"));
    assert_eq!(trunc.truncations.len(), 1);
}

#[test]
fn stale_snapshot_is_detected_on_modification_and_deletion() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_file(root, "a.rs", b"fn a() { 1 }\n");
    write_file(root, "b.rs", b"fn b() { 2 }\n");

    let report = scan_workspace(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let selected = vec!["a.rs".to_string(), "b.rs".to_string()];

    // Mutate a.rs and remove b.rs after scan
    write_file(root, "a.rs", b"fn a() { 999 }\n");
    fs::remove_file(root.join("b.rs")).unwrap();

    let art = build_export_artifact(root, &report, &selected, &ExportConfig::default()).unwrap();
    assert_eq!(art.stale_changes.len(), 2);
    assert!(
        art.stale_changes
            .iter()
            .any(|c| c.rel_path == "a.rs" && c.kind == "modified")
    );
    assert!(
        art.stale_changes
            .iter()
            .any(|c| c.rel_path == "b.rs" && c.kind == "deleted")
    );
}

#[test]
fn budget_split_bundles_cover_all_files_without_duplicates() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    for i in 0..8 {
        let body = format!("// file {i}\n{}\n", "let x = 42;\n".repeat(120));
        write_file(root, &format!("src/mod_{i}.rs"), body.as_bytes());
    }

    let report = scan_workspace(
        root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let selected: Vec<String> = report.files.iter().map(|f| f.rel_path.clone()).collect();
    let cfg = ExportConfig {
        budget_tokens: 1_200,
        ordering: OrderingStrategy::Path,
        ..ExportConfig::default()
    };

    let art = build_export_artifact(root, &report, &selected, &cfg).unwrap();
    assert!(art.budget.over_budget);
    assert!(!art.recommendations.is_empty());

    let plan = plan_split_bundles(&art.ordered_files, 1_200, 120);
    assert!(plan.total_parts > 1);

    let mut covered: Vec<String> = plan
        .parts
        .iter()
        .flat_map(|p| p.file_paths.iter().cloned())
        .collect();
    covered.sort();
    let mut expected = selected.clone();
    expected.sort();
    assert_eq!(covered, expected);

    // Save split bundles to disk and check manifest
    let out_dir = tmp.path().join("split_out");
    let written = save_split_bundles(root, &report, &selected, &cfg, &out_dir, true).unwrap();
    assert_eq!(written.len(), plan.total_parts + 1);
    let manifest_text = fs::read_to_string(written.last().unwrap()).unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&manifest_text).unwrap();
    assert_eq!(manifest["totalParts"], plan.total_parts);
}

#[test]
fn offline_tiktoken_and_heuristic_token_counters_work() {
    let text = "fn main() { println!(\"Context Forge offline BPE test\"); }";
    let h = count_tokens(text, TokenizerMode::HeuristicCharsDiv4);
    let cl = count_tokens(text, TokenizerMode::Cl100kBase);
    let o2 = count_tokens(text, TokenizerMode::O200kBase);
    assert!(h > 0);
    assert!(cl > 0);
    assert!(o2 > 0);

    let b = compute_budget_breakdown(text, text.len(), cl, 1, 100, TokenizerMode::Cl100kBase);
    assert_eq!(b.overhead_bytes, 0);
    assert!(!b.is_approximate);
    assert!(!b.over_budget);
}

#[test]
fn cancel_token_aborts_scan() {
    let tmp = TempDir::new().unwrap();
    write_file(tmp.path(), "a.rs", b"fn a() {}");
    let cancel = AtomicBool::new(true);
    let res = scan_workspace(tmp.path(), &ScanOptions::default(), &cancel, |_| {});
    assert!(matches!(
        res,
        Err(context_forge_core::ForgeError::Cancelled)
    ));
}

#[test]
fn atomic_save_refuses_overwrite_unless_confirmed() {
    let tmp = TempDir::new().unwrap();
    let dest = tmp.path().join("bundle.md");
    save_artifact_atomic(&dest, "v1", false).unwrap();
    assert!(save_artifact_atomic(&dest, "v2", false).is_err());
    save_artifact_atomic(&dest, "v2", true).unwrap();
    assert_eq!(fs::read_to_string(&dest).unwrap(), "v2");
}

#[test]
fn settings_roundtrip_is_safe_and_schema_versioned() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("settings.json");
    let mut s = load_settings_from_path(&p);
    s.theme = "light".to_string();
    s.default_budget_tokens = 64_000;
    s.recent_folders = vec!["D:/example".to_string()];
    save_settings_to_path(&p, &s).unwrap();
    let loaded = load_settings_from_path(&p);
    assert_eq!(loaded.theme, "light");
    assert_eq!(loaded.default_budget_tokens, 64_000);
    assert_eq!(loaded.schema_version, 1);
}

#[test]
fn sample_repo_git_status_diff_and_content_search() {
    let tmp = TempDir::new().unwrap();
    let sample_root = create_sample_repository(tmp.path()).unwrap();
    let report = scan_workspace(
        &sample_root,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();

    assert!(report.files.len() >= 10);
    assert!(report.excluded.iter().any(|e| e.rel_path == ".env"));
    assert!(
        report
            .excluded
            .iter()
            .any(|e| e.rel_path == "assets/icon.bin")
    );
    assert!(
        report
            .files
            .iter()
            .any(|f| f.rel_path == "logs/important.log")
    );
    assert!(!report.files.iter().any(|f| f.rel_path == "debug.log"));

    if Command::new("git").arg("--version").output().is_ok() {
        assert!(report.git.is_git_repo);
        let diff = get_readonly_diff(&sample_root, None, 32_768).unwrap();
        assert!(diff.contains("is_empty"));
    }

    let paths: Vec<String> = report.files.iter().map(|f| f.rel_path.clone()).collect();
    let search = search_file_contents(
        &sample_root,
        &paths,
        "parse_note",
        50,
        100,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(!search.matches.is_empty());
}
