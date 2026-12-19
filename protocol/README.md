<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-protocol logo" height="120">

# euv-agent-protocol

**Zero-OS domain models, provider configs, permissions and dynamic UI schemas**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-protocol` defines all serializable, OS-independent data contracts shared across `euv-agent`, including multi-provider LLM configurations and pricing tables (`ModelPricingPerMillion`), 3-tier session preferences, persisted `allowed_workspace_roots` and sandbox policy fields, and per-session workspace defaults, atomic session snapshot/rollback and archived transcript schemas (`ArchivedTranscriptBundle`, `FrozenPromptSnapshot`), 80/20 default auto-compaction preferences and retrieval-gated compaction budgets (`CompactionWindowBudget`), upgraded mission charters with invalidated-constraint/superseded-decision/open-question ledgers (`TaskCharter`), bounded delegation contracts and telemetry handovers (`WorkContract`, `HandoverReport`), multi-command slash batching/escaping and typo suggestions (`AgentCommand`), permission policies, progressive skill tiers, Swarm and multi-role sub-agent state machines (including `SubAgentModelPairingPreset`, `SubAgentPairingCheck`, `SubAgentExecutionRegime`, `SubAgentTurnLimits`, `ReviewerImmutableSnapshot`, and `SubAgentDeliveryWatermark`), analytics telemetry (`SessionUsageEvent`), plugin manifests, zero-JSON progressive streaming OpenUI-Lang and unified fuel-bounded `DynamicScriptVm` / `GameCanvas` contracts (`DynamicUiBlock::eval_value_expr`), voice profiles, and peer RPC payloads.

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-protocol = { path = "../protocol" }
```

## Usage

```rust
use euv_agent_protocol::{AgentCommand, PermissionMode, PluginCategory, PluginLockPolicy};

fn main() {
    let mode: PermissionMode = PermissionMode::default();
    let policy: PluginLockPolicy = PluginLockPolicy::Optional;
    let batch: Vec<String> = AgentCommand::split_batch("/snapshot pre-edit && /status");
    println!("{mode:?} / {policy:?} / {:?} / {batch:?}", PluginCategory::Automation);
}
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-protocol --all-targets -- -D warnings
cargo test -p euv-agent-protocol
cargo check -p euv-agent-protocol --lib --target wasm32-unknown-unknown
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
