//! 강의용 실무 예제: 썸네일 생성. 작업이 많아도 동시에 3개만 처리한다.
//! 실행: cargo run -p work-queue --example work-queue-example
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn main() {
    let (jobs, queue) = mpsc::sync_channel::<u32>(4); // 가득 차면 제출자가 기다린다.
    let (done, results) = mpsc::channel();
    let queue = Arc::new(Mutex::new(queue));

    let workers: Vec<_> = (1..=3)
        .map(|worker| {
            let (queue, done) = (Arc::clone(&queue), done.clone());
            thread::spawn(move || loop {
                // 꺼낼 때만 잠근다. 처리하는 동안에는 lock을 놓는다.
                let job = queue.lock().expect("queue lock").recv();
                let Ok(image) = job else { break };
                let outcome = if image % 7 == 0 {
                    Err("손상된 파일")
                } else {
                    Ok(image * 10)
                };
                done.send((image, worker, outcome))
                    .expect("collector alive");
            })
        })
        .collect();
    drop(done);

    for image in 1..=10 {
        jobs.send(image).expect("workers alive");
    }
    drop(jobs); // 1. 큐 닫기
    for worker in workers {
        worker.join().expect("worker"); // 2. 남은 일을 끝낼 때까지 기다리기
    }

    let mut all: Vec<_> = results.iter().collect();
    all.sort_by_key(|(image, ..)| *image);
    for (image, worker, outcome) in &all {
        println!("이미지 {image:>2} (worker {worker}): {outcome:?}");
    }
    assert_eq!(all.len(), 10);
}
