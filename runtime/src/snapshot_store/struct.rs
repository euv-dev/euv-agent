use super::*;

/// Zero-sized namespace exposing atomic per-thread session snapshot persistence helpers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SessionSnapshotStore;
