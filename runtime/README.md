<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-runtime logo" height="120">

# euv-agent-runtime

**Workspace tools, multi-provider LLM client, local/remote voice and peer RPC**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-runtime` executes permission-gated local and remote workspace operations, enforces fail-closed cross-platform OS and policy sandboxing (`SandboxEngine`, with tightened macOS SBPL, Linux `bwrap` user-namespace isolation, and shared canonical path/hardlink checks wired into `AgentRuntimeEngine`), runs checkpointable DAG workflows (`WorkflowEngine`), persists atomic per-thread session snapshots and archived transcript bundles with BM25 search (`transcript_search`/`transcript_read`) and backup recovery (`SessionSnapshotStore`), streams OpenAI/Anthropic/Gemini LLM requests and direct HTTP `GET` downloads (`HttpRetryPolicy::stream_get`) with automatic retries, prompt-cache accounting, single-shot background compaction summarization (`ProviderStepResponse::summarize_compaction_slice`), sub-agent limit enforcement (`ProviderStepResponse::run_agent_turn_streaming_with_limits`), compaction-boundary deferred prompt refresh (`FrozenPromptSnapshot`), deferred tool loading (`tool_search`/`mcp_invoke`) with fail-closed `ToolDomain` classification and depth-1 delegation, persistent MCP `stdio` pooling (`McpStdioPool`) and expanded MCP server discovery (`McpClientManager::discover_server_tools` / `discover_discovered_server_tools`, resolving secrets on demand without persistence), budgeted skill catalogs, spill-to-disk oversized tool outputs, and RGBA8 region crop-and-zoom (`LiveVisionFrame::crop_and_zoom`), runs modular cross-platform local neural (`sherpa-onnx`) and cloud STT/TTS pipelines, schedules Swarm sub-agents (`AsyncSubAgentScheduler`, `SubAgentContractGuard`, slot-releasing `spawn_resumable_async`, coalesced report flushes, review close guards, and weak `SubAgentProfileLookup` handles) with cold-start delivery watermarks (`ColdStartRecoveryBundle`), persists analytics with token and cost efficiency telemetry (`AnalyticsStore`), provides thin `sparse-engram` (`12.3.0`) sparse SDR routing, grounded associative memory, and bilingual palette indexing (`SparseIndexRouter`, `EngramMemoryIndex`, `PaletteSparseMatcher`) backed directly by `TextSparseRouter`, `GroundedMemory`, `AliasRouter`, and unconditional cross-platform `sparse-engram-gpu` (`WgpuSdrAccelerator::query_text_batch_shared`, with internal lazy `wgpu` initialization on desktop and zero-dependency CPU fallback on `wasm32`/mobile), and hosts the authenticated PC/Mobile peer RPC server.

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-runtime = { path = "../runtime" }
```

## Usage

```rust
use std::path::PathBuf;
use euv_agent_runtime::{AgentConfigStore, SandboxEngine, SandboxPolicy, VoiceEngineHandle};

fn main() {
    let sandbox: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(PathBuf::from(".")));
    println!("Persistent home: {:?}", AgentConfigStore::resolve_persistent_home_dir());
    println!("Sandbox backend: {}", sandbox.capabilities().get_backend().as_str());
    println!("Voice catalog entries: {}", VoiceEngineHandle::builtin_model_catalog().len());
}
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-runtime --all-targets -- -D warnings
cargo test -p euv-agent-runtime
cargo check -p euv-agent-runtime --lib --target wasm32-unknown-unknown
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
