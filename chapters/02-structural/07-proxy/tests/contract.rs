#[path = "fixtures/02_proxy.rs"]
mod after_proxy;
#[path = "fixtures/01_direct.rs"]
mod before_proxy;
use proxy::DocumentStore;
use std::cell::RefCell;
use std::rc::Rc;

type ProxyExample = fn(&str) -> (Result<String, proxy::StoreError>, usize);

#[test]
fn proxy_caches_success_but_not_failure() {
    let calls = Rc::new(RefCell::new(0));
    let store = proxy::MemoryStore::new(calls.clone());
    let cached = proxy::CachedProxy::new(store);
    assert_eq!(cached.fetch("guide"), Ok("Rust guide".into()));
    assert_eq!(cached.fetch("guide"), Ok("Rust guide".into()));
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(cached.fetch("missing"), Err(proxy::StoreError::NotFound));
    assert_eq!(cached.fetch("missing"), Err(proxy::StoreError::NotFound));
    assert_eq!(*calls.borrow(), 3);
    let examples: [(ProxyExample, usize); 2] = [
        (before_proxy::fetch_twice, 2),
        (after_proxy::fetch_twice, 1),
    ];
    for (fetch_twice, success_calls) in examples {
        assert_eq!(
            fetch_twice("guide"),
            (Ok("Rust guide".into()), success_calls)
        );
        assert_eq!(
            fetch_twice("missing"),
            (Err(proxy::StoreError::NotFound), 2)
        );
    }
}
