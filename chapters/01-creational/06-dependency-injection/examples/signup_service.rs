//! 강의용 실무 예제: 회원 가입. 시계와 메일 발송을 주입해 테스트할 수 있게 만든다.
//! 실행: cargo run -p dependency-injection --example dependency-injection-example
use std::cell::RefCell;

trait Clock {
    fn now(&self) -> u64;
}
trait Mailer {
    fn send(&self, to: &str, body: &str) -> Result<(), String>;
}

struct SignupService<C: Clock, M: Mailer> {
    clock: C,
    mailer: M,
}

impl<C: Clock, M: Mailer> SignupService<C, M> {
    fn new(clock: C, mailer: M) -> Self {
        Self { clock, mailer }
    }

    /// 업무 규칙: 인증 링크는 1시간 뒤 만료된다.
    fn signup(&self, email: &str) -> Result<u64, String> {
        if !email.contains('@') {
            return Err("잘못된 이메일".into());
        }
        let expires_at = self.clock.now() + 3_600;
        self.mailer
            .send(email, &format!("인증 링크 만료: {expires_at}"))?;
        Ok(expires_at)
    }
}

/// 테스트 대역: 고정된 시각과 기록만 하는 메일러
struct FixedClock(u64);
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}
#[derive(Default)]
struct Outbox(RefCell<Vec<String>>);
impl Mailer for &Outbox {
    fn send(&self, to: &str, body: &str) -> Result<(), String> {
        self.0.borrow_mut().push(format!("{to} <- {body}"));
        Ok(())
    }
}
struct BrokenMailer;
impl Mailer for BrokenMailer {
    fn send(&self, _: &str, _: &str) -> Result<(), String> {
        Err("SMTP 연결 실패".into())
    }
}

fn main() {
    let outbox = Outbox::default();
    let service = SignupService::new(FixedClock(1_000), &outbox);
    println!("만료 시각: {:?}", service.signup("kim@example.com"));
    println!("거절    : {:?}", service.signup("kim"));
    println!("발송함  : {:?}", outbox.0.borrow());

    // 장애 상황도 실제 서버 없이 재현한다.
    let failing = SignupService::new(FixedClock(1_000), BrokenMailer);
    println!("장애    : {:?}", failing.signup("lee@example.com"));
    assert_eq!(outbox.0.borrow().len(), 1);
}
