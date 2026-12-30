<p align="center">
  <img src="assets/logo.svg" alt="Context Forge Logo" width="88" height="88" />
</p>

<h1 align="center">Context Forge</h1>

<p align="center">
  <strong>Offline, Rust-powered desktop app that turns local codebases into safe, budgeted, AI-ready context bundles.</strong>
</p>

<p align="center">
  <a href="https://github.com/ziadkarem00/Context-Forge/releases/latest">
    <img src="https://img.shields.io/badge/Download-Windows%20x64%20(v0.1.0)-D9822B?style=for-the-badge&logo=windows&logoColor=white" alt="Download Windows x64" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-3EA67A?style=for-the-badge" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/100%25-Offline-272D36?style=for-the-badge" alt="100% Offline" />
  <img src="https://img.shields.io/badge/Core-Rust%20%2B%20Tauri%202-272D36?style=for-the-badge" alt="Rust + Tauri 2" />
</p>

<p align="center">
  <a href="https://github.com/ziadkarem00/Context-Forge/releases/latest"><strong>Releases &amp; Installer Download →</strong></a>
  &nbsp;·&nbsp;
  <a href="#key-features">Features</a>
  &nbsp;·&nbsp;
  <a href="#screenshots">Screenshots</a>
  &nbsp;·&nbsp;
  <a href="#benchmarks-real-measurements">Benchmarks</a>
  &nbsp;·&nbsp;
  <a href="#build-from-source">Build from Source</a>
</p>

---

<p align="center">
  <img src="docs/screenshots/context-forge-workspace.png" alt="Context Forge Workspace — live export preview, budget meter, Git status, and secret redaction" width="960" />
</p>

## Download & Install (Windows x64)

