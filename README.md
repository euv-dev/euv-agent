<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv Agent logo" height="140">

# Euv Agent

**Cross-platform native AI Agent Client & CLI built on `euv`, `euv-ui`, and a shared headless session core**

_Shared headless session engine · Terminal CLI & REPL · Microkernel plugins · Multi-provider LLM tool calling · OS Accessibility Computer Use · Local neural voice_

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture) · [CLI](./cli/README.md) · [Plugins](./plugins/README.md) · [Releases](https://github.com/euv-dev/euv-agent/releases)

</div>

---

## Overview

Euv Agent is a native cross-platform AI agent workbench and terminal CLI built with Rust `2024`, `euv`, and `euv-ui` targeting macOS, Windows, Linux, iOS, Android, and WebAssembly. Its seven-crate microkernel architecture separates zero-OS protocol contracts, the plugin microkernel, cross-platform workspace/LLM/sandbox/voice/RPC runtime, 18 first-party toggleable plugins, and the GUI-free `euv-agent-session` controller shared identically by both the adaptive `euv-agent-app` graphical workbench and the standalone `euv-agent-cli` terminal client, REPL, JSON/NDJSON automation runner, and headless peer bridge host daemon.

```mermaid
flowchart LR
    App["euv-agent-app: adaptive euv-ui workbench"] --> Session["euv-agent-session: headless session & turn engine"]
    Cli["euv-agent-cli: terminal CLI, REPL & host daemon"] --> Session
    Session --> Plugins["euv-agent-plugins: 18 built-in & dynamic plugins"]
    Session --> Kernel["euv-agent-kernel: registry, commands, hooks & tools"]
    Session --> Runtime["euv-agent-runtime: LLM HTTP, workspace, voice & RPC"]
    Plugins --> Kernel
    Plugins --> Runtime
    Kernel --> Protocol["euv-agent-protocol: zero-OS schemas & contracts"]
    Runtime --> Protocol
    Session --> Protocol
```

---

## Quick Start

Build and launch the native desktop client from a workspace clone alongside sibling `euv`:

```sh
cargo build --release -p euv-agent-app --bin euv-agent
./target/release/euv-agent --headless --software --workspace .
./target/release/euv-agent --interactive --workspace .
```

Build and use the standalone terminal CLI (`euv-agent-cli`), sharing the same `~/.euv-agent/` config, vault, and thread history:

```sh
cargo build --release -p euv-agent-cli --bin euv-agent-cli
./target/release/euv-agent-cli status --json --workspace .
./target/release/euv-agent-cli run "Summarize this repository" --json --workspace .
printf "Review staged changes\n" | ./target/release/euv-agent-cli -p - --stream-json --workspace .
./target/release/euv-agent-cli chat --workspace .
./target/release/euv-agent-cli host --bind 127.0.0.1:47890 --qr --workspace .
```

Package a native desktop installer directly with `euv-cli`:

```sh
cargo run --manifest-path ../euv/Cargo.toml -p euv-cli -- build \
  --target macos --release --installer --app-name "Euv Agent" --bundle-id dev.euv.agent
```

Run workspace lint, tests, parallel automation suites, and headless UI verification:

```sh
cargo clippy --workspace --all-targets -- -D warnings
python3 -B scripts/test/workspace_tests.py fast
python3 -B scripts/test/run_automation_suites.py --mode gate
python3 -B ../euv/scripts/test/ui_verify.py agent --agent-root . --suite quick
```

---

## Workspace Architecture

All seven crates inherit their version and Rust 2024 edition from the [workspace manifest](./Cargo.toml).

| Crate                                        | Path        | Responsibility                                                                                                                                   |
| -------------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`euv-agent-protocol`](./protocol/README.md) | `protocol/` | Zero-OS domain schemas, session snapshots, slash-command batching, permissions, dynamic UI, Swarm and RPC types                                  |
| [`euv-agent-kernel`](./kernel/README.md)     | `kernel/`   | Microkernel plugin registry, capability indexing, lifecycle hooks, command dispatch and external plugin IO                                       |
| [`euv-agent-runtime`](./runtime/README.md)   | `runtime/`  | Workspace tools, sandbox, DAG orchestrator, `sparse-engram` indexing, snapshot store, LLM HTTP, voice, Swarm and peer RPC                        |
| [`euv-agent-plugins`](./plugins/README.md)   | `plugins/`  | 18 first-party plugins (7 mandatory core + 11 optional including Computer Use, `sparse-engram` Memory, DeepSearch, Replay and bilingual Palette) |
| [`euv-agent-session`](./session/README.md)   | `session/`  | GUI-free headless session controller, thread/vault persistence, turn orchestration, slash-command routing, approval and remote-peer coordination |
| [`euv-agent-app`](./app/README.md)           | `app/`      | Native `euv` + `euv-ui` adaptive workbench, release updater, snapshot inspector, error boundary and UI tests                                     |
| [`euv-agent-cli`](./cli/README.md)           | `cli/`      | Standalone cross-platform terminal CLI, interactive REPL, `--json`/`--stream-json` automation runner and remote-peer host daemon                 |

---

## Documentation

- **[Protocol Schemas](./protocol/README.md)** — Provider protocols, tool schemas, permissions, and dynamic UI contracts.
- **[Plugin Microkernel](./kernel/README.md)** — Plugin manifests, capability slots, lifecycle hooks, and dynamic loading.
- **[Runtime & Voice Engine](./runtime/README.md)** — Workspace operations, LLM adapters, neural STT/TTS, and peer sync.
- **[Built-in Plugins](./plugins/README.md)** — OS Accessibility Computer Use (`xa11y`), Swarm, Memory, DeepSearch, Replay, Analytics, and Voice.
- **[Headless Session Core](./session/README.md)** — Shared session controller, persistence hooks, turn streaming, slash commands, and remote peers.
- **[Native Application](./app/README.md)** — Desktop/mobile/WASM launcher flags, adaptive layouts, and headless UI verification.
- **[Terminal CLI](./cli/README.md)** — One-shot runs, NDJSON streaming, interactive REPL, approval gates, and headless peer host daemon.

---

## Contributing

https://github.com/euv-dev/euv-agent/pulls

## License

This project is licensed under the MIT License. See the [LICENSE](./LICENSE) file for details.

## Contact

For inquiries, please reach out to [root@devhub.vip](mailto:root@devhub.vip).
