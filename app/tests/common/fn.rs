use super::*;

static UI_TEST_MUTEX: Mutex<()> = Mutex::new(());
static APP_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) fn lock_ui_runtime() -> MutexGuard<'static, ()> {
    let guard: MutexGuard<'static, ()> = UI_TEST_MUTEX
        .lock()
        .unwrap_or_else(|err: PoisonError<MutexGuard<'static, ()>>| err.into_inner());
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "en-US");
    }
    ReactiveRuntime::reset();
    guard
}

pub(crate) fn make_app_temp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = APP_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let dir: PathBuf = env::temp_dir().join(format!("euv-agent-app-{prefix}-{pid}-{seq}"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(crate) fn seed_sample_workspace(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub fn greet(name: &str) -> String {\n    format!(\"hello {name}\")\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("AGENTS.md"),
        "# Project Rules\nKeep modules clean and tested.\n",
    )
    .unwrap();
    let skill_dir: PathBuf = root.join(".agents/skills/code-audit");
    fs::create_dir_all(skill_dir.join("references")).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: code-audit\ndescription: Audits workspace modules\n---\n# Code Audit\nCheck types and tests.\n",
    )
    .unwrap();
    fs::write(
        skill_dir.join("references/checklist.md"),
        "- Zero warnings\n- All tests green\n",
    )
    .unwrap();
}

pub(crate) fn init_test_git_repo(repo_dir: &Path) {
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
    fs::write(repo_dir.join("README.md"), "# Cloned Target\n").unwrap();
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

pub(crate) fn settle_app_animations(app: &mut App) -> FrameStats {
    let mut stats: FrameStats = app.step_frame().unwrap();
    for _ in 0..30 {
        if !app.has_active_animations() {
            break;
        }
        stats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    stats
}
