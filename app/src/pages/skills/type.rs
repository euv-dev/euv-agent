use super::*;

/// Channel endpoints carrying asynchronous `.agents` skill re-fetch outcomes back to the UI thread.
pub(crate) type SkillRefetchChannel = (
    Sender<Result<ManagedSkillItem, String>>,
    Receiver<Result<ManagedSkillItem, String>>,
);

/// Channel endpoints carrying asynchronous `.agents` remote skill URL fetch outcomes back to the UI thread.
pub(crate) type SkillFetchChannel = (
    Sender<Result<SkillFetchOutcome, String>>,
    Receiver<Result<SkillFetchOutcome, String>>,
);
