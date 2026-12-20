use super::*;

/// Construction and rendering helpers for [`SchedulesPlugin`].
impl SchedulesPlugin {
    /// Creates the optional `builtin.schedules` plugin instance with zero active tasks (zero idle wakeups).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SchedulesPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_SCHEDULES.to_string(),
            SCHEDULES_NAME.to_string(),
            SCHEDULES_DESC.to_string(),
            PluginCategory::Automation,
            SCHEDULES_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::BackgroundTick,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_BUILTIN_SCHEDULES,
            SCHEDULES_VIEW_TITLE,
            SCHEDULES_ICON,
            SIDEBAR_ORDER_SCHEDULES,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_SCHEDULE,
            CMD_SCHEDULE_USAGE,
            CMD_SCHEDULE_DESC,
            &[CMD_SCHEDULES_ALIAS],
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self {
            manifest,
            tasks: Vec::new(),
            next_seq: 1,
        }
    }

    /// Builds a [`DynamicUiBlock::DataTable`] summarizing all configured scheduled tasks.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Rendered schedules table block.
    #[must_use]
    fn build_table_block(&self) -> DynamicUiBlock {
        let columns: Vec<String> = vec![
            COL_ID.to_string(),
            COL_INTERVAL.to_string(),
            COL_RUNS.to_string(),
            COL_PROMPT.to_string(),
        ];
        let rows: Vec<Vec<String>> = self
            .get_tasks()
            .iter()
            .map(|entry: &ScheduledTaskEntry| {
                let secs: u64 = entry.get_interval_ms() / MS_PER_SECOND;
                vec![
                    entry.get_id().clone(),
                    format!("{secs}s"),
                    entry.get_run_count().to_string(),
                    entry.get_prompt().clone(),
                ]
            })
            .collect();
        DynamicUiBlock::DataTable {
            title: TABLE_SCHEDULES_TITLE.to_string(),
            columns,
            rows,
        }
    }
}

