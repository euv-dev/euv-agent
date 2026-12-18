use super::*;

/// Returns the default local persistence path (`~/.euv-agent/analytics.json`) for session usage analytics.
///
/// # Returns
///
/// - `PathBuf` - Resolved local analytics JSON file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_analytics_path() -> PathBuf {
    default_persistent_data_dir().join(ANALYTICS_FILE_NAME)
}

/// Returns the relative fallback analytics persistence path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `analytics.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_analytics_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(ANALYTICS_FILE_NAME)
}

/// Loads persisted local [`SessionUsageEvent`] records from `path`, returning sanitized entries capped at [`ANALYTICS_MAX_EVENTS`].
///
/// # Arguments
///
/// - `&Path` - Source `analytics.json` file path.
///
/// # Returns
///
/// - `Vec<SessionUsageEvent>` - Loaded and sanitized usage events (empty when absent or unreadable).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_analytics_events(path: &Path) -> Vec<SessionUsageEvent> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut parsed: Vec<SessionUsageEvent> = from_str::<Vec<SessionUsageEvent>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .map(|ev: SessionUsageEvent| ev.sanitized())
        .collect();
    if parsed.len() > ANALYTICS_MAX_EVENTS {
        let excess: usize = parsed.len() - ANALYTICS_MAX_EVENTS;
        let _: Vec<SessionUsageEvent> = parsed.drain(..excess).collect();
    }
    parsed
}

/// Returns an empty in-memory event list on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored file path on WebAssembly.
///
/// # Returns
///
/// - `Vec<SessionUsageEvent>` - Empty vector.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_analytics_events(path: &Path) -> Vec<SessionUsageEvent> {
    let _: &Path = path;
    Vec::new()
}

/// Atomically persists local [`SessionUsageEvent`] records to `path` via temp-file write and rename.
///
/// # Arguments
///
/// - `&Path` - Destination `analytics.json` file path.
/// - `&[SessionUsageEvent]` - Usage events slice to serialize.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic commit or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_analytics_events(
    path: &Path,
    events: &[SessionUsageEvent],
) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create analytics dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(events)
        .map_err(|err: Error| format!("serialize analytics events failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(ANALYTICS_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp analytics failed: {err}"))?;
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit analytics file failed: {err}"))
}

/// No-op analytics persistence stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on WebAssembly.
/// - `&[SessionUsageEvent]` - Ignored events slice on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_analytics_events(
    path: &Path,
    events: &[SessionUsageEvent],
) -> Result<(), String> {
    let _: (&Path, &[SessionUsageEvent]) = (path, events);
    Ok(())
}

/// Returns the current host local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `i32` - Local offset from UTC in seconds (e.g. `+28_800` for UTC+8).
#[must_use]
pub(crate) fn local_tz_offset_secs() -> i32 {
    Local::now().offset().local_minus_utc()
}

/// Converts days since Unix epoch (`1970-01-01 = 0`) into proleptic Gregorian `(year, month, day)`.
///
/// # Arguments
///
/// - `i64` - Signed day count relative to `1970-01-01`.
///
/// # Returns
///
/// - `(i32, u32, u32)` - Calendar `(year, month 1..=12, day 1..=31)`.
#[must_use]
pub(crate) fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z: i64 = days_since_epoch + 719_468;
    let era: i64 = z.div_euclid(146_097);
    let doe: u64 = (z - era * 146_097) as u64;
    let yoe: u64 = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y: i64 = (yoe as i64) + era * 400;
    let doy: u64 = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp: u64 = (5 * doy + 2) / 153;
    let day: u32 = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month: u32 = if mp < 10 {
        (mp + 3) as u32
    } else {
        (mp - 9) as u32
    };
    let year: i32 = (y + if month <= 2 { 1 } else { 0 }) as i32;
    (year, month, day)
}

