use super::*;

static TEMP_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) fn make_temp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = TEMP_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let dir: PathBuf = env::temp_dir().join(format!("euv-agent-test-{prefix}-{pid}-{seq}"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(crate) fn init_sample_git_repo(repo_dir: &Path) {
    let _: Output = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["config", "user.name", "Test Bot"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    fs::write(repo_dir.join("README.md"), "# Sample Repo\n").unwrap();
    let _: Output = Command::new("git")
        .args(["add", "."])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["commit", "--no-verify", "-m", "initial commit"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
}