/// [`AgentPlugin`] implementation for [`SchedulesPlugin`].
impl AgentPlugin for SchedulesPlugin {
    /// Returns the immutable manifest for `builtin.schedules`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/schedule` and `/schedules` commands (`add`, `list`, `clear`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured schedules summary or mutation result.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        if trigger != CMD_SCHEDULE && trigger != CMD_SCHEDULES_ALIAS {
            return None;
        }
        let args: &str = request.get_args().trim();
        let mut parts: SplitWhitespace<'_> = args.split_whitespace();
        let sub: &str = parts.next().unwrap_or("");
        if sub.eq_ignore_ascii_case(SUBCMD_CLEAR) {
            self.get_mut_tasks().clear();
            return Some(make_callout_result(
                true,
                EMPTY_SCHEDULES_MSG.to_string(),
                CALLOUT_SCHEDULES_TITLE,
                EMPTY_SCHEDULES_MSG.to_string(),
                DynamicTone::Neutral,
                Some(VIEW_ID_BUILTIN_SCHEDULES),
            ));
        }
        if sub.eq_ignore_ascii_case(SUBCMD_ADD) {
            let secs: u64 = parts
                .next()
                .and_then(|tok: &str| tok.parse::<u64>().ok())
                .filter(|v: &u64| *v > 0)
                .unwrap_or(DEFAULT_INTERVAL_SECS);
            let prompt_parts: Vec<&str> = parts.collect();
            let prompt: String = prompt_parts.join(" ");
            if prompt.trim().is_empty() {
                return Some(with_plugin_i18n(
                    make_callout_result(
                        false,
                        format!("Usage: `{CMD_SCHEDULE_USAGE}`"),
                        CALLOUT_SCHEDULES_TITLE,
                        format!("Missing prompt. Usage: {CMD_SCHEDULE_USAGE}"),
                        DynamicTone::Warning,
                        Some(VIEW_ID_BUILTIN_SCHEDULES),
                    ),
                    I18N_PLUGIN_REPLY_USAGE,
                    &[(I18N_ARG_CMD, CMD_SCHEDULE_USAGE)],
                ));
            }
            let seq: u64 = self.get_next_seq();
            let _: &mut Self = self.set_next_seq(seq.saturating_add(1));
            let interval_ms: u64 = secs.saturating_mul(MS_PER_SECOND);
            let now_ms: u64 = current_epoch_ms();
            let id: String = format!("{SCHEDULE_ID_PREFIX}{seq}");
            let entry: ScheduledTaskEntry = ScheduledTaskEntry::new(
                id.clone(),
                prompt,
                interval_ms,
                now_ms.saturating_add(interval_ms),
                0,
                true,
            );
            self.get_mut_tasks().push(entry);
            let table: DynamicUiBlock = self.build_table_block();
            let interval_str: String = format!("{secs}s");
            let mut res: PluginCommandResult =
                PluginCommandResult::new(true, format!("Scheduled `{id}` every `{interval_str}`."));
            let _: &mut PluginCommandResult = res
                .set_blocks(vec![table])
                .set_focus_view_id(Some(VIEW_ID_BUILTIN_SCHEDULES.to_string()))
                .set_i18n_payload(
                    I18N_PLUGIN_REPLY_SCHED_CREATED,
                    &[
                        (I18N_ARG_ID, id.as_str()),
                        (I18N_ARG_INTERVAL, interval_str.as_str()),
                    ],
                );
            return Some(res);
        }
        if self.get_tasks().is_empty() {
            return Some(make_callout_result(
                true,
                EMPTY_SCHEDULES_MSG.to_string(),
                CALLOUT_SCHEDULES_TITLE,
                EMPTY_SCHEDULES_MSG.to_string(),
                DynamicTone::Neutral,
                Some(VIEW_ID_BUILTIN_SCHEDULES),
            ));
        }
        let count: usize = self.get_tasks().len();
        let count_str: String = count.to_string();
        let table: DynamicUiBlock = self.build_table_block();
        let mut res: PluginCommandResult =
            PluginCommandResult::new(true, format!("{count} scheduled task(s) armed."));
        let _: &mut PluginCommandResult = res
            .set_blocks(vec![table])
            .set_focus_view_id(Some(VIEW_ID_BUILTIN_SCHEDULES.to_string()))
            .set_i18n_payload(
                I18N_PLUGIN_REPLY_SCHED_LIST,
                &[(I18N_ARG_COUNT, count_str.as_str())],
            );
        Some(res)
    }

    /// Fires any scheduled tasks whose `next_run_ms <= now_ms` and advances their next deadlines.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    /// - `&mut PluginHostContext` - Mutable host context for event publication.
    ///
    /// # Returns
    ///
    /// - `PluginTickOutcome` - [`PluginTickOutcome::Updated`] if any schedule fired, else [`PluginTickOutcome::Idle`].
    fn background_tick(&mut self, now_ms: u64, host: &mut PluginHostContext) -> PluginTickOutcome {
        let mut fired_any: bool = false;
        for task in self.get_mut_tasks().iter_mut() {
            if !task.get_active() || now_ms < task.get_next_run_ms() {
                continue;
            }
            let next_runs: u64 = task.get_run_count().saturating_add(1);
            let next_due: u64 = now_ms.saturating_add(task.get_interval_ms().max(1));
            let _: &mut ScheduledTaskEntry =
                task.set_run_count(next_runs).set_next_run_ms(next_due);
            let id: String = task.get_id().clone();
            let prompt: String = task.get_prompt().clone();
            let _: u64 = host.publish_event(
                PLUGIN_ID_BUILTIN_SCHEDULES,
                PluginEventKind::Custom,
                format!("Scheduled task `{id}` triggered: {prompt}"),
            );
            fired_any = true;
        }
        if fired_any {
            PluginTickOutcome::Updated
        } else {
            PluginTickOutcome::Idle
        }
    }

    /// Computes exact remaining milliseconds until the earliest active schedule, or `None` when idle.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Shortest wakeup delay in milliseconds or `None` for zero-wakeup idle sleep.
    fn next_tick_delay_ms(&self, now_ms: u64) -> Option<u64> {
        let mut min_delay: Option<u64> = None;
        for task in self.get_tasks().iter() {
            if !task.get_active() {
                continue;
            }
            let delay: u64 = task.get_next_run_ms().saturating_sub(now_ms);
            min_delay = Some(match min_delay {
                Some(cur) => cur.min(delay),
                None => delay,
            });
        }
        min_delay
    }
}
