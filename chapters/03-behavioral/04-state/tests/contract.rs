#[path = "fixtures/02_state.rs"]
mod after_state;
#[path = "fixtures/01_direct.rs"]
mod before_state;

#[test]
fn state_accepts_only_valid_transitions() {
    use state::{OrderState, TransitionError};
    assert_eq!(
        OrderState::Draft.ship(),
        Err(TransitionError::InvalidTransition)
    );
    assert_eq!(OrderState::Draft.place(), Ok(OrderState::Placed));
    assert_eq!(
        OrderState::Placed.place(),
        Err(TransitionError::InvalidTransition)
    );
    assert_eq!(OrderState::Placed.ship(), Ok(OrderState::Shipped));
    assert_eq!(
        OrderState::Shipped.ship(),
        Err(TransitionError::InvalidTransition)
    );
    for run in [before_state::run, after_state::run] {
        assert_eq!(
            run(&[state::Action::Place, state::Action::Ship]),
            Ok(OrderState::Shipped)
        );
        assert_eq!(
            run(&[state::Action::Ship]),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(run(&[]), Ok(OrderState::Draft));
        assert_eq!(run(&[state::Action::Place]), Ok(OrderState::Placed));
        assert_eq!(
            run(&[state::Action::Place, state::Action::Place]),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(
            run(&[
                state::Action::Place,
                state::Action::Ship,
                state::Action::Place
            ]),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(
            run(&[
                state::Action::Place,
                state::Action::Ship,
                state::Action::Ship
            ]),
            Err(TransitionError::InvalidTransition)
        );
    }
}