/// Converts proleptic Gregorian `(year, month, day)` into signed days since Unix epoch (`1970-01-01 = 0`).
///
/// # Arguments
///
/// - `i32` - Calendar year.
/// - `u32` - Calendar month (`1..=12`).
/// - `u32` - Calendar day (`1..=31`).
///
/// # Returns
///
/// - `i64` - Signed day offset from `1970-01-01`.
#[must_use]
pub(crate) fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let adj_year: i64 = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era: i64 = adj_year.div_euclid(400);
    let yoe: u64 = (adj_year - era * 400) as u64;
    let m_shifted: u64 = if month > 2 {
        u64::from(month - 3)
    } else {
        u64::from(month + 9)
    };
    let doy: u64 = (153 * m_shifted + 2) / 5 + u64::from(day) - 1;
    let doe: u64 = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

/// Decomposes a UTC Unix timestamp using `tz_offset_secs` into `(year, month, day, hour, minute, weekday_mon0)`.
///
/// # Arguments
///
/// - `u64` - Unix UTC timestamp in seconds.
/// - `i32` - Local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `(i32, u32, u32, usize, usize, usize)` - `(year, month, day, hour 0..24, minute 0..60, weekday 0=Mon..6=Sun)`.
fn decompose_local_epoch(
    epoch_secs: u64,
    tz_offset_secs: i32,
) -> (i32, u32, u32, usize, usize, usize) {
    let local_secs: i64 = (epoch_secs as i64).saturating_add(i64::from(tz_offset_secs));
    let days: i64 = local_secs.div_euclid(ANALYTICS_SECS_PER_DAY);
    let secs_of_day: i64 = local_secs.rem_euclid(ANALYTICS_SECS_PER_DAY);
    let hour: usize = (secs_of_day / ANALYTICS_SECS_PER_HOUR) as usize;
    let minute: usize =
        ((secs_of_day % ANALYTICS_SECS_PER_HOUR) / ANALYTICS_SECS_PER_MINUTE) as usize;
    let weekday_mon0: usize = (days + 3).rem_euclid(7) as usize;
    let (year, month, day): (i32, u32, u32) = civil_from_days(days);
    (year, month, day, hour, minute, weekday_mon0)
}

