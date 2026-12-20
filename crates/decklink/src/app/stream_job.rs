//! A streaming worker with progress and an append-only result cursor.
//!
//! Bulk and batch workflows all run a worker that appends items to a shared
//! result vector and bumps a progress counter. The UI applies new items from
//! the cursor while the job is running and consumes the final run value when
//! the worker finishes.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use rune::{Latest, Waker};

pub struct StreamJob<R: Send + 'static, T: Send + 'static> {
    run: Latest<Result<R, String>>,
    progress: Arc<AtomicUsize>,
    results: Arc<Mutex<Vec<T>>>,
    waker: Option<Waker>,
}

impl<R, T> Default for StreamJob<R, T>
where
    R: Send + 'static,
    T: Send + 'static,
{
    fn default() -> Self {
        Self {
            run: Latest::default(),
            progress: Arc::new(AtomicUsize::new(0)),
            results: Arc::new(Mutex::new(Vec::new())),
            waker: None,
        }
    }
}

impl<R, T> StreamJob<R, T>
where
    R: Send + 'static,
    T: Send + 'static,
{
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker.clone());
        self.run.set_waker(waker);
    }

    pub fn waker(&self) -> Option<Waker> {
        self.waker.clone()
    }

    pub fn begin(
        &mut self,
        work: impl FnOnce(Arc<AtomicUsize>, Arc<Mutex<Vec<T>>>, Option<Waker>) -> Result<R, String>
        + Send
        + 'static,
    ) {
        let progress = Arc::new(AtomicUsize::new(0));
        let results = Arc::new(Mutex::new(Vec::new()));
        self.progress = progress.clone();
        self.results = results.clone();
        let waker = self.waker.clone();
        self.run
            .request((), move |()| work(progress, results, waker));
    }

    pub fn reset(&mut self) {
        self.run.cancel();
        self.progress = Arc::new(AtomicUsize::new(0));
        self.results = Arc::new(Mutex::new(Vec::new()));
    }

    pub fn take(&mut self) -> Option<Result<R, String>> {
        self.run.take()
    }

    pub fn results(&self) -> Arc<Mutex<Vec<T>>> {
        self.results.clone()
    }

    pub fn progress(&self) -> usize {
        self.progress.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn wait_ready<R: Send + 'static, T: Send + 'static>(
        job: &mut StreamJob<R, T>,
    ) -> Option<Result<R, String>> {
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if let Some(result) = job.take() {
                return Some(result);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        None
    }

    #[test]
    fn progress_results_and_the_final_run_stay_separate() {
        let mut job = StreamJob::<&'static str, u32>::default();
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        job.begin(move |progress, results, _| {
            started_tx.send(()).expect("signal worker start");
            release_rx.recv().expect("wait for release");
            results.lock().unwrap().push(1);
            progress.fetch_add(1, Ordering::SeqCst);
            Ok("done")
        });
        started_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("worker started");
        assert_eq!(job.progress(), 0);
        assert_eq!(job.results().lock().unwrap().len(), 0);
        release_tx.send(()).expect("release worker");
        assert_eq!(wait_ready(&mut job), Some(Ok("done")));
        assert_eq!(job.progress(), 1);
        assert_eq!(*job.results().lock().unwrap(), vec![1]);
    }

    #[test]
    fn reset_cancels_the_pending_run() {
        let mut job = StreamJob::<u32, ()>::default();
        job.begin(|_, _, _| {
            std::thread::sleep(Duration::from_millis(50));
            Ok(1)
        });
        job.reset();
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(job.take(), None);
        assert_eq!(job.progress(), 0);
    }

    #[test]
    fn a_new_job_replaces_the_previous_cursor() {
        let mut job = StreamJob::<u32, u32>::default();
        job.begin(|_, results, _| {
            results.lock().unwrap().push(1);
            Ok(1)
        });
        assert_eq!(wait_ready(&mut job), Some(Ok(1)));
        job.begin(|_, results, _| {
            results.lock().unwrap().push(2);
            Ok(2)
        });
        assert_eq!(wait_ready(&mut job), Some(Ok(2)));
        assert_eq!(*job.results().lock().unwrap(), vec![2]);
    }
}
