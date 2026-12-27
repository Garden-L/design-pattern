//! 강의용 실무 예제: 로그 처리 파이프라인. 읽기 → 파싱 → 집계를 동시에 진행한다.
//! 실행: cargo run -p channel-pipeline --example channel-pipeline-example
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

fn main() {
    let lines = [
        "INFO start",
        "ERROR db timeout",
        "broken",
        "INFO ok",
        "ERROR disk",
    ];
    // 용량이 작은 채널: 뒤 단계가 느리면 앞 단계가 기다린다.
    let (raw_tx, raw_rx) = mpsc::sync_channel::<&str>(2);
    let (parsed_tx, parsed_rx) = mpsc::sync_channel::<(String, String)>(2);

    let counts = thread::scope(|scope| {
        scope.spawn(move || {
            for line in lines {
                if raw_tx.send(line).is_err() {
                    break;
                }
            }
        }); // raw_tx가 drop되어 다음 단계에 끝을 알린다.
        scope.spawn(move || {
            for line in raw_rx {
                let Some((level, message)) = line.split_once(' ') else {
                    println!("건너뜀: {line:?}");
                    continue;
                };
                if parsed_tx.send((level.into(), message.into())).is_err() {
                    break;
                }
            }
        });
        let mut counts = BTreeMap::new();
        for (level, message) in parsed_rx {
            if level == "ERROR" {
                println!("경보: {message}");
            }
            *counts.entry(level).or_insert(0) += 1;
        }
        counts
    });
    println!("집계: {counts:?}");
    assert_eq!(counts.get("ERROR"), Some(&2));
}
