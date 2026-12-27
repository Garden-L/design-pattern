#[path = "fixtures/02_interior_mutability.rs"]
mod after_interior;
#[path = "fixtures/01_direct.rs"]
mod before_interior;

#[test]
fn interior_mutability_records_through_shared_reference() {
    let log = interior_mutability::AuditLog::new();
    let shared = &log;
    shared.record("created");
    shared.record("paid");
    assert_eq!(shared.entries(), vec!["created", "paid"]);
    for run in [before_interior::run, after_interior::run] {
        assert_eq!(run(&["created", "paid"]), vec!["created", "paid"]);
        assert!(run(&[]).is_empty());
    }
}
