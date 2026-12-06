use super::*;

/// Behavioral methods for [`SwarmMemberState`].
impl SwarmMemberState {
    /// Returns the human-readable status label for UI lanes and badges.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Status label string.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Waiting => SWARM_STATE_WAITING,
            Self::Working => SWARM_STATE_WORKING,
            Self::Stopped => SWARM_STATE_STOPPED,
            Self::Killed => SWARM_STATE_KILLED,
        }
    }
}

/// Behavioral methods for [`SwarmWorkspaceMode`].
impl SwarmWorkspaceMode {
    /// Parses a workspace isolation string (`inherit`, `share`, `branch`).
    ///
    /// # Arguments
    ///
    /// - `&str` - User or CLI workspace mode string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed workspace mode variant if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            SWARM_WS_INHERIT => Some(Self::Inherit),
            SWARM_WS_SHARE => Some(Self::Share),
            SWARM_WS_BRANCH => Some(Self::Branch),
            _ => None,
        }
    }

    /// Returns the canonical lowercase identifier for this workspace mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Workspace mode identifier.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inherit => SWARM_WS_INHERIT,
            Self::Share => SWARM_WS_SHARE,
            Self::Branch => SWARM_WS_BRANCH,
        }
    }
}

/// Accessor helpers for optional fields on [`SwarmMember`].
impl SwarmMember {
    /// Returns the optional member name whose conversation history was forked.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fork source member name if present.
    #[must_use]
    pub fn forked_from_name(&self) -> Option<&str> {
        let Self { forked_from, .. } = self;
        forked_from.as_deref()
    }
}

/// Accessor helpers for optional fields on [`SwarmSpawnSpec`].
impl SwarmSpawnSpec {
    /// Returns the optional requested model override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested model name if supplied.
    #[must_use]
    pub fn requested_model(&self) -> Option<&str> {
        let Self { model, .. } = self;
        model.as_deref()
    }

    /// Returns the optional fork source member name.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fork source name if supplied.
    #[must_use]
    pub fn fork_source(&self) -> Option<&str> {
        let Self { fork, .. } = self;
        fork.as_deref()
    }
}

/// State-machine operations for [`SwarmSession`].
impl SwarmSession {
    /// Initializes an idle swarm session bound to `coordinator_model`.
    ///
    /// # Arguments
    ///
    /// - `String` - Coordinator model identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean inactive swarm session ready for activation.
    #[must_use]
    pub fn new_idle(coordinator_model: String) -> Self {
        let mut session: Self = Self::new(String::new(), String::new(), false, coordinator_model);
        session.set_next_msg_id(1);
        session
    }

    /// Sets the swarm title (coordinator-only invariant).
    ///
    /// # Arguments
    ///
    /// - `&str` - Roster actor requesting the title update.
    /// - `String` - New swarm title.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or permission error.
    pub fn rename_swarm(&mut self, actor: &str, title: String) -> Result<(), String> {
        if actor != SWARM_COORDINATOR_NAME {
            return Err(ERR_SWARM_COORDINATOR_ONLY_TITLE.to_string());
        }
        self.set_title(title);
        self.set_active(true);
        Ok(())
    }

    /// Spawns one worker, `n` homogeneous copies, or sharded task workers, posting each brief publicly on the board.
    ///
    /// # Arguments
    ///
    /// - `SwarmSpawnSpec` - Spawn specification including brief, workspace mode, count/tasks, and requester.
    /// - `&str` - Base workspace directory path for inherited workspaces.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SwarmMember>, String>` - Newly created roster entries or validation error.
    pub fn spawn_workers(
        &mut self,
        spec: SwarmSpawnSpec,
        base_workspace: &str,
        timestamp: &str,
    ) -> Result<Vec<SwarmMember>, String> {
        let trimmed_brief: &str = spec.get_brief().trim();
        if trimmed_brief.is_empty() {
            return Err(ERR_SWARM_EMPTY_BODY.to_string());
        }
        let requester: String = if spec.get_requested_by().trim().is_empty() {
            SWARM_COORDINATOR_NAME.to_string()
        } else {
            spec.get_requested_by().trim().to_string()
        };
        let pinned_model: String = if requester == SWARM_COORDINATOR_NAME {
            spec.requested_model()
                .filter(|val: &&str| !val.trim().is_empty())
                .map(|val: &str| val.trim().to_string())
                .unwrap_or_else(|| self.get_coordinator_model().clone())
        } else {
            self.get_coordinator_model().clone()
        };
        let mut planned: Vec<(String, String)> = Vec::new();
        if !spec.get_tasks().is_empty() {
            for (idx, slice_target) in spec.get_tasks().iter().enumerate() {
                let worker_name: String = format!("{}-{}", spec.get_name(), idx + 1);
                let combined: String = format!("{trimmed_brief}\nTarget slice: {slice_target}");
                planned.push((worker_name, combined));
            }
        } else if spec.get_count() > 1 {
            for idx in 1..=spec.get_count() {
                let worker_name: String = format!("{}-{idx}", spec.get_name());
                planned.push((worker_name, trimmed_brief.to_string()));
            }
        } else {
            planned.push((spec.get_name().clone(), trimmed_brief.to_string()));
        }
        for (candidate_name, _) in planned.iter() {
            validate_swarm_member_name(candidate_name)?;
            if self
                .get_members()
                .iter()
                .any(|existing: &SwarmMember| existing.get_name() == candidate_name)
            {
                return Err(ERR_SWARM_DUPLICATE_MEMBER.to_string());
            }
        }
        let ws_mode: SwarmWorkspaceMode = spec.get_workspace();
        let fork_ref: Option<String> = spec.fork_source().map(|val: &str| val.to_string());
        let mut spawned: Vec<SwarmMember> = Vec::with_capacity(planned.len());
        let mut group_members: Vec<String> = Vec::with_capacity(planned.len());
        for (worker_name, worker_brief) in planned.into_iter() {
            let ws_path: String = match ws_mode {
                SwarmWorkspaceMode::Inherit => base_workspace.to_string(),
                SwarmWorkspaceMode::Share | SwarmWorkspaceMode::Branch => {
                    format!("{base_workspace}/.euv-swarm/{worker_name}")
                }
            };
            let mut member: SwarmMember = SwarmMember::new(
                worker_name.clone(),
                requester.clone(),
                pinned_model.clone(),
                SwarmMemberState::Working,
                ws_mode,
                worker_brief.clone(),
            );
            member.set_workspace_path(ws_path);
            member.set_forked_from(fork_ref.clone());
            member.set_started_at(timestamp.to_string());
            member.set_last_activity(timestamp.to_string());
            self.get_mut_members().push(member.clone());
            spawned.push(member);
            group_members.push(worker_name.clone());
            let post_text: String = format!("@{worker_name} {worker_brief}");
            let _: SwarmBoardMessage = self.post_message(&requester, post_text, timestamp)?;
        }
        let group_id: String = format!("grp-{}", self.get_work_groups().len() + 1);
        self.get_mut_work_groups().push(SwarmWorkGroup::new(
            group_id,
            spec.get_name().clone(),
            group_members,
            SWARM_DEFAULT_GROUP_STATUS.to_string(),
        ));
        self.set_active(true);
        Ok(spawned)
    }

