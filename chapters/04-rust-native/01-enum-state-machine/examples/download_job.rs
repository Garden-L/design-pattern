//! 강의용 실무 예제: 파일 다운로드 작업. 상태마다 가진 데이터가 다르다.
//! 실행: cargo run -p enum-state-machine --example enum-state-machine-example

#[derive(Debug, Clone, PartialEq, Eq)]
enum Download {
    Queued,
    Running { received: u64, total: u64 },
    Paused { received: u64, total: u64 },
    Done { bytes: u64 },
    Failed { reason: &'static str },
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Start(u64),
    Chunk(u64),
    Pause,
    Resume,
    Drop,
}

impl Download {
    fn on(self, event: Event) -> Self {
        use Download::{Done, Failed, Paused, Queued, Running};
        match (self, event) {
            (Queued, Event::Start(total)) => Running { received: 0, total },
            (Running { received, total }, Event::Chunk(size)) => {
                let received = received + size;
                if received >= total {
                    Done { bytes: total }
                } else {
                    Running { received, total }
                }
            }
            (Running { received, total }, Event::Pause) => Paused { received, total },
            (Paused { received, total }, Event::Resume) => Running { received, total },
            (Running { .. }, Event::Drop) => Failed {
                reason: "연결 끊김",
            },
            (state, _) => state, // 의미 없는 사건은 무시한다.
        }
    }
}

fn main() {
    let events = [
        Event::Start(100),
        Event::Chunk(40),
        Event::Pause,
        Event::Chunk(40), // 일시정지 중에는 무시
        Event::Resume,
        Event::Chunk(60),
    ];
    let mut job = Download::Queued;
    for event in events {
        job = job.on(event);
        println!("{event:?} -> {job:?}");
    }
    assert_eq!(job, Download::Done { bytes: 100 });

    let lost = Download::Queued.on(Event::Start(10)).on(Event::Drop);
    println!("연결이 끊긴 작업: {lost:?}");
}
