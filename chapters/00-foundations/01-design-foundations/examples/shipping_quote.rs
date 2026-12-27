//! 강의용 실무 예제: 배송비 견적. 설계의 기초인 "계약·가능한 값·실패"를 분리한다.
//! 실행: cargo run -p design-foundations --example design-foundations-example

/// 가능한 값은 enum으로 닫는다.
#[derive(Debug, Clone, Copy)]
enum Region {
    Domestic,
    Overseas,
}

/// 실패는 호출자가 구분할 수 있게 나눈다.
#[derive(Debug, PartialEq, Eq)]
enum QuoteError {
    EmptyWeight,
    NotANumber,
    TooHeavy(u32),
}

/// 바뀌는 것(요금 규칙)만 계약으로 뺀다.
trait Carrier {
    fn name(&self) -> &str;
    fn fee(&self, grams: u32, region: Region) -> u32;
}

struct Post;
impl Carrier for Post {
    fn name(&self) -> &str {
        "우편"
    }
    fn fee(&self, grams: u32, region: Region) -> u32 {
        let base = match region {
            Region::Domestic => 3_000,
            Region::Overseas => 12_000,
        };
        base + grams / 1_000 * 500
    }
}

struct Courier;
impl Carrier for Courier {
    fn name(&self) -> &str {
        "특송"
    }
    fn fee(&self, grams: u32, region: Region) -> u32 {
        match region {
            Region::Domestic => 5_000 + grams / 500 * 400,
            Region::Overseas => 25_000 + grams / 500 * 900,
        }
    }
}

/// 바뀌지 않는 것(입력 검증)은 한곳에 둔다.
fn parse_grams(input: &str) -> Result<u32, QuoteError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(QuoteError::EmptyWeight);
    }
    let grams = input.parse().map_err(|_| QuoteError::NotANumber)?;
    if grams > 30_000 {
        return Err(QuoteError::TooHeavy(grams));
    }
    Ok(grams)
}

fn main() {
    // 실행 중에 고르는 목록이므로 `dyn`을 쓴다.
    let carriers: [&dyn Carrier; 2] = [&Post, &Courier];
    for input in ["1500", "", "abc", "45000"] {
        match parse_grams(input) {
            Ok(grams) => {
                for carrier in carriers {
                    for region in [Region::Domestic, Region::Overseas] {
                        let fee = carrier.fee(grams, region);
                        println!("{grams}g {region:?} {}: {fee}원", carrier.name());
                    }
                }
            }
            Err(error) => println!("{input:?} 거절: {error:?}"),
        }
    }
    assert_eq!(parse_grams("45000"), Err(QuoteError::TooHeavy(45_000)));
}
