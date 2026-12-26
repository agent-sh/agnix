//! Editor settings and `.agnix.toml` while the server runs.

use crate::client::{Editor, file_uri, workspace};
use serde_json::json;

const UNCLOSED: &str = "# Project\n\n<unclosed>\n";

/// The VS Code extension sends only the settings the user has set, so a
/// setting the user deletes is absent from the next update.
#[test]
fn a_deleted_setting_stops_applying() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, UNCLOSED);
    assert!(editor.wait_until(&uri, |shown| shown.has("XML-001")));

    editor.configure(json!({"rules": {"disabled_rules": ["XML-001"]}}));
    assert!(editor.wait_until(&uri, |shown| !shown.has("XML-001")));

    editor.configure(json!({}));
    assert!(
        editor.wait_until(&uri, |shown| shown.has("XML-001")),
        "XML-001 stays off after the setting that disabled it is gone"
    );
}

/// Deleting a setting brings back the value from `.agnix.toml`, not the
/// built-in default.
#[test]
fn a_deleted_setting_gives_way_to_the_config_file() {
    let (_dir, root) = workspace();
    std::fs::write(
        root.join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"XML-001\"]\n",
    )
    .unwrap();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, UNCLOSED);
    assert!(editor.wait_until(&uri, |shown| !shown.has("XML-001")));

    editor.configure(json!({"rules": {"disabled_rules": []}}));
    assert!(editor.wait_until(&uri, |shown| shown.has("XML-001")));

    editor.configure(json!({}));
    assert!(
        editor.wait_until(&uri, |shown| !shown.has("XML-001")),
        "XML-001 is still shown, though .agnix.toml disables it"
    );
}
