#[path = "fixtures/02_memento.rs"]
mod after_memento;
#[path = "fixtures/01_direct.rs"]
mod before_memento;
use memento::Editor;

#[test]
fn memento_restores_opaque_snapshot_without_aliasing_current_text() {
    let mut editor = Editor::new("draft");
    let snapshot = editor.snapshot();
    editor.replace("published");
    editor.restore(snapshot);
    assert_eq!(editor.text(), "draft");
    for edits in [vec![], vec!["a"], vec!["a", "", "b"]] {
        assert_eq!(
            before_memento::undo_last(&edits),
            after_memento::undo_last(&edits)
        );
    }
    assert_eq!(after_memento::undo_last(&["a", "b"]), "a");
}
