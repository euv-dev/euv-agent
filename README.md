# euv-agent

Cross-platform native Agent Client built on `euv` and `euv-ui` for Desktop (macOS, Linux, Windows), Mobile (iOS, Android, HarmonyOS), and Web/WASM.

## Architecture

- `protocol/` (`euv-agent-protocol`): Zero-OS-dependency domain models, zero built-in skills or prompts, 3-tier progressive rule/skill disclosure contracts, mainstream agent command and permission/YOLO engine, dynamic AI UI component protocol, Antigravity Swarm state machine, and bidirectional PC/Mobile RPC schema.
- `runtime/` (`euv-agent-runtime`): Local and remote workspace operations (directory explorer, syntax-ready file reader, atomic code editor with unified diff, real `git clone`), 3-tier progressive filesystem loader, permission-gated command execution, Swarm worktree/board runner, and authenticated PC/Mobile HTTP/JSON peer RPC bridge.
- `app/` (`euv-agent-app`): Native `euv` + `euv-ui` single-page Codex-style responsive workspace (Desktop 3-pane: left conversation history, center chat/code/terminal/swarm/rules stage, right persistent code tree with click-to-preview/edit/diff; Tablet 2-pane + slide-over history drawer; Mobile safe-area single-pane + bottom switcher; 16 dynamic native AI UI blocks and 17-scheme Light/Dark themes).

## Build and Verification

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p euv-agent-app
./target/release/euv-agent --headless --software --workspace .
./target/release/euv-agent --interactive --yolo --host 0.0.0.0:47890 --token <secret>
```
