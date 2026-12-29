# Contributing to Context Forge

Thank you for contributing to Context Forge!

## Architecture Overview
- `crates/context-forge-core`: Pure, cross-platform Rust engine (scanning, nested `.gitignore` rules, secret detection/redaction, offline token estimation, Git read-only helpers, budgeting, split bundles, and deterministic Markdown/XML/JSON/TXT exporters).
- `crates/context-forge-cli`: Optional CLI reusing `context-forge-core`.
- `src-tauri`: Thin Tauri 2 desktop shell exposing narrow, validated IPC commands.
- `src`: React + TypeScript + Vite desktop UI.

## Local Development Checks
Run these before opening a pull request:

```powershell
# Rust core formatting, linting, and tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p context-forge-core

# Frontend lint, typecheck, unit tests, and build
npm run lint
npm run format:check
npm run typecheck
npm test
npm run build
```

## Security Guidelines for Contributors
- Never add network requests, telemetry, or external font/CDN references to the default experience.
- Keep all filesystem reads strictly validated through `context_forge_core::security::resolve_within_root`.
- Never log, persist, or display matched secret values from redaction checks.
- Test fixtures must be 100% synthetic. Never commit personal files, real paths, or real API keys.
