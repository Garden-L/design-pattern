#[path = "fixtures/02_bridge.rs"]
mod after_bridge;
#[path = "fixtures/01_direct.rs"]
mod before_bridge;
use bridge::Brackets;
use bridge::Notice;
use bridge::Plain;

#[test]
fn bridge_varies_message_policy_and_renderer_independently() {
    for text in ["", "hello"] {
        for urgent in [false, true] {
            for brackets in [false, true] {
                assert_eq!(
                    before_bridge::render(text, urgent, brackets),
                    after_bridge::render(text, urgent, brackets)
                );
            }
        }
    }
    assert_eq!(Notice::new(Plain).render("hi", true), "! hi");
    assert_eq!(Notice::new(Brackets).render("hi", false), "[hi]");
}
