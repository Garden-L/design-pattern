#[path = "fixtures/02_flyweight.rs"]
mod after_flyweight;
#[path = "fixtures/01_direct.rs"]
mod before_flyweight;
use flyweight::StylePool;

#[test]
fn flyweight_shares_intrinsic_style_but_not_position() {
    let mut pool = StylePool::default();
    let a = pool.glyph("red", 1);
    let b = pool.glyph("red", 2);
    let c = pool.glyph("blue", 1);
    assert!(std::rc::Rc::ptr_eq(&a.style, &b.style));
    assert!(!std::rc::Rc::ptr_eq(&a.style, &c.style));
    assert_eq!(a.render(), "red@1");
    assert_eq!(b.render(), "red@2");
    for items in [vec![], vec![("red", 1), ("red", 2), ("blue", 1)]] {
        assert_eq!(
            before_flyweight::render(&items),
            after_flyweight::render(&items)
        );
    }
}
