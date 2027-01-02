<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-session logo" height="120">

# euv-agent-session

**GUI-free headless session controller, turn orchestrator, and persistence engine shared by GUI and CLI frontends**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-session` provides the target-independent headless agent session layer shared by both `euv-agent-app` and `euv-agent-cli` across desktop, mobile, and WebAssembly (including `guest-wasm`). It manages atomic `config.json`/`secrets.json`/`threads.json`/`paired_pcs.json` persistence hooks, multi-turn streaming execution, canonical slash-command routing, approval suspension/resume, sub-agent thread trees, and sanitized remote-peer coordination.

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-session = { path = "../session" }
```

## Usage

```rust
use std::path::PathBuf;
use euv_agent_session::{
    AgentSessionController, SessionBootOptions, SessionStatusSnapshot, SlashCommandRouter,
};

fn main() -> Result<(), String> {
    let options: SessionBootOptions = SessionBootOptions::isolated_memory(PathBuf::from("."));
    let controller: AgentSessionController = AgentSessionController::boot(options)?;
    let status: SessionStatusSnapshot = controller.status_snapshot();
    println!(
        "Thread: {} | Workspace: {} | Slash commands: {}",
        status.get_active_thread_id(),
        status.get_workspace_path(),
        SlashCommandRouter::catalog().len()
    );
    Ok(())
}
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-session --all-targets -- -D warnings
cargo test -p euv-agent-session --lib
cargo check -p euv-agent-session --lib --target wasm32-unknown-unknown
cargo check -p euv-agent-session --lib --target wasm32-unknown-unknown --features guest-wasm
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
