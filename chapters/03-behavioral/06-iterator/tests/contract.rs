#[path = "fixtures/02_iterator.rs"]
mod after_iterator;
#[path = "fixtures/01_direct.rs"]
mod before_iterator;

#[test]
fn iterator_exhausts_and_handles_empty_input() {
    let numbers = [2, 4, 6];
    let mut cursor = iterator::Cursor::new(&numbers);
    assert_eq!(cursor.next(), Some(&2));
    assert_eq!(cursor.next(), Some(&4));
    assert_eq!(cursor.next(), Some(&6));
    assert_eq!(cursor.next(), None);
    assert_eq!(cursor.next(), None);
    for collect in [before_iterator::collect, after_iterator::collect] {
        assert_eq!(collect(&numbers), vec![2, 4, 6]);
        assert!(collect(&[]).is_empty());
    }
}

#[test]
fn empty_cursor_stays_exhausted_and_composes_with_adaptors() {
    let empty: [i32; 0] = [];
    let mut cursor = iterator::Cursor::new(&empty);
    assert_eq!(cursor.next(), None);
    assert_eq!(cursor.next(), None);
    let words = [String::from("one"), String::from("two")];
    assert_eq!(
        iterator::Cursor::new(&words)
            .map(String::len)
            .collect::<Vec<_>>(),
        [3, 3]
    );
}
