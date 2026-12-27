//! 강의용 실무 예제: 계좌 잔액을 한 스레드만 소유한다. 확인과 출금이 끼어들기 없이 일어난다.
//! 실행: cargo run -p actor --example actor-example
use std::sync::mpsc;
use std::thread;

enum Command {
    Withdraw {
        amount: u64,
        reply: mpsc::Sender<Result<u64, &'static str>>,
    },
}

fn spawn_account(mut balance: u64) -> (mpsc::SyncSender<Command>, thread::JoinHandle<u64>) {
    let (sender, inbox) = mpsc::sync_channel(8);
    let worker = thread::spawn(move || {
        for Command::Withdraw { amount, reply } in inbox {
            let result = match balance.checked_sub(amount) {
                Some(left) => {
                    balance = left;
                    Ok(left)
                }
                None => Err("잔액 부족"),
            };
            let _ = reply.send(result); // 요청자가 사라졌어도 계속 처리한다.
        }
        balance
    });
    (sender, worker)
}

fn main() {
    let (account, worker) = spawn_account(10_000);
    let approved = thread::scope(|scope| {
        let requests: Vec<_> = (0..5)
            .map(|_| {
                let account = account.clone();
                scope.spawn(move || {
                    let (reply, response) = mpsc::channel();
                    account
                        .send(Command::Withdraw {
                            amount: 3_000,
                            reply,
                        })
                        .expect("actor alive");
                    response.recv().expect("actor replies").is_ok()
                })
            })
            .collect();
        requests
            .into_iter()
            .map(|request| request.join().expect("request"))
            .filter(|ok| *ok)
            .count()
    });
    drop(account); // 마지막 sender가 사라지면 actor가 끝난다.
    let left = worker.join().expect("actor");
    println!("승인 {approved}건, 거절 {}건, 잔액 {left}원", 5 - approved);
    assert_eq!((approved, left), (3, 1_000));
}
