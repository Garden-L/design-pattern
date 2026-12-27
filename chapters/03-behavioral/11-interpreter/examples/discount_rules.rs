//! 강의용 실무 예제: 운영자가 입력하는 할인 조건식을 해석한다.
//! 실행: cargo run -p interpreter --example interpreter-example

/// 문법: `total >= 50000 and vip` 처럼 and로 이은 조건
#[derive(Debug)]
enum Expr {
    TotalAtLeast(u32),
    Vip,
    And(Box<Expr>, Box<Expr>),
}

struct Customer {
    total: u32,
    vip: bool,
}

impl Expr {
    fn eval(&self, customer: &Customer) -> bool {
        match self {
            Expr::TotalAtLeast(min) => customer.total >= *min,
            Expr::Vip => customer.vip,
            Expr::And(left, right) => left.eval(customer) && right.eval(customer),
        }
    }
}

fn parse(input: &str) -> Result<Expr, String> {
    if input.len() > 200 {
        return Err("식이 너무 깁니다".into()); // 재귀 깊이 제한
    }
    let mut parts = input.split(" and ").map(|part| {
        match part.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["vip"] => Ok(Expr::Vip),
            ["total", ">=", number] => number
                .parse()
                .map(Expr::TotalAtLeast)
                .map_err(|_| format!("숫자가 아님: {number}")),
            _ => Err(format!("알 수 없는 조건: {part:?}")),
        }
    });
    let first = parts.next().ok_or("빈 식")??;
    parts.try_fold(first, |left, right| {
        Ok(Expr::And(Box::new(left), Box::new(right?)))
    })
}

fn main() {
    let customer = Customer {
        total: 70_000,
        vip: false,
    };
    for rule in ["total >= 50000", "total >= 50000 and vip", "drop table"] {
        match parse(rule) {
            Ok(expr) => println!("{rule:<24} -> {}  {expr:?}", expr.eval(&customer)),
            Err(error) => println!("{rule:<24} -> 오류: {error}"),
        }
    }
    assert!(parse("").is_err());
}
