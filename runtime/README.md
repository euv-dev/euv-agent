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

`euv-agent-runtime` executes permission-gated local and remote workspace operations, streams OpenAI/Anthropic/Gemini LLM requests with automatic retries and prompt-cache accounting, runs cross-platform local neural (`sherpa-onnx`) and cloud STT/TTS pipelines, schedules Swarm sub-agents, persists analytics, and hosts the authenticated PC/Mobile peer RPC server.

## Installation

Add the workspace crate in `Cargo.toml`:

```toml
[dependencies]
euv-agent-runtime = { path = "../runtime" }
```

## Usage

```rust
use euv_agent_runtime::{AgentConfigStore, VoiceEngineHandle};

fn main() {
    println!("Persistent home: {:?}", AgentConfigStore::resolve_persistent_home_dir());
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
