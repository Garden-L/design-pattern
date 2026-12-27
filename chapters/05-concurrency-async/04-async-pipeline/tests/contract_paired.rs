#[path = "fixtures/02_async_pipeline.rs"]
mod after_async;
#[path = "fixtures/01_direct.rs"]
mod before_async;
use async_pipeline::AsyncPipelineError;
use concurrency_core::{Job, JobResult};
use std::future::poll_fn;
use std::future::Future;
use std::pin::Pin;
use std::task::Poll;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

fn jobs() -> Vec<Job> {
    vec![
        Job { id: 8, value: 2 },
        Job { id: 1, value: 3 },
        Job {
            id: 8,
            value: u32::MAX,
        },
    ]
}

fn expected() -> Vec<JobResult> {
    vec![
        JobResult { id: 8, value: 4 },
        JobResult { id: 1, value: 9 },
        JobResult {
            id: 8,
            value: 18_446_744_065_119_617_025,
        },
    ]
}

type AsyncRun =
    fn(
        mpsc::Receiver<Job>,
        oneshot::Receiver<()>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<JobResult>, AsyncPipelineError>> + Send>>;

#[tokio::test]
async fn async_callers_share_order_eof_and_cancellation_contracts() {
    let runs: [AsyncRun; 2] = [
        |input, cancel| Box::pin(before_async::run(input, cancel)),
        |input, cancel| Box::pin(after_async::run(input, cancel)),
    ];
    tokio::time::timeout(Duration::from_secs(5), async {
        for run in runs {
            let (sender, input) = mpsc::channel(1);
            let (_cancel, cancelled) = oneshot::channel();
            let producer = async move {
                for job in jobs() {
                    sender.send(job).await.unwrap();
                }
            };
            let (_, result) = tokio::join!(producer, run(input, cancelled));
            assert_eq!(result, Ok(expected()));

            let (sender, input) = mpsc::channel(1);
            let (_cancel, cancelled) = oneshot::channel();
            drop(sender);
            assert_eq!(run(input, cancelled).await, Ok(vec![]));

            let (sender, input) = mpsc::channel(1);
            let (cancel, cancelled) = oneshot::channel();
            let mut pipeline = run(input, cancelled);
            poll_fn(|cx| {
                assert!(pipeline.as_mut().poll(cx).is_pending());
                Poll::Ready(())
            })
            .await;
            cancel.send(()).unwrap();
            assert_eq!(pipeline.await, Err(AsyncPipelineError::Cancelled));
            sender.closed().await;

            let (sender, input) = mpsc::channel(1);
            let (cancel, cancelled) = oneshot::channel();
            sender.send(Job { id: 1, value: 2 }).await.unwrap();
            drop(sender);
            cancel.send(()).unwrap();
            assert_eq!(
                run(input, cancelled).await,
                Err(AsyncPipelineError::Cancelled)
            );

            let (sender, input) = mpsc::channel(1);
            let (cancel, cancelled) = oneshot::channel();
            drop(cancel);
            assert_eq!(
                run(input, cancelled).await,
                Err(AsyncPipelineError::Cancelled)
            );
            sender.closed().await;

            let (sender, input) = mpsc::channel(1);
            let (_cancel, cancelled) = oneshot::channel();
            let mut pipeline = run(input, cancelled);
            poll_fn(|cx| {
                assert!(pipeline.as_mut().poll(cx).is_pending());
                Poll::Ready(())
            })
            .await;
            drop(pipeline);
            sender.closed().await;
        }
    })
    .await
    .unwrap();
}
