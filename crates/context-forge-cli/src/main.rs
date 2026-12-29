use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use clap::{Parser, Subcommand, ValueEnum};

use context_forge_core::exporter::{build_export_artifact, save_artifact_atomic};
use context_forge_core::model::{ExportConfig, ExportFormat, ScanOptions, TokenizerMode};
use context_forge_core::scanner::scan_workspace;

#[derive(Parser)]
#[command(
    name = "context-forge-cli",
    version,
    about = "Offline codebase context bundler powered by context-forge-core"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a local directory and print summary statistics as JSON.
    Scan {
        /// Path to the local workspace directory.
        path: PathBuf,
    },
    /// Export selected eligible files to Markdown, XML, JSON, or plain text.
    Export {
        /// Path to the local workspace directory.
        path: PathBuf,
        #[arg(long, value_enum, default_value_t = CliFormat::Markdown)]
        format: CliFormat,
        #[arg(long, value_enum, default_value_t = CliTokenizer::Heuristic)]
        tokenizer: CliTokenizer,
        #[arg(long, default_value_t = 32_000)]
        budget: usize,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long, default_value_t = false)]
        overwrite: bool,
        #[arg(long)]
        task: Option<String>,
        #[arg(long = "include")]
        include_paths: Vec<String>,
    },
}

#[derive(Clone, ValueEnum)]
enum CliFormat {
    Markdown,
    Xml,
    Json,
    Text,
}

#[derive(Clone, ValueEnum)]
enum CliTokenizer {
    Heuristic,
    Cl100k,
    O200k,
}

fn main() {
    let cli = Cli::parse();
    let res = match cli.command {
        Commands::Scan { path } => run_scan(path),
        Commands::Export {
            path,
            format,
            tokenizer,
            budget,
            output,
            overwrite,
            task,
            include_paths,
        } => run_export(
            path,
            format,
            tokenizer,
            budget,
            output,
            overwrite,
            task,
            include_paths,
        ),
    };

    if let Err(err) = res {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run_scan(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let report = scan_workspace(
        &path,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_export(
    path: PathBuf,
    format: CliFormat,
    tokenizer: CliTokenizer,
    budget: usize,
    output: Option<PathBuf>,
    overwrite: bool,
    task: Option<String>,
    include_paths: Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = scan_workspace(
        &path,
        &ScanOptions::default(),
        &AtomicBool::new(false),
        |_| {},
    )?;
    let selected: Vec<String> = if include_paths.is_empty() {
        report.files.iter().map(|f| f.rel_path.clone()).collect()
    } else {
        include_paths
    };

    let cfg = ExportConfig {
        format: match format {
            CliFormat::Markdown => ExportFormat::Markdown,
            CliFormat::Xml => ExportFormat::Xml,
            CliFormat::Json => ExportFormat::Json,
            CliFormat::Text => ExportFormat::PlainText,
        },
        tokenizer: match tokenizer {
            CliTokenizer::Heuristic => TokenizerMode::HeuristicCharsDiv4,
            CliTokenizer::Cl100k => TokenizerMode::Cl100kBase,
            CliTokenizer::O200k => TokenizerMode::O200kBase,
        },
        budget_tokens: budget,
        task_instruction: task.unwrap_or_default(),
        ..ExportConfig::default()
    };

    let artifact = build_export_artifact(&path, &report, &selected, &cfg)?;
    if let Some(out_path) = output {
        let bytes = save_artifact_atomic(&out_path, &artifact.content, overwrite)?;
        eprintln!(
            "Saved {} ({} bytes, ~{} est. tokens, {} redaction group(s))",
            out_path.display(),
            bytes,
            artifact.budget.estimated_tokens,
            artifact.redaction_findings.len()
        );
    } else {
        print!("{}", artifact.content);
    }
    Ok(())
}
