//! A queue in front of the local language model.
//!
//! The model answers one question at a time and [`super::generation::LlmService::generate`] refuses a second one
//! outright ("busy"). That suits a tester used by one administrator, but not a chatbot many people use at once: there
//! a question that arrives while another is being answered should wait its turn. Take a permit with [`acquire`] before
//! generating and hold it until the answer is done; permits are handed out in the order they were asked for.

use std::sync::OnceLock;
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;

/// How long a question waits for its turn unless `ASSISTANT_QUEUE_TIMEOUT_SECS` says otherwise
pub const DEFAULT_WAIT_SECS: u64 = 90;

/// The wait ran out before the model was free
#[derive(Debug, PartialEq, Eq)]
pub struct QueueTimeout;

fn queue() -> &'static std::sync::Arc<Semaphore> {
    static QUEUE: OnceLock<std::sync::Arc<Semaphore>> = OnceLock::new();
    QUEUE.get_or_init(|| std::sync::Arc::new(Semaphore::new(1)))
}

fn wait_limit() -> Duration {
    let secs = std::env::var("ASSISTANT_QUEUE_TIMEOUT_SECS").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(DEFAULT_WAIT_SECS);
    Duration::from_secs(secs)
}

/// Waits for the model. The permit frees it again when dropped
pub async fn acquire() -> Result<OwnedSemaphorePermit, QueueTimeout> {
    acquire_within(wait_limit()).await
}

/// Like [`acquire`], but calls `on_wait` first when the model is busy, so the asker can be told they are queued.
/// Taking a free turn and noticing a busy model is one step, so a question never waits without being told
pub async fn acquire_notifying(on_wait: impl FnOnce()) -> Result<OwnedSemaphorePermit, QueueTimeout> {
    if let Ok(permit) = queue().clone().try_acquire_owned() {
        return Ok(permit);
    }
    on_wait();
    acquire().await
}

async fn acquire_within(limit: Duration) -> Result<OwnedSemaphorePermit, QueueTimeout> {
    match timeout(limit, queue().clone().acquire_owned()).await {
        Ok(Ok(permit)) => Ok(permit),
        _ => Err(QueueTimeout),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    // The queue is one shared instance, so the cases run in a single test
    #[tokio::test]
    async fn questions_wait_their_turn_and_give_up_after_the_limit() {
        let told = AtomicBool::new(false);
        let first = acquire_notifying(|| told.store(true, Ordering::SeqCst)).await.expect("the model is free");
        assert!(!told.load(Ordering::SeqCst), "a free model needs no waiting notice");

        // A second question cannot get in while the first holds the turn
        assert_eq!(acquire_within(Duration::from_millis(30)).await.err(), Some(QueueTimeout));

        // It is told to wait, and gets in as soon as the first is done
        let waiting = tokio::spawn(async {
            let told = AtomicBool::new(false);
            let turn = acquire_notifying(|| told.store(true, Ordering::SeqCst)).await;
            (turn.is_ok(), told.load(Ordering::SeqCst))
        });
        tokio::time::sleep(Duration::from_millis(30)).await;
        drop(first);
        let (got_turn, was_told) = waiting.await.expect("task");
        assert!(got_turn, "the waiting question must get its turn");
        assert!(was_told, "the waiting question must be told it is queued");
    }
}
