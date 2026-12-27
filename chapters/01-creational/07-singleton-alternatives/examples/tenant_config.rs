//! 강의용 실무 예제: 전역 설정 대신 설정을 만들어 건넨다. 테넌트가 둘이어도 동작한다.
//! 실행: cargo run -p singleton-alternatives --example singleton-alternatives-example
use std::sync::{Arc, OnceLock};

struct Config {
    tenant: String,
    rate_limit: u32,
}

struct RateLimiter {
    config: Arc<Config>,
    used: u32,
}
impl RateLimiter {
    fn new(config: Arc<Config>) -> Self {
        Self { config, used: 0 }
    }
    fn allow(&mut self) -> bool {
        self.used += 1;
        self.used <= self.config.rate_limit
    }
}

struct Audit {
    config: Arc<Config>,
}
impl Audit {
    fn line(&self, event: &str) -> String {
        format!("[{}] {event}", self.config.tenant)
    }
}

/// 원래 프로세스에 하나뿐인 값이라면 전역이 맞다.
fn process_id_label() -> &'static str {
    static LABEL: OnceLock<String> = OnceLock::new();
    LABEL.get_or_init(|| format!("pid-{}", std::process::id()))
}

fn main() {
    for (tenant, rate_limit) in [("무료", 1), ("유료", 3)] {
        let config = Arc::new(Config {
            tenant: tenant.into(),
            rate_limit,
        });
        let mut limiter = RateLimiter::new(Arc::clone(&config));
        let audit = Audit { config };
        for request in 1..=3 {
            let result = if limiter.allow() { "허용" } else { "차단" };
            println!("{}", audit.line(&format!("요청 {request} {result}")));
        }
    }
    println!("프로세스 전역: {}", !process_id_label().is_empty());
}
