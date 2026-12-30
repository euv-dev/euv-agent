use super::*;

/// Zero-sized namespace struct providing the canonical slash-command catalog and unified parser/executor shared by GUI and CLI frontends.
#[derive(Clone, Copy, Debug, Default)]
pub struct SlashCommandRouter;
