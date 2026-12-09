use super::*;

/// Declarative `euv` component rendering the active Chat execution mode banner (Goal, Plan, Swarm, GrillMe).
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct ActiveChatModeBanner {
    /// Reactive active chat execution mode signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) mode_sig: Option<Signal<ChatExecutionMode>>,
    /// Reactive Swarm board snapshot signal for live Swarm banner telemetry.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) board_sig: Option<Signal<SwarmBoardSnapshot>>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Callback invoked when toggling the inline Swarm board expansion.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_board: Option<ChatModeActionHandler>,
    /// Callback invoked when stopping the active execution mode.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_stop_mode: Option<ChatModeActionHandler>,
    /// Callback invoked when exiting Plan mode.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_exit_plan: Option<ChatModeActionHandler>,
}
