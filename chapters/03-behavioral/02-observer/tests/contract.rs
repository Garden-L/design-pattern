#[path = "fixtures/02_observer.rs"]
mod after_observer;
#[path = "fixtures/01_direct.rs"]
mod before_observer;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn observer_delivers_in_registration_order_and_unsubscribes() {
    let bus = observer::EventBus::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let first = seen.clone();
    let id = bus.subscribe(move |event| first.borrow_mut().push(format!("first:{}", event.0)));
    let second = seen.clone();
    bus.subscribe(move |event| second.borrow_mut().push(format!("second:{}", event.0)));
    bus.publish(observer::Event("paid".into()));
    assert!(bus.unsubscribe(id));
    assert!(!bus.unsubscribe(id));
    bus.publish(observer::Event("shipped".into()));
    assert_eq!(
        *seen.borrow(),
        ["first:paid", "second:paid", "second:shipped"]
    );
    for run in [before_observer::run, after_observer::run] {
        assert_eq!(
            run(&["paid", "shipped"]),
            ["email:paid", "audit:paid", "email:shipped", "audit:shipped"]
        );
        assert!(run(&[]).is_empty());
    }
}

#[test]
fn observer_changes_during_delivery_apply_to_the_next_event() {
    use observer::{Event, EventBus};
    use std::cell::Cell;
    let bus = Rc::new(EventBus::new());
    let seen = Rc::new(RefCell::new(Vec::new()));
    let changed = Rc::new(Cell::new(false));
    let removed = Rc::new(Cell::new(0));
    let weak_bus = Rc::downgrade(&bus);
    let output = seen.clone();
    let removed_id = removed.clone();
    bus.subscribe(move |event| {
        output.borrow_mut().push(format!("first:{}", event.0));
        if !changed.replace(true) {
            let bus = weak_bus.upgrade().unwrap();
            assert!(bus.unsubscribe(removed_id.get()));
            let late_output = output.clone();
            bus.subscribe(move |event| late_output.borrow_mut().push(format!("late:{}", event.0)));
        }
    });
    let output = seen.clone();
    removed
        .set(bus.subscribe(move |event| output.borrow_mut().push(format!("second:{}", event.0))));
    bus.publish(Event("one".into()));
    bus.publish(Event("two".into()));
    assert_eq!(
        *seen.borrow(),
        ["first:one", "second:one", "first:two", "late:two"]
    );
    EventBus::new().publish(Event("no subscribers".into()));
}
