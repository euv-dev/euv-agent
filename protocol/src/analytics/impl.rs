use super::*;

/// Granularity metadata and segmented-index conversion helpers for [`AnalyticsGranularity`].
impl AnalyticsGranularity {
    /// Returns the concise UI tab/segmented label for this granularity.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact label (`"Min"`, `"Hour"`, `"Day"`, `"Month"`, `"Year"`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Minute => ANALYTICS_GRAN_MINUTE_LABEL,
            Self::Hour => ANALYTICS_GRAN_HOUR_LABEL,
            Self::Day => ANALYTICS_GRAN_DAY_LABEL,
            Self::Month => ANALYTICS_GRAN_MONTH_LABEL,
            Self::Year => ANALYTICS_GRAN_YEAR_LABEL,
        }
    }

    /// Returns the fixed number of chronological buckets rendered for this granularity.
    ///
    /// # Returns
    ///
    /// - `usize` - Bucket count (`60`, `24`, `30`, `12`, or `5`).
    #[must_use]
    pub fn bucket_count(self) -> usize {
        match self {
            Self::Minute => ANALYTICS_BUCKETS_MINUTE,
            Self::Hour => ANALYTICS_BUCKETS_HOUR,
            Self::Day => ANALYTICS_BUCKETS_DAY,
            Self::Month => ANALYTICS_BUCKETS_MONTH,
            Self::Year => ANALYTICS_BUCKETS_YEAR,
        }
    }

    /// Returns all five granularities in canonical segmented-control display order.
    ///
    /// # Returns
    ///
    /// - `[Self; 5]` - Ordered granularity array (`Minute`, `Hour`, `Day`, `Month`, `Year`).
    #[must_use]
    pub fn all() -> [Self; 5] {
        [Self::Minute, Self::Hour, Self::Day, Self::Month, Self::Year]
    }

    /// Converts this granularity into its canonical segmented-control index (`0..=4`).
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based segmented index.
    #[must_use]
    pub fn to_index(self) -> usize {
        match self {
            Self::Minute => 0,
            Self::Hour => 1,
            Self::Day => 2,
            Self::Month => 3,
            Self::Year => 4,
        }
    }

    /// Resolves a zero-based segmented-control index back into [`AnalyticsGranularity`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based segmented index.
    ///
    /// # Returns
    ///
    /// - `Self` - Matching granularity (defaulting to `Day` when out of bounds).
    #[must_use]
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Minute,
            1 => Self::Hour,
            2 => Self::Day,
            3 => Self::Month,
            4 => Self::Year,
            _ => Self::Day,
        }
    }
}

/// Display label helper for [`UsageEventSource`].
impl UsageEventSource {
    /// Returns the human-readable category name for this usage event source.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"Chat"`, `"Scheduled"`, or `"SubAgent"`.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Chat => ANALYTICS_SOURCE_CHAT_LABEL,
            Self::Scheduled => ANALYTICS_SOURCE_SCHEDULED_LABEL,
            Self::SubAgent => ANALYTICS_SOURCE_SUBAGENT_LABEL,
        }
    }
}

/// Sanitization and normalization helpers for [`SessionUsageEvent`].
impl SessionUsageEvent {
    /// Returns the optional remote paired PC identifier when this event originated on a controlled remote host.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Remote paired PC identifier slice, or `None` for local usage events.
    #[must_use]
    pub fn try_get_remote_pc_id(&self) -> Option<&str> {
        let Self { remote_pc_id, .. } = self;
        remote_pc_id.as_deref()
    }

    /// Returns the optional parent thread identifier when this event originated from a delegated sub-agent.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Parent thread identifier slice when present.
    #[must_use]
    pub fn try_get_parent_thread_id(&self) -> Option<&str> {
        let Self {
            parent_thread_id, ..
        } = self;
        parent_thread_id.as_deref()
    }

    /// Returns a normalized copy with trimmed metadata and consistent `total_tokens`.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized usage event ready for persistence and aggregation.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut next: Self = self.clone();
        let trimmed_remote: Option<String> = self
            .try_get_remote_pc_id()
            .map(str::trim)
            .filter(|val: &&str| !val.is_empty())
            .map(str::to_string);
        let trimmed_parent: Option<String> = self
            .try_get_parent_thread_id()
            .map(str::trim)
            .filter(|val: &&str| !val.is_empty())
            .map(str::to_string);
        let raw_cost: f64 = self.get_estimated_cost();
        let safe_cost: f64 = if raw_cost.is_finite() && raw_cost >= 0.0 {
            raw_cost
        } else {
            0.0
        };
        let _: &mut Self = next
            .set_thread_id(self.get_thread_id().trim().to_string())
            .set_thread_title(self.get_thread_title().trim().to_string())
            .set_provider_name(self.get_provider_name().trim().to_string())
            .set_model_id(self.get_model_id().trim().to_string())
            .set_remote_pc_id(trimmed_remote)
            .set_parent_thread_id(trimmed_parent)
            .set_estimated_cost(safe_cost);
        let summed: u64 = next
            .get_prompt_tokens()
            .saturating_add(next.get_completion_tokens());
        if next.get_total_tokens() < summed {
            let _: &mut Self = next.set_total_tokens(summed);
        }
        if next.get_uncached_prompt_tokens() == 0 && next.get_prompt_tokens() > 0 {
            let derived_uncached: u64 = next
                .get_prompt_tokens()
                .saturating_sub(next.get_cache_read_tokens());
            let _: &mut Self = next.set_uncached_prompt_tokens(derived_uncached);
        }
        next
    }
}

/// Factory helpers for [`AnalyticsDashboardSnapshot`].
impl AnalyticsDashboardSnapshot {
    /// Builds an empty analytics dashboard snapshot initialized to `granularity`.
    ///
    /// # Arguments
    ///
    /// - `AnalyticsGranularity` - Target time-series granularity.
    ///
    /// # Returns
    ///
    /// - `Self` - Zeroed dashboard snapshot.
    #[must_use]
    pub fn empty(granularity: AnalyticsGranularity) -> Self {
        let mut snap: Self = Self::default();
        let _: &mut Self = snap.set_granularity(granularity);
        snap
    }
}
