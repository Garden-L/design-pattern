#[path = "fixtures/02_mediator.rs"]
mod after_mediator;
#[path = "fixtures/01_direct.rs"]
mod before_mediator;
use mediator::ChatError;
use mediator::ChatRoom;

#[test]
fn mediator_routes_without_self_delivery_and_rejects_unknown_sender() {
    let mut room = ChatRoom::default();
    assert!(room.register("a"));
    assert!(!room.register("a"));
    assert!(room.register("b"));
    room.send("a", "").unwrap();
    room.send("a", "hello").unwrap();
    assert_eq!(room.inbox("a"), Some(&[][..]));
    assert_eq!(
        room.inbox("b"),
        Some(&["a: ".to_string(), "a: hello".to_string()][..])
    );
    assert_eq!(room.send("missing", "bad"), Err(ChatError::UnknownSender));
    assert_eq!(room.inbox("missing"), None);
    assert_eq!(room.inbox("b").unwrap().len(), 2);
    for messages in [vec![], vec!["", "hi"]] {
        assert_eq!(
            before_mediator::conversation(&messages),
            after_mediator::conversation(&messages)
        );
    }
}
