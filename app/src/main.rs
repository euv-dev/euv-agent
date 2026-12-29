#[cfg(test)]
#[path = "../tests/binary/mod.rs"]
mod tests;

use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};

#[cfg(test)]
use euv::{AppConfig, AppMode, RenderConfig, SystemEvent, WindowConfig};
#[cfg(test)]
use std::{fs, io, process};
use {
    euv::{
        App, Context, FrameStats, GuestUpdaterSyncState, PanicForensicsRecord, PlatformError,
        RenderMode,
    },
    euv_agent_app::{
        AGENT_DEFAULT_INTERACTIVE_FPS_CAP, AGENT_MIN_FRAME_DT_SECS, APP_DEFAULT_HEIGHT,
        APP_DEFAULT_WIDTH, AgentClientState, BACKGROUND_ACTIVE_POLL_INTERVAL_MS, CLI_FLAG_CONNECT,
        CLI_FLAG_HARDWARE, CLI_FLAG_HEADLESS, CLI_FLAG_HOST, CLI_FLAG_HYBRID, CLI_FLAG_INTERACTIVE,
        CLI_FLAG_SOFTWARE, CLI_FLAG_TOKEN, CLI_FLAG_WORKSPACE, CLI_FLAG_YOLO,
        DEFAULT_PAIRING_TOKEN, ENV_AGENT_INSPECTOR_ADDR, LLM_STREAM_POLL_INTERVAL_MS,
        PEER_EVENT_POLL_INTERVAL_MS, SUBAGENT_POLL_INTERVAL_MS, VISION_POLL_INTERVAL_MS,
        VOICE_CALL_MINIMIZED_POLL_INTERVAL_MS, VOICE_CALL_POLL_INTERVAL_MS, VOICE_POLL_INTERVAL_MS,
    },
    euv_agent_protocol::PermissionMode,
    euv_automation::{DEV_AI_INSPECTOR_ADDR, DevAutomationBridge},
};

/// Computes the next frame pacing deadline and optional millisecond sleep duration for the interactive event loop.
///
/// # Arguments
///
/// - `Option<u32>` - Optional explicit application FPS cap (`None` defaults to `AGENT_DEFAULT_INTERACTIVE_FPS_CAP`).
/// - `Instant` - Frame start timestamp.
/// - `Instant` - Previous target frame deadline.
/// - `Instant` - Current timestamp after stepping the frame.
///
/// # Returns
///
/// - `(Instant, Option<u32>)` - Updated deadline and optional sleep duration in milliseconds.
#[must_use]
fn compute_interactive_frame_deadline(
    fps_limit: Option<u32>,
    frame_start: Instant,
    next_deadline: Instant,
    now: Instant,
) -> (Instant, Option<u32>) {
    let effective_fps_cap: u32 = fps_limit
        .unwrap_or(AGENT_DEFAULT_INTERACTIVE_FPS_CAP)
        .max(1);
    let target_hz: f64 = f64::from(effective_fps_cap);
    let target: Duration = Duration::from_secs_f64(1.0 / target_hz);
    let advanced: Instant = next_deadline.checked_add(target).unwrap_or(frame_start);
    if now >= advanced {
        let clamped: Instant = if now.duration_since(advanced) > target {
            now
        } else {
            advanced
        };
        (clamped, None)
    } else {
        let remaining_ms: u32 = advanced
            .duration_since(now)
            .as_millis()
            .clamp(1, u32::MAX as u128) as u32;
        (advanced, Some(remaining_ms))
    }
}

/// Synchronizes the platform frame-pump pause state for foreground idle sleep.
///
/// # Arguments
///
/// - `&mut App` - Live native `euv` application instance.
/// - `&mut bool` - Tracked foreground idle-sleep frame-pump pause flag.
/// - `bool` - `true` to pause platform frame-pump ticks while parked; `false` to resume.
fn sync_idle_frame_pump_paused(app: &mut App, idle_pump_paused: &mut bool, desired_paused: bool) {
    let target: bool = desired_paused && app.get_running() && app.should_pump_frames();
    if *idle_pump_paused != target {
        app.set_frame_pump_paused(target);
        *idle_pump_paused = target;
    }
}

