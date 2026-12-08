use super::*;

/// Persistent `tokio::sync::RwLock`-backed session analytics store operations for [`AnalyticsStore`].
impl AnalyticsStore {
    /// Opens or initializes an [`AnalyticsStore`] persisted at `path`, hydrating existing events from disk.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Destination `analytics.json` file path.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready thread-safe analytics store handle.
    #[must_use]
    pub fn open(path: PathBuf) -> Self {
        let loaded: Vec<SessionUsageEvent> = load_analytics_events(&path);
        Self {
            path: Arc::new(RwLock::new(path)),
            events: Arc::new(RwLock::new(loaded)),
        }
    }

    /// Creates an [`AnalyticsStore`] wired to the default `~/.euv-agent/analytics.json` path.
    ///
    /// # Returns
    ///
    /// - `Self` - Default local analytics store.
    #[must_use]
    pub fn default_local() -> Self {
        Self::open(default_analytics_path())
    }

    /// Creates an isolated in-memory [`AnalyticsStore`] seeded with `initial_events` (no disk reads).
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Path label stored on the handle.
    /// - `Vec<SessionUsageEvent>` - Initial usage events.
    ///
    /// # Returns
    ///
    /// - `Self` - In-memory analytics store handle.
    #[must_use]
    pub fn from_events(path: PathBuf, initial_events: Vec<SessionUsageEvent>) -> Self {
        let mut clean: Vec<SessionUsageEvent> = initial_events
            .into_iter()
            .map(|ev: SessionUsageEvent| ev.sanitized())
            .collect();
        if clean.len() > ANALYTICS_MAX_EVENTS {
            let excess: usize = clean.len() - ANALYTICS_MAX_EVENTS;
            let _: Vec<SessionUsageEvent> = clean.drain(..excess).collect();
        }
        Self {
            path: Arc::new(RwLock::new(path)),
            events: Arc::new(RwLock::new(clean)),
        }
    }

