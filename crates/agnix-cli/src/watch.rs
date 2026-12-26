//! Watch mode implementation for continuous validation

use colored::Colorize;
use notify_debouncer_mini::{
    DebounceEventResult, DebouncedEventBatch, new_debouncer, notify::RecursiveMode,
};
use rust_i18n::t;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

/// What one debouncer notification means for the watch loop.
#[derive(Debug, PartialEq, Eq)]
enum WatchAction {
    /// Run validation again.
    Revalidate,
    /// Nothing that validation reads has changed.
    Nothing,
}

/// Map a debouncer notification to a loop action.
///
/// `Rescan` is handled before the path filter: the watcher sends it when events
/// were missed, it carries no paths, and it applies to every watched path.
/// Notification kinds the debouncer adds later also revalidate: one extra run
/// costs little, stale output costs more.
///
/// The names of the folders above the watched one, given in `roots` as it can be
/// spelled, say nothing about a file: a project may lie in a folder named
/// `docs`.
fn action_for(roots: &[PathBuf], batch: &DebouncedEventBatch) -> WatchAction {
    let relevant = |path: &Path| {
        let mut below = roots.iter().filter_map(|root| path.strip_prefix(root).ok());
        is_relevant_file(path) || below.any(is_relevant_file)
    };
    match batch {
        DebouncedEventBatch::Events(events) => {
            if events.iter().any(|e| relevant(&e.path)) {
                WatchAction::Revalidate
            } else {
                WatchAction::Nothing
            }
        }
        // `Rescan` names no path, and so does any kind added later.
        _ => WatchAction::Revalidate,
    }
}

/// Run validation in watch mode, re-running on file changes
pub fn watch_and_validate<F>(path: &Path, mut validate_fn: F) -> anyhow::Result<()>
where
    F: FnMut() -> anyhow::Result<bool>,
{
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    // Initial validation
    println!("{}\n", t!("cli.watch_starting"));
    run_and_report(&mut validate_fn);

    // Watchers report absolute paths on some systems, below the resolved folder
    // on macOS.
    let mut roots = vec![path.to_path_buf()];
    roots.extend(path.canonicalize());

    // Set up file watcher
    let (tx, rx) = channel::<DebounceEventResult>();

    let mut debouncer = new_debouncer(Duration::from_millis(500), tx)?;
    debouncer.watcher().watch(path, RecursiveMode::Recursive)?;

    // Watch loop
    while running.load(Ordering::SeqCst) {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Ok(batch)) => {
                if action_for(&roots, &batch) == WatchAction::Revalidate {
                    clear_screen();
                    println!("{}\n", t!("cli.watch_changes_detected"));
                    run_and_report(&mut validate_fn);
                }
            }
            Ok(Err(e)) => {
                eprintln!("{}", t!("cli.watch_error", error = format!("{:?}", e)));
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Continue watching
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    println!("\n{}", t!("cli.watch_stopped"));
    Ok(())
}

/// Run validation once. A run that cannot finish, for example because the
/// config being edited does not parse, prints why. Watching goes on.
fn run_and_report(validate_fn: &mut impl FnMut() -> anyhow::Result<bool>) {
    if let Err(error) = validate_fn() {
        eprintln!("{} {}", t!("cli.error_label").red().bold(), error);
    }
}

/// Whether saving this file can change the results: the config, and every file
/// that agnix has a validator for.
fn is_relevant_file(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == ".agnix.toml")
        || agnix_core::detect_file_type(path) != agnix_core::FileType::Unknown
}

fn clear_screen() {
    // ANSI escape code to clear screen and move cursor to top
    print!("\x1B[2J\x1B[1;1H");
    let _ = std::io::Write::flush(&mut std::io::stdout());
}

#[cfg(test)]
mod tests {
    use super::{DebouncedEventBatch, WatchAction, action_for, is_relevant_file};
    use notify_debouncer_mini::{
        DebouncedEvent, DebouncedEventKind, new_debouncer, notify::RecursiveMode,
    };
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    #[test]
    fn codex_config_files_are_relevant() {
        assert!(is_relevant_file(Path::new(".codex/config.toml")));
        assert!(is_relevant_file(Path::new(".codex/config.json")));
        assert!(is_relevant_file(Path::new(".codex/config.yaml")));
        assert!(is_relevant_file(Path::new(".codex/config.yml")));
    }

    #[test]
    fn non_codex_config_files_are_not_relevant_by_name() {
        assert!(!is_relevant_file(Path::new("configs/config.yaml")));
        assert!(!is_relevant_file(Path::new("configs/config.json")));
    }

