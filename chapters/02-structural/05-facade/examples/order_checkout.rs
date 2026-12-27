//! 강의용 실무 예제: 주문 처리. 결제에 실패하면 재고 예약을 되돌려야 한다.
//! 실행: cargo run -p facade --example facade-example
use std::cell::Cell;

struct Inventory {
    stock: Cell<u32>,
}
impl Inventory {
    fn reserve(&self, quantity: u32) -> Result<(), OrderError> {
        let left = self
            .stock
            .get()
            .checked_sub(quantity)
            .ok_or(OrderError::OutOfStock)?;
        self.stock.set(left);
        Ok(())
    }
    fn release(&self, quantity: u32) {
        self.stock.set(self.stock.get() + quantity);
    }
}
struct Payment {
    limit: u32,
}
impl Payment {
    fn charge(&self, won: u32) -> Result<(), OrderError> {
        if won > self.limit {
            Err(OrderError::Declined)
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum OrderError {
    OutOfStock,
    Declined,
}

/// 호출자는 `place` 하나만 안다. 순서와 보상 처리는 여기에만 있다.
struct Checkout {
    inventory: Inventory,
    payment: Payment,
}
impl Checkout {
    fn place(&self, quantity: u32, price: u32) -> Result<u32, OrderError> {
        let total = quantity * price;
        self.inventory.reserve(quantity)?;
        if let Err(error) = self.payment.charge(total) {
            self.inventory.release(quantity); // 보상
            return Err(error);
        }
        Ok(total)
    }
}

fn main() {
    let shop = Checkout {
        inventory: Inventory {
            stock: Cell::new(5),
        },
        payment: Payment { limit: 30_000 },
    };
    for quantity in [2, 4, 3] {
        println!("{quantity}개 주문: {:?}", shop.place(quantity, 12_000));
        println!("  남은 재고 {}", shop.inventory.stock.get());
    }
    assert_eq!(shop.inventory.stock.get(), 3);
}