    /// Returns the filesystem path backing this analytics store.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Configured `analytics.json` path.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        let Self { path, .. } = self;
        if let Ok(guard) = path.try_read() {
            return guard.clone();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| path.blocking_read().clone())
            } else {
                path.blocking_read().clone()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            path.try_read()
                .map(|guard: RwLockReadGuard<'_, PathBuf>| guard.clone())
                .unwrap_or_default()
        }
    }

    /// Rebinds this analytics store to `new_path` across all cloned handles and reloads persisted events from disk.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Relocated `analytics.json` persistence path.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of reloaded usage events.
    pub fn rebind_and_reload(&self, new_path: PathBuf) -> usize {
        let loaded: Vec<SessionUsageEvent> = load_analytics_events(&new_path);
        let count: usize = loaded.len();
        {
            let Self { path, .. } = self;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut pguard: RwLockWriteGuard<'_, PathBuf> = if Handle::try_current().is_ok() {
                    block_in_place(|| path.blocking_write())
                } else {
                    path.blocking_write()
                };
                *pguard = new_path;
            }
            #[cfg(target_arch = "wasm32")]
            {
                if let Ok(mut pguard) = path.try_write() {
                    *pguard = new_path;
                }
            }
        }
        let mut guard: RwLockWriteGuard<'_, Vec<SessionUsageEvent>> = self.write_events();
        *guard = loaded;
        count
    }

    /// Appends a sanitized [`SessionUsageEvent`], enforces the 20,000-event ring cap, and persists atomically to disk.
    ///
    /// # Arguments
    ///
    /// - `SessionUsageEvent` - Completed turn usage event to record.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when recorded and persisted cleanly.
    pub fn record_event(&self, event: SessionUsageEvent) -> Result<(), String> {
        let snapshot: Vec<SessionUsageEvent> = {
            let mut guard: RwLockWriteGuard<'_, Vec<SessionUsageEvent>> = self.write_events();
            guard.push(event.sanitized());
            if guard.len() > ANALYTICS_MAX_EVENTS {
                let excess: usize = guard.len() - ANALYTICS_MAX_EVENTS;
                let _: Vec<SessionUsageEvent> = guard.drain(..excess).collect();
            }
            guard.clone()
        };
        let target: PathBuf = self.path();
        save_analytics_events(&target, &snapshot)
    }

    /// Clears all recorded events in memory and persists an empty `analytics.json` array.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on atomic persistence.
    pub fn clear(&self) -> Result<(), String> {
        {
            let mut guard: RwLockWriteGuard<'_, Vec<SessionUsageEvent>> = self.write_events();
            guard.clear();
        }
        let target: PathBuf = self.path();
        save_analytics_events(&target, &[])
    }

    /// Returns a cloned snapshot of all retained [`SessionUsageEvent`] entries.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionUsageEvent>` - Chronological usage event history.
    #[must_use]
    pub fn events_snapshot(&self) -> Vec<SessionUsageEvent> {
        let guard: RwLockReadGuard<'_, Vec<SessionUsageEvent>> = self.read_events();
        guard.clone()
    }

    /// Returns the number of currently retained usage events.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of retained events.
    #[must_use]
    pub fn event_count(&self) -> usize {
        let guard: RwLockReadGuard<'_, Vec<SessionUsageEvent>> = self.read_events();
        guard.len()
    }

    /// Aggregates stored usage events using the host local timezone offset.
    ///
    /// # Arguments
    ///
    /// - `AnalyticsGranularity` - Selected time-series granularity.
    /// - `u64` - Reference current Unix UTC timestamp in seconds.
    /// - `Option<&str>` - Optional model filter (`None` or `"all"` includes all models).
    ///
    /// # Returns
    ///
    /// - `AnalyticsDashboardSnapshot` - Aggregated dashboard snapshot.
    #[must_use]
    pub fn aggregate(
        &self,
        granularity: AnalyticsGranularity,
        now_epoch_secs: u64,
        model_filter: Option<&str>,
    ) -> AnalyticsDashboardSnapshot {
        self.aggregate_with_tz_offset(
            granularity,
            now_epoch_secs,
            model_filter,
            local_tz_offset_secs(),
        )
    }

    /// Aggregates stored usage events using an explicit timezone offset in seconds (ideal for deterministic tests).
    ///
    /// # Arguments
    ///
    /// - `AnalyticsGranularity` - Selected time-series granularity.
    /// - `u64` - Reference current Unix UTC timestamp in seconds.
    /// - `Option<&str>` - Optional model filter.
    /// - `i32` - Timezone offset from UTC in seconds.
    ///
    /// # Returns
    ///
    /// - `AnalyticsDashboardSnapshot` - Aggregated dashboard snapshot.
    #[must_use]
    pub fn aggregate_with_tz_offset(
        &self,
        granularity: AnalyticsGranularity,
        now_epoch_secs: u64,
        model_filter: Option<&str>,
        tz_offset_secs: i32,
    ) -> AnalyticsDashboardSnapshot {
        let guard: RwLockReadGuard<'_, Vec<SessionUsageEvent>> = self.read_events();
        aggregate_session_usage(
            guard.as_slice(),
            granularity,
            now_epoch_secs,
            model_filter,
            tz_offset_secs,
        )
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, Vec<SessionUsageEvent>>` - Shared read guard.
    fn read_events(&self) -> RwLockReadGuard<'_, Vec<SessionUsageEvent>> {
        let Self { events, .. } = self;
        if let Ok(guard) = events.try_read() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| events.blocking_read())
            } else {
                events.blocking_read()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            events.try_read().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, Vec<SessionUsageEvent>>` - Exclusive write guard.
    fn write_events(&self) -> RwLockWriteGuard<'_, Vec<SessionUsageEvent>> {
        let Self { events, .. } = self;
        if let Ok(guard) = events.try_write() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| events.blocking_write())
            } else {
                events.blocking_write()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            events.try_write().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }
}
