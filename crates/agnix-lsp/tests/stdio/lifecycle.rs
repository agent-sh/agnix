//! How the server process ends.

use crate::client::{Editor, file_uri, workspace};
use std::time::Duration;

/// Long enough for a loaded machine; a server that obeys `exit` takes
/// milliseconds.
const EXIT_WAIT: Duration = Duration::from_secs(3);

#[test]
fn the_server_stops_when_the_editor_closes_the_pipe() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start(&file_uri(&root));
    editor.shut_down();
    editor.close_input();
    let status = editor.exit_status(EXIT_WAIT);
    assert!(status.is_some_and(|status| status.success()), "{status:?}");
}

/// The `exit` notification asks the server to exit its process. Editors such
/// as Neovim keep the pipe open until it does.
#[test]
fn the_server_stops_on_the_exit_notification() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start(&file_uri(&root));
    editor.shut_down();
    editor.exit();
    let status = editor.exit_status(EXIT_WAIT);
    assert!(
        status.is_some_and(|status| status.success()),
        "still running after shutdown and exit: {status:?}"
    );
}

/// Neovim 0.12 sends `shutdown` again when it quits after the client was
/// stopped. The closed pipe has to stop the server then too, or it outlives
/// the editor.
#[test]
fn the_server_stops_when_the_pipe_closes_after_a_message_past_exit() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start(&file_uri(&root));
    editor.shut_down();
    editor.exit();
    editor.shut_down_again();
    editor.close_input();
    let status = editor.exit_status(EXIT_WAIT);
    assert!(
        status.is_some_and(|status| status.success()),
        "still running after the pipe closed: {status:?}"
    );
}

/// Without `shutdown` first, the exit code is 1.
#[test]
fn exit_without_shutdown_is_a_failure() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start(&file_uri(&root));
    editor.exit();
    let status = editor.exit_status(EXIT_WAIT);
    assert_eq!(status.and_then(|status| status.code()), Some(1));
}

/// An editor that crashes closes the pipe while the server still validates.
#[test]
fn the_server_stops_when_the_pipe_closes_while_it_works() {
    let (_dir, root) = workspace();
    let mut editor = Editor::start(&file_uri(&root));
    let text = "# Project\n\n<unclosed>\n".repeat(200);
    for n in 0..40 {
        editor.open(&file_uri(&root.join(format!("d{n}/CLAUDE.md"))), &text);
    }
    editor.close_input();
    assert!(editor.exit_status(EXIT_WAIT).is_some(), "still running");
}
