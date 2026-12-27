//! 강의용 실무 예제: 외부 API 호출에 재시도와 로깅을 조합한다. 순서가 결과를 바꾼다.
//! 실행: cargo run -p decorator --example decorator-example
use std::cell::{Cell, RefCell};

trait Api {
    fn call(&self, path: &str) -> Result<String, String>;
}

/// 처음 두 번은 실패하는 가짜 서버
#[derive(Default)]
struct Flaky {
    calls: Cell<u32>,
}
impl Api for &Flaky {
    fn call(&self, path: &str) -> Result<String, String> {
        self.calls.set(self.calls.get() + 1);
        if self.calls.get() < 3 {
            Err("503".into())
        } else {
            Ok(format!("200 {path}"))
        }
    }
}

struct Retry<A> {
    inner: A,
    attempts: u32,
}
impl<A: Api> Api for Retry<A> {
    fn call(&self, path: &str) -> Result<String, String> {
        let mut result = self.inner.call(path);
        for _ in 1..self.attempts {
            if result.is_ok() {
                break;
            }
            result = self.inner.call(path);
        }
        result
    }
}

struct Logging<'a, A> {
    inner: A,
    log: &'a RefCell<Vec<String>>,
}
impl<A: Api> Api for Logging<'_, A> {
    fn call(&self, path: &str) -> Result<String, String> {
        let result = self.inner.call(path);
        self.log.borrow_mut().push(format!("{path} -> {result:?}"));
        result
    }
}

fn main() {
    // 로깅이 바깥: 재시도 전체를 한 번 기록한다.
    let (server, log) = (Flaky::default(), RefCell::new(Vec::new()));
    let api = Logging {
        inner: Retry {
            inner: &server,
            attempts: 3,
        },
        log: &log,
    };
    println!("응답: {:?}", api.call("/users"));
    println!("로깅(바깥) {}건: {:?}", log.borrow().len(), log.borrow());

    // 로깅이 안쪽: 시도마다 기록한다.
    let (server, log) = (Flaky::default(), RefCell::new(Vec::new()));
    let api = Retry {
        inner: Logging {
            inner: &server,
            log: &log,
        },
        attempts: 3,
    };
    println!("응답: {:?}", api.call("/users"));
    println!("로깅(안쪽) {}건: {:?}", log.borrow().len(), log.borrow());
    assert_eq!(log.borrow().len(), 3);
}
