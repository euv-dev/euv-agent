use super::*;

/// Internal mutable state protected by `tokio::sync::RwLock` inside [`SwarmBoardEngine`].
#[derive(Clone, Debug, Default)]
pub(crate) struct SwarmBoardEngineInner {
    /// Whether an inline Swarm session is currently active.
    pub(crate) active: bool,
    /// Display title for the inline Swarm Board.
    pub(crate) title: String,
    /// High-level objective seeded when the Swarm started.
    pub(crate) goal: String,
    /// Highest monotonic board sequence number assigned so far.
    pub(crate) head_seq: u64,
    /// Ordered roster of Swarm workers and their live states.
    pub(crate) workers: Vec<SwarmWorkerEntry>,
    /// Chronological public board posts shared across coordinator and workers.
    pub(crate) messages: Vec<SwarmBoardPost>,
}

/// Thread-safe, `wasm32`-clean inline Swarm shared message board engine backed strictly by `tokio::sync::RwLock` (zero `std::sync::Mutex`).
#[derive(Clone, Debug)]
pub struct SwarmBoardEngine {
    /// Shared asynchronous read-write state backing the Swarm roster and board log.
    pub(crate) inner: Arc<RwLock<SwarmBoardEngineInner>>,
}

/// Stateless evaluator and prompt builder for autonomous `/goal` verification loops and recurring `/loop` ticks.
#[derive(Clone, Copy, Debug, Default)]
pub struct GoalLoopEvaluator;
