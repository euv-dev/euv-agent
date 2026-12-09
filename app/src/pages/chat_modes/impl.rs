use super::*;

/// Fluent prop setters and declarative rendering for [`ActiveChatModeBanner`].
impl ActiveChatModeBanner {
    /// Binds the reactive active chat execution mode signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<ChatExecutionMode>` - Reactive mode signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn mode_sig(mut self, value: Signal<ChatExecutionMode>) -> Self {
        self.set_mode_sig(Some(value));
        self
    }

    /// Binds the reactive Swarm board snapshot signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<SwarmBoardSnapshot>` - Reactive board snapshot signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn board_sig(mut self, value: Signal<SwarmBoardSnapshot>) -> Self {
        self.set_board_sig(Some(value));
        self
    }

    /// Binds the board-toggle callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Callback invoked when toggling the Swarm board.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_toggle_board<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn() + 'static,
    {
        self.set_on_toggle_board(Some(Rc::new(callback)));
        self
    }

    /// Binds the stop-mode callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Callback invoked when stopping the active mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_stop_mode<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn() + 'static,
    {
        self.set_on_stop_mode(Some(Rc::new(callback)));
        self
    }

    /// Binds the exit-plan callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Callback invoked when exiting Plan mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_exit_plan<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn() + 'static,
    {
        self.set_on_exit_plan(Some(Rc::new(callback)));
        self
    }

    /// Renders the active chat execution mode banner into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted mode banner container handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (Some(mode_sig), Some(board_sig)) = (self.try_get_mode_sig(), self.try_get_board_sig())
        else {
            return view! { fragment {} };
        };
        let noop: ChatModeActionHandler = Rc::new(|| {});
        let on_toggle: ChatModeActionHandler = self
            .try_get_on_toggle_board()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_stop: ChatModeActionHandler = self
            .try_get_on_stop_mode()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_exit: ChatModeActionHandler = self.try_get_on_exit_plan().clone().unwrap_or(noop);
        render_active_chat_mode_banner(
            *mode_sig,
            *board_sig,
            self.get_tokens(),
            on_toggle,
            on_stop,
            on_exit,
        )
    }
}
