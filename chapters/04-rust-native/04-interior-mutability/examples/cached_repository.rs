//! 강의용 실무 예제: 조회 메서드는 `&self`인데 캐시와 통계는 바뀌어야 한다.
//! 실행: cargo run -p interior-mutability --example interior-mutability-example
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Default)]
struct Repository {
    cache: RefCell<HashMap<u32, String>>,
    hits: Cell<u32>,
    misses: Cell<u32>,
}

impl Repository {
    /// 호출자에게는 읽기 연산이다. 그래서 `&self`가 맞다.
    fn name(&self, id: u32) -> String {
        // 빌림을 이 블록 안에서 끝낸다. 겹치면 실행 중 panic한다.
        if let Some(name) = self.cache.borrow().get(&id) {
            self.hits.set(self.hits.get() + 1);
            return name.clone();
        }
        self.misses.set(self.misses.get() + 1);
        let name = format!("user-{id}");
        self.cache.borrow_mut().insert(id, name.clone());
        name
    }
}

fn main() {
    let repository = Repository::default();
    for id in [1, 2, 1, 1] {
        println!("{id} -> {}", repository.name(id));
    }
    println!(
        "적중 {} / 실패 {}",
        repository.hits.get(),
        repository.misses.get()
    );
    assert_eq!((repository.hits.get(), repository.misses.get()), (2, 2));
}
