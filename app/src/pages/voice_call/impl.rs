use super::*;

/// Releases a model worker even if the worker returns early or unwinds.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for VoiceDownloadWorker {
    /// Returns one slot to the generation that started this worker.
    fn drop(&mut self) {
        let Self { generation } = self;
        voice_model_download_finish(*generation);
    }
}

/// Fluent prop setters and declarative rendering for [`VoiceCallOverlay`].
impl VoiceCallOverlay {
    /// Binds the reactive voice call snapshot signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<VoiceCallSnapshot>` - Reactive snapshot signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn snapshot_sig(mut self, value: Signal<VoiceCallSnapshot>) -> Self {
        self.set_snapshot_sig(Some(value));
        self
    }

    /// Binds the reactive speaker output signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<bool>` - Reactive speaker enabled signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn speaker_sig(mut self, value: Signal<bool>) -> Self {
        self.set_speaker_sig(Some(value));
        self
    }

    /// Binds the reactive hardware [`AudioOutputRoute`] signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<AudioOutputRoute>` - Reactive hardware audio output route signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn audio_route_sig(mut self, value: Signal<AudioOutputRoute>) -> Self {
        self.set_audio_route_sig(Some(value));
        self
    }

    /// Binds the reactive call duration signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<u64>` - Reactive elapsed seconds signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn elapsed_sig(mut self, value: Signal<u64>) -> Self {
        self.set_elapsed_sig(Some(value));
        self
    }

    /// Binds the minimize button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_minimize<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_minimize(Some(Rc::new(callback)));
        self
    }

    /// Binds the speaker toggle button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_toggle_speaker<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_toggle_speaker(Some(Rc::new(callback)));
        self
    }

    /// Binds the end-call button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_end_call<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_end_call(Some(Rc::new(callback)));
        self
    }

    /// Binds the mute toggle button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_toggle_mute<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_toggle_mute(Some(Rc::new(callback)));
        self
    }

    /// Binds the download-models action click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_download_models<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_download_models(Some(Rc::new(callback)));
        self
    }

    /// Renders the full-screen voice call overlay into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted voice call overlay root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (Some(snapshot_sig), Some(speaker_sig), Some(elapsed_sig)) = (
            self.try_get_snapshot_sig(),
            self.try_get_speaker_sig(),
            self.try_get_elapsed_sig(),
        ) else {
            return view! { fragment {} };
        };
        let noop: VoiceCallActionHandler = Rc::new(|_: &Event| {});
        let on_min: VoiceCallActionHandler = self
            .try_get_on_minimize()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_spk: VoiceCallActionHandler = self
            .try_get_on_toggle_speaker()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_end: VoiceCallActionHandler = self
            .try_get_on_end_call()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_mute: VoiceCallActionHandler = self
            .try_get_on_toggle_mute()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_dl: VoiceCallActionHandler =
            self.try_get_on_download_models().clone().unwrap_or(noop);
        render_voice_call_overlay(
            *snapshot_sig,
            (*speaker_sig, *self.try_get_audio_route_sig()),
            *elapsed_sig,
            self.get_caller_title().clone(),
            (on_min, on_spk, on_end, on_mute, on_dl),
            self.get_tokens(),
            self.get_reduced_motion(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`VoiceCallMiniPill`].
impl VoiceCallMiniPill {
    /// Binds the shared [`AgentClientState`] prop fluently for declarative `view!` mounting.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn state(mut self, value: AgentClientState) -> Self {
        self.set_state(Some(value));
        self
    }

    /// Renders the floating minimized voice call pill into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted voice call mini-pill portal handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_voice_call_mini_pill(state, self.get_tokens())
    }
}
