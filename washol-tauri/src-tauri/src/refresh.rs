use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(30 * 60);
const RETRY: Duration = Duration::from_secs(2 * 60);

// A manual selection invalidates any pending lookup, even if automatic mode
// is selected again before Core Location returns.
pub struct Refresh {
    generation: u64,
    next: Option<Instant>,
    running: bool,
    pub error: Option<String>,
}

impl Refresh {
    pub fn new(automatic: bool, now: Instant) -> Self {
        Self {
            generation: 0,
            next: automatic.then_some(now),
            running: false,
            error: None,
        }
    }

    pub fn selected(&mut self, automatic: bool, now: Instant) {
        self.generation += 1;
        self.next = automatic.then_some(now + INTERVAL);
        self.error = None;
        self.running = false;
    }

    pub fn begin(&mut self, now: Instant, wake: bool) -> Option<u64> {
        let deadline = self.next?;
        if !wake && (self.running || now < deadline) {
            return None;
        }
        // A pre-sleep lookup can describe a different city after wake.
        self.generation += 1;
        self.running = true;
        Some(self.generation)
    }

    pub fn current(&self, generation: u64) -> bool {
        self.running && self.generation == generation
    }

    pub fn finish(&mut self, now: Instant, error: Option<String>) {
        self.running = false;
        let retry = error.is_some() && error.as_deref() != Some("location-denied");
        self.next = Some(now + if retry { RETRY } else { INTERVAL });
        self.error = error;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_interval_wake_and_retry() {
        let now = Instant::now();
        let mut schedule = Refresh::new(true, now);
        assert!(schedule.begin(now, false).is_some());
        assert!(schedule.begin(now, false).is_none());
        schedule.finish(now, None);
        assert!(schedule
            .begin(now + INTERVAL - Duration::from_secs(1), false)
            .is_none());
        assert!(schedule.begin(now + INTERVAL, false).is_some());
        let now = now + INTERVAL;
        schedule.finish(now, Some("offline".into()));
        assert!(schedule
            .begin(now + Duration::from_secs(119), false)
            .is_none());
        assert!(schedule.begin(now + RETRY, false).is_some());
        schedule.finish(now + RETRY, None);
        assert!(schedule.error.is_none());
        assert!(schedule.begin(now + RETRY, true).is_some());
    }

    #[test]
    fn wake_supersedes_pre_sleep_lookup() {
        let now = Instant::now();
        let mut schedule = Refresh::new(true, now);
        let old = schedule.begin(now, false).unwrap();
        let fresh = schedule.begin(now, true).unwrap();
        assert!(!schedule.current(old));
        assert!(schedule.current(fresh));
        assert!(schedule.begin(now, false).is_none());
    }

    #[test]
    fn manual_selection_cancels_in_flight_result() {
        let now = Instant::now();
        let mut schedule = Refresh::new(false, now);
        assert_eq!(schedule.begin(now, true), None);
        schedule.selected(true, now);
        let old = schedule.begin(now, true).unwrap();
        schedule.selected(false, now);
        assert!(!schedule.current(old));
        assert_eq!(schedule.begin(now + INTERVAL, true), None);
        schedule.selected(true, now);
        assert!(schedule.begin(now, true).is_some());
        assert!(!schedule.current(old));
    }
}
