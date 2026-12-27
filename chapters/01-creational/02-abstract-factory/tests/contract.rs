#[path = "fixtures/02_abstract_factory.rs"]
mod after_factory;
#[path = "fixtures/01_direct.rs"]
mod before_factory;
use abstract_factory as family;

#[test]
fn abstract_factory_keeps_both_products_in_the_selected_family() {
    for (dark, expected) in [
        (false, ("light button".into(), "light checkbox".into())),
        (true, ("dark button".into(), "dark checkbox".into())),
    ] {
        assert_eq!(before_factory::screen(dark), expected);
        assert_eq!(after_factory::screen(dark), expected);
    }
    assert_eq!(
        family::screen(&family::Dark),
        ("dark button".into(), "dark checkbox".into())
    );
}
