//! euv-agent-plugins
//!
//! First-party mandatory core plugins and optional toggleable plugins registered
//! into the `euv-agent-kernel` microkernel registry.

mod catalog;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use catalog::*;

use euv_agent_kernel::PluginRegistry;
