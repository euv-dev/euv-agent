<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-kernel logo" height="120">

# euv-agent-kernel

**Microkernel plugin registry, lifecycle hooks and tool dispatch**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-kernel` provides the `AgentPlugin` trait, `PluginRegistry`, mandatory-core lock enforcement, O(1) capability/view/command/tool indexing, synchronous lifecycle hooks (`PreToolUse`, `PostToolUse`), and hot-imported external plugin management.

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-kernel = { path = "../kernel" }
```

## Usage

```rust
use std::{path::PathBuf, sync::Arc};
use euv_agent_kernel::{NoopExternalToolExecutor, PluginRegistry, SharedToolExecutor};
use euv_agent_protocol::PermissionMode;

fn main() {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let registry: PluginRegistry = PluginRegistry::create(
        PathBuf::from("."),
        PermissionMode::default(),
        PathBuf::from("plugins.json"),
        PathBuf::from("plugins"),
        exec,
    );
    println!("Registered plugins: {}", registry.snapshots().len());
}
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-kernel --all-targets -- -D warnings
cargo test -p euv-agent-kernel
cargo check -p euv-agent-kernel --lib --target wasm32-unknown-unknown
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
