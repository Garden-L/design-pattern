//! 강의용 실무 예제: 주문 상태. 상태마다 필요한 데이터가 다르다.
//! 실행: cargo run -p state --example state-example

#[derive(Debug, Clone, PartialEq, Eq)]
enum Order {
    Draft,
    Paid {
        receipt: u32,
    },
    Shipped {
        receipt: u32,
        tracking: &'static str,
    },
    Cancelled {
        refunded: bool,
    },
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Pay(u32),
    Ship(&'static str),
    Cancel,
}

#[derive(Debug, PartialEq, Eq)]
struct Rejected(Order);

impl Order {
    /// 모든 (상태, 사건) 조합이 여기 한 곳에 있다.
    fn on(self, event: Event) -> Result<Order, Rejected> {
        match (self, event) {
            (Order::Draft, Event::Pay(receipt)) => Ok(Order::Paid { receipt }),
            (Order::Paid { receipt }, Event::Ship(tracking)) => {
                Ok(Order::Shipped { receipt, tracking })
            }
            (Order::Draft, Event::Cancel) => Ok(Order::Cancelled { refunded: false }),
            (Order::Paid { .. }, Event::Cancel) => Ok(Order::Cancelled { refunded: true }),
            (state, _) => Err(Rejected(state)),
        }
    }
}

fn main() {
    let scenarios: [&[Event]; 3] = [
        &[Event::Pay(100), Event::Ship("KR-1")],
        &[Event::Pay(101), Event::Cancel],
        &[Event::Ship("KR-2")], // 결제 전 발송
    ];
    for events in scenarios {
        let mut order = Order::Draft;
        for &event in events {
            match order.clone().on(event) {
                Ok(next) => order = next,
                Err(Rejected(state)) => println!("거절: {state:?}에서 {event:?}"),
            }
        }
        println!("최종: {order:?}");
    }
    assert!(Order::Draft.on(Event::Ship("x")).is_err());
}
