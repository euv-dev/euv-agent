<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-plugins logo" height="120">

# euv-agent-plugins

**First-party core and toggleable plugins including OS Accessibility Computer Use**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-plugins` implements all 18 first-party plugins (7 mandatory locked core plugins and 11 toggleable optional plugins): Chat, Models, Permissions, Theme, Plugins Manager, Voice Studio, Peer Bridge, Explorer, Schedules, Skills & MCP, Terminal, Swarm, Command Palette (with bilingual CJK+English natural-language matching via `PaletteSparseMatcher`), Long-Term Memory (backed by `EngramMemoryIndex` with `.engram` binary sidecars, grounded citations, contradiction warnings, and `/memory sleep` consolidation), DeepSearch (with incremental `(mtime, size)` caching, `SparseIndexRouter` coarse file recall, and `sparse-engram` `ComputeMode`-configured desktop `wgpu` batch acceleration), Replay & Evals (with verified passing-eval and successful-tool experience recall), Analytics, and OS Accessibility Computer Use (`builtin.computer_use`, powered by `xa11y` over native macOS `AXUIElement`, Windows `UI Automation`, and Linux `AT-SPI2` with bounded compact tree snapshots and automatic semantic diffs via `ComputerUseSnapshotCache`, sequential stop-on-failure `computer_use_batch`, cross-platform region `computer_use_zoom` bounds mapping, and 3-boundary `Authentication`/`Payment`/`IrreversibleAction` safety escalation).

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-plugins = { path = "../plugins" }
```

## Usage

```rust
use std::{path::PathBuf, sync::Arc};
use euv_agent_kernel::{NoopExternalToolExecutor, PluginRegistry, SharedToolExecutor};
use euv_agent_plugins::FirstPartyPlugins;
use euv_agent_protocol::{PermissionMode, SubAgentConfigStore, VoiceConfig};
use euv_agent_runtime::{AnalyticsStore, AsyncSubAgentScheduler, VoiceEngineHandle};

fn main() {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut registry: PluginRegistry = PluginRegistry::create(
        PathBuf::from("."),
        PermissionMode::default(),
        PathBuf::from("plugins.json"),
        PathBuf::from("plugins"),
        exec,
    );
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(SubAgentConfigStore::default());
    let analytics: AnalyticsStore = AnalyticsStore::open(PathBuf::from("analytics.json"));
    let voice: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), PathBuf::from("voice"));
    FirstPartyPlugins::register_all_with_voice(&mut registry, scheduler, analytics, voice);
    println!("Loaded {} first-party plugins", registry.snapshots().len());
}
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-plugins --all-targets -- -D warnings
cargo test -p euv-agent-plugins
cargo check -p euv-agent-plugins --lib --target wasm32-unknown-unknown
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