/// Runs the interactive native event loop with zero-wakeup event-driven idle sleep and optional `devtools` bridge polling.
///
/// # Arguments
///
/// - `&mut App` - Live native `euv` application instance.
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `FrameStats` - Final rendered frame telemetry.
fn run_interactive_agent(app: &mut App, state: &AgentClientState) -> FrameStats {
    let explicit_bridge_env: bool = env::var(ENV_AGENT_INSPECTOR_ADDR)
        .ok()
        .is_some_and(|text_val: String| !text_val.trim().is_empty());
    let bind_addr: String = env::var(ENV_AGENT_INSPECTOR_ADDR)
        .ok()
        .filter(|text_val: &String| !text_val.trim().is_empty())
        .unwrap_or_else(|| DEV_AI_INSPECTOR_ADDR.to_string());
    let mut dev_bridge: DevAutomationBridge = DevAutomationBridge::start(&bind_addr);
    let mut last_stats: FrameStats = FrameStats::default();
    let mut prev_tick: Instant = Instant::now();
    let mut next_deadline: Instant = prev_tick;
    let mut last_peer_poll: Instant = prev_tick;
    let peer_poll_interval: Duration = Duration::from_millis(PEER_EVENT_POLL_INTERVAL_MS);
    let mut rendered_initial: bool = false;
    let mut idle_pump_paused: bool = false;
    let mut window_focused: bool = app.should_pump_frames() && app.get_window_state().get_focused();
    let mut force_resume_frame: bool = false;
    let mut pending_foreground_sync: bool = false;
    let mut last_guest_sync: Option<(u64, String, GuestUpdaterSyncState)> = None;
    while app.get_running() {
        let cur_pumping: bool = app.should_pump_frames();
        let cur_focused: bool = cur_pumping && app.get_window_state().get_focused();
        if cur_focused && !window_focused {
            window_focused = true;
            Context::notify_frame_needed();
            force_resume_frame = true;
            pending_foreground_sync = true;
        } else if !cur_focused {
            window_focused = false;
        }
        if rendered_initial {
            state.poll_runtime_background_ticks();
        }
        if app.is_guest_hot_swap_active() {
            let sync_key: (u64, String, GuestUpdaterSyncState) = (
                app.guest_swap_generation(),
                state.active_guest_sync_identity(),
                state.build_guest_updater_sync_state(),
            );
            if last_guest_sync.as_ref() != Some(&sync_key) {
                let _: bool = app.push_guest_updater_sync(&sync_key.2);
                last_guest_sync = Some(sync_key);
            }
        } else if last_guest_sync.is_some() {
            last_guest_sync = None;
        }
        let any_thread_running: bool = state.has_any_running_thread();
        let vision_active: bool = state.get_camera_active().get_untracked()
            || state.get_screen_share_active().get_untracked();
        let voice_call_active: bool = state.get_voice_call_open().get_untracked();
        let voice_call_orb_visible: bool =
            voice_call_active && !state.get_voice_call_minimized().get_untracked();
        let orb_frame_dirty: bool = if voice_call_orb_visible && cur_pumping {
            let orb_dt: f32 = Instant::now()
                .duration_since(prev_tick)
                .as_secs_f32()
                .clamp(AGENT_MIN_FRAME_DT_SECS, 0.05);
            let dirty: bool = state.tick_voice_call_audio_frame(orb_dt);
            if dirty {
                Context::notify_frame_needed();
            }
            dirty
        } else {
            false
        };
        let voice_active: bool = state.get_voice_is_recording().get_untracked()
            || state.get_voice_is_speaking().get_untracked();
        let subagent_active: bool = state.subagent_scheduler().active_task_count() > 0;
        let has_bg_work: bool =
            state.has_active_background_work() || state.has_pending_deferred_startup();
        let sched_delay_ms: Option<u64> = state.next_scheduled_task_delay_ms();
        let plugin_delay_ms: Option<u64> = state.next_plugin_tick_delay_ms();
        let has_remote_peer: bool = state.get_peer_connection().get_untracked().get_connected();
        if has_remote_peer && last_peer_poll.elapsed() >= peer_poll_interval {
            let _: usize = state.poll_remote_events();
            last_peer_poll = Instant::now();
        }
        let bridge_requires_poll: bool = DevAutomationBridge::is_enabled() && explicit_bridge_env;
        if !app.should_pump_frames() {
            idle_pump_paused = false;
            window_focused = false;
            if has_bg_work {
                if let Err(err) = app.wait_idle_events_timeout(BACKGROUND_ACTIVE_POLL_INTERVAL_MS) {
                    eprintln!("{err}");
                    break;
                }
            } else {
                match app.wait_background_events() {
                    Ok(stats) => {
                        last_stats = stats;
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        break;
                    }
                }
            }
            if app.should_pump_frames() {
                window_focused = app.get_window_state().get_focused();
                Context::notify_frame_needed();
                force_resume_frame = true;
                pending_foreground_sync = true;
            }
            let resume_now: Instant = Instant::now();
            prev_tick = resume_now;
            next_deadline = resume_now;
            continue;
        }
        let idle_sleep: bool = rendered_initial
            && !force_resume_frame
            && !orb_frame_dirty
            && !app.has_pending_work()
            && !bridge_requires_poll;
        if idle_sleep {
            sync_idle_frame_pump_paused(app, &mut idle_pump_paused, true);
            let settle_delay: Option<u64> = app.idle_settle_delay_ms();
            if settle_delay.is_some()
                && app.has_idle_settle_elapsed()
                && app.transition_to_idle_if_settled()
            {
                let resume_now: Instant = Instant::now();
                prev_tick = resume_now;
                next_deadline = resume_now;
                sync_idle_frame_pump_paused(app, &mut idle_pump_paused, false);
                continue;
            }
            let mut timeout_ms: Option<u64> = settle_delay;
            if has_remote_peer {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(PEER_EVENT_POLL_INTERVAL_MS),
                    None => PEER_EVENT_POLL_INTERVAL_MS,
                });
            }
            if let Some(sched_ms) = sched_delay_ms {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(sched_ms),
                    None => sched_ms,
                });
            }
            if let Some(loop_ms) = state.next_chat_loop_delay_ms() {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(loop_ms),
                    None => loop_ms,
                });
            }
            if let Some(plug_ms) = plugin_delay_ms {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(plug_ms),
                    None => plug_ms,
                });
            }
            if any_thread_running {
                let llm_ms: u64 = u64::from(LLM_STREAM_POLL_INTERVAL_MS);
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(llm_ms),
                    None => llm_ms,
                });
            }
            if voice_call_active {
                let voice_call_poll_ms: u64 = if voice_call_orb_visible {
                    VOICE_CALL_POLL_INTERVAL_MS
                } else {
                    VOICE_CALL_MINIMIZED_POLL_INTERVAL_MS
                };
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(voice_call_poll_ms),
                    None => voice_call_poll_ms,
                });
            }
            if voice_active {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(VOICE_POLL_INTERVAL_MS),
                    None => VOICE_POLL_INTERVAL_MS,
                });
            }
            if subagent_active {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(SUBAGENT_POLL_INTERVAL_MS),
                    None => SUBAGENT_POLL_INTERVAL_MS,
                });
            }
            if vision_active {
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(VISION_POLL_INTERVAL_MS),
                    None => VISION_POLL_INTERVAL_MS,
                });
            }
            if has_bg_work {
                let bg_ms: u64 = u64::from(BACKGROUND_ACTIVE_POLL_INTERVAL_MS);
                timeout_ms = Some(match timeout_ms {
                    Some(cur) => cur.min(bg_ms),
                    None => bg_ms,
                });
            }
            let wait_res: Result<bool, PlatformError> = match timeout_ms {
                Some(effective_ms) => {
                    app.wait_idle_events_timeout(effective_ms.clamp(1, u32::MAX as u64) as u32)
                }
                None => app.wait_idle_events(),
            };
            match wait_res {
                Ok(received) => {
                    if settle_delay.is_some()
                        && !app.has_pending_work()
                        && (!received || app.has_idle_settle_elapsed())
                    {
                        let _: bool = app.transition_to_idle_if_settled();
                    }
                }
                Err(err) => {
                    eprintln!("{err}");
                    break;
                }
            }
            let resume_now: Instant = Instant::now();
            prev_tick = resume_now;
            next_deadline = resume_now;
            sync_idle_frame_pump_paused(app, &mut idle_pump_paused, !app.has_pending_work());
            continue;
        }
        sync_idle_frame_pump_paused(app, &mut idle_pump_paused, false);
        force_resume_frame = false;
        let frame_start: Instant = Instant::now();
        let dt: f32 = frame_start
            .duration_since(prev_tick)
            .as_secs_f32()
            .clamp(AGENT_MIN_FRAME_DT_SECS, 0.05);
        prev_tick = frame_start;
        match app.step_game_frame(dt) {
            Ok(stats) => {
                if !rendered_initial {
                    rendered_initial = true;
                    state.run_deferred_post_frame1_init();
                }
                last_stats = stats;
            }
            Err(err) => {
                eprintln!("{err}");
                break;
            }
        }
        if pending_foreground_sync {
            pending_foreground_sync = false;
            if state.on_foreground_resume() {
                Context::notify_frame_needed();
            }
        }
        let _: usize = dev_bridge.poll(app);
        let (updated_deadline, wait_ms_opt): (Instant, Option<u32>) =
            compute_interactive_frame_deadline(
                app.fps_limit(),
                frame_start,
                next_deadline,
                Instant::now(),
            );
        next_deadline = updated_deadline;
        if let Some(remaining_ms) = wait_ms_opt {
            let _: Result<bool, PlatformError> = app.wait_idle_events_timeout(remaining_ms);
        }
    }
    state.disconnect_hot_updates();
    state.sync_active_thread_snapshot();
    state.persist_threads_store_sync();
    state.stop_local_peer_host();
    state.stop_local_a2a_server();
    state.stop_signal_session();
    last_stats
}

