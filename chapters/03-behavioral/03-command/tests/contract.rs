#[path = "fixtures/02_command.rs"]
mod after_command;
#[path = "fixtures/01_direct.rs"]
mod before_command;

#[test]
fn command_execute_undo_and_invalid_replay() {
    use command::Command;
    let mut context = command::Context { balance: 10 };
    let mut add = command::Add::new(4);
    assert_eq!(add.execute(&mut context), Ok(()));
    assert_eq!(context.balance, 14);
    assert_eq!(
        add.execute(&mut context),
        Err(command::CommandError::AlreadyExecuted)
    );
    assert_eq!(add.undo(&mut context), Ok(()));
    assert_eq!(context.balance, 10);
    assert_eq!(
        add.undo(&mut context),
        Err(command::CommandError::NotExecuted)
    );
    for run in [before_command::run, after_command::run] {
        assert_eq!(run(10, 4), Ok((14, 10)));
        assert_eq!(run(i32::MAX, 1), Err(command::CommandError::Overflow));
        assert_eq!(run(i32::MIN, -1), Err(command::CommandError::Overflow));
        assert_eq!(run(10, -4), Ok((6, 10)));
        assert_eq!(run(10, 0), Ok((10, 10)));
    }
}

#[test]
fn command_overflow_preserves_context_and_replay_state() {
    use command::{Add, Command, CommandError, Context};
    let mut context = Context { balance: i32::MAX };
    let mut add = Add::new(1);
    assert_eq!(add.undo(&mut context), Err(CommandError::NotExecuted));
    assert_eq!(add.execute(&mut context), Err(CommandError::Overflow));
    assert_eq!(context.balance, i32::MAX);
    assert_eq!(add.undo(&mut context), Err(CommandError::NotExecuted));
    context.balance = 0;
    assert_eq!(add.execute(&mut context), Ok(()));
    context.balance = i32::MIN;
    assert_eq!(add.undo(&mut context), Err(CommandError::Overflow));
    assert_eq!(context.balance, i32::MIN);
    assert_eq!(
        add.execute(&mut context),
        Err(CommandError::AlreadyExecuted)
    );
    context.balance = 1;
    assert_eq!(add.undo(&mut context), Ok(()));
    assert_eq!(context.balance, 0);
    assert_eq!(add.execute(&mut context), Ok(()));
    assert_eq!(context.balance, 1);
}
