#[path = "fixtures/02_builder.rs"]
mod after_builder;
#[path = "fixtures/01_direct.rs"]
mod before_builder;

#[test]
fn builder_before_and_after_render_same_report() {
    let before = before_builder::report("Quarterly", "Ready").unwrap();
    let after = builder::ReportBuilder::new()
        .title("Quarterly")
        .body("Ready")
        .build()
        .unwrap();
    assert_eq!(before, after.render());
    assert_eq!(after.render(), "Quarterly\nReady");
    assert_eq!(after_builder::report("Quarterly", "Ready"), Ok(before));
}

#[test]
fn builder_rejects_missing_and_blank_required_fields() {
    assert_eq!(
        before_builder::report("", "Ready"),
        Err(before_builder::BuildError::MissingTitle)
    );
    assert_eq!(
        builder::ReportBuilder::new().body("Ready").build(),
        Err(builder::BuildError::MissingTitle)
    );
    assert_eq!(
        before_builder::report("Quarterly", "  "),
        Err(before_builder::BuildError::MissingBody)
    );
    assert_eq!(
        builder::ReportBuilder::new()
            .title("Quarterly")
            .body("  ")
            .build(),
        Err(builder::BuildError::MissingBody)
    );
    assert_eq!(
        after_builder::report("", "Ready"),
        Err(builder::BuildError::MissingTitle)
    );
}
