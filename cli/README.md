<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-agent-cli logo" height="120">

# euv-agent-cli

**Cross-platform terminal CLI, interactive REPL, JSON/NDJSON automation runner, and headless peer bridge host**

[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv-agent/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv-agent/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md)

</div>

---

## Overview

`euv-agent-cli` delivers a lightweight, GUI-free terminal client powered by `euv-agent-session` for interactive REPL sessions, deterministic single-shot scripting (`--json` and `--stream-json` NDJSON), approval-gated CI workflows (`--non-interactive` exit code `3` / `--yolo`), local and paired remote model management, and headless PC peer bridge hosting with Unicode QR pairing.

## Installation

Build the release binary from the workspace root:

```sh
cargo build --release -p euv-agent-cli --bin euv-agent-cli
```

## Usage

```sh
# Inspect CLI version, help, and active session status
./target/release/euv-agent-cli --version
./target/release/euv-agent-cli --help
./target/release/euv-agent-cli status --json --workspace .

# Configure a model profile (secrets are stored in secrets.json and never printed)
./target/release/euv-agent-cli models add https://api.openai.com/v1 gpt-5 "$OPENAI_API_KEY"
./target/release/euv-agent-cli models list --json

# Run one-shot prompts in JSON, streaming NDJSON, or piped stdin mode
./target/release/euv-agent-cli run "Summarize recent commits" --json --workspace .
./target/release/euv-agent-cli run "Explain the failing test" --continue --json --workspace .
printf "Audit sandbox policy\n" | ./target/release/euv-agent-cli -p - --stream-json --workspace .

# Start an interactive terminal REPL or headless remote-peer host with ASCII QR pairing
./target/release/euv-agent-cli chat --workspace .
./target/release/euv-agent-cli host --bind 127.0.0.1:47890 --qr --workspace .
./target/release/euv-agent-cli peers pair "euv-agent://pair?..." --json
```

## Verification

From the workspace root:

```sh
cargo clippy -p euv-agent-cli --all-targets -- -D warnings
cargo test -p euv-agent-cli --lib
python3 -B scripts/test/cli_e2e.py
python3 -B scripts/test/run_automation_suites.py --mode gate --suite session_core --suite cli_e2e
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
