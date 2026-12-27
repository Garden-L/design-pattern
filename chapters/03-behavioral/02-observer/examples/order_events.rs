//! 강의용 실무 예제: 주문 완료를 여러 시스템에 알린다. 발행자는 구독자를 모른다.
//! 실행: cargo run -p observer --example observer-example
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone)]
struct OrderPaid {
    id: u32,
    amount: u32,
}

#[derive(Default)]
struct Publisher {
    subscribers: Vec<mpsc::Sender<OrderPaid>>,
}
impl Publisher {
    fn subscribe(&mut self) -> mpsc::Receiver<OrderPaid> {
        let (sender, receiver) = mpsc::channel();
        self.subscribers.push(sender);
        receiver
    }
    /// 끊어진 구독자는 발행할 때 정리한다.
    fn publish(&mut self, event: &OrderPaid) {
        self.subscribers
            .retain(|subscriber| subscriber.send(event.clone()).is_ok());
    }
}

fn main() {
    let mut publisher = Publisher::default();
    let email = publisher.subscribe();
    let ledger = publisher.subscribe();
    let gone = publisher.subscribe();
    drop(gone); // 해지

    let email = thread::spawn(move || {
        for event in email {
            println!("메일: 주문 {} 영수증 발송", event.id);
        }
    });
    let ledger = thread::spawn(move || ledger.into_iter().map(|event| event.amount).sum::<u32>());

    for (id, amount) in [(1, 12_000), (2, 30_000)] {
        publisher.publish(&OrderPaid { id, amount });
    }
    println!("남은 구독자 {}명", publisher.subscribers.len());
    drop(publisher); // 채널이 닫혀 구독 스레드가 끝난다.

    email.join().expect("email");
    let total = ledger.join().expect("ledger");
    println!("장부 합계 {total}원");
    assert_eq!(total, 42_000);
}
