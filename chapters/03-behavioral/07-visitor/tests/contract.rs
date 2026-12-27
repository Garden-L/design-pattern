#[path = "fixtures/02_visitor.rs"]
mod after_visitor;
#[path = "fixtures/01_direct.rs"]
mod before_visitor;

#[test]
fn visitor_covers_every_element() {
    use visitor::{Element, Summary};
    let elements = [
        Element::Text("hi".into()),
        Element::Number(7),
        Element::Text("!".into()),
    ];
    let mut summary = Summary::default();
    for element in &elements {
        element.accept(&mut summary);
    }
    assert_eq!(summary.finish(), "hi7!");
    for render in [before_visitor::render, after_visitor::render] {
        assert_eq!(render(&elements), "hi7!");
        assert_eq!(render(&[]), "");
        assert_eq!(
            render(&[
                Element::Text(String::new()),
                Element::Number(-12),
                Element::Number(0)
            ]),
            "-120"
        );
    }
}

#[test]
fn visitor_supports_a_second_operation_without_changing_elements() {
    use visitor::{Element, Visitor};
    #[derive(Default)]
    struct Counts {
        text: usize,
        number: usize,
    }
    impl Visitor for Counts {
        fn visit_text(&mut self, _: &str) {
            self.text += 1;
        }
        fn visit_number(&mut self, _: i32) {
            self.number += 1;
        }
    }
    let elements = [
        Element::Number(0),
        Element::Text("hi".into()),
        Element::Number(-1),
    ];
    let mut counts = Counts::default();
    for element in &elements {
        element.accept(&mut counts);
    }
    assert_eq!((counts.text, counts.number), (1, 2));
}
