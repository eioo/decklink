//! One asynchronous value with its loading and error state.
//!
//! `Load<T>` is the small state machine behind background reads that only ever
//! need the latest answer. The work runs on the `Latest` worker; `poll` takes a
//! finished answer and updates the value/error pair.

use rune::Latest;

pub struct Load<T: Send + 'static> {
    value: Option<T>,
    loading: bool,
    error: Option<String>,
    latest: Latest<Result<T, String>>,
}

impl<T> Default for Load<T>
where
    T: Send + 'static,
{
    fn default() -> Self {
        Self {
            value: None,
            loading: false,
            error: None,
            latest: Latest::default(),
        }
    }
}

impl<T> Load<T>
where
    T: Send + 'static,
{
    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.latest.set_waker(waker);
    }

    /// Starts work and marks the value as loading. A newer request supersedes an
    /// older answer.
    pub fn begin(&mut self, work: impl FnOnce() -> Result<T, String> + Send + 'static) {
        self.loading = true;
        self.error = None;
        self.latest.request((), |()| work());
    }

    /// Starts work only when no request is in flight.
    pub fn begin_if_idle(&mut self, work: impl FnOnce() -> Result<T, String> + Send + 'static) {
        if self.latest.is_pending() {
            return;
        }
        self.begin(work);
    }

    pub fn is_pending(&self) -> bool {
        self.latest.is_pending()
    }

    /// Takes a finished answer. Returns whether anything changed.
    pub fn poll(&mut self) -> bool {
        let Some(result) = self.latest.take() else {
            return false;
        };
        self.loading = false;
        match result {
            Ok(value) => {
                self.value = Some(value);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
        true
    }

    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    pub fn value_mut(&mut self) -> Option<&mut T> {
        self.value.as_mut()
    }

    pub fn loading(&self) -> bool {
        self.loading
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn replace(&mut self, value: T) {
        self.value = Some(value);
        self.loading = false;
        self.error = None;
    }

    pub fn set_error(&mut self, error: String) {
        self.loading = false;
        self.error = Some(error);
    }

    pub fn clear(&mut self) {
        self.value = None;
        self.loading = false;
        self.error = None;
        self.latest.cancel();
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn wait_ready<T: Send + 'static>(load: &mut Load<T>) -> bool {
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if load.poll() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        false
    }

    #[test]
    fn a_successful_request_replaces_the_value_and_clears_the_error() {
        let mut load = Load::default();
        load.set_error("old".to_owned());
        load.begin(|| Ok(42));
        assert!(load.loading());
        assert!(wait_ready(&mut load));
        assert!(!load.loading());
        assert_eq!(load.value(), Some(&42));
        assert_eq!(load.error(), None);
    }

    #[test]
    fn a_failed_request_keeps_the_previous_value_and_sets_the_error() {
        let mut load = Load::default();
        load.replace(7);
        load.begin(|| Err("nope".to_owned()));
        assert!(wait_ready(&mut load));
        assert_eq!(load.value(), Some(&7));
        assert_eq!(load.error(), Some("nope"));
        assert!(!load.loading());
    }

    #[test]
    fn a_registered_waker_is_called_when_the_answer_lands() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let wakes = Arc::new(AtomicUsize::new(0));
        let count = wakes.clone();
        let mut load = Load::default();
        load.set_waker(Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        }));
        load.begin(|| Ok(1));
        assert!(wait_ready(&mut load));
        assert!(wakes.load(Ordering::SeqCst) >= 1);
    }

    #[test]
    fn clear_cancels_a_pending_request_and_drops_the_value() {
        let mut load = Load::default();
        load.replace(7);
        load.begin(|| {
            std::thread::sleep(Duration::from_millis(50));
            Ok(9)
        });
        assert!(load.is_pending());
        load.clear();
        assert_eq!(load.value(), None);
        assert_eq!(load.error(), None);
        assert!(!load.loading());
        assert!(!load.is_pending());
    }
}
