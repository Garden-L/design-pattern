//! 강의용 실무 예제: 센서 데이터 수집. 종료 신호를 받으면 남은 값을 처리하고 끝낸다.
//! 실행: cargo run -p async-pipeline --example async-pipeline-example
use tokio::sync::{mpsc, oneshot};

async fn collect(mut input: mpsc::Receiver<u32>, mut stop: oneshot::Receiver<()>) -> (u32, u32) {
    let (mut count, mut sum) = (0, 0);
    loop {
        tokio::select! {
            biased;
            _ = &mut stop => break,
            value = input.recv() => match value {
                Some(value) => { count += 1; sum += value; }
                None => return (count, sum),
            }
        }
    }
    // 종료: 새 입력은 막고, 이미 받은 것은 마저 처리한다.
    input.close();
    while let Some(value) = input.recv().await {
        count += 1;
        sum += value;
    }
    (count, sum)
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let (sender, input) = mpsc::channel(8);
        let (stop_tx, stop_rx) = oneshot::channel();
        for value in [3, 4, 5] {
            sender.send(value).await.expect("receiver alive");
        }
        stop_tx.send(()).expect("collector alive"); // 데이터가 남은 채로 종료 요청

        let (count, sum) = collect(input, stop_rx).await;
        println!("처리 {count}건, 합계 {sum}");
        println!("종료 후 전송 실패: {}", sender.send(6).await.is_err());
        assert_eq!((count, sum), (3, 12));
    });
}
