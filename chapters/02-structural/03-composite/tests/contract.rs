#[path = "fixtures/02_composite.rs"]
mod after_composite;
#[path = "fixtures/01_direct.rs"]
mod before_composite;

use composite::Node;
#[test]
fn composite_renders_nested_nodes_in_child_order() {
    let mut inner = composite::Group::new();
    inner.push(composite::Text::new("B"));
    inner.push(composite::Text::new("C"));
    let mut outer = composite::Group::new();
    outer.push(composite::Text::new("A"));
    outer.push(inner);
    assert_eq!(outer.render(), "ABC");
    assert_eq!(composite::Group::new().render(), "");
    assert_eq!(before_composite::render(), "ABC");
    assert_eq!(after_composite::render(), "ABC");
}
