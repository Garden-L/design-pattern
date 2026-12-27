//! 강의용 실무 예제: 배송비 정책을 설정에 따라 바꾼다.
//! 실행: cargo run -p strategy --example strategy-example

struct Order {
    total: u32,
    weight_kg: u32,
}

trait ShippingPolicy {
    fn fee(&self, order: &Order) -> u32;
}

struct Flat(u32);
impl ShippingPolicy for Flat {
    fn fee(&self, _: &Order) -> u32 {
        self.0
    }
}
struct FreeOver {
    threshold: u32,
    otherwise: u32,
}
impl ShippingPolicy for FreeOver {
    fn fee(&self, order: &Order) -> u32 {
        if order.total >= self.threshold {
            0
        } else {
            self.otherwise
        }
    }
}
struct ByWeight {
    per_kg: u32,
}
impl ShippingPolicy for ByWeight {
    fn fee(&self, order: &Order) -> u32 {
        order.weight_kg * self.per_kg
    }
}

/// 설정 파일의 이름으로 정책을 고른다. 분기는 여기 한 곳뿐이다.
fn policy(name: &str) -> Option<Box<dyn ShippingPolicy>> {
    match name {
        "flat" => Some(Box::new(Flat(3_000))),
        "free" => Some(Box::new(FreeOver {
            threshold: 50_000,
            otherwise: 3_000,
        })),
        "weight" => Some(Box::new(ByWeight { per_kg: 800 })),
        _ => None,
    }
}

fn checkout(order: &Order, policy: &dyn ShippingPolicy) -> u32 {
    order.total + policy.fee(order)
}

fn main() {
    let order = Order {
        total: 60_000,
        weight_kg: 7,
    };
    for name in ["flat", "free", "weight", "drone"] {
        match policy(name) {
            Some(policy) => println!("{name:>6}: {}원", checkout(&order, policy.as_ref())),
            None => println!("{name:>6}: 알 수 없는 정책"),
        }
    }
    assert_eq!(checkout(&order, &Flat(1)), 60_001);
}
