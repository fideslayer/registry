use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

/// Requests per minute for one token and for one user.
pub(super) const PER_MINUTE: u32 = 30;
/// Most token and user keys held in one minute; a full table evicts a key.
const MAX_KEYS: usize = 10_000;
/// Forwarded records per day. A record is at most 1 KiB, so at most about 100 MB per day.
const DAILY_RECORDS: usize = 100_000;

/// Counters of the current minute and day.
#[derive(Default)]
struct Counters {
    /// Current minute since the epoch.
    minute: u64,
    /// Requests of each key in this minute.
    hits: HashMap<[u8; 32], u32>,
    /// Current UTC day since the epoch.
    day: u64,
    /// Records admitted this day.
    records: usize,
    /// Records dropped this day.
    dropped: usize,
}

/// What the daily cap did with one batch.
pub(super) struct Admission {
    /// Records to forward.
    pub(super) admitted: usize,
    /// True for the first batch of the day that loses records.
    pub(super) first_drop: bool,
}

// ponytail: in memory, per instance. Ceiling: 30 requests/minute per user and 100000
// records/day per instance; a restart resets both, and N instances allow N times as much.
// One caller can use up the day for all. Use a shared store if instances are raised.
/// Rate limit and daily cap of one instance.
#[derive(Default)]
pub(super) struct Limits(Mutex<Counters>);

impl Limits {
    /// Counts one request of `key` and reports whether it is within the limit.
    pub(super) fn allow(&self, key: [u8; 32], now_secs: u64) -> bool {
        let mut counters = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if counters.minute != now_secs.div_euclid(60) {
            counters.minute = now_secs.div_euclid(60);
            counters.hits.clear();
        }
        if counters.hits.len() >= MAX_KEYS && !counters.hits.contains_key(&key) {
            // Evict one key instead of refusing: unverified tokens must not lock out new callers.
            let evicted = counters.hits.keys().next().copied();
            if let Some(evicted) = evicted {
                counters.hits.remove(&evicted);
            }
        }
        let hits = counters.hits.entry(key).or_default();
        *hits = hits.saturating_add(1);
        let within = *hits <= PER_MINUTE;
        drop(counters);
        within
    }

    /// Takes up to `wanted` records from the day's budget.
    pub(super) fn admit(&self, wanted: usize, now_secs: u64) -> Admission {
        let mut counters = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if counters.day != now_secs.div_euclid(86_400) {
            counters.day = now_secs.div_euclid(86_400);
            counters.records = 0;
            counters.dropped = 0;
        }
        let admitted = wanted.min(DAILY_RECORDS - counters.records);
        counters.records += admitted;
        let first_drop = counters.dropped == 0 && admitted < wanted;
        counters.dropped += wanted - admitted;
        drop(counters);
        Admission { admitted, first_drop }
    }
}

#[cfg(test)]
#[path = "tests/limits.rs"]
mod tests;
