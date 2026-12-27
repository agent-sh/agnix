//! Drives the built server over stdio, as an editor does. Published
//! diagnostics are visible here, which the backend unit tests cannot see.

mod client;
mod columns;
mod fixes;
mod lifecycle;
mod project;
mod settings;

use client::{Editor, file_uri, workspace};
use serde_json::json;

#[test]
fn an_opened_file_shows_its_findings_and_a_change_updates_them() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));

    editor.open(&uri, "# Project\n\n<unclosed>\n");
    assert!(editor.wait_until(&uri, |shown| shown.has("XML-001")));

    editor.change(&uri, 2, "# Project\n");
    assert!(editor.wait_until(&uri, |shown| !shown.has("XML-001")));
}

/// A client may put several changes into one notification. They apply in
/// order, so with full synchronisation the last one is the document.
#[test]
fn the_last_of_several_changes_is_the_document() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, "# Project\n");
    editor.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": 2},
            "contentChanges": [{"text": "# Project\n"}, {"text": "# Project\n\n<unclosed>\n"}]
        }),
    );
    assert!(
        editor.wait_until(&uri, |shown| shown.version == Some(2)
            && shown.has("XML-001")),
        "version {:?} shows {:?}",
        editor.shown(&uri).version,
        editor.shown(&uri).rules()
    );
}
