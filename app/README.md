<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-app logo" height="120">

# euv-agent-app

**Native cross-platform AI Agent UI binary and headless test suite**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-app` provides the `euv-agent` executable and an `EuvErrorBoundary`-guarded, single-entry-point `euv` + `euv-ui` workbench spanning Chat (with an interactive Snapshots/Rollback inspector that deduplicates unchanged snapshots, asynchronous background LLM compaction with 90/10 default threshold/keep-ratio, rich multimedia clipboard paste and external file drag-and-drop attachments, atomic turn-boundary prompt-epoch swaps, and stale-generation cancellation, and multi-command slash sessions supporting `/help`, `/clear`, `/new`, `/compact`, `/model`, `/mode`, `/theme`, `/lang`, `/workspace`, `/snapshot`, `/snapshots`, `/rollback`, `/sandbox`, `/plan`, `/run`, `/cancel`, `/retry`, `/status` with prompt-epoch and pairing inversion diagnostics, `/export`, `/diff`, `/memory`, `/plugins`, `/skills`, `/update`, multi-line/`&&`/`;` chaining, and `//`/`\!` escaping), Code Explorer, Terminal, Swarm, Schedules, Skills & MCP, Memory, DeepSearch, Replay & Evals, Analytics (including exact parent-thread sub-agent token and cost attribution from `HandoverReport`), Voice Studio, Computer Use (Accessibility), Models, Settings (including a single-entry Sandbox & Workspace section with confirmation-gated `FullAccess`/`Disabled` modes and blocked-attempt audit log, reactive MCP server probing, 90/10 Coordinator/Worker model pairing preset & inverted-pairing warnings, execution regime switching, and built-in GitHub Release update checks for `.wasm` dynamic hot updates and native installers plus a header progress pill), and Plugins Manager with bilingual CJK+English natural-language Command Palette matching (`PaletteSparseMatcher`), inline input trailing actions, and grapheme-safe truncation across Desktop, Tablet, Mobile, and WebAssembly across 11 locales (including the pre-WASM web splash).

## Installation

Build the release binary from the workspace root:

```sh
cargo build --release -p euv-agent-app --bin euv-agent
```

## Usage

```sh
./target/release/euv-agent --headless --software --workspace .
./target/release/euv-agent --interactive --workspace .
./target/release/euv-agent --interactive --yolo --host 0.0.0.0:47890 --token <secret>
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-app --all-targets -- -D warnings
cargo test -p euv-agent-app
cargo check -p euv-agent-app --lib --target wasm32-unknown-unknown
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
