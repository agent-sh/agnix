//! Drives the built server over stdio, as an editor does. Published
//! diagnostics are visible here, which the backend unit tests cannot see.

mod client;
mod lifecycle;
mod project;
mod settings;

use client::{Editor, file_uri, workspace};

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
