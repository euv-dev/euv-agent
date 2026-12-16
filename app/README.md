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

`euv-agent-app` provides the `euv-agent` executable and adaptive `euv` + `euv-ui` workbench spanning Chat, Code Explorer, Terminal, Swarm, Schedules, Skills & MCP, Memory, DeepSearch, Replay & Evals, Analytics, Voice Studio, Computer Use (Accessibility), Models, Settings, and Plugins Manager across Desktop, Tablet, Mobile, and WebAssembly.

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
