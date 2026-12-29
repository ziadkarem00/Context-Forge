# Changelog

All notable changes to Context Forge will be documented in this file.

## [0.1.0] - 2026-12-29
### Added
- Initial open-source release of **Context Forge** (Windows x64 desktop app + portable core crate + optional CLI).
- Safe, cancellable offline directory scanner with nested `.gitignore` support (including negation rules `!pattern`), default dependency/build/binary/minified exclusions, and root boundary + symlink/reparse point protection.
- Safe text encoding detection (UTF-8, UTF-8 BOM, UTF-16 LE/BE, cautious Windows-1252 fallback) and binary rejection.
- Inspectable exclusions with exact rule source and session-only override confirmation for eligible blocked paths.
- Secret path blocking and best-effort deterministic redaction (`[REDACTED:API_KEY]`, `[REDACTED:AWS_ACCESS_KEY]`, `[REDACTED:GITHUB_TOKEN]`, `[REDACTED:PRIVATE_KEY]`, `[REDACTED:JWT]`, etc.) without exposing original secret values.
- Offline token estimation supporting fast heuristic (`chars/4`, clearly labeled approximate) and bundled `cl100k_base` / `o200k_base` BPE vocabularies via `tiktoken-rs` (zero network access).
- Exact UTF-8 byte/char/overhead budgeting, over-budget recommendations, baseline comparison vs. all eligible text, explicit truncation markers, and deterministic split-bundle export with portable JSON manifest.
- Read-only Git status badges, `Changed` scope preset, and unified diff inspection/export (no hooks, no writes, no shell execution).
- Deterministic export engine producing **Markdown** (dynamic safe backtick fence escaping), **XML** (strict XML 1.0 escaping), **JSON** (schema-versioned), and **Plain Text**.
- Snapshot revalidation (SHA-256) detecting modified or deleted files between scan and export.
- Polished dark graphite desktop UI with copper/amber accent, light theme toggle, virtualized file tree, resizable panels, keyboard shortcuts, onboarding with synthetic `atlas-notes` sample repo, local settings persistence, and zero telemetry.
- Optional `context-forge-cli` sharing `context-forge-core`.
