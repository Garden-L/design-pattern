#[path = "fixtures/02_typestate.rs"]
mod after_typestate;
#[path = "fixtures/01_direct.rs"]
mod before_typestate;

#[test]
fn typestate_requires_both_fields_and_preserves_values() {
    let request: typestate::Request = typestate::RequestBuilder::new()
        .method("GET")
        .url("/health")
        .build();
    assert_eq!(
        (request.method.as_str(), request.url.as_str()),
        ("GET", "/health")
    );
    let request = typestate::RequestBuilder::new()
        .url("/health")
        .method("GET")
        .build();
    assert_eq!(request.method, "GET");
    for run in [before_typestate::run, after_typestate::run] {
        assert_eq!(
            run(Some("POST"), Some("/orders")),
            Ok(typestate::Request {
                method: "POST".into(),
                url: "/orders".into()
            })
        );
        assert_eq!(
            run(None, Some("/orders")),
            Err(typestate::BuildError::MissingMethod)
        );
        assert_eq!(
            run(Some("GET"), None),
            Err(typestate::BuildError::MissingUrl)
        );
        assert_eq!(run(None, None), Err(typestate::BuildError::MissingMethod));
    }
}