/// Prints formatted frame rendering statistics to stdout.
///
/// # Arguments
///
/// - `&FrameStats` - Frame telemetry snapshot.
fn print_frame_stats(stats: &FrameStats) {
    println!(
        "backend={:?} draw_commands={} draw_batches={} layout_nodes={} frame_hash={:#018x}",
        stats.get_active_backend(),
        stats.get_draw_commands(),
        stats.get_draw_batches(),
        stats.get_layout_nodes(),
        stats.get_frame_hash()
    );
}

/// Parses optional value following a named CLI flag.
///
/// # Arguments
///
/// - `&[String]` - Raw process argument vector.
/// - `&str` - Flag name to locate.
///
/// # Returns
///
/// - `Option<String>` - Value immediately following `flag` if present.
fn find_flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|arg: &String| arg == flag)
        .and_then(|idx: usize| args.get(idx + 1))
        .cloned()
}

/// Resolves a standalone version query without opening a window or a workspace.
///
/// # Arguments
///
/// - `&[String]` - Process arguments, including the executable path.
///
/// # Returns
///
/// - `Option<&'static str>` - Cargo binary name and package version for an explicit query.
fn binary_version(args: &[String]) -> Option<&'static str> {
    match args {
        [_, flag] if flag == "--version" => Some(concat!(
            env!("CARGO_BIN_NAME"),
            " ",
            env!("CARGO_PKG_VERSION")
        )),
        _ => None,
    }
}