Go to the [**Latest Release**](https://github.com/ziadkarem00/Context-Forge/releases/latest) in the **Releases** sidebar on the right:

- **`Context Forge_0.1.0_x64-setup.exe`** *(4.4 MiB, recommended)* — Windows x64 NSIS installer (current user, no admin rights required).
- **`context-forge.exe`** *(16.9 MiB)* — Standalone desktop executable (requires Microsoft Edge WebView2 Runtime, pre-installed on Windows 11 and modern Windows 10).
- **`context-forge-cli.exe`** *(8.3 MiB)* — Optional command-line utility sharing `context-forge-core` (no WebView2 needed).
- **`SHA256SUMS.txt`** — SHA-256 verification checksums for all release binaries.

> **Unsigned build notice**: v0.1.0 binaries are not code-signed. Windows SmartScreen may show an "Unknown publisher" warning on first launch. Verify SHA-256 checksums against `SHA256SUMS.txt` before running.

---

## What & Why

**Context Forge** is the developer counterpart to **MD Forge**. Instead of pasting an entire repository into Claude, Gemini, ChatGPT, or a local model — risking leaked secrets, noisy build artifacts, and wasted context — Context Forge lets you:

1. **Choose** a local repository folder (or try the built-in synthetic `atlas-notes` sample repo).
2. **Inspect & select** relevant files with nested `.gitignore` rules, preset scopes, language filters, path/content search, and tri-state checkboxes.
3. **Budget** exact exported UTF-8 bytes, characters, formatting overhead, and clearly labeled offline token estimates (`chars/4` heuristic or bundled `cl100k_base` / `o200k_base` BPE via `tiktoken-rs`).
4. **Redact** common credential formats deterministically (`[REDACTED:API_KEY]`, `[REDACTED:AWS_ACCESS_KEY]`, `[REDACTED:GITHUB_TOKEN]`, `[REDACTED:PRIVATE_KEY]`, etc.) without exposing original secret values.
5. **Preview** the *exact* exported bytes (with dynamic safe Markdown backtick fencing, strict XML 1.0 escaping, or schema-versioned JSON).
6. **Copy or save** a self-contained bundle — or export numbered split bundles with a portable JSON manifest.

## Screenshots

### Workspace (Live Sample Repository)
File tree with `.gitignore` negations, Unicode paths, Git modified badges, live redacted Markdown preview, and real-time budget breakdown:

![Context Forge Workspace](docs/screenshots/context-forge-workspace.png)

### Onboarding & Drop Zone
Clean zero-account start screen with folder picker, drag-and-drop boundary protection, and one-click synthetic sample repository:

![Context Forge Onboarding](docs/screenshots/context-forge-onboarding.png)

## Key Features

- **Rust workspace core (`context-forge-core`)** separated cleanly from Tauri IPC and reusable via `context-forge-cli`.
- **Nested `.gitignore` engine** with negation rules (`!pattern`), exact exclusion reason inspection (`ruleSource`), and session-only overrides with warnings.
- **Safe encoding & binary handling**: UTF-8, UTF-8 BOM, UTF-16 LE/BE, cautious Windows-1252 fallback, and binary/UTF-32 rejection.
- **Snapshot revalidation**: SHA-256 checks detect files modified or deleted between scan and export.
- **Smart scope & ordering**: Presets (`All`, `Source`, `Tests`, `Docs`, `Config`, `Changed`), language filter, bounded local content search, and deterministic ordering (path, language, size, or transparent offline heuristic relevance).
- **Four real export formats**: Markdown (dynamic backtick fence escaping), XML (strict XML 1.0 escaping), JSON (schema-versioned v1), and Plain Text.
- **Context budgeting**: Byte/char/overhead breakdown, arbitrary presets (8k / 16k / 32k / 64k / 128k / custom), baseline comparison vs. all eligible text, explicit truncation markers, over-budget recommendations, and split-bundle export + JSON manifest.
- **Read-only Git awareness**: Branch/status badges, `Changed` preset, and unified diff inspection/export (no shell, hooks, or writes).
- **Polished Windows-first UI**: Dark graphite matte panels with copper/amber accent, optional light theme, virtualized file tree, resizable panels, keyboard shortcuts, reduced-motion support, and local settings persistence.

## Privacy & Offline Promises

Verified behavior in `0.1.0`:
- **100% offline**: Works with no account, subscription, AI API key, or runtime model downloads. Bundled `cl100k_base` and `o200k_base` BPE assets ship inside the binary.
- **No telemetry or external calls**: No analytics, tracking pixels, ads, remote fonts, or hidden network requests.
- **Strict folder boundary**: Reads are confined to the folder explicitly selected by the user. `..` traversal, absolute paths, and symlink/junction/reparse points are rejected by default.
- **No repository mutations**: Git integration is strictly read-only (`--no-optional-locks`, `core.fsmonitor=false`, `core.hooksPath=`, no shell execution).
- **Best-effort secret safety**: `.env` files and private key paths are excluded by default, and redaction is enabled by default. Automated detection can still miss sensitive values — **always review output before sharing**.

> Note: Context Forge does **not** claim universal provider pricing savings or guarantee that a particular context size produces better AI answers. It displays measured bytes and clearly labeled token estimates.

## Architecture

```mermaid
flowchart LR
  UI["React + TypeScript + Vite\n(Dark Graphite UI)"] -->|Narrow Tauri IPC| TAURI["Tauri 2 Shell\n(src-tauri)"]
  TAURI --> CORE["context-forge-core\n(Pure Rust Engine)"]
  CLI["context-forge-cli\n(Optional CLI)"] --> CORE
  CORE --> FS["Local Workspace\n(Read-Only Boundary)"]
  CORE --> GIT["Git CLI\n(Read-Only, No Shell/Hooks)"]
  CORE --> TOK["Offline Tokenizers\n(heuristic / cl100k / o200k)"]
```

## Benchmarks (Real Measurements)

Measured in release mode (`cargo run --release -p context-forge-core --example bench_scan`) on generated synthetic Rust repositories (includes full SHA-256 snapshotting, encoding detection, secret regex scanning, and `.gitignore` evaluation):

- **Environment**: Microsoft Windows 10 Pro · Intel Core i7-6500U @ 2.50 GHz (4 logical threads) · 7.9 GB RAM · `rustc 1.99.1` · `node v24.15.0`

| Dataset | Eligible Files | Excluded | Scan Time (ms) | Files/sec | All-Eligible Bytes | Selected Files | Selected Export Bytes | Est. Tokens (heuristic) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 51 | 2 | 76.8 | 690 | 105,028 | 10 | 20,644 | 5,128 |
| medium | 501 | 2 | 167.3 | 3,007 | 1,315,028 | 20 | 53,006 | 13,203 |
| large | 2,001 | 2 | 1,132.5 | 1,769 | 5,260,028 | 25 | 66,829 | 16,648 |

*Benchmarks are indicative measurements on synthetic repos; real-world performance depends on storage speed, file sizes, and regex/tokenizer choice.*

### Measure the downloadable CLI

Run with Python 3.10+ and the [v0.1.0 command-line executable](https://github.com/ziadkarem00/Context-Forge/releases/tag/v0.1.0) from the repository root.

```powershell
python benchmarks/scan.py .\context-forge-cli.exe
```

The [script](benchmarks/scan.py) generates 100 Rust files (3,180 bytes) outside Git, discards one warm-up and checks the eligible count and byte total on every scan. Wall time includes process startup, scanning, JSON serialization and pipe transfer. Fixture creation and JSON parsing are excluded.

**28.98 ms median** across 11 scans on Windows 10 build 19045, i7-6500U, Python 3.12.10. Sample variance was **3,958.38 ms²**. One 237.68 ms run accounts for much of the spread and is retained in the [raw measurements and binary hash](benchmarks/windows.txt). This small warm workload is sensitive to background activity. Compare separately from the in-process benchmark above.

## Build from Source

```powershell
# 1. Install frontend dependencies
npm install

# 2. Run checks & tests
cargo fmt --all -- --check
cargo clippy -p context-forge-core -p context-forge-cli --all-targets -- -D warnings
cargo test -p context-forge-core
npm run lint
npm run typecheck
npm test

# 3. Build Windows desktop app & NSIS installer
npx tauri build --bundles nsis

# Optional CLI usage
cargo run --release -p context-forge-cli -- scan "C:\path\to\repo"
cargo run --release -p context-forge-cli -- export "C:\path\to\repo" --format markdown --tokenizer cl100k --output bundle.md
```

## Known Limitations (v0.1.0)

- Tokenizers are offline `cl100k_base` / `o200k_base` BPE (exact for those OpenAI tokenizer families) or a fast `chars/4` heuristic. Other model families (Claude, Gemini, Llama, etc.) are estimated approximately.
- Secret redaction is pattern-based and cannot catch custom credential formats or obfuscated secrets.
- Content search is bounded to 1,500 files / 200 matches per query for responsiveness.
- Windows x64 binaries built and verified in v0.1.0; the Rust core is cross-platform compatible.
- Desktop installer is unsigned in v0.1.0.

## License

Licensed under the [MIT License](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for open-source attributions.
