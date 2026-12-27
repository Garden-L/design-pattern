#[path = "fixtures/02_function_composition.rs"]
mod after_composition;
#[path = "fixtures/01_direct.rs"]
mod before_composition;
use function_composition::compose;
use function_composition::normalize;
use function_composition::positive;
use function_composition::InputError;

#[test]
fn composition_preserves_typed_errors_and_short_circuits() {
    for (text, expected) in [
        (" 12 ", Ok(12)),
        ("", Err(InputError::Invalid)),
        ("x", Err(InputError::Invalid)),
        ("0", Err(InputError::NonPositive)),
    ] {
        assert_eq!(before_composition::parse(text), expected);
        assert_eq!(after_composition::parse(text), expected);
    }
    let called = std::cell::Cell::new(false);
    let pipeline = compose(normalize, |n| {
        called.set(true);
        positive(n)
    });
    assert_eq!(pipeline("bad"), Err(InputError::Invalid));
    assert!(!called.get());
    assert_eq!(pipeline("1"), Ok(1));
    assert!(called.get());
}
