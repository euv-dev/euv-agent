# AGENTS.md — euv-agent Architecture & Standards

Mandatory architectural, plugin, voice, accessibility, verification, and governance standards for `euv-agent`.

---

## 1. Project Architecture

`euv-agent` is a Rust 2024 Cargo workspace (`Cargo.toml`) delivering a cross-platform native AI Agent Client and standalone terminal CLI powered by a shared headless session core across Desktop (macOS, Linux, Windows), Mobile (iOS, Android), and WebAssembly.

- **Root-Cause Redesign Over Patchwork**: Fix architectural, layout, voice, plugin, and rendering flaws at their source rather than layering workarounds across views or platforms.

| Crate                | Path        | Architectural Responsibility                                                                                |
| :------------------- | :---------- | :---------------------------------------------------------------------------------------------------------- |
| `euv-agent-protocol` | `protocol/` | Zero-OS domain schemas, provider configs, permissions, Swarm state, plugin contracts, and RPC payloads.     |
| `euv-agent-kernel`   | `kernel/`   | Microkernel plugin registry, mandatory core locks, capability slots, lifecycle hooks, and dynamic IO.       |
| `euv-agent-runtime`  | `runtime/`  | Workspace tools, multi-protocol LLM client, local/remote STT/TTS voice engine, Swarm runner, and RPC.       |
| `euv-agent-plugins`  | `plugins/`  | First-party mandatory core and optional toggleable plugins including OS Accessibility Computer Use.         |
| `euv-agent-session`  | `session/`  | GUI-free headless session controller, atomic persistence, turn orchestration, slash routing, and peer sync. |
| `euv-agent-app`      | `app/`      | Native `euv` + `euv-ui` adaptive multi-pane client, plugin views, and headless UI verification suites.      |
| `euv-agent-cli`      | `cli/`      | Standalone cross-platform terminal CLI, interactive REPL, JSON/NDJSON automation runner, and peer host.     |

---

## 2. Core Engineering Standards

### 2.1 UI Assembly, Plugins & Documentation Freshness

- **Design System & Microkernel Discipline**: Follow `~/.agents/skills/euv` UI standards for chart/diagram containment, equal-height grids, inline input trailing slots, stretched tabs, equal-split buttons, and guarded transitions; keep optional capabilities modular as toggleable plugins under `plugins/` with strict permission gating.
- **Pre-Commit README Syntax & Performance Data Sync**: Before every commit, update root and all sub-package `README.md` code examples to match the latest syntax, CLI flags, and public APIs, refresh any reported performance or benchmark data from the latest verified run, and exclude `AGENTS.md` and non-code governance/tooling files in `Cargo.toml` `exclude` for crates.io packaging (keeping human-facing `README.md` files strictly free of AI/agent governance).
- **Rust Hygiene & Cross-Platform Parity**: Enforce `~/.agents/skills/rust-standards` across all crates without exception, preserve zero-warning builds across native desktop, Android ABIs, iOS, and `wasm32-unknown-unknown`, and never mutate sibling repositories outside task scope.

### 2.2 Verification, Coverage & Fail-Fast CI Parity

- **Local Hook == CI Fail-Fast Parity**: Keep `.githooks/pre_commit.py` and `.github/workflows/rust.yml` strictly synchronized in gate commands, thresholds, and fail-fast order, enforce `fail-fast: true` on all workflow matrices, and never bypass `.githooks/`.
- **Test-First Coverage & Headless UI Verification**: Follow `~/.agents/skills/unit-testing-standards`, maintain all-page headless UI verification with zero layout/contrast/z-order anomalies across Desktop, Tablet, and Mobile in Light and Dark modes, and meet full and incremental line/branch coverage gates.

---

## 3. Governance, Skills & Verification

Keep human-facing `README.md` files strictly free of AI/agent governance per `~/.agents/skills/agents-standards`, and apply required global skills under `~/.agents/skills/`:

| Skill                    | Directory                                 | Domain                                                              |
| :----------------------- | :---------------------------------------- | :------------------------------------------------------------------ |
| `euv`                    | `~/.agents/skills/euv`                    | Euv UI layout standards, rendering, headless automation & packaging |
| `agents-standards`       | `~/.agents/skills/agents-standards`       | `AGENTS.md`, global skill, and `README.md` governance standards     |
| `rust-standards`         | `~/.agents/skills/rust-standards`         | Mandatory Rust module layout, typing, linting & safety gates        |
| `unit-testing-standards` | `~/.agents/skills/unit-testing-standards` | Test-first delivery and evidence-based correctness gates            |
| `git-standards`          | `~/.agents/skills/git-standards`          | Pure-English commits, hooks, PR lifecycle & merge gates             |

### Mandatory Pre-Merge Gate Sequence

1. **README & Benchmark Freshness**: Verify all root and sub-package `README.md` code examples reflect the latest syntax and refresh any reported performance metrics before committing.
2. **Formatting, Lint, Cross-Target & Coverage**: Pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `wasm32` and Android ABI checks, headless UI verification, `workspace_tests.py fast`, and full/incremental `crate coverage` gates via `.githooks/pre-commit`.
3. **Version Bump, Sibling Pin & PR Delivery**: Update `[workspace.package].version` and `.github/actions/checkout-siblings/revisions.lock` after upstream `euv` release, then deliver via PR per `~/.agents/skills/git-standards`.
