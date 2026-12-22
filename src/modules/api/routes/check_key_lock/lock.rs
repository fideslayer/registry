use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

use tokio::sync::Mutex;

/// Lock stripes for check posts. Stripes are a power of two, so a mask picks one.
const STRIPES: usize = 64;

/// The mask that picks a stripe.
const MASK: u64 = 63;

// shortcut: ordering is per process, upgrade to a DB advisory lock when replicas > 1
/// The post lock for one repository id and head sha, in this process only. Webhook and run
/// publishes take it and read the verdict under it, so the newest verdict wins within one
/// process. Commits that share a stripe wait for each other.
pub(crate) fn check_post_lock(repository_id: &str, head_sha: &str) -> &'static Mutex<()> {
    static LOCKS: OnceLock<Vec<Mutex<()>>> = OnceLock::new();
    let locks = LOCKS.get_or_init(|| {
        std::iter::repeat_with(|| Mutex::new(()))
            .take(STRIPES)
            .collect()
    });
    let mut hasher = DefaultHasher::new();
    (repository_id, head_sha).hash(&mut hasher);
    let stripe = usize::try_from(hasher.finish() & MASK).unwrap_or(0);
    &locks[stripe]
}
