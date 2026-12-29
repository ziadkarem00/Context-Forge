use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use context_forge_core::exporter::build_export_artifact;
use context_forge_core::model::{ExportConfig, ExportFormat, ScanOptions, TokenizerMode};
use context_forge_core::scanner::scan_workspace;

fn generate_synthetic_repo(root: &Path, file_count: usize, lines_per_file: usize) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join(".gitignore"), "target/\nnode_modules/\n*.log\n").unwrap();
    let body: String = (0..lines_per_file)
        .map(|i| format!("pub fn item_{i}(v: i32) -> i32 {{ v.wrapping_add({i}) }}\n"))
        .collect();
    for i in 0..file_count {
        let dir = root.join(format!("src/pkg_{:02}", i % 16));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("mod_{i:04}.rs")), &body).unwrap();
    }
    // Add a few noise entries
    let nm = root.join("node_modules/fake");
    fs::create_dir_all(&nm).unwrap();
    fs::write(nm.join("index.js"), "module.exports = 1;\n").unwrap();
    fs::write(root.join("build.log"), "ignored log\n").unwrap();
}

fn main() {
    let base = std::env::temp_dir().join("context-forge-bench");
    let _ = fs::remove_dir_all(&base);

    let scenarios = [
        ("small", 50usize, 40usize, 10usize),
        ("medium", 500usize, 50usize, 20usize),
        ("large", 2_000usize, 50usize, 25usize),
    ];

    println!(
        "| Dataset | Eligible Files | Excluded | Scan Time (ms) | Files/sec | All-Eligible Bytes | Selected Files | Selected Export Bytes | Est. Tokens (heuristic) |"
    );
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");

    for (label, count, lines, selected_take) in scenarios {
        let repo = base.join(label);
        generate_synthetic_repo(&repo, count, lines);

        let t0 = Instant::now();
        let report = scan_workspace(
            &repo,
            &ScanOptions::default(),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        let scan_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let fps = if scan_ms > 0.0 {
            (report.stats.eligible_file_count + report.stats.excluded_count) as f64
                / (scan_ms / 1000.0)
        } else {
            0.0
        };

        let selected: Vec<String> = report
            .files
            .iter()
            .take(selected_take)
            .map(|f| f.rel_path.clone())
            .collect();
        let cfg = ExportConfig {
            format: ExportFormat::Markdown,
            tokenizer: TokenizerMode::HeuristicCharsDiv4,
            ..ExportConfig::default()
        };
        let art = build_export_artifact(&repo, &report, &selected, &cfg).unwrap();

        println!(
            "| {} | {} | {} | {:.1} | {:.0} | {} | {} | {} | {} |",
            label,
            report.stats.eligible_file_count,
            report.stats.excluded_count,
            scan_ms,
            fps,
            report.stats.eligible_total_bytes,
            selected.len(),
            art.budget.total_bytes,
            art.budget.estimated_tokens,
        );
    }

    let _ = fs::remove_dir_all(&base);
}
