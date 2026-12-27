//! 강의용 실무 예제: 경비 결재. 처리할 수 있는 사람이 나올 때까지 넘긴다.
//! 실행: cargo run -p chain-of-responsibility --example chain-of-responsibility-example

struct Expense {
    amount: u32,
    category: &'static str,
}

enum Decision {
    Approved(&'static str),
    Rejected(&'static str),
    /// 내 권한이 아니므로 다음 처리자에게 넘긴다.
    Pass,
}

trait Approver {
    fn decide(&self, expense: &Expense) -> Decision;
}

struct Policy;
impl Approver for Policy {
    fn decide(&self, expense: &Expense) -> Decision {
        if expense.category == "게임" {
            Decision::Rejected("규정 위반")
        } else {
            Decision::Pass
        }
    }
}
struct Limit {
    title: &'static str,
    max: u32,
}
impl Approver for Limit {
    fn decide(&self, expense: &Expense) -> Decision {
        if expense.amount <= self.max {
            Decision::Approved(self.title)
        } else {
            Decision::Pass
        }
    }
}

fn review(chain: &[Box<dyn Approver>], expense: &Expense) -> Result<&'static str, &'static str> {
    for approver in chain {
        match approver.decide(expense) {
            Decision::Approved(by) => return Ok(by),
            Decision::Rejected(why) => return Err(why),
            Decision::Pass => {}
        }
    }
    Err("결재할 수 있는 사람이 없음")
}

fn main() {
    // 순서가 곧 정책이다. 규정 검사를 맨 앞에 둔다.
    let chain: Vec<Box<dyn Approver>> = vec![
        Box::new(Policy),
        Box::new(Limit {
            title: "팀장",
            max: 100_000,
        }),
        Box::new(Limit {
            title: "본부장",
            max: 1_000_000,
        }),
    ];
    for (amount, category) in [
        (30_000, "식비"),
        (500_000, "장비"),
        (10_000, "게임"),
        (5_000_000, "장비"),
    ] {
        let expense = Expense { amount, category };
        println!("{category} {amount}원: {:?}", review(&chain, &expense));
    }
    assert_eq!(
        review(
            &chain,
            &Expense {
                amount: 1,
                category: "게임"
            }
        ),
        Err("규정 위반")
    );
}
