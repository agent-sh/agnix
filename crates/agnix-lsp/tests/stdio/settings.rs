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

/// The server starts with one configuration file, which then disables the
/// only finding. `tell` is how the editor reports the new file.
fn assert_config_file_change_applies(tell: impl Fn(&mut Editor, &str, &str)) {
    let (_dir, root) = workspace();
    let config = root.join(".agnix.toml");
    std::fs::write(&config, "[rules]\n").unwrap();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, UNCLOSED);
    assert!(editor.wait_until(&uri, |shown| shown.has("XML-001")));

    let changed = "[rules]\ndisabled_rules = [\"XML-001\"]\n";
    std::fs::write(&config, changed).unwrap();
    tell(&mut editor, &file_uri(&config), changed);
    assert!(
        editor.wait_until(&uri, |shown| !shown.has("XML-001")),
        "XML-001 is still shown after .agnix.toml disabled it"
    );
}

#[test]
fn saving_the_config_file_applies_it() {
    assert_config_file_change_applies(|editor, uri, text| {
        editor.open(uri, text);
        editor.save(uri);
    });
}

/// How an editor reports a file it does not have open.
fn report_change(editor: &mut Editor, uri: &str) {
    editor.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [{"uri": uri, "type": 2}]}),
    );
}

#[test]
fn a_watched_change_of_the_config_file_applies_it() {
    assert_config_file_change_applies(|editor, uri, _text| report_change(editor, uri));
}

/// An editor reports changes of `.agnix.toml` only when the server asks, and
/// may be asked only when it can.
#[test]
fn the_server_asks_an_editor_that_can_to_watch_the_config_file() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start_with(
        &file_uri(&root),
        json!({"workspace": {"didChangeWatchedFiles": {"dynamicRegistration": true}}}),
    );
    assert!(editor.wait_for(|editor| !editor.asked.is_empty()));
    assert_eq!(editor.asked[0]["method"], "client/registerCapability");
    let registration = &editor.asked[0]["params"]["registrations"][0];
    assert_eq!(registration["method"], "workspace/didChangeWatchedFiles");
    let watchers = registration["registerOptions"]["watchers"].to_string();
    assert!(watchers.contains("\"**/.agnix.toml\""), "{watchers}");

    let mut editor = Editor::start(&file_uri(&root));
    editor.request("workspace/executeCommand", json!({"command": "agnix.none"}));
    assert_eq!(editor.asked, Vec::<serde_json::Value>::new());
}

#[test]
fn a_config_file_that_does_not_load_keeps_the_last_one() {
    let (_dir, root) = workspace();
    let config = root.join(".agnix.toml");
    let disabled = "locale = \"es\"\n[rules]\ndisabled_rules = [\"XML-001\"]\n";
    std::fs::write(&config, disabled).unwrap();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = Editor::start(&file_uri(&root));

    std::fs::write(&config, "[rules\n").unwrap();
    report_change(&mut editor, &file_uri(&config));
    assert!(editor.wait_for(|editor| editor.told.iter().any(|text| text.contains(".agnix.toml"))));
    // In the language of the configuration that stays in use.
    assert!(editor.told[0].contains("conserva"), "{:?}", editor.told);
    editor.open(&uri, UNCLOSED);
    assert!(editor.wait_until(&uri, |shown| !shown.has("XML-001")));

    std::fs::remove_file(&config).unwrap();
    report_change(&mut editor, &file_uri(&config));
    assert!(
        editor.wait_until(&uri, |shown| shown.has("XML-001")),
        "XML-001 stays off after the file that disabled it is gone"
    );
}

/// Project-level findings are listed without any open file, so new settings
/// have to reach them then too. VS Code sends its settings right after start.
#[test]
fn settings_reach_project_findings_while_no_file_is_open() {
    let (_dir, root) = workspace();
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("AGENTS.md"), "Run `npm install`.\n").unwrap();
    std::fs::write(root.join("sub/AGENTS.md"), "Run `yarn install`.\n").unwrap();
    let uri = file_uri(&root.join("AGENTS.md"));
    let mut editor = Editor::start(&file_uri(&root));
    assert!(editor.wait_until(&uri, |shown| shown.has("XP-004")));

    editor.configure(json!({"rules": {"disabled_rules": ["XP-004"]}}));
    assert!(
        editor.wait_until(&uri, |shown| !shown.has("XP-004")),
        "XP-004 is still shown after the settings disabled it"
    );
}
