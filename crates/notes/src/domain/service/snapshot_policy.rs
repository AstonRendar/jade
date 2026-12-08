const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// When to keep a new snapshot of a note and how long to keep it: Obsidian's defaults of
/// one snapshot every 5 minutes at most, kept for 7 days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotPolicy {
    interval: i64,
    retention: i64,
}

impl Default for SnapshotPolicy {
    fn default() -> Self {
        Self {
            interval: 5 * MINUTE,
            retention: 7 * DAY,
        }
    }
}

impl SnapshotPolicy {
    pub fn is_due(&self, latest: Option<i64>, now: i64) -> bool {
        latest.is_none_or(|taken_at| now - taken_at >= self.interval)
    }

    pub fn is_expired(&self, taken_at: i64, now: i64) -> bool {
        now - taken_at > self.retention
    }
}
