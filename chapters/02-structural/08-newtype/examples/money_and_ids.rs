//! 강의용 실무 예제: 계좌 이체. 섞이면 사고가 나는 값을 타입으로 나눈다.
//! 실행: cargo run -p newtype --example newtype-example

#[derive(Debug, Clone, Copy)]
struct AccountId(u64);

/// 통화를 섞지 않고, 음수가 될 수 없는 금액
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Won(u64);

/// 검증을 통과한 값만 존재한다.
#[derive(Debug)]
struct Email(String);
impl Email {
    fn parse(raw: &str) -> Option<Self> {
        let (name, host) = raw.trim().split_once('@')?;
        (!name.is_empty() && host.contains('.')).then(|| Self(raw.trim().to_lowercase()))
    }
}

fn transfer(from: AccountId, to: AccountId, amount: Won, balance: Won) -> Option<Won> {
    let left = balance.0.checked_sub(amount.0)?;
    println!("계좌 {} -> {}: {}원", from.0, to.0, amount.0);
    Some(Won(left))
}

fn main() {
    let balance = Won(10_000);
    let left = transfer(AccountId(1), AccountId(2), Won(3_000), balance);
    println!("잔액: {left:?}");
    println!(
        "초과 이체: {:?}",
        transfer(AccountId(1), AccountId(2), Won(30_000), balance)
    );
    println!(
        "이메일: {:?}",
        Email::parse(" Kim@Example.com ").map(|email| email.0)
    );
    println!("잘못된 값 거절: {}", Email::parse("kim").is_none());
    // transfer(Won(1), AccountId(2), ...)  ← 컴파일되지 않는다.
    assert_eq!(left, Some(Won(7_000)));
}
