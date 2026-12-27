//! 강의용 실무 예제: 모양이 다른 두 결제사 API를 하나의 계약으로 맞춘다.
//! 실행: cargo run -p adapter --example adapter-example

/// 수정할 수 없는 외부 SDK 1: 원 단위 정수, 숫자 오류 코드
mod alpha_sdk {
    pub fn pay(won: i64) -> Result<String, i32> {
        match won {
            w if w > 1_000_000 => Err(51),
            w => Ok(format!("A-{w}")),
        }
    }
}
/// 수정할 수 없는 외부 SDK 2: 문자열 금액, 문자열 상태
mod beta_sdk {
    pub struct Response {
        pub status: &'static str,
        pub id: u32,
    }
    pub fn request(amount: &str) -> Response {
        let status = if amount == "0" { "BAD_AMOUNT" } else { "OK" };
        Response { status, id: 7 }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum PaymentError {
    InvalidAmount,
    LimitExceeded,
    /// 모르는 오류는 버리지 않고 원문을 남긴다.
    Unknown(String),
}

/// 우리 도메인의 계약
trait PaymentGateway {
    fn charge(&self, won: u64) -> Result<String, PaymentError>;
}

struct Alpha;
impl PaymentGateway for Alpha {
    fn charge(&self, won: u64) -> Result<String, PaymentError> {
        let won = i64::try_from(won).map_err(|_| PaymentError::InvalidAmount)?;
        alpha_sdk::pay(won).map_err(|code| match code {
            51 => PaymentError::LimitExceeded,
            other => PaymentError::Unknown(other.to_string()),
        })
    }
}

struct Beta;
impl PaymentGateway for Beta {
    fn charge(&self, won: u64) -> Result<String, PaymentError> {
        let response = beta_sdk::request(&won.to_string());
        match response.status {
            "OK" => Ok(format!("B-{}", response.id)),
            "BAD_AMOUNT" => Err(PaymentError::InvalidAmount),
            other => Err(PaymentError::Unknown(other.into())),
        }
    }
}

/// 주문 로직은 어느 결제사인지 모른다.
fn checkout(gateway: &dyn PaymentGateway, won: u64) -> String {
    match gateway.charge(won) {
        Ok(receipt) => format!("{won}원 승인 {receipt}"),
        Err(error) => format!("{won}원 실패 {error:?}"),
    }
}

fn main() {
    for gateway in [&Alpha as &dyn PaymentGateway, &Beta] {
        for won in [0, 30_000, 2_000_000] {
            println!("{}", checkout(gateway, won));
        }
    }
    assert_eq!(Alpha.charge(2_000_000), Err(PaymentError::LimitExceeded));
}
