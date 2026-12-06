use super::*;

/// Prepares the physical filesystem workspace for a spawned Antigravity Swarm worker (`Inherit`, `Share`, or `Branch`).
///
/// # Arguments
///
/// - `&Path` - Coordinator workspace root directory.
/// - `&SwarmMember` - Newly spawned roster member metadata.
///
/// # Returns
///
/// - `Result<String, String>` - Effective workspace directory path assigned to the worker.
#[cfg(not(target_arch = "wasm32"))]
pub fn prepare_swarm_workspace(base_root: &Path, member: &SwarmMember) -> Result<String, String> {
    if member.get_workspace_mode() == SwarmWorkspaceMode::Inherit {
        return Ok(base_root.to_string_lossy().to_string());
    }
    let swarm_dir: PathBuf = base_root.join(SWARM_WORKSPACES_DIR);
    fs::create_dir_all(&swarm_dir)
        .map_err(|err: io::Error| format!("swarm dir creation error: {err}"))?;
    let worker_dir: PathBuf = swarm_dir.join(member.get_name());
    if base_root.join(GIT_DIR_MARKER).exists() {
        let mut cmd: Command = Command::new(GIT_BIN);
        let _: &mut Command = cmd.arg(GIT_SUBCMD_WORKTREE).arg(GIT_WORKTREE_ADD);
        if member.get_workspace_mode() == SwarmWorkspaceMode::Branch {
            let branch_name: String = format!("{SWARM_BRANCH_PREFIX}{}", member.get_name());
            let _: &mut Command = cmd.arg("-b").arg(branch_name);
        } else {
            let _: &mut Command = cmd.arg(GIT_FLAG_DETACH);
        }
        let status_res: Result<Output, io::Error> =
            cmd.arg(&worker_dir).current_dir(base_root).output();
        if let Ok(output) = status_res
            && output.status.success()
        {
            return Ok(worker_dir.to_string_lossy().to_string());
        }
    }
    fs::create_dir_all(&worker_dir)
        .map_err(|err: io::Error| format!("worker dir creation error: {err}"))?;
    Ok(worker_dir.to_string_lossy().to_string())
}

/// WebAssembly fallback returning the logical worker workspace path without host filesystem writes.
///
/// # Arguments
///
/// - `&Path` - Logical coordinator workspace root.
/// - `&SwarmMember` - Newly spawned roster member metadata.
///
/// # Returns
///
/// - `Result<String, String>` - Assigned workspace path string.
#[cfg(target_arch = "wasm32")]
pub fn prepare_swarm_workspace(_base_root: &Path, member: &SwarmMember) -> Result<String, String> {
    Ok(member.get_workspace_path().clone())
}

/// Removes an isolated `Share` or `Branch` worker workspace upon permanent `kill`, never modifying `Inherit` workspaces.
///
/// # Arguments
///
/// - `&Path` - Coordinator workspace root directory.
/// - `&SwarmMember` - Killed swarm member snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub fn cleanup_swarm_workspace(base_root: &Path, member: &SwarmMember) {
    if member.get_workspace_mode() == SwarmWorkspaceMode::Inherit {
        return;
    }
    let worker_dir: PathBuf = base_root.join(SWARM_WORKSPACES_DIR).join(member.get_name());
    if base_root.join(GIT_DIR_MARKER).exists() {
        let _: Result<Output, io::Error> = Command::new(GIT_BIN)
            .arg(GIT_SUBCMD_WORKTREE)
            .arg(GIT_WORKTREE_REMOVE)
            .arg(GIT_FLAG_FORCE)
            .arg(&worker_dir)
            .current_dir(base_root)
            .output();
    }
    if worker_dir.exists() {
        let _: Result<(), io::Error> = fs::remove_dir_all(&worker_dir);
    }
}

/// WebAssembly no-op cleanup for killed Swarm workers.
///
/// # Arguments
///
/// - `&Path` - Unused coordinator root on WebAssembly.
/// - `&SwarmMember` - Killed swarm member snapshot.
#[cfg(target_arch = "wasm32")]
pub fn cleanup_swarm_workspace(_base_root: &Path, _member: &SwarmMember) {}
