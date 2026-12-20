use super::*;

/// Construction, status reporting, and voice runtime helpers for [`VoicePlugin`].
impl VoicePlugin {
    /// Creates the mandatory locked `builtin.voice` plugin wired to the default local `~/.euv-agent/voice.json` engine.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`VoicePlugin`].
    #[must_use]
    pub fn create() -> Self {
        Self::with_engine(VoiceEngineHandle::default_local())
    }

    /// Creates the mandatory locked `builtin.voice` plugin backed by an explicit [`VoiceEngineHandle`].
    ///
    /// # Arguments
    ///
    /// - `VoiceEngineHandle` - Thread-safe voice engine handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`VoicePlugin`].
    #[must_use]
    pub fn with_engine(engine: VoiceEngineHandle) -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_VOICE.to_string(),
            VOICE_PLUGIN_NAME.to_string(),
            VOICE_PLUGIN_DESC.to_string(),
            PluginCategory::Integration,
            VOICE_PLUGIN_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_VOICE,
            VOICE_VIEW_TITLE,
            VOICE_PLUGIN_ICON,
            SIDEBAR_ORDER_VOICE,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_VOICE, CMD_VOICE_USAGE, CMD_VOICE_DESC, &[]),
            make_slash_command(CMD_SPEAK, CMD_SPEAK_USAGE, CMD_SPEAK_DESC, &[CMD_TTS_ALIAS]),
            make_slash_command(CMD_STT, CMD_STT_USAGE, CMD_STT_DESC, &[]),
            make_slash_command(CMD_LISTEN, CMD_LISTEN_USAGE, CMD_LISTEN_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(TOOL_TEXT_TO_SPEECH, TOOL_TTS_DESC, SCHEMA_TEXT_TO_SPEECH, 0),
            make_tool_spec(TOOL_SPEECH_TO_TEXT, TOOL_STT_DESC, SCHEMA_SPEECH_TO_TEXT, 0),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self { manifest, engine }
    }

    /// Returns a cloned thread-safe handle to the backing [`VoiceEngineHandle`].
    ///
    /// # Returns
    ///
    /// - `VoiceEngineHandle` - Shared voice engine handle.
    #[must_use]
    pub fn engine(&self) -> VoiceEngineHandle {
        let Self { engine, .. } = self;
        engine.clone()
    }

    /// Builds live `MetricGrid` and `DataTable` dynamic UI blocks summarizing engine status and all built-in TTS/STT models.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Status metrics and catalog table blocks.
    #[must_use]
    pub fn build_status_blocks(&self) -> Vec<DynamicUiBlock> {
        let Self { engine, .. } = self;
        let status: VoiceEngineStatus = engine.status();
        let installed: HashSet<&str> = status
            .get_installed_model_ids()
            .iter()
            .map(|id: &String| id.as_str())
            .collect();
        let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
            title: VOICE_METRIC_TITLE.to_string(),
            items: vec![
                DynamicMetricItem::new(
                    VOICE_METRIC_ACTIVE_TTS.to_string(),
                    status.get_active_tts_model().clone(),
                    if status.get_is_speaking() {
                        VOICE_DELTA_SPEAKING.to_string()
                    } else {
                        VOICE_DELTA_IDLE.to_string()
                    },
                    if status.get_is_speaking() {
                        DynamicTone::Primary
                    } else {
                        DynamicTone::Success
                    },
                ),
                DynamicMetricItem::new(
                    VOICE_METRIC_ACTIVE_STT.to_string(),
                    status.get_active_stt_model().clone(),
                    if status.get_is_recording() {
                        VOICE_DELTA_RECORDING.to_string()
                    } else {
                        VOICE_DELTA_IDLE.to_string()
                    },
                    if status.get_is_recording() {
                        DynamicTone::Warning
                    } else {
                        DynamicTone::Success
                    },
                ),
                DynamicMetricItem::new(
                    VOICE_METRIC_INSTALLED.to_string(),
                    status.get_installed_model_ids().len().to_string(),
                    VOICE_DELTA_OFFLINE.to_string(),
                    DynamicTone::Primary,
                ),
                DynamicMetricItem::new(
                    VOICE_METRIC_OS_VOICES.to_string(),
                    status.get_available_os_voices().len().to_string(),
                    VOICE_DELTA_SYSTEM.to_string(),
                    DynamicTone::Neutral,
                ),
            ],
        };
        let mut rows: Vec<Vec<String>> = Vec::new();
        for spec in VoiceEngineHandle::builtin_model_catalog() {
            let state_label: &str = if spec.get_is_os_builtin() {
                VOICE_STATE_BUILTIN
            } else if installed.contains(spec.get_id().as_str()) {
                VOICE_STATE_INSTALLED
            } else if spec.get_download_url().is_empty() {
                VOICE_STATE_CLOUD
            } else {
                VOICE_STATE_DOWNLOADABLE
            };
            rows.push(vec![
                spec.get_id().clone(),
                spec.get_kind().as_str().to_ascii_uppercase(),
                spec.get_name().clone(),
                spec.get_size_label().clone(),
                state_label.to_string(),
            ]);
        }
        let table: DynamicUiBlock = DynamicUiBlock::DataTable {
            title: VOICE_TABLE_TITLE.to_string(),
            columns: vec![
                VOICE_COL_ID.to_string(),
                VOICE_COL_KIND.to_string(),
                VOICE_COL_NAME.to_string(),
                VOICE_COL_SIZE.to_string(),
                VOICE_COL_STATUS.to_string(),
            ],
            rows,
        };
        vec![metrics, table]
    }
}

