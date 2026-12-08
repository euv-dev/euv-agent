use super::*;

/// Lifecycle and UI display helpers for [`ChatExecutionMode`].
impl ChatExecutionMode {
    /// Returns `true` when an explicit chat mode (`/swarm`, `/goal`, `/loop`, or `/plan`) is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` in `Standard` mode and `true` in all specialized modes.
    #[must_use]
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::Standard)
    }

    /// Returns the short canonical mode name for badges and telemetry.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical mode label.
    #[must_use]
    pub fn mode_label(&self) -> &'static str {
        match self {
            Self::Standard => CHAT_MODE_LABEL_STANDARD,
            Self::Swarm { .. } => CHAT_MODE_LABEL_SWARM,
            Self::Goal { .. } => CHAT_MODE_LABEL_GOAL,
            Self::Loop { .. } => CHAT_MODE_LABEL_LOOP,
            Self::Plan { .. } => CHAT_MODE_LABEL_PLAN,
        }
    }

    /// Formats the compact single-row badge text displayed in the inline Chat Mode Banner.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted badge text (for example `"Goal · 2/12"` or `"Loop · #3 · 30s"`).
    #[must_use]
    pub fn badge_label(&self) -> String {
        match self {
            Self::Standard => CHAT_MODE_LABEL_STANDARD.to_string(),
            Self::Swarm { .. } => CHAT_MODE_LABEL_SWARM.to_string(),
            Self::Goal {
                iteration,
                max_iterations,
                verified,
                ..
            } => {
                if *verified {
                    format!("{CHAT_MODE_LABEL_GOAL} · {GOAL_BADGE_VERIFIED_SUFFIX}")
                } else {
                    format!("{CHAT_MODE_LABEL_GOAL} · {iteration}/{max_iterations}")
                }
            }
            Self::Loop {
                interval_secs,
                max_iterations,
                completed_runs,
                ..
            } => {
                let cadence: String =
                    if *interval_secs >= 3600 && interval_secs.is_multiple_of(3600) {
                        format!("{}{LOOP_UNIT_HOURS}", interval_secs / 3600)
                    } else if *interval_secs >= 60 && interval_secs.is_multiple_of(60) {
                        format!("{}{LOOP_UNIT_MINUTES}", interval_secs / 60)
                    } else {
                        format!("{interval_secs}{LOOP_UNIT_SECONDS}")
                    };
                if *max_iterations > 0 {
                    format!(
                        "{CHAT_MODE_LABEL_LOOP} · {completed_runs}/{max_iterations} · {cadence}"
                    )
                } else {
                    format!("{CHAT_MODE_LABEL_LOOP} · #{completed_runs} · {cadence}")
                }
            }
            Self::Plan { .. } => CHAT_MODE_LABEL_PLAN.to_string(),
        }
    }

    /// Returns the concise human-readable objective or title summary for the inline Chat Mode Banner.
    ///
    /// # Returns
    ///
    /// - `String` - Single-line mode summary caption.
    #[must_use]
    pub fn summary_text(&self) -> String {
        match self {
            Self::Standard => String::new(),
            Self::Swarm { title, .. } => {
                let trimmed: &str = title.trim();
                if trimmed.is_empty() {
                    DEFAULT_SWARM_BOARD_TITLE.to_string()
                } else {
                    trimmed.to_string()
                }
            }
            Self::Goal { objective, .. } => objective.trim().to_string(),
            Self::Loop { prompt, .. } => prompt.trim().to_string(),
            Self::Plan { objective } => {
                let trimmed: &str = objective.trim();
                if trimmed.is_empty() {
                    PLAN_DEFAULT_SUMMARY.to_string()
                } else {
                    trimmed.to_string()
                }
            }
        }
    }

    /// Returns `true` when the active mode enforces read-only planning posture.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` in `Plan` mode.
    #[must_use]
    pub fn is_read_only(&self) -> bool {
        matches!(self, Self::Plan { .. })
    }

    /// Returns `true` when inline Swarm mode is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` in `Swarm` mode.
    #[must_use]
    pub fn is_swarm(&self) -> bool {
        matches!(self, Self::Swarm { .. })
    }

    /// Returns `true` when inline Swarm mode is active and its collapsible board card is expanded.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `Swarm { board_open: true, .. }`.
    #[must_use]
    pub fn is_swarm_board_open(&self) -> bool {
        matches!(
            self,
            Self::Swarm {
                board_open: true,
                ..
            }
        )
    }

    /// Toggles the inline Swarm Board expanded state when in `Swarm` mode.
    ///
    /// # Returns
    ///
    /// - `bool` - Resulting `board_open` state (`false` when not in `Swarm` mode).
    pub fn toggle_swarm_board(&mut self) -> bool {
        if let Self::Swarm { board_open, .. } = self {
            *board_open = !*board_open;
            return *board_open;
        }
        false
    }
}

/// Display and lifecycle helpers for [`SwarmWorkerState`].
impl SwarmWorkerState {
    /// Returns the human-readable badge label for this worker state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical state label.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Working => SWARM_WORKER_LABEL_WORKING,
            Self::Waiting => SWARM_WORKER_LABEL_WAITING,
            Self::Done => SWARM_WORKER_LABEL_DONE,
            Self::Killed => SWARM_WORKER_LABEL_KILLED,
        }
    }

    /// Returns `true` when the worker is no longer active (`Done` or `Killed`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for terminal worker states.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Killed)
    }
}

/// Roster aggregation helpers for [`SwarmBoardSnapshot`].
impl SwarmBoardSnapshot {
    /// Counts non-killed workers present on the board roster.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of living (`Working`, `Waiting`, or `Done`) workers.
    #[must_use]
    pub fn active_worker_count(&self) -> usize {
        self.get_workers()
            .iter()
            .filter(|entry: &&SwarmWorkerEntry| entry.get_state() != SwarmWorkerState::Killed)
            .count()
    }

    /// Counts workers currently in [`SwarmWorkerState::Working`].
    ///
    /// # Returns
    ///
    /// - `usize` - Number of actively working roster members.
    #[must_use]
    pub fn working_worker_count(&self) -> usize {
        self.get_workers()
            .iter()
            .filter(|entry: &&SwarmWorkerEntry| entry.get_state() == SwarmWorkerState::Working)
            .count()
    }
}
