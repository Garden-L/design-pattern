#[path = "fixtures/02_dependency_injection.rs"]
mod after_di;
#[path = "fixtures/01_direct.rs"]
mod before_di;
use dependency_injection as di;
use std::cell::RefCell;

struct RecordingSender(RefCell<Vec<String>>);

impl RecordingSender {
    fn drain(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.borrow_mut())
    }
}

impl di::NotificationSender for RecordingSender {
    fn send(&self, message: &str) {
        self.0.borrow_mut().push(format!("EMAIL: {message}"));
    }
}

#[test]
fn injection_sends_same_message_without_hard_coded_transport() {
    let before = before_di::notify("Hello");
    assert_eq!(before, vec!["EMAIL: Hello"]);
    let sender = RecordingSender(RefCell::new(Vec::new()));
    let notifier = di::Notifier::new(sender);
    notifier.notify("Hello");
    assert_eq!(*notifier.sender().0.borrow(), before);
    let sender = RecordingSender(RefCell::new(Vec::new()));
    after_di::notify(&sender, "Hello");
    assert_eq!(*sender.0.borrow(), before);
}

#[test]
fn injection_forwards_empty_messages_once_in_order_and_can_be_reused() {
    let sender = RecordingSender(RefCell::new(Vec::new()));
    let notifier = di::Notifier::new(&sender);
    for message in ["first", "", "last"] {
        notifier.notify(message);
    }
    assert_eq!(sender.drain(), ["EMAIL: first", "EMAIL: ", "EMAIL: last"]);
    notifier.notify("again");
    assert_eq!(sender.drain(), ["EMAIL: again"]);
    assert!(sender.drain().is_empty());
}
