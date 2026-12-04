//! When does a play count as a play?
//!
//! A scrobble is submitted once a track has been *listened to* for half its
//! length or four minutes, whichever comes first (plan 2.10). Time spent
//! paused does not count; seeking does not change the total. The tracker is
//! pure: callers pass the clock in, so tests need no sleeping.

use std::time::{Duration, Instant};

/// The most listening time a submission ever needs.
pub const MAX_THRESHOLD: Duration = Duration::from_secs(4 * 60);

/// Listening time after which a track of `length` counts as played.
///
/// Half the length, capped at four minutes. An unknown length uses the cap.
pub fn threshold(length: Option<Duration>) -> Duration {
    match length {
        Some(len) if !len.is_zero() => (len / 2).min(MAX_THRESHOLD),
        _ => MAX_THRESHOLD,
    }
}

/// Tracks listening time of one play of one track.
#[derive(Debug, Clone)]
pub struct ScrobbleTracker {
    song_id: String,
    started_unix_ms: u64,
    threshold: Duration,
    accumulated: Duration,
    running_since: Option<Instant>,
    submitted: bool,
}

impl ScrobbleTracker {
    /// Starts tracking a play that began at `now`. `started_unix_ms` is the
    /// wall-clock start time sent to the server.
    pub fn start(
        song_id: impl Into<String>,
        length: Option<Duration>,
        started_unix_ms: u64,
        now: Instant,
    ) -> Self {
        Self {
            song_id: song_id.into(),
            started_unix_ms,
            threshold: threshold(length),
            accumulated: Duration::ZERO,
            running_since: Some(now),
            submitted: false,
        }
    }

    /// The song being tracked.
    pub fn song_id(&self) -> &str {
        &self.song_id
    }

    /// When the play started, as Unix milliseconds.
    pub fn started_unix_ms(&self) -> u64 {
        self.started_unix_ms
    }

    /// Audio stopped advancing at `now`.
    pub fn pause(&mut self, now: Instant) {
        if let Some(since) = self.running_since.take() {
            self.accumulated += now.saturating_duration_since(since);
        }
    }

    /// Audio advances again from `now`.
    pub fn resume(&mut self, now: Instant) {
        if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    /// Total listening time at `now`.
    pub fn listened(&self, now: Instant) -> Duration {
        self.accumulated
            + self
                .running_since
                .map_or(Duration::ZERO, |s| now.saturating_duration_since(s))
    }

    /// Whether the track has been played long enough and not yet submitted.
    pub fn due(&self, now: Instant) -> bool {
        !self.submitted && self.listened(now) >= self.threshold
    }

    /// Returns true exactly once, when the submission is due.
    pub fn take_due(&mut self, now: Instant) -> bool {
        if self.due(now) {
            self.submitted = true;
            true
        } else {
            false
        }
    }

    /// Whether the submission was already taken.
    pub fn submitted(&self) -> bool {
        self.submitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn threshold_is_half_capped_at_four_minutes() {
        assert_eq!(threshold(Some(secs(100))), secs(50));
        assert_eq!(threshold(Some(secs(300))), secs(150));
        assert_eq!(threshold(Some(secs(600))), secs(240));
        assert_eq!(threshold(Some(secs(480))), secs(240));
        assert_eq!(threshold(None), secs(240));
        assert_eq!(threshold(Some(Duration::ZERO)), secs(240));
    }

    #[test]
    fn fires_once_at_half_length() {
        let t0 = Instant::now();
        let mut t = ScrobbleTracker::start("s", Some(secs(100)), 0, t0);
        assert!(!t.take_due(t0 + secs(49)));
        assert!(t.take_due(t0 + secs(50)));
        assert!(!t.take_due(t0 + secs(80)), "only once");
        assert!(t.submitted());
    }

    #[test]
    fn pause_time_does_not_count() {
        let t0 = Instant::now();
        let mut t = ScrobbleTracker::start("s", Some(secs(100)), 0, t0);
        t.pause(t0 + secs(30));
        assert!(!t.due(t0 + secs(500)));
        t.resume(t0 + secs(500));
        assert_eq!(t.listened(t0 + secs(510)), secs(40));
        assert!(!t.due(t0 + secs(519)));
        assert!(t.due(t0 + secs(520)));
    }

    #[test]
    fn long_track_uses_four_minutes() {
        let t0 = Instant::now();
        let mut t = ScrobbleTracker::start("s", Some(secs(1200)), 0, t0);
        assert!(!t.take_due(t0 + secs(239)));
        assert!(t.take_due(t0 + secs(240)));
    }

    #[test]
    fn pause_and_resume_are_idempotent() {
        let t0 = Instant::now();
        let mut t = ScrobbleTracker::start("s", Some(secs(100)), 0, t0);
        t.resume(t0 + secs(10));
        t.pause(t0 + secs(20));
        t.pause(t0 + secs(30));
        assert_eq!(t.listened(t0 + secs(99)), secs(20));
    }
}
