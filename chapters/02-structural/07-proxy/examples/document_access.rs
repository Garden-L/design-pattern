//! 강의용 실무 예제: 문서 저장소 앞에 권한 검사와 캐시를 두는 대리자.
//! 실행: cargo run -p proxy --example proxy-example
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

trait Documents {
    fn read(&self, user: &str, id: u32) -> Result<String, AccessError>;
}

#[derive(Debug, PartialEq, Eq)]
enum AccessError {
    Forbidden,
}

#[derive(Default)]
struct Database {
    queries: Cell<u32>,
}
impl Documents for &Database {
    fn read(&self, _user: &str, id: u32) -> Result<String, AccessError> {
        self.queries.set(self.queries.get() + 1);
        Ok(format!("문서 {id} 본문"))
    }
}

/// 원본과 같은 계약이라 호출자는 바뀌지 않는다.
struct Guarded<D> {
    inner: D,
    admins: Vec<&'static str>,
    cache: RefCell<HashMap<u32, String>>,
}
impl<D: Documents> Documents for Guarded<D> {
    fn read(&self, user: &str, id: u32) -> Result<String, AccessError> {
        // 권한 검사가 캐시보다 먼저다. 순서가 바뀌면 캐시로 우회된다.
        if !self.admins.contains(&user) {
            return Err(AccessError::Forbidden);
        }
        if let Some(body) = self.cache.borrow().get(&id) {
            return Ok(body.clone());
        }
        let body = self.inner.read(user, id)?;
        self.cache.borrow_mut().insert(id, body.clone());
        Ok(body)
    }
}

fn main() {
    let database = Database::default();
    let documents = Guarded {
        inner: &database,
        admins: vec!["kim"],
        cache: RefCell::default(),
    };
    for user in ["kim", "kim", "guest"] {
        println!("{user}: {:?}", documents.read(user, 1));
    }
    println!("실제 질의 {}회", database.queries.get());
    assert_eq!(database.queries.get(), 1);
}
