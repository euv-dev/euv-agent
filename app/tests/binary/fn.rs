use super::*;

#[test]
fn version_query_reports_the_packaged_binary_and_ignores_option_values() {
    let args: Vec<String> = vec!["renamed-client".to_string(), "--version".to_string()];
    let expected: String = format!("euv-agent {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(binary_version(&args), Some(expected.as_str()));
    assert_eq!(binary_version(&args[..1]), None);
    let value: Vec<String> = vec![
        "renamed-client".to_string(),
        "--workspace".to_string(),
        "--version".to_string(),
    ];
    assert_eq!(binary_version(&value), None);
}

#[test]
fn default_workspace_root_prefers_explicit_flag_then_user_home_directory() {
    let explicit_args: Vec<String> = vec![
        "euv-agent".to_string(),
        "--workspace".to_string(),
        "/tmp/custom-workspace".to_string(),
    ];
    assert_eq!(
        resolve_default_workspace_root(&explicit_args),
        PathBuf::from("/tmp/custom-workspace")
    );
    let empty_args: Vec<String> = vec!["euv-agent".to_string()];
    let resolved: PathBuf = resolve_default_workspace_root(&empty_args);
    if let Ok(home) = env::var("HOME")
        && !home.trim().is_empty()
    {
        assert_eq!(resolved, PathBuf::from(home.trim()));
        assert_ne!(resolved, PathBuf::from("/"));
    }
}

#[test]
fn interactive_frame_deadline_paces_default_and_explicit_fps_caps() {
    let base: Instant = Instant::now();
    let (dl_wait, wait_ms): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(None, base, base, base + Duration::from_millis(2));
    assert!(dl_wait > base);
    assert!(wait_ms.is_some_and(|ms: u32| (10..=20).contains(&ms)));
    let (dl_on_time, wait_none): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(Some(120), base, base, base + Duration::from_millis(10));
    assert!(wait_none.is_none());
    assert!(dl_on_time > base);
    let far_now: Instant = base + Duration::from_millis(250);
    let (dl_clamped, wait_far): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(Some(60), base, base, far_now);
    assert!(wait_far.is_none());
    assert_eq!(dl_clamped, far_now);
}
