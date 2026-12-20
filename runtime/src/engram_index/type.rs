use super::*;

/// Execution backend selected for batch sparse overlap queries.
pub type SparseBackendKind = ComputeBackend;

/// Startup execution mode controlling CPU/GPU dispatch for sparse routers and grounded memory.
pub type SparseComputeMode = ComputeMode;

/// Closed-world grounded pre-check outcome for a natural-language or structured memory query.
pub type GroundedPreCheckResult = GroundedMemoryResult;

/// Single ranked episodic or semantic recall hit returned by [`EngramMemoryIndex::recall_text`].
pub type EngramRecallHit = MemoryRecallHit;

/// Redactable export record representing either a semantic triple or a text memory entry.
pub type EngramExportRecord = MemoryExchangeRecord;

/// Line-oriented serialization format for [`EngramMemoryIndex`] knowledge exchange.
pub type EngramExchangeFormat = DataFormat;

/// Cross-platform associative memory index backed by [`GroundedMemory`].
pub type EngramMemoryIndex = GroundedMemory;
