#[path = "fixtures/02_extension_trait.rs"]
mod after_extension;
#[path = "fixtures/01_direct.rs"]
mod before_extension;

#[test]
fn extension_trait_matches_all_callers() {
    use extension_trait::SlugExt;
    assert_eq!("  Rust Native  ".slug(), "rust-native");
    assert_eq!("A   B".slug(), "a-b");
    assert_eq!("".slug(), "");
    for run in [before_extension::run, after_extension::run] {
        assert_eq!(run("  Rust Native  "), "rust-native");
        assert_eq!(run("A   B"), "a-b");
        assert_eq!(run(""), "");
    }
}
