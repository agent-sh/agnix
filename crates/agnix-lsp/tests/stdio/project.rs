//! Project-level findings (XP-004 and the like) on files the editor has open.

use crate::client::{Editor, file_uri, workspace};
use std::path::Path;
use tower_lsp::lsp_types::Url;

fn file_path(uri: &str) -> String {
    let path = Url::parse(uri).unwrap().to_file_path().unwrap();
    path.to_str().unwrap().to_string()
}

const ROOT_FILE: &str = "# Root\n\nRun `npm install`.\n\n<unclosed>\n";

/// A project whose two AGENTS.md files disagree about the package manager
/// (XP-004, a project-level finding). The outer one also has an unclosed tag
/// (XML-001, a finding of the file itself).
fn write_conflicting_project(root: &Path) {
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("AGENTS.md"), ROOT_FILE).unwrap();
    std::fs::write(
        root.join("sub/AGENTS.md"),
        "# Nested\n\nRun `yarn install`.\n",
    )
    .unwrap();
}

/// Open the outer AGENTS.md of the workspace at `root_uri` and save it, then
/// check that the editor gets both kinds of finding for the document it
/// opened.
fn assert_open_file_shows_both_kinds(root_uri: &str) {
    let uri = format!("{root_uri}/AGENTS.md");
    let mut editor = Editor::start(root_uri);
    editor.open(&uri, ROOT_FILE);
    editor.save(&uri);
    let both = editor.wait_until(&uri, |shown| shown.has("XP-004") && shown.has("XML-001"));
    assert!(
        both,
        "{uri} shows {:?}, and XP-004 is shown on {:?}",
        editor.shown(&uri).rules(),
        editor.uris_showing("XP-004")
    );
    // Each file is listed once, below the folder the editor has open.
    let root = file_path(root_uri);
    let once = editor.wait_for(|editor| {
        let mut paths = editor.uris_showing("XP-004");
        paths.iter_mut().for_each(|uri| *uri = file_path(uri));
        let below_root = paths.iter().all(|path| path.starts_with(&root));
        paths.sort();
        let count = paths.len();
        paths.dedup();
        count > 0 && paths.len() == count && below_root
    });
    assert!(
        once,
        "XP-004 is shown on {:?}",
        editor.uris_showing("XP-004")
    );
}

#[test]
fn project_findings_join_the_open_file() {
    let (_dir, root) = workspace();
    write_conflicting_project(&root);
    assert_open_file_shows_both_kinds(&file_uri(&root));
}

/// VS Code escapes every character outside `A-Za-z0-9-._~/` in a URI, so a
/// folder such as `my(app)` or `@scope` reaches the server escaped.
#[test]
fn project_findings_join_a_file_opened_under_an_escaped_uri() {
    let (_dir, root) = workspace();
    let root = root.join("my(app)");
    write_conflicting_project(&root);
    let root_uri = file_uri(&root).replace('(', "%28").replace(')', "%29");
    assert_open_file_shows_both_kinds(&root_uri);
}

#[cfg(unix)]
#[test]
fn project_findings_join_a_file_opened_through_a_symlinked_folder() {
    let (_dir, root) = workspace();
    write_conflicting_project(&root.join("real"));
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
    assert_open_file_shows_both_kinds(&file_uri(&root.join("link")));
}

/// The folder the editor has open is a link, so a file listed below the
/// folder it points to is not part of the workspace the user sees.
#[cfg(unix)]
#[test]
fn project_findings_are_listed_below_the_folder_the_editor_opened() {
    let (_dir, root) = workspace();
    write_conflicting_project(&root.join("real"));
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
    let uri = file_uri(&root.join("link/AGENTS.md"));
    let mut editor = Editor::start(&file_uri(&root.join("link")));
    assert!(
        editor.wait_until(&uri, |shown| shown.has("XP-004")),
        "XP-004 is shown on {:?}",
        editor.uris_showing("XP-004")
    );
}

/// Project-level findings are listed for files nobody opened, so opening and
/// closing one must not remove them.
#[test]
fn closing_a_file_keeps_its_project_findings() {
    let (_dir, root) = workspace();
    write_conflicting_project(&root);
    let uri = file_uri(&root.join("AGENTS.md"));
    let mut editor = Editor::start(&file_uri(&root));
    assert!(editor.wait_until(&uri, |shown| shown.rules() == ["XP-004"]));

    editor.open(&uri, ROOT_FILE);
    assert!(editor.wait_until(&uri, |shown| shown.has("XP-004") && shown.has("XML-001")));

    editor.close(&uri);
    let kept = editor.wait_until(&uri, |shown| shown.rules() == ["XP-004"]);
    assert!(
        kept,
        "after closing, {uri} shows {:?}",
        editor.shown(&uri).rules()
    );
}

/// XP-004 is listed for one of the two files that disagree. It goes when the
/// other one is deleted.
#[test]
fn findings_about_a_deleted_file_go() {
    let (_dir, root) = workspace();
    write_conflicting_project(&root);
    let uri = file_uri(&root.join("AGENTS.md"));
    let mut editor = Editor::start(&file_uri(&root));
    assert!(editor.wait_until(&uri, |shown| shown.rules() == ["XP-004"]));

    let nested = root.join("sub/AGENTS.md");
    editor.open(
        &file_uri(&nested),
        &std::fs::read_to_string(&nested).unwrap(),
    );
    std::fs::remove_file(&nested).unwrap();
    editor.close(&file_uri(&nested));
    assert!(
        editor.wait_until(&uri, |shown| shown.rules().is_empty()),
        "{uri} shows {:?}",
        editor.shown(&uri).rules()
    );
}

/// A file that is gone has no findings, whether it was open or not.
#[test]
fn findings_of_a_deleted_file_go() {
    for opened in [true, false] {
        let (_dir, root) = workspace();
        write_conflicting_project(&root);
        let uri = file_uri(&root.join("AGENTS.md"));
        let mut editor = Editor::start(&file_uri(&root));
        assert!(editor.wait_until(&uri, |shown| shown.rules() == ["XP-004"]));

        if opened {
            editor.open(&uri, ROOT_FILE);
            assert!(editor.wait_until(&uri, |shown| shown.has("XP-004") && shown.has("XML-001")));
        }
        std::fs::remove_file(root.join("AGENTS.md")).unwrap();
        if opened {
            editor.close(&uri);
        } else {
            let deleted = serde_json::json!({"changes": [{"uri": uri, "type": 3}]});
            editor.notify("workspace/didChangeWatchedFiles", deleted);
        }
        assert!(
            editor.wait_until(&uri, |shown| shown.rules().is_empty()),
            "opened: {opened}, {uri} shows {:?}",
            editor.shown(&uri).rules()
        );
    }
}
