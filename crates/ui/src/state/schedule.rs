use oi_core::storage::config::remote_data::{RETRY_DELAYS, REVISION_DEBOUNCE};
use std::time::Duration;

/// Decides when a page's data is fetched. It is asked whenever the path, the revision or the
/// tab's visibility changed, and whenever a retry is due.
#[derive(Default)]
pub struct Schedule {
    path: Option<String>,
    hidden: bool,
    /// The revision of the data on screen. Forgotten while a fetch runs, so one that is cut off
    /// by hiding the tab runs again on return.
    fetched_revision: Option<u64>,
    failures: usize,
    retry_now: bool,
}

impl Schedule {
    pub fn is_at(&self, path: &str) -> bool {
        self.path.as_deref() == Some(path)
    }

    /// There is no path to fetch.
    pub fn stop(&mut self) {
        self.path = None;
    }

    /// How long to wait before fetching, or `None` to leave it. A new path (user action) and the
    /// first load fetch at once; a new revision alone is debounced, and put off while the tab is
    /// hidden, so that one catch-up fetch runs when it returns.
    pub fn next(&mut self, path: &str, revision: u64, visible: bool) -> Option<Duration> {
        let moved = !self.is_at(path);
        let became_visible = visible && self.hidden;
        let immediate = std::mem::take(&mut self.retry_now);
        self.path = Some(path.to_owned());
        self.hidden = !visible;
        let up_to_date = became_visible && self.fetched_revision == Some(revision);
        if !moved && !immediate && (!visible || up_to_date) {
            return None;
        }
        self.fetched_revision = None;
        if moved {
            self.failures = 0;
        }
        Some(if moved || became_visible || immediate {
            Duration::ZERO
        } else {
            REVISION_DEBOUNCE
        })
    }

    pub fn succeeded(&mut self, revision: u64) {
        self.fetched_revision = Some(revision);
        self.failures = 0;
    }

    /// How long to wait before the next automatic retry, until they are used up.
    pub fn failed(&mut self) -> Option<Duration> {
        let wait = RETRY_DELAYS.get(self.failures).copied()?;
        self.failures += 1;
        Some(wait)
    }

    /// The user asked to try again: `next` fetches at once, whatever else it is told.
    pub fn retry_now(&mut self) {
        self.failures = 0;
        self.retry_now = true;
    }
}

#[cfg(test)]
mod tests {
    use super::Schedule;
    use std::time::Duration;

    const NOW: Option<Duration> = Some(Duration::ZERO);
    const DEBOUNCED: Option<Duration> = Some(Duration::from_millis(600));

    /// A schedule whose first fetch, of `/a` at revision 1, has arrived.
    fn loaded() -> Schedule {
        let mut schedule = Schedule::default();
        assert_eq!(schedule.next("/a", 1, true), NOW);
        schedule.succeeded(1);
        schedule
    }

    #[test]
    fn a_new_path_is_fetched_at_once_and_a_new_revision_debounced() {
        let mut schedule = loaded();
        assert_eq!(schedule.next("/a", 2, true), DEBOUNCED);
        assert_eq!(schedule.next("/b", 2, true), NOW);
    }

    #[test]
    fn a_path_that_went_away_is_new_when_it_returns() {
        let mut schedule = loaded();
        schedule.stop();
        assert_eq!(schedule.next("/a", 1, true), NOW);
    }

    #[test]
    fn a_first_load_does_not_wait_for_a_hidden_tab() {
        assert_eq!(Schedule::default().next("/a", 1, false), NOW);
    }

    #[test]
    fn revisions_missed_while_hidden_are_caught_up_with_once() {
        let mut schedule = loaded();
        assert_eq!(schedule.next("/a", 1, false), None);
        assert_eq!(schedule.next("/a", 2, false), None);
        assert_eq!(schedule.next("/a", 3, false), None);
        assert_eq!(schedule.next("/a", 3, true), NOW);
        schedule.succeeded(3);
        assert_eq!(schedule.next("/a", 3, false), None);
        assert_eq!(schedule.next("/a", 3, true), None);
    }

    #[test]
    fn a_fetch_cut_off_by_hiding_the_tab_runs_again_on_return() {
        let mut schedule = loaded();
        assert_eq!(schedule.next("/a", 2, true), DEBOUNCED);
        assert_eq!(schedule.next("/a", 2, false), None);
        assert_eq!(schedule.next("/a", 2, true), NOW);
    }

    #[test]
    fn retries_wait_longer_each_time_and_then_stop() {
        let mut schedule = loaded();
        let waits: Vec<_> = (0..5).map(|_| schedule.failed()).collect();
        let seconds = |seconds| Some(Duration::from_secs(seconds));
        assert_eq!(
            waits,
            [seconds(2), seconds(5), seconds(15), seconds(30), None]
        );
        // A success, another path or the Retry button starts them over.
        schedule.succeeded(1);
        assert_eq!(schedule.failed(), seconds(2));
        schedule.next("/b", 1, true);
        assert_eq!(schedule.failed(), seconds(2));
        schedule.retry_now();
        assert_eq!(schedule.failed(), seconds(2));
    }

    #[test]
    fn a_retry_fetches_at_once_even_when_hidden_and_only_once() {
        let mut schedule = loaded();
        schedule.retry_now();
        assert_eq!(schedule.next("/a", 1, false), NOW);
        assert_eq!(schedule.next("/a", 1, false), None);
    }
}
