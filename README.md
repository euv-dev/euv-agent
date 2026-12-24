<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent logo" height="140">

# euv-agent

**Cross-platform native AI Agent Client built on `euv` and `euv-ui`**

_Microkernel plugins · Multi-provider LLM tool calling · OS Accessibility Computer Use · Local neural voice_

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture) · [Plugins](./plugins/README.md) · [Releases](https://github.com/euv-dev/euv-agent/releases)

</div>

---

## Overview

`euv-agent` is a native cross-platform AI agent workbench built with Rust `2024`, `euv`, and `euv-ui` targeting macOS, Windows, Linux, iOS, Android, and WebAssembly. Its microkernel architecture cleanly separates zero-OS protocol contracts (including append-only `SessionEventLog` + non-destructive `SurfaceOp::Replace` context projections, hierarchical `AGENTS.md`/`CLAUDE.md` preload and `<system-reminder>` discovery, pressure-gated zero-LLM `ToolResultPruner`, prefix-KV-cache-preserving 8-section `<compacted-summary>` `ContextCompactor`, flat `todo_write`, `spawn_subagent`/`fork_subagent`/`subagent_report` isolation, hazard-aware hybrid parallel/serial DAG tool & MCP scheduling via `ToolExecutionScheduler` with lock-free parallel `PreparedExternalToolCall` MCP I/O, session snapshot/rollback records, archived transcript bundles, multi-command slash batching and fuzzy suggestions, zero-JSON progressive streaming OpenUI-Lang, and a unified fuel-bounded `DynamicScriptVm` for interactive `GameCanvas` widgets), 3-tier global/new-session/per-session workspace isolation, cross-platform fail-closed OS and policy sandboxing (`SandboxEngine`), atomic deduplicated snapshot and archived-transcript persistence (`SessionSnapshotStore`), compaction-boundary deferred prompt refresh (`FrozenPromptSnapshot`), persistent MCP `stdio` pooling (`McpStdioPool`) and expanded MCP server discovery, budgeted skill catalogs, modular local neural voice runtimes, 18 first-party toggleable plugins, native mobile camera QR pairing, a built-in GitHub Release updater, and an `EuvErrorBoundary`-guarded adaptive single-entry-point UI across 11 locales.

```mermaid
flowchart LR
    App["euv-agent-app: adaptive euv-ui workbench"] --> Plugins["euv-agent-plugins: 18 built-in & dynamic plugins"]
    Plugins --> Kernel["euv-agent-kernel: registry, commands, hooks & tools"]
    Plugins --> Runtime["euv-agent-runtime: LLM HTTP, workspace, voice & RPC"]
    Kernel --> Protocol["euv-agent-protocol: zero-OS schemas & contracts"]
    Runtime --> Protocol
    App --> Protocol
```

---

## Quick Start

Build and launch `euv-agent` from a workspace clone alongside sibling `euv`:

```sh
cargo build --release -p euv-agent-app
./target/release/euv-agent --headless --software --workspace .
./target/release/euv-agent --interactive --workspace .
```

Package a native desktop installer directly with `euv-cli`:

```sh
cargo run --manifest-path ../euv/Cargo.toml -p euv-cli -- build \
  --target macos --release --installer --app-name "Euv Agent" --bundle-id dev.euv.agent
```

Run workspace checks, cold-start non-blank first-frame gate, and 19-rule headless UI verification:

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 -B ../euv/scripts/test/ui_verify.py agent --agent-root . --suite quick
```

---

## Workspace Architecture

All five crates inherit their version and Rust 2024 edition from the [workspace manifest](./Cargo.toml).

| Crate                                        | Path        | Responsibility                                                                                                                                   |
| -------------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`euv-agent-protocol`](./protocol/README.md) | `protocol/` | Zero-OS domain schemas, session snapshots, slash-command batching, permissions, dynamic UI, Swarm and RPC types                                  |
| [`euv-agent-kernel`](./kernel/README.md)     | `kernel/`   | Microkernel plugin registry, capability indexing, lifecycle hooks, command dispatch and external plugin IO                                       |
| [`euv-agent-runtime`](./runtime/README.md)   | `runtime/`  | Workspace tools, sandbox, DAG orchestrator, `sparse-engram` indexing, snapshot store, LLM HTTP, voice, Swarm and peer RPC                        |
| [`euv-agent-plugins`](./plugins/README.md)   | `plugins/`  | 18 first-party plugins (7 mandatory core + 11 optional including Computer Use, `sparse-engram` Memory, DeepSearch, Replay and bilingual Palette) |
| [`euv-agent-app`](./app/README.md)           | `app/`      | Native `euv` + `euv-ui` adaptive workbench, release updater, snapshot inspector, error boundary and UI tests                                     |

---

## Documentation

- **[Protocol Schemas](./protocol/README.md)** — Provider protocols, tool schemas, permissions, and dynamic UI contracts.
- **[Plugin Microkernel](./kernel/README.md)** — Plugin manifests, capability slots, lifecycle hooks, and dynamic loading.
- **[Runtime & Voice Engine](./runtime/README.md)** — Workspace operations, LLM adapters, neural STT/TTS, and peer sync.
- **[Built-in Plugins](./plugins/README.md)** — OS Accessibility Computer Use (`xa11y`), Swarm, Memory, DeepSearch, Replay, Analytics, and Voice.
- **[Native Application](./app/README.md)** — CLI launcher flags, adaptive layouts, and headless verification commands.

---

## Contributing

https://github.com/euv-dev/euv-agent/pulls

## License

This project is licensed under the MIT License. See the [LICENSE](./LICENSE) file for details.

## Contact

For inquiries, please reach out to [root@devhub.vip](mailto:root@devhub.vip).
