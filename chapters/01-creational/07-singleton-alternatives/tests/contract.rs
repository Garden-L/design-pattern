#[path = "fixtures/02_singleton_alternatives.rs"]
mod after_singleton;
#[path = "fixtures/01_direct.rs"]
mod before_singleton;
use singleton_alternatives as singleton;
use std::sync::Arc;

#[test]
fn explicit_shared_config_gives_services_same_values() {
    let before = before_singleton::describe("course", "chapter 1");
    let config = Arc::new(singleton::Config::new("course"));
    let first = singleton::Service::new(Arc::clone(&config));
    let second = singleton::Service::new(config);
    assert_eq!(first.describe("chapter 1"), before);
    assert_eq!(second.describe("chapter 2"), "course: chapter 2");
    assert_eq!(after_singleton::describe("course", "chapter 1"), before);
}
