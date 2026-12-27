#[path = "fixtures/02_chain_of_responsibility.rs"]
mod after_chain;
#[path = "fixtures/01_direct.rs"]
mod before_chain;
use chain_of_responsibility as chain;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn chain_short_circuits_on_immediate_event_activation() {
    use chain::{Event, EventManager, EventRequest};
    let calls = Rc::new(RefCell::new(Vec::new()));
    struct Probe(Rc<RefCell<Vec<&'static str>>>, &'static str, bool);
    impl chain::EventHandler for Probe {
        fn handle(&self, request: &EventRequest) -> chain::EventDecision {
            self.0.borrow_mut().push(self.1);
            if self.2 {
                chain::EventDecision::Activate(request.candidates[0].clone())
            } else {
                chain::EventDecision::Continue
            }
        }
    }
    let mut manager = EventManager::new();
    manager.push(Probe(calls.clone(), "first", true));
    manager.push(Probe(calls.clone(), "unreached", true));
    let event = Event {
        id: "alarm",
        priority: 100,
        urgent: true,
    };
    assert_eq!(
        manager
            .process(EventRequest::new(vec![event.clone()]))
            .activated,
        Some(event)
    );
    assert_eq!(*calls.borrow(), ["first"]);
    assert_eq!(before_chain::run(vec![], None).active, None);
    assert_eq!(after_chain::run(vec![]).active, None);
}
