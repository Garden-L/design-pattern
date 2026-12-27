#[path = "fixtures/02_interpreter.rs"]
mod after_interpreter;
#[path = "fixtures/01_direct.rs"]
mod before_interpreter;
use interpreter::EvalError;

#[test]
fn interpreter_handles_nested_postfix_and_reports_all_invalid_boundaries() {
    for (input, expected) in [
        ("2 3 + 4 +", Ok(9)),
        ("-2 3 +", Ok(1)),
        ("0", Ok(0)),
        ("", Err(EvalError::Syntax)),
        ("1 +", Err(EvalError::Syntax)),
        ("1 2", Err(EvalError::Syntax)),
        ("abc", Err(EvalError::Syntax)),
        ("9223372036854775807 1 +", Err(EvalError::Overflow)),
    ] {
        assert_eq!(before_interpreter::evaluate(input), expected);
        assert_eq!(after_interpreter::evaluate(input), expected);
    }
    let expression = interpreter::parse("2 3 +").unwrap();
    assert_eq!(expression.evaluate(), Ok(5));
}
