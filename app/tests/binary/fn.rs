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
