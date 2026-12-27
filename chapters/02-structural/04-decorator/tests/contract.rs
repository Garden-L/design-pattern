#[path = "fixtures/02_decorator.rs"]
mod after_decorator;
#[path = "fixtures/01_direct.rs"]
mod before_decorator;
use decorator::Service;
use std::cell::RefCell;
use std::rc::Rc;

type DecoratorExample = fn(&str) -> (Result<String, decorator::ServiceError>, Vec<String>);

struct RecordingService(Rc<RefCell<Vec<String>>>);

impl Service for RecordingService {
    fn execute(&self, input: &str) -> Result<String, decorator::ServiceError> {
        self.0.borrow_mut().push(format!("service:{input}"));
        if input.is_empty() {
            Err(decorator::ServiceError::EmptyInput)
        } else {
            Ok(input.to_uppercase())
        }
    }
}

#[test]
fn decorator_logs_in_order_and_preserves_failure() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let logger = decorator::Logger::new(RecordingService(events.clone()), events.clone());
    assert_eq!(logger.execute("hi"), Ok("HI".into()));
    assert_eq!(logger.execute(""), Err(decorator::ServiceError::EmptyInput));
    assert_eq!(
        *events.borrow(),
        [
            "before:hi",
            "service:hi",
            "after:ok",
            "before:",
            "service:",
            "after:error"
        ]
    );
    let examples: [DecoratorExample; 2] = [before_decorator::execute, after_decorator::execute];
    for execute in examples {
        assert_eq!(
            execute("hi"),
            (
                Ok("HI".into()),
                vec!["before:hi".to_string(), "after:ok".to_string()]
            )
        );
        assert_eq!(
            execute(""),
            (
                Err(decorator::ServiceError::EmptyInput),
                vec!["before:".to_string(), "after:error".to_string()]
            )
        );
    }
}
