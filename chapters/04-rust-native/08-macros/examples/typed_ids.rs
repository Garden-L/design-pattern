//! 강의용 실무 예제: ID 타입과 그 구현을 여러 개 만든다. 함수로는 타입을 만들 수 없다.
//! 실행: cargo run -p macros --example macros-example

macro_rules! id_types {
    ($($name:ident => $prefix:literal),+ $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            struct $name(u64);

            impl std::fmt::Display for $name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "{}-{:05}", $prefix, self.0)
                }
            }
        )+
    };
}

id_types!(UserId => "USR", OrderId => "ORD", InvoiceId => "INV");

fn receipt(user: UserId, order: OrderId, invoice: InvoiceId) -> String {
    format!("{user} {order} {invoice}")
}

fn main() {
    let line = receipt(UserId(7), OrderId(42), InvoiceId(3));
    println!("{line}");
    // receipt(OrderId(42), UserId(7), InvoiceId(3))  ← 컴파일되지 않는다.
    assert_eq!(line, "USR-00007 ORD-00042 INV-00003");
}
