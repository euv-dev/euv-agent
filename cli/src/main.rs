use std::process::exit;

use euv_agent_cli::CliApp;

/// Launches the `euv-agent-cli` binary and exits with the deterministic CLI status code.
fn main() {
    exit(CliApp::run_from_env());
}