/// [`AgentPlugin`] implementation for built-in offline TTS and STT capabilities.
impl AgentPlugin for VoicePlugin {
    /// Returns the immutable validated manifest for `builtin.voice`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest metadata and capability declarations.
    fn manifest(&self) -> &PluginManifest {
        let Self { manifest, .. } = self;
        manifest
    }

    /// Dispatches `/voice`, `/speak` (`/tts`), `/stt`, and `/listen` slash commands.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed trigger and argument text.
    /// - `&mut PluginHostContext` - Mutable host execution context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Command execution result with emitted blocks.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: &str = request.get_trigger().as_str();
        let args: &str = request.get_args().trim();
        match trigger {
            CMD_VOICE => {
                let status: VoiceEngineStatus = self.engine().status();
                let summary: String = format!(
                    "Voice Studio ready (TTS: `{}`, STT: `{}`, {} offline model(s) ready).",
                    status.get_active_tts_model(),
                    status.get_active_stt_model(),
                    status.get_installed_model_ids().len()
                );
                let mut res: PluginCommandResult = PluginCommandResult::new(true, summary);
                let _: &mut PluginCommandResult = res
                    .set_blocks(self.build_status_blocks())
                    .set_focus_view_id(Some(VIEW_ID_VOICE.to_string()));
                Some(res)
            }
            CMD_SPEAK | CMD_TTS_ALIAS => {
                if args.is_empty() {
                    let msg: String = format!("Usage: `{CMD_SPEAK_USAGE}`");
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            msg.clone(),
                            VOICE_CALLOUT_TITLE,
                            msg,
                            DynamicTone::Warning,
                            Some(VIEW_ID_VOICE),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_SPEAK_USAGE)],
                    ));
                }
                match self.engine().speak_text_async(args) {
                    Ok(outcome) => {
                        let msg: String = format!(
                            "Speaking with `{}` ({}, {}).",
                            outcome.get_model_id(),
                            outcome.get_voice_name(),
                            outcome.get_backend_label()
                        );
                        Some(make_callout_result(
                            true,
                            msg.clone(),
                            VOICE_CALLOUT_TITLE,
                            msg,
                            DynamicTone::Success,
                            None,
                        ))
                    }
                    Err(err) => {
                        let msg: String = format!("TTS failed: {err}");
                        Some(with_plugin_i18n(
                            make_callout_result(
                                false,
                                msg.clone(),
                                VOICE_CALLOUT_TITLE,
                                msg,
                                DynamicTone::Destructive,
                                Some(VIEW_ID_VOICE),
                            ),
                            I18N_PLUGIN_REPLY_VOICE_TTS_FAILED,
                            &[(I18N_ARG_ERR, err.as_str())],
                        ))
                    }
                }
            }
            CMD_STT => {
                if args.is_empty() {
                    let msg: String = format!("Usage: `{CMD_STT_USAGE}`");
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            msg.clone(),
                            VOICE_CALLOUT_TITLE,
                            msg,
                            DynamicTone::Warning,
                            Some(VIEW_ID_VOICE),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_STT_USAGE)],
                    ));
                }
                match self.engine().transcribe_audio_file(Path::new(args)) {
                    Ok(outcome) => {
                        let msg: String = format!(
                            "Transcribed ({}, {}ms): {}",
                            outcome.get_model_id(),
                            outcome.get_duration_ms(),
                            outcome.get_text()
                        );
                        Some(make_callout_result(
                            true,
                            msg.clone(),
                            VOICE_CALLOUT_TITLE,
                            msg,
                            DynamicTone::Success,
                            None,
                        ))
                    }
                    Err(err) => {
                        let msg: String = format!("STT failed: {err}");
                        Some(with_plugin_i18n(
                            make_callout_result(
                                false,
                                msg.clone(),
                                VOICE_CALLOUT_TITLE,
                                msg,
                                DynamicTone::Destructive,
                                Some(VIEW_ID_VOICE),
                            ),
                            I18N_PLUGIN_REPLY_VOICE_STT_FAILED,
                            &[(I18N_ARG_ERR, err.as_str())],
                        ))
                    }
                }
            }
            CMD_LISTEN => {
                let sub: String = args.to_ascii_lowercase();
                if sub == VOICE_SUB_START {
                    match self.engine().start_mic_recording() {
                        Ok(wav_path) => {
                            let msg: String = format!(
                                "Microphone dictation started (`{}`). Run `/listen stop` to transcribe.",
                                wav_path.display()
                            );
                            Some(make_callout_result(
                                true,
                                msg.clone(),
                                VOICE_CALLOUT_TITLE,
                                msg,
                                DynamicTone::Primary,
                                Some(VIEW_ID_VOICE),
                            ))
                        }
                        Err(err) => {
                            let msg: String = format!("Start dictation failed: {err}");
                            Some(with_plugin_i18n(
                                make_callout_result(
                                    false,
                                    msg.clone(),
                                    VOICE_CALLOUT_TITLE,
                                    msg,
                                    DynamicTone::Destructive,
                                    Some(VIEW_ID_VOICE),
                                ),
                                I18N_PLUGIN_REPLY_VOICE_LISTEN_START_FAILED,
                                &[(I18N_ARG_ERR, err.as_str())],
                            ))
                        }
                    }
                } else if sub == VOICE_SUB_STOP {
                    match self.engine().stop_mic_recording_and_transcribe() {
                        Ok(outcome) => {
                            let msg: String = format!(
                                "Dictation transcribed ({}): {}",
                                outcome.get_model_id(),
                                outcome.get_text()
                            );
                            Some(make_callout_result(
                                true,
                                msg.clone(),
                                VOICE_CALLOUT_TITLE,
                                msg,
                                DynamicTone::Success,
                                None,
                            ))
                        }
                        Err(err) => {
                            let msg: String = format!("Stop dictation failed: {err}");
                            Some(with_plugin_i18n(
                                make_callout_result(
                                    false,
                                    msg.clone(),
                                    VOICE_CALLOUT_TITLE,
                                    msg,
                                    DynamicTone::Destructive,
                                    Some(VIEW_ID_VOICE),
                                ),
                                I18N_PLUGIN_REPLY_VOICE_LISTEN_STOP_FAILED,
                                &[(I18N_ARG_ERR, err.as_str())],
                            ))
                        }
                    }
                } else if sub == VOICE_SUB_CANCEL {
                    self.engine().cancel_mic_recording();
                    let msg: String = VOICE_MSG_CANCELLED.to_string();
                    Some(make_callout_result(
                        true,
                        msg.clone(),
                        VOICE_CALLOUT_TITLE,
                        msg,
                        DynamicTone::Neutral,
                        Some(VIEW_ID_VOICE),
                    ))
                } else if sub.is_empty() || sub == VOICE_SUB_STATUS {
                    let status: VoiceEngineStatus = self.engine().status();
                    let label: &str = if status.get_is_recording() {
                        VOICE_DELTA_RECORDING
                    } else {
                        VOICE_DELTA_IDLE
                    };
                    let mut res: PluginCommandResult = PluginCommandResult::new(
                        true,
                        format!(
                            "Dictation status: {label} (active STT: `{}`).",
                            status.get_active_stt_model()
                        ),
                    );
                    let _: &mut PluginCommandResult = res
                        .set_blocks(self.build_status_blocks())
                        .set_focus_view_id(Some(VIEW_ID_VOICE.to_string()));
                    Some(res)
                } else {
                    let msg: String = format!("Usage: `{CMD_LISTEN_USAGE}`");
                    Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            msg.clone(),
                            VOICE_CALLOUT_TITLE,
                            msg,
                            DynamicTone::Warning,
                            Some(VIEW_ID_VOICE),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_LISTEN_USAGE)],
                    ))
                }
            }
            _ => None,
        }
    }

    /// Executes `text_to_speech` and `speech_to_text` LLM agent tool calls through [`VoiceEngineHandle`].
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host execution context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Serialized synthesis/transcription outcome or error diagnostic.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let _: &mut PluginHostContext = host;
        let args_json: &str = request.get_arguments_json().as_str();
        match request.get_tool_name().as_str() {
            TOOL_TEXT_TO_SPEECH => {
                let Some(text) = extract_json_string(args_json, VOICE_JSON_KEY_TEXT) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{VOICE_JSON_KEY_TEXT}` argument."),
                    ));
                };
                let engine: VoiceEngineHandle = self.engine();
                let prev_cfg: VoiceConfig = engine.config();
                let voice_override: Option<String> =
                    extract_json_string(args_json, VOICE_JSON_KEY_VOICE);
                if let Some(voice) = voice_override.as_ref() {
                    let mut temp_cfg: VoiceConfig = prev_cfg.clone();
                    let _: &mut VoiceConfig = temp_cfg.set_tts_voice_name(voice.clone());
                    engine.update_config(temp_cfg);
                }
                let result: Result<VoiceSynthesisResult, String> = engine.speak_text(&text);
                if voice_override.is_some() {
                    engine.update_config(prev_cfg);
                }
                match result {
                    Ok(outcome) => {
                        let payload: String =
                            to_string(&outcome).unwrap_or_else(|_| outcome.get_model_id().clone());
                        Some(PluginToolCallResult::new(true, payload))
                    }
                    Err(err) => Some(PluginToolCallResult::new(false, err)),
                }
            }
            TOOL_SPEECH_TO_TEXT => {
                let Some(audio_path) = extract_json_string(args_json, VOICE_JSON_KEY_AUDIO_PATH)
                else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{VOICE_JSON_KEY_AUDIO_PATH}` argument."),
                    ));
                };
                let engine: VoiceEngineHandle = self.engine();
                let mut cfg: VoiceConfig = engine.config();
                if let Some(lang) = extract_json_string(args_json, VOICE_JSON_KEY_LANGUAGE) {
                    let _: &mut VoiceConfig = cfg.set_stt_language(lang);
                }
                match VoiceEngineHandle::transcribe_audio_file_with_config(
                    Path::new(&audio_path),
                    &cfg,
                    &engine.models_dir(),
                ) {
                    Ok(outcome) => {
                        let payload: String =
                            to_string(&outcome).unwrap_or_else(|_| outcome.get_text().clone());
                        Some(PluginToolCallResult::new(true, payload))
                    }
                    Err(err) => Some(PluginToolCallResult::new(false, err)),
                }
            }
            _ => None,
        }
    }
}
