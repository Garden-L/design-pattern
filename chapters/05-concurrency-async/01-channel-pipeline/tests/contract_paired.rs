#[path = "fixtures/02_channel_pipeline.rs"]
mod after_channel;
#[path = "fixtures/01_direct.rs"]
mod before_channel;
use channel_pipeline::PipelineError;
use concurrency_core::{Job, JobResult};

mod support;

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

#[test]
fn channel_callers_share_order_empty_and_validation_contracts() {
    support::bounded(|| {
        for run in [before_channel::run, after_channel::run] {
            for workers in [1, 4] {
                assert_eq!(run(jobs(), workers), Ok(expected()));
            }
            assert_eq!(run(vec![], 2), Ok(vec![]));
            assert_eq!(run(vec![], 0), Err(PipelineError::ZeroWorkers));
            assert_eq!(run(jobs(), 0), Err(PipelineError::ZeroWorkers));
        }
    });
}