    #[test]
    fn cursor_rule_files_are_relevant() {
        for path in [
            ".cursor/rules/test.md",
            ".cursor/rules/test.MD",
            ".cursor/rules/test.mdc",
            ".cursor/rules/test.MDC",
        ] {
            assert!(is_relevant_file(Path::new(path)));
        }

        assert!(!is_relevant_file(Path::new("docs/test.md")));
    }

    fn events(paths: &[&str]) -> DebouncedEventBatch {
        DebouncedEventBatch::Events(
            paths
                .iter()
                .map(|path| DebouncedEvent::new(PathBuf::from(path), DebouncedEventKind::Any))
                .collect(),
        )
    }

    #[test]
    fn relevant_change_revalidates() {
        assert_eq!(
            action_for(&[], &events(&["skills/lint/SKILL.md"])),
            WatchAction::Revalidate
        );
        assert_eq!(
            action_for(&[], &events(&["notes.txt", ".cursor/rules/x.mdc"])),
            WatchAction::Revalidate
        );
    }

    #[test]
    fn irrelevant_or_empty_batch_does_not_revalidate() {
        assert_eq!(
            action_for(&[], &events(&["README.md", "target/debug/agnix"])),
            WatchAction::Nothing
        );
        assert_eq!(action_for(&[], &events(&[])), WatchAction::Nothing);
    }

    // A saved file that agnix validates but watch mode ignores leaves stale
    // results on the screen.
    #[test]
    fn tool_files_agnix_validates_revalidate() {
        let ignored: Vec<_> = [
            ".mcp.json",
            "mcp.json",
            ".claude/commands/deploy.md",
            ".claude/rules/style.md",
            ".claude-plugin/marketplace.json",
            ".codex/hooks.json",
            ".cursor/hooks.json",
            ".cursor/mcp.json",
            ".cursorrules",
            ".clinerules",
            ".github/hooks/audit.json",
            ".kiro/steering/product.md",
            ".opencode/commands/review.md",
            "hooks/hooks.json",
            "opencode.json",
            "notes.md",
        ]
        .into_iter()
        .inspect(|path| {
            assert_ne!(
                agnix_core::detect_file_type(Path::new(path)),
                agnix_core::FileType::Unknown,
                "agnix has a validator for {path}"
            );
        })
        .filter(|path| action_for(&[], &events(&[path])) == WatchAction::Nothing)
        .collect();
        assert!(
            ignored.is_empty(),
            "saving these files must start a new run: {ignored:?}"
        );
    }

    // The names of the folders above the watched one say nothing about a file.
    #[test]
    fn folders_above_the_watched_one_do_not_hide_a_file() {
        let roots = [PathBuf::from("/home/me/docs/project")];
        for (path, expected) in [
            ("/home/me/docs/project/notes.md", WatchAction::Revalidate),
            ("/home/me/docs/project/docs/page.md", WatchAction::Nothing),
            ("/home/me/docs/project/notes.txt", WatchAction::Nothing),
        ] {
            assert_eq!(action_for(&roots, &events(&[path])), expected, "{path}");
        }
        // The watched folder can be the one that gives a file its type.
        let commands = [PathBuf::from("/home/me/project/.claude")];
        let command = "/home/me/project/.claude/commands/deploy.md";
        assert_eq!(
            action_for(&commands, &events(&[command])),
            WatchAction::Revalidate
        );
    }

    #[test]
    fn rescan_revalidates_without_paths() {
        // The debouncer sends Rescan when events were missed. It names no
        // path, so the path filter must not apply to it.
        assert_eq!(
            action_for(&[], &DebouncedEventBatch::Rescan),
            WatchAction::Revalidate
        );
    }

    // Runs the real watcher backend of the host. A full CI run covers inotify,
    // FSEvents and ReadDirectoryChangesW.
    #[test]
    fn debouncer_reports_a_written_relevant_file() {
        // Register and compare the canonical root: macOS reports events under
        // the resolved `/private/var/...` for a temp dir under the `/var`
        // symlink, and that never equals the path tempfile returned.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let skill = root.join("SKILL.md");
        std::fs::write(&skill, "a").unwrap();

        let (tx, rx) = std::sync::mpsc::channel::<super::DebounceEventResult>();
        let mut debouncer = new_debouncer(Duration::from_millis(50), tx).unwrap();
        debouncer
            .watcher()
            .watch(&root, RecursiveMode::Recursive)
            .unwrap();
        std::fs::write(&skill, "b").unwrap();

        let deadline = Instant::now() + Duration::from_secs(15);
        let mut written = false;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(Ok(batch)) => {
                    if matches!(
                        batch,
                        DebouncedEventBatch::Events(ref events)
                            if events.iter().any(|event| event.path == skill)
                    ) {
                        written = true;
                        break;
                    }
                }
                Ok(Err(_)) => {}
                Err(_) => break,
            }
        }
        assert!(written, "no debounced event for the written file");
    }
}