/// Resolves the initial workspace root directory from explicit `--workspace` CLI flags or the user's home directory, preventing packaged desktop apps launched with `/` CWD from opening the filesystem root.
///
/// # Arguments
///
/// - `&[String]` - Process arguments, including the executable path.
///
/// # Returns
///
/// - `PathBuf` - Resolved initial workspace root directory.
fn resolve_default_workspace_root(args: &[String]) -> PathBuf {
    if let Some(explicit) = find_flag_value(args, CLI_FLAG_WORKSPACE) {
        let trimmed: &str = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    for env_key in ["HOME", "USERPROFILE"] {
        if let Ok(home) = env::var(env_key) {
            let trimmed: &str = home.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
    }
    match env::current_dir() {
        Ok(dir) => dir,
        Err(_) => PathBuf::from("."),
    }
}

/// Entry point for the cross-platform `euv-agent` native client binary.
fn main() {
    PanicForensicsRecord::install_hook();
    let args: Vec<String> = env::args().collect();
    if let Some(version) = binary_version(&args) {
        println!("{version}");
        return;
    }
    let workspace_root: PathBuf = resolve_default_workspace_root(&args);
    let headless: bool = args.iter().any(|arg: &String| arg == CLI_FLAG_HEADLESS);
    let _explicit_interactive: bool = args.iter().any(|arg: &String| arg == CLI_FLAG_INTERACTIVE);
    let yolo: bool = args.iter().any(|arg: &String| arg == CLI_FLAG_YOLO);
    let mode: RenderMode = if args.iter().any(|arg: &String| arg == CLI_FLAG_SOFTWARE) {
        RenderMode::Software
    } else if args.iter().any(|arg: &String| arg == CLI_FLAG_HARDWARE) {
        RenderMode::Hardware
    } else if args.iter().any(|arg: &String| arg == CLI_FLAG_HYBRID) {
        RenderMode::Hybrid
    } else {
        RenderMode::Auto
    };
    if headless {
        match AgentClientState::run_headless_smoke(mode, workspace_root) {
            Ok(stats) => print_frame_stats(&stats),
            Err(err) => eprintln!("{err}"),
        }
        return;
    }
    let perm_mode: PermissionMode = if yolo {
        PermissionMode::Yolo
    } else {
        PermissionMode::AutoSafe
    };
    let host_addr: Option<String> = find_flag_value(&args, CLI_FLAG_HOST);
    let pair_token: String =
        find_flag_value(&args, CLI_FLAG_TOKEN).unwrap_or_else(|| DEFAULT_PAIRING_TOKEN.to_string());
    let connect_url: Option<String> = find_flag_value(&args, CLI_FLAG_CONNECT);
    match AgentClientState::create_app_with_viewport(
        false,
        mode,
        APP_DEFAULT_WIDTH,
        APP_DEFAULT_HEIGHT,
        1.0,
        workspace_root,
        perm_mode,
    ) {
        Ok((mut app, state)) => {
            if let Some(addr) = host_addr {
                match state.start_local_peer_host(&addr, pair_token.clone()) {
                    Ok(url) => println!("peer_host={url}"),
                    Err(err) => eprintln!("{err}"),
                }
            }
            if let Some(remote_url) = connect_url {
                match state.connect_remote_peer(&remote_url, &pair_token) {
                    Ok(info) => println!("peer_connected={}", info.get_display_name()),
                    Err(err) => eprintln!("{err}"),
                }
            }
            let stats: FrameStats = run_interactive_agent(&mut app, &state);
            print_frame_stats(&stats);
        }
        Err(err) => eprintln!("{err}"),
    }
}
