use macros::string_pairs;
#[path = "fixtures/02_macros.rs"]
mod after_macros;
#[path = "fixtures/01_direct.rs"]
mod before_macros;

#[test]
fn macro_preserves_order_duplicates_and_evaluates_each_expression_once() {
    assert_eq!(
        before_macros::row("Ada", "Rust"),
        after_macros::row("Ada", "Rust")
    );
    assert_eq!(
        after_macros::row("", ""),
        vec![
            ("name".to_string(), "".to_string()),
            ("topic".to_string(), "".to_string())
        ]
    );
    let mut calls = 0;
    let rows = string_pairs!("x" => { calls += 1; calls }, "x" => 2,);
    assert_eq!(calls, 1);
    assert_eq!(
        rows,
        vec![
            ("x".to_string(), "1".to_string()),
            ("x".to_string(), "2".to_string())
        ]
    );
    let empty: Vec<(String, String)> = string_pairs!();
    assert!(empty.is_empty());
}
