#[path = "fixtures/02_prototype.rs"]
mod after_prototype;
#[path = "fixtures/01_direct.rs"]
mod before_prototype;

#[test]
fn prototype_clones_independent_trait_objects() {
    let before = before_prototype::copy_template("Weekly", "Draft");
    let original: Box<dyn prototype::Prototype> =
        Box::new(prototype::ReportTemplate::new("Weekly", "Draft"));
    let copy = original.clone_box();
    assert_eq!(before, copy.render());
    assert_eq!(copy.render(), "Weekly\nDraft");
    assert_eq!(after_prototype::copy_template("Weekly", "Draft"), before);
    drop(original);
    assert_eq!(copy.render(), "Weekly\nDraft");
}