    /// Posts a public message onto the shared Swarm board, reviving `Stopped` mentioned workers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sender roster name.
    /// - `String` - Message body text.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<SwarmBoardMessage, String>` - Recorded board message or validation error.
    pub fn post_message(
        &mut self,
        sender: &str,
        body: String,
        timestamp: &str,
    ) -> Result<SwarmBoardMessage, String> {
        let trimmed: &str = body.trim();
        if trimmed.is_empty() {
            return Err(ERR_SWARM_EMPTY_BODY.to_string());
        }
        let (mentions, broadcast_all): (Vec<String>, bool) = extract_board_mentions(trimmed);
        for member in self.get_mut_members().iter_mut() {
            let targeted: bool = broadcast_all
                || mentions
                    .iter()
                    .any(|target: &String| target == member.get_name());
            if targeted && member.get_state() != SwarmMemberState::Killed {
                if member.get_state() == SwarmMemberState::Stopped
                    || member.get_state() == SwarmMemberState::Waiting
                {
                    member.set_state(SwarmMemberState::Working);
                }
                member.set_last_activity(timestamp.to_string());
            }
        }
        let msg_id: u64 = self.get_next_msg_id();
        self.set_next_msg_id(msg_id.saturating_add(1));
        let record: SwarmBoardMessage = SwarmBoardMessage::new(
            msg_id,
            sender.to_string(),
            mentions,
            broadcast_all,
            trimmed.to_string(),
            timestamp.to_string(),
        );
        let board: &mut Vec<SwarmBoardMessage> = self.get_mut_board();
        board.push(record.clone());
        if board.len() > SWARM_MAX_BOARD_MESSAGES {
            let overflow: usize = board.len() - SWARM_MAX_BOARD_MESSAGES;
            let _: Vec<SwarmBoardMessage> = board.drain(0..overflow).collect();
        }
        self.set_active(true);
        Ok(record)
    }

    /// Permanently kills `target` if authorized (`coordinator` may kill any worker; workers may kill only helpers they spawned).
    ///
    /// # Arguments
    ///
    /// - `&str` - Actor requesting termination.
    /// - `&str` - Target worker roster name.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<SwarmMember, String>` - Updated killed member snapshot for workspace cleanup.
    pub fn kill_worker(
        &mut self,
        actor: &str,
        target: &str,
        timestamp: &str,
    ) -> Result<SwarmMember, String> {
        let maybe_idx: Option<usize> = self
            .get_members()
            .iter()
            .position(|member: &SwarmMember| member.get_name() == target);
        let Some(idx) = maybe_idx else {
            return Err(ERR_SWARM_MEMBER_NOT_FOUND.to_string());
        };
        let owner_matches: bool =
            actor == SWARM_COORDINATOR_NAME || self.get_members()[idx].get_owner() == actor;
        if !owner_matches {
            return Err(ERR_SWARM_KILL_FORBIDDEN.to_string());
        }
        let member: &mut SwarmMember = &mut self.get_mut_members()[idx];
        member.set_state(SwarmMemberState::Killed);
        member.set_last_activity(timestamp.to_string());
        Ok(member.clone())
    }

    /// Transitions a non-killed worker between `Waiting`, `Working`, and `Stopped`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target worker roster name.
    /// - `SwarmMemberState` - Next lifecycle state.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when updated or error when unknown/already killed.
    pub fn update_member_state(
        &mut self,
        name: &str,
        next_state: SwarmMemberState,
        timestamp: &str,
    ) -> Result<(), String> {
        let Some(member) = self
            .get_mut_members()
            .iter_mut()
            .find(|item: &&mut SwarmMember| item.get_name() == name)
        else {
            return Err(ERR_SWARM_MEMBER_NOT_FOUND.to_string());
        };
        if member.get_state() == SwarmMemberState::Killed && next_state != SwarmMemberState::Killed
        {
            return Err(ERR_SWARM_MEMBER_KILLED.to_string());
        }
        member.set_state(next_state);
        member.set_last_activity(timestamp.to_string());
        Ok(())
    }
}