/// Formats a UTC Unix timestamp in local wall-clock time as `YYYY-MM-DD HH:MM`.
///
/// # Arguments
///
/// - `u64` - Unix UTC timestamp in seconds.
/// - `i32` - Local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
fn format_local_timestamp(epoch_secs: u64, tz_offset_secs: i32) -> String {
    let (year, month, day, hour, minute, _): (i32, u32, u32, usize, usize, usize) =
        decompose_local_epoch(epoch_secs, tz_offset_secs);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// Subtracts `months_back` calendar months from `(year, month)` accurately across year boundaries.
///
/// # Arguments
///
/// - `i32` - Base calendar year.
/// - `u32` - Base calendar month (`1..=12`).
/// - `usize` - Number of months to move backward.
///
/// # Returns
///
/// - `(i32, u32)` - Shifted `(year, month 1..=12)`.
fn subtract_months(year: i32, month: u32, months_back: usize) -> (i32, u32) {
    let total_months: i64 = i64::from(year) * 12 + i64::from(month - 1) - (months_back as i64);
    let target_year: i32 = total_months.div_euclid(12) as i32;
    let target_month: u32 = (total_months.rem_euclid(12) + 1) as u32;
    (target_year, target_month)
}

/// Initializes chronological empty time-series buckets and lookup keys for `granularity` ending at `now_epoch_secs`.
///
/// # Arguments
///
/// - `AnalyticsGranularity` - Target chart granularity.
/// - `u64` - Reference current Unix UTC timestamp in seconds.
/// - `i32` - Local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `(Vec<AnalyticsTimeBucket>, HashMap<i64, usize>)` - Ordered empty buckets and bucket-key-to-index map.
fn init_time_buckets(
    granularity: AnalyticsGranularity,
    now_epoch_secs: u64,
    tz_offset_secs: i32,
) -> (Vec<AnalyticsTimeBucket>, HashMap<i64, usize>) {
    let count: usize = granularity.bucket_count();
    let mut buckets: Vec<AnalyticsTimeBucket> = Vec::with_capacity(count);
    let mut key_to_idx: HashMap<i64, usize> = HashMap::with_capacity(count);
    let tz_i64: i64 = i64::from(tz_offset_secs);
    let local_now: i64 = (now_epoch_secs as i64).saturating_add(tz_i64);
    let (now_year, now_month, _, _, _, _): (i32, u32, u32, usize, usize, usize) =
        decompose_local_epoch(now_epoch_secs, tz_offset_secs);
    match granularity {
        AnalyticsGranularity::Minute => {
            let cur_min: i64 = local_now.div_euclid(ANALYTICS_SECS_PER_MINUTE);
            let start_min: i64 = cur_min - ((count as i64) - 1);
            for offset in 0..count {
                let key: i64 = start_min + (offset as i64);
                let utc_start: u64 = (key * ANALYTICS_SECS_PER_MINUTE - tz_i64).max(0) as u64;
                let (_, _, _, hh, mm, _): (i32, u32, u32, usize, usize, usize) =
                    decompose_local_epoch(utc_start, tz_offset_secs);
                let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
                let _: &mut AnalyticsTimeBucket = bucket
                    .set_label(format!("{hh:02}:{mm:02}"))
                    .set_bucket_epoch_secs(utc_start);
                buckets.push(bucket);
                let _: Option<usize> = key_to_idx.insert(key, offset);
            }
        }
        AnalyticsGranularity::Hour => {
            let cur_hour: i64 = local_now.div_euclid(ANALYTICS_SECS_PER_HOUR);
            let start_hour: i64 = cur_hour - ((count as i64) - 1);
            for offset in 0..count {
                let key: i64 = start_hour + (offset as i64);
                let utc_start: u64 = (key * ANALYTICS_SECS_PER_HOUR - tz_i64).max(0) as u64;
                let (_, _, _, hh, _, _): (i32, u32, u32, usize, usize, usize) =
                    decompose_local_epoch(utc_start, tz_offset_secs);
                let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
                let _: &mut AnalyticsTimeBucket = bucket
                    .set_label(format!("{hh:02}:00"))
                    .set_bucket_epoch_secs(utc_start);
                buckets.push(bucket);
                let _: Option<usize> = key_to_idx.insert(key, offset);
            }
        }
        AnalyticsGranularity::Day => {
            let cur_day: i64 = local_now.div_euclid(ANALYTICS_SECS_PER_DAY);
            let start_day: i64 = cur_day - ((count as i64) - 1);
            for offset in 0..count {
                let key: i64 = start_day + (offset as i64);
                let utc_start: u64 = (key * ANALYTICS_SECS_PER_DAY - tz_i64).max(0) as u64;
                let (_, mo, dd): (i32, u32, u32) = civil_from_days(key);
                let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
                let _: &mut AnalyticsTimeBucket = bucket
                    .set_label(format!("{mo:02}-{dd:02}"))
                    .set_bucket_epoch_secs(utc_start);
                buckets.push(bucket);
                let _: Option<usize> = key_to_idx.insert(key, offset);
            }
        }
        AnalyticsGranularity::Month => {
            for offset in 0..count {
                let months_back: usize = (count - 1) - offset;
                let (yr, mo): (i32, u32) = subtract_months(now_year, now_month, months_back);
                let key: i64 = i64::from(yr) * 12 + i64::from(mo - 1);
                let day0: i64 = days_from_civil(yr, mo, 1);
                let utc_start: u64 = (day0 * ANALYTICS_SECS_PER_DAY - tz_i64).max(0) as u64;
                let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
                let _: &mut AnalyticsTimeBucket = bucket
                    .set_label(format!("{yr:04}-{mo:02}"))
                    .set_bucket_epoch_secs(utc_start);
                buckets.push(bucket);
                let _: Option<usize> = key_to_idx.insert(key, offset);
            }
        }
        AnalyticsGranularity::Year => {
            let start_year: i32 = now_year - ((count as i32) - 1);
            for offset in 0..count {
                let yr: i32 = start_year + (offset as i32);
                let key: i64 = i64::from(yr);
                let day0: i64 = days_from_civil(yr, 1, 1);
                let utc_start: u64 = (day0 * ANALYTICS_SECS_PER_DAY - tz_i64).max(0) as u64;
                let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
                let _: &mut AnalyticsTimeBucket = bucket
                    .set_label(format!("{yr:04}"))
                    .set_bucket_epoch_secs(utc_start);
                buckets.push(bucket);
                let _: Option<usize> = key_to_idx.insert(key, offset);
            }
        }
    }
    (buckets, key_to_idx)
}

/// Computes the bucket lookup key for `epoch_secs` under `granularity` and `tz_offset_secs`.
///
/// # Arguments
///
/// - `AnalyticsGranularity` - Target chart granularity.
/// - `u64` - Event Unix UTC timestamp in seconds.
/// - `i32` - Local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `i64` - Bucket key matching the map generated by [`init_time_buckets`].
fn event_bucket_key(
    granularity: AnalyticsGranularity,
    epoch_secs: u64,
    tz_offset_secs: i32,
) -> i64 {
    let local_secs: i64 = (epoch_secs as i64).saturating_add(i64::from(tz_offset_secs));
    match granularity {
        AnalyticsGranularity::Minute => local_secs.div_euclid(ANALYTICS_SECS_PER_MINUTE),
        AnalyticsGranularity::Hour => local_secs.div_euclid(ANALYTICS_SECS_PER_HOUR),
        AnalyticsGranularity::Day => local_secs.div_euclid(ANALYTICS_SECS_PER_DAY),
        AnalyticsGranularity::Month => {
            let (yr, mo, _, _, _, _): (i32, u32, u32, usize, usize, usize) =
                decompose_local_epoch(epoch_secs, tz_offset_secs);
            i64::from(yr) * 12 + i64::from(mo - 1)
        }
        AnalyticsGranularity::Year => {
            let (yr, _, _, _, _, _): (i32, u32, u32, usize, usize, usize) =
                decompose_local_epoch(epoch_secs, tz_offset_secs);
            i64::from(yr)
        }
    }
}

/// Aggregates `events` into a complete [`AnalyticsDashboardSnapshot`] covering KPIs, time-series buckets, 7x24 heatmap, model shares, and local session threads.
///
/// # Arguments
///
/// - `&[SessionUsageEvent]` - Source usage event history.
/// - `AnalyticsGranularity` - Selected time-series granularity (`Minute`, `Hour`, `Day`, `Month`, `Year`).
/// - `u64` - Reference current Unix UTC timestamp in seconds.
/// - `Option<&str>` - Optional model identifier filter (`None` or `"all"` includes every model).
/// - `i32` - Local timezone offset from UTC in seconds.
///
/// # Returns
///
/// - `AnalyticsDashboardSnapshot` - Complete chart-ready analytics snapshot.
#[must_use]
pub(crate) fn aggregate_session_usage(
    events: &[SessionUsageEvent],
    granularity: AnalyticsGranularity,
    now_epoch_secs: u64,
    model_filter: Option<&str>,
    tz_offset_secs: i32,
) -> AnalyticsDashboardSnapshot {
    let active_filter: Option<String> = model_filter
        .map(|raw: &str| raw.trim().to_ascii_lowercase())
        .filter(|val: &String| !val.is_empty() && val.as_str() != ANALYTICS_FILTER_ALL);
    let (mut series, key_to_idx): (Vec<AnalyticsTimeBucket>, HashMap<i64, usize>) =
        init_time_buckets(granularity, now_epoch_secs, tz_offset_secs);
    let mut bucket_latency_sum: Vec<u64> = vec![0; series.len()];
    let mut heatmap_raw: [[u64; ANALYTICS_HEATMAP_HOURS]; ANALYTICS_HEATMAP_DAYS] =
        [[0; ANALYTICS_HEATMAP_HOURS]; ANALYTICS_HEATMAP_DAYS];
    let mut model_acc: ModelAccumulatorMap = BTreeMap::new();
    let mut thread_acc: ThreadAccumulatorMap = BTreeMap::new();
    let mut total_prompt: u64 = 0;
    let mut total_completion: u64 = 0;
    let mut total_tokens: u64 = 0;
    let mut total_cache_read: u64 = 0;
    let mut total_cache_creation: u64 = 0;
    let mut total_turns: u64 = 0;
    let mut total_tools: u64 = 0;
    let mut total_latency_sum: u64 = 0;
    let mut total_success: u64 = 0;
    let mut total_model_requests: u64 = 0;
    let mut total_retries: u64 = 0;
    let mut total_estimated_cost: f64 = 0.0;
    let mut total_uncached_prompt: u64 = 0;
    let mut total_visible_output: u64 = 0;
    let mut total_followup_user: u64 = 0;
    let mut total_thread_switches: u64 = 0;
    for raw_ev in events.iter() {
        let ev: SessionUsageEvent = raw_ev.sanitized();
        if ev.try_get_remote_pc_id().is_some() {
            continue;
        }
        let model_name: String = if ev.get_model_id().is_empty() {
            ANALYTICS_UNKNOWN_MODEL.to_string()
        } else {
            ev.get_model_id().clone()
        };
        if let Some(ref needle) = active_filter
            && model_name.to_ascii_lowercase() != *needle
        {
            continue;
        }
        let provider_name: String = if ev.get_provider_name().is_empty() {
            ANALYTICS_UNKNOWN_PROVIDER.to_string()
        } else {
            ev.get_provider_name().clone()
        };
        let ev_prompt: u64 = ev.get_prompt_tokens();
        let ev_comp: u64 = ev.get_completion_tokens();
        let ev_total: u64 = ev.get_total_tokens();
        let ev_cache_read: u64 = ev.get_cache_read_tokens();
        let ev_cache_create: u64 = ev.get_cache_creation_tokens();
        let ev_elapsed: u64 = ev.get_elapsed_ms();
        let ev_tools: u64 = ev.get_tool_calls() as u64;
        let ev_ts: u64 = ev.get_timestamp_epoch_secs();
        total_prompt = total_prompt.saturating_add(ev_prompt);
        total_completion = total_completion.saturating_add(ev_comp);
        total_tokens = total_tokens.saturating_add(ev_total);
        total_cache_read = total_cache_read.saturating_add(ev_cache_read);
        total_cache_creation = total_cache_creation.saturating_add(ev_cache_create);
        total_turns = total_turns.saturating_add(1);
        total_tools = total_tools.saturating_add(ev_tools);
        total_latency_sum = total_latency_sum.saturating_add(ev_elapsed);
        if ev.get_success() {
            total_success = total_success.saturating_add(1);
        }
        total_model_requests =
            total_model_requests.saturating_add(u64::from(ev.get_model_request_count()));
        total_retries = total_retries.saturating_add(u64::from(ev.get_retry_count()));
        total_estimated_cost += ev.get_estimated_cost();
        total_uncached_prompt =
            total_uncached_prompt.saturating_add(ev.get_uncached_prompt_tokens());
        total_visible_output = total_visible_output.saturating_add(ev.get_visible_output_tokens());
        total_followup_user = total_followup_user.saturating_add(ev.get_followup_user_tokens());
        total_thread_switches = total_thread_switches.saturating_add(ev.get_thread_switch_count());
        let b_key: i64 = event_bucket_key(granularity, ev_ts, tz_offset_secs);
        if let Some(&idx) = key_to_idx.get(&b_key) {
            let bucket: &mut AnalyticsTimeBucket = &mut series[idx];
            let next_p: u64 = bucket.get_prompt_tokens().saturating_add(ev_prompt);
            let next_c: u64 = bucket.get_completion_tokens().saturating_add(ev_comp);
            let next_t: u64 = bucket.get_total_tokens().saturating_add(ev_total);
            let next_cr: u64 = bucket.get_cache_read_tokens().saturating_add(ev_cache_read);
            let next_cc: u64 = bucket
                .get_cache_creation_tokens()
                .saturating_add(ev_cache_create);
            let next_turns: u64 = bucket.get_turn_count().saturating_add(1);
            let next_tools: u64 = bucket.get_tool_calls().saturating_add(ev_tools);
            let _: &mut AnalyticsTimeBucket = bucket
                .set_prompt_tokens(next_p)
                .set_completion_tokens(next_c)
                .set_total_tokens(next_t)
                .set_cache_read_tokens(next_cr)
                .set_cache_creation_tokens(next_cc)
                .set_turn_count(next_turns)
                .set_tool_calls(next_tools);
            bucket_latency_sum[idx] = bucket_latency_sum[idx].saturating_add(ev_elapsed);
        }
        let (_, _, _, hh, _, weekday_mon0): (i32, u32, u32, usize, usize, usize) =
            decompose_local_epoch(ev_ts, tz_offset_secs);
        if weekday_mon0 < ANALYTICS_HEATMAP_DAYS && hh < ANALYTICS_HEATMAP_HOURS {
            heatmap_raw[weekday_mon0][hh] = heatmap_raw[weekday_mon0][hh].saturating_add(ev_total);
        }
        let model_entry: &mut (String, u64, u64, u64, u64, u64, u64, u64, u64) = model_acc
            .entry(model_name.clone())
            .or_insert_with(|| (provider_name.clone(), 0, 0, 0, 0, 0, 0, 0, 0));
        model_entry.1 = model_entry.1.saturating_add(ev_prompt);
        model_entry.2 = model_entry.2.saturating_add(ev_comp);
        model_entry.3 = model_entry.3.saturating_add(ev_total);
        model_entry.4 = model_entry.4.saturating_add(1);
        model_entry.5 = model_entry.5.saturating_add(ev_elapsed);
        if ev.get_success() {
            model_entry.6 = model_entry.6.saturating_add(1);
        }
        model_entry.7 = model_entry.7.saturating_add(ev_cache_read);
        model_entry.8 = model_entry.8.saturating_add(ev_cache_create);
        let thread_id: String = if ev.get_thread_id().is_empty() {
            ANALYTICS_UNTITLED_THREAD.to_string()
        } else {
            ev.get_thread_id().clone()
        };
        let thread_title: String = if ev.get_thread_title().is_empty() {
            thread_id.clone()
        } else {
            ev.get_thread_title().clone()
        };
        let th_entry: &mut (String, u64, u64, u64, BTreeMap<String, u64>) = thread_acc
            .entry(thread_id)
            .or_insert_with(|| (thread_title.clone(), 0, 0, 0, BTreeMap::new()));
        if ev_ts >= th_entry.3 {
            th_entry.0 = thread_title;
            th_entry.3 = ev_ts;
        }
        th_entry.1 = th_entry.1.saturating_add(ev_total);
        th_entry.2 = th_entry.2.saturating_add(1);
        let th_model_tok: &mut u64 = th_entry.4.entry(model_name).or_insert(0);
        *th_model_tok = th_model_tok.saturating_add(ev_total);
    }
    for (idx, bucket) in series.iter_mut().enumerate() {
        if let Some(avg_ms) = bucket_latency_sum[idx].checked_div(bucket.get_turn_count()) {
            let _: &mut AnalyticsTimeBucket = bucket.set_avg_latency_ms(avg_ms);
        }
    }
    let mut max_heat: u64 = 0;
    for row_vals in heatmap_raw.iter() {
        for &val in row_vals.iter() {
            if val > max_heat {
                max_heat = val;
            }
        }
    }
    let mut heatmap_7x24: Vec<AnalyticsHeatmapCell> =
        Vec::with_capacity(ANALYTICS_HEATMAP_DAYS * ANALYTICS_HEATMAP_HOURS);
    for (row_idx, day_label) in ANALYTICS_WEEKDAY_LABELS.iter().enumerate() {
        for (col_idx, &value) in heatmap_raw[row_idx].iter().enumerate() {
            let intensity: f32 = if max_heat > 0 {
                ((value as f32) / (max_heat as f32)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            heatmap_7x24.push(AnalyticsHeatmapCell::new(
                row_idx,
                col_idx,
                format!("{day_label} {col_idx:02}:00"),
                value,
                intensity,
            ));
        }
    }
    let mut models: Vec<AnalyticsModelBreakdown> = Vec::with_capacity(model_acc.len());
    for (model_id, (provider_name, p_tok, c_tok, t_tok, turns, lat_sum, ok_cnt, cr_tok, cc_tok)) in
        model_acc.into_iter()
    {
        let share_pct: f32 = if total_tokens > 0 {
            ((t_tok as f32) * 100.0 / (total_tokens as f32)).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let avg_lat: u64 = lat_sum.checked_div(turns).unwrap_or(0);
        let ok_pct: f32 = if turns > 0 {
            ((ok_cnt as f32) * 100.0 / (turns as f32)).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let model_cache_hit_pct: f32 = if p_tok > 0 {
            ((cr_tok as f32) * 100.0 / (p_tok as f32)).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let mut item: AnalyticsModelBreakdown = AnalyticsModelBreakdown::default();
        let _: &mut AnalyticsModelBreakdown = item
            .set_model_id(model_id)
            .set_provider_name(provider_name)
            .set_prompt_tokens(p_tok)
            .set_completion_tokens(c_tok)
            .set_total_tokens(t_tok)
            .set_cache_read_tokens(cr_tok)
            .set_cache_creation_tokens(cc_tok)
            .set_cache_hit_rate_pct(model_cache_hit_pct)
            .set_share_pct(share_pct)
            .set_turn_count(turns)
            .set_avg_latency_ms(avg_lat)
            .set_success_rate_pct(ok_pct);
        models.push(item);
    }
    models.sort_by(
        |lhs: &AnalyticsModelBreakdown, rhs: &AnalyticsModelBreakdown| {
            rhs.get_total_tokens()
                .cmp(&lhs.get_total_tokens())
                .then_with(|| lhs.get_model_id().cmp(rhs.get_model_id()))
        },
    );
    let mut threads: Vec<AnalyticsThreadBreakdown> = Vec::with_capacity(thread_acc.len());
    for (thread_id, (title, t_tok, turns, last_ts, model_counts)) in thread_acc.into_iter() {
        let primary_model: String = model_counts
            .into_iter()
            .max_by(|lhs: &(String, u64), rhs: &(String, u64)| {
                lhs.1.cmp(&rhs.1).then_with(|| rhs.0.cmp(&lhs.0))
            })
            .map(|(name, _): (String, u64)| name)
            .unwrap_or_else(|| ANALYTICS_UNKNOWN_MODEL.to_string());
        let last_active: String = format_local_timestamp(last_ts, tz_offset_secs);
        threads.push(AnalyticsThreadBreakdown::new(
            thread_id,
            title,
            primary_model,
            t_tok,
            turns,
            last_active,
        ));
    }
    threads.sort_by(
        |lhs: &AnalyticsThreadBreakdown, rhs: &AnalyticsThreadBreakdown| {
            rhs.get_total_tokens()
                .cmp(&lhs.get_total_tokens())
                .then_with(|| lhs.get_thread_id().cmp(rhs.get_thread_id()))
        },
    );
    let top_model: String = models
        .first()
        .map(|m: &AnalyticsModelBreakdown| m.get_model_id().clone())
        .unwrap_or_default();
    let avg_latency_ms: u64 = total_latency_sum.checked_div(total_turns).unwrap_or(0);
    let success_rate_pct: f32 = if total_turns > 0 {
        ((total_success as f32) * 100.0 / (total_turns as f32)).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let cache_hit_rate_pct: f32 = if total_prompt > 0 {
        ((total_cache_read as f32) * 100.0 / (total_prompt as f32)).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let active_threads: usize = threads.len();
    let weighted_tau: f64 =
        compute_weighted_tau(total_uncached_prompt, total_cache_read, total_completion);
    let (tokens_per_success, requests_per_success, retries_per_success): (f64, f64, f64) =
        if total_success > 0 {
            let denom: f64 = total_success as f64;
            (
                (total_tokens as f64) / denom,
                (total_model_requests as f64) / denom,
                (total_retries as f64) / denom,
            )
        } else {
            (0.0, 0.0, 0.0)
        };
    let mut snapshot: AnalyticsDashboardSnapshot = AnalyticsDashboardSnapshot::empty(granularity);
    let _: &mut AnalyticsDashboardSnapshot = snapshot
        .set_total_prompt_tokens(total_prompt)
        .set_total_completion_tokens(total_completion)
        .set_total_tokens(total_tokens)
        .set_total_cache_read_tokens(total_cache_read)
        .set_total_cache_creation_tokens(total_cache_creation)
        .set_cache_hit_rate_pct(cache_hit_rate_pct)
        .set_total_turns(total_turns)
        .set_total_tool_calls(total_tools)
        .set_active_threads(active_threads)
        .set_avg_latency_ms(avg_latency_ms)
        .set_success_rate_pct(success_rate_pct)
        .set_top_model(top_model)
        .set_series(series)
        .set_models(models)
        .set_heatmap_7x24(heatmap_7x24)
        .set_threads(threads)
        .set_succeeded_tasks(total_success)
        .set_total_model_requests(total_model_requests)
        .set_total_retries(total_retries)
        .set_total_estimated_cost(total_estimated_cost)
        .set_weighted_tau(weighted_tau)
        .set_tokens_per_success(tokens_per_success)
        .set_requests_per_success(requests_per_success)
        .set_retries_per_success(retries_per_success)
        .set_total_uncached_prompt_tokens(total_uncached_prompt)
        .set_total_visible_output_tokens(total_visible_output)
        .set_total_followup_user_tokens(total_followup_user)
        .set_total_thread_switches(total_thread_switches);
    snapshot
}

/// Computes estimated monetary cost (`C_cost`) from configured per-million-token pricing and server-authoritative token counts.
///
/// # Arguments
///
/// - `&ModelPricingPerMillion` - Per-million-token pricing rates.
/// - `u64` - Uncached input/prompt tokens (`prompt_tokens - cache_read_tokens`).
/// - `u64` - Cached prompt-read tokens.
/// - `u64` - Cached prompt-write/creation tokens.
/// - `u64` - Output/completion tokens.
///
/// # Returns
///
/// - `f64` - Finite non-negative estimated cost in the pricing table's currency.
#[must_use]
pub(crate) fn estimate_turn_cost(
    pricing: &ModelPricingPerMillion,
    uncached_prompt: u64,
    cache_read: u64,
    cache_write: u64,
    output: u64,
) -> f64 {
    let safe_rate: fn(f64) -> f64 = |rate: f64| -> f64 {
        if rate.is_finite() && rate > 0.0 {
            rate
        } else {
            0.0
        }
    };
    let raw: f64 = ((uncached_prompt as f64) * safe_rate(pricing.get_input())
        + (cache_read as f64) * safe_rate(pricing.get_cache_read())
        + (cache_write as f64) * safe_rate(pricing.get_cache_write())
        + (output as f64) * safe_rate(pricing.get_output()))
        / ANALYTICS_TOKENS_PER_MILLION;
    if raw.is_finite() && raw > 0.0 {
        raw
    } else {
        0.0
    }
}

/// Computes weighted effective token cost `tau = 1.0 * uncached + 0.2 * cache_read + 4.0 * output`.
///
/// # Arguments
///
/// - `u64` - Uncached input/prompt tokens.
/// - `u64` - Cached prompt-read tokens.
/// - `u64` - Output/completion tokens.
///
/// # Returns
///
/// - `f64` - Weighted effective token count.
#[must_use]
pub(crate) fn compute_weighted_tau(uncached_prompt: u64, cache_read: u64, output: u64) -> f64 {
    (uncached_prompt as f64) * ANALYTICS_TAU_WEIGHT_UNCACHED
        + (cache_read as f64) * ANALYTICS_TAU_WEIGHT_CACHED
        + (output as f64) * ANALYTICS_TAU_WEIGHT_OUTPUT
}
