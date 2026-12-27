#[path = "fixtures/02_enum_state_machine.rs"]
mod after_enum;
#[path = "fixtures/01_direct.rs"]
mod before_enum;
use enum_state_machine as connection;

#[test]
fn connection_transitions_and_invalid_operations() {
    use connection::{ConnectionError, ConnectionState};
    assert_eq!(
        ConnectionState::Disconnected.send(),
        Err(ConnectionError::NotConnected)
    );
    assert_eq!(
        ConnectionState::Disconnected.connect(),
        Ok(ConnectionState::Connected)
    );
    assert_eq!(
        ConnectionState::Connected.connect(),
        Err(ConnectionError::AlreadyConnected)
    );
    assert_eq!(ConnectionState::Connected.send(), Ok(()));
    assert_eq!(
        ConnectionState::Connected.disconnect(),
        Ok(ConnectionState::Disconnected)
    );
    assert_eq!(
        ConnectionState::Disconnected.disconnect(),
        Err(ConnectionError::NotConnected)
    );
    for run in [before_enum::run, after_enum::run] {
        assert_eq!(
            run(&[
                connection::Action::Connect,
                connection::Action::Send,
                connection::Action::Disconnect
            ]),
            Ok(ConnectionState::Disconnected)
        );
        assert_eq!(
            run(&[connection::Action::Send]),
            Err(ConnectionError::NotConnected)
        );
        assert_eq!(
            run(&[connection::Action::Connect, connection::Action::Connect]),
            Err(ConnectionError::AlreadyConnected)
        );
        assert_eq!(run(&[]), Ok(ConnectionState::Disconnected));
    }
}
