#[path = "fixtures/02_error_design.rs"]
mod after_error;
#[path = "fixtures/01_direct.rs"]
mod before_error;
use std::error::Error;

#[test]
fn app_error_preserves_parse_source_and_inputs() {
    let error = error_design::parse_count("oops").unwrap_err();
    assert!(matches!(error, error_design::AppError::Parse(_)));
    assert!(error.source().is_some());
    assert!(error
        .source()
        .unwrap()
        .to_string()
        .contains("invalid digit"));
    let io_error = error_design::AppError::from(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "missing file",
    ));
    assert_eq!(io_error.source().unwrap().to_string(), "missing file");
    assert!(error_design::AppError::MissingCount.source().is_none());
    for run in [before_error::run, after_error::run] {
        assert_eq!(run("42").unwrap(), 42);
        assert!(matches!(run("oops"), Err(error_design::AppError::Parse(_))));
        assert!(matches!(run(""), Err(error_design::AppError::MissingCount)));
    }
}
