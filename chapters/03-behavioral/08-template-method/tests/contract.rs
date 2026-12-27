#[path = "fixtures/02_template_method.rs"]
mod after_template;
#[path = "fixtures/01_direct.rs"]
mod before_template;
use template_method::Empty;
use template_method::Lower;
use template_method::Pipeline;
use template_method::Upper;

#[test]
fn template_preserves_validation_order_and_swaps_only_transform() {
    for s in ["", "   ", " Hi "] {
        for upper in [false, true] {
            assert_eq!(
                before_template::run(s, upper),
                after_template::run(s, upper)
            );
        }
    }
    assert_eq!(Upper.run(" Hi "), Ok("HI".into()));
    assert_eq!(Lower.run(" Hi "), Ok("hi".into()));
    assert_eq!(Upper.run(" "), Err(Empty));
}
