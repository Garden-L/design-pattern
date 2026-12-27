#[path = "fixtures/02_actor.rs"]
mod after_actor;
#[path = "fixtures/01_direct.rs"]
mod before_actor;
use actor::ActorError;

mod support;

#[test]
fn actor_callers_share_initial_state_updates_and_overflow_contracts() {
    support::bounded(|| {
        for run in [before_actor::run, after_actor::run] {
            assert_eq!(run(10, &[2, 3]), Ok(15));
            assert_eq!(run(4, &[]), Ok(4));
            assert_eq!(run(u64::MAX, &[1]), Err(ActorError::Overflow));
        }
    });
}
