/// Hidden directory under a workspace root storing isolated Swarm worker checkouts.
pub const SWARM_WORKSPACES_DIR: &str = ".euv-swarm";

/// Git worktree subcommand keyword.
pub const GIT_SUBCMD_WORKTREE: &str = "worktree";

/// Git worktree add verb.
pub const GIT_WORKTREE_ADD: &str = "add";

/// Git worktree remove verb.
pub const GIT_WORKTREE_REMOVE: &str = "remove";

/// Git worktree detached HEAD flag for `Share` workspaces.
pub const GIT_FLAG_DETACH: &str = "--detach";

/// Git force removal flag for cleaning up killed Swarm worker worktrees.
pub const GIT_FLAG_FORCE: &str = "--force";

/// Git branch prefix for isolated `Branch` Swarm workers.
pub const SWARM_BRANCH_PREFIX: &str = "swarm/";

/// Git directory marker name indicating a repository root.
pub const GIT_DIR_MARKER: &str = ".git";
