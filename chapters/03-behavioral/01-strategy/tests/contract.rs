#[path = "fixtures/02_strategy.rs"]
mod after_strategy;
#[path = "fixtures/01_direct.rs"]
mod before_strategy;

#[test]
fn strategy_substitution_preserves_prices() {
    use strategy::{Order, PricingStrategy};
    let order = Order { subtotal: 105 };
    assert_eq!(strategy::Regular.price(&order), 105);
    assert_eq!(strategy::TenPercentOff.price(&order), 95);
    assert_eq!(strategy::price_with(&strategy::TenPercentOff, &order), 95);
    let selected: &dyn PricingStrategy = &strategy::TenPercentOff;
    assert_eq!(selected.price(&order), 95);
    assert_eq!(strategy::price_with(selected, &order), 95);
    // A caller-defined strategy requires no change to Order or price_with.
    struct HalfPrice;
    impl PricingStrategy for HalfPrice {
        fn price(&self, order: &Order) -> strategy::Money {
            order.subtotal / 2
        }
    }
    assert_eq!(strategy::price_with(&HalfPrice, &order), 52);
    for quote in [before_strategy::quote, after_strategy::quote] {
        assert_eq!(quote(105, false), 105);
        assert_eq!(quote(105, true), 95);
        assert_eq!(quote(0, true), 0);
        assert_eq!(quote(i64::MAX, true), 8_301_034_833_169_298_227);
        assert_eq!(quote(-105, true), -95);
    }
}
