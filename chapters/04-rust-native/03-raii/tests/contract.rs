#[path = "fixtures/02_raii.rs"]
mod after_raii;
#[path = "fixtures/01_direct.rs"]
mod before_raii;

#[test]
fn raii_releases_on_return_and_unwind() {
    let tracker = raii::Tracker::new();
    assert_eq!(tracker.active(), 0);
    {
        let _guard = tracker.enter();
        assert_eq!(tracker.active(), 1);
    }
    assert_eq!(tracker.active(), 0);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = tracker.enter();
        panic!("unwind");
    }));
    assert_eq!(tracker.active(), 0);
    for run in [before_raii::run, after_raii::run] {
        assert_eq!(run(false), (1, 0));
        assert_eq!(run(true), (1, 0));
    }
}
