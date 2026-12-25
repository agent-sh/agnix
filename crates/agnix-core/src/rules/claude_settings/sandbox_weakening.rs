//! CC-SET-037: sandbox settings that weaken the sandbox for everyone who
//! clones the repository (code.claude.com/docs/en/sandboxing, page dated
//! 2026-10-17). Checked in the shared `.claude/settings.json` only:
//! "A repository's `.claude/settings.json` can too ... Each one weakens the
//! sandbox". The `excludedCommands` and `allowWrite` checks follow
//! code.claude.com/docs/en/settings-reference (`sandbox.excludedCommands`,
//! `sandbox.filesystem.allowWrite`, "Sandbox path prefixes") and
//! code.claude.com/docs/en/sandbox-setup, read 2026-12-25.

use crate::{
    diagnostics::Diagnostic,
    schemas::kiro_json::{JsonMember, JsonNode, LineIndex},
};
use rust_i18n::t;
use std::path::Path;

/// "Unless managed settings set them, ... A repository's `.claude/settings.json`
/// can too, unless the sandbox is admin-required. Each one weakens the
/// sandbox".
const WEAKENING_FLAGS: &[&str] = &[
    "enableWeakerNestedSandbox",
    "enableWeakerNetworkIsolation",
    "network.allowAllUnixSockets",
    "network.allowLocalBinding",
];

/// Programs that run the code they are handed. The page on
/// `excludedCommands`: "Claude can edit a script or Docker Compose file first,
/// then run it unsandboxed. Keep each pattern as narrow as the program
/// allows." An entry for one of these is broad when the wildcard can be the
/// script or the inline code: `bash *`, `python3 scripts/*`, `node --eval *`.
/// A fixed script with free arguments (`python3 tools/release.py *`) is not.
/// A version suffix is dropped before the comparison.
const INTERPRETERS: &[&str] = &[
    "ash",
    "awk",
    "bash",
    "csh",
    "dash",
    "fish",
    "gawk",
    "java",
    "ksh",
    "lua",
    "node",
    "nodejs",
    "osascript",
    "perl",
    "php",
    "powershell",
    "pwsh",
    "pypy",
    "python",
    "rscript",
    "ruby",
    "sh",
    "tclsh",
    "tcsh",
    "ts-node",
    "tsx",
    "zsh",
];

/// What the words after a tool, or after its subcommand, run.
#[derive(Clone, Copy)]
enum Runs {
    /// Code or commands wherever the wildcard stands: `make *`,
    /// `find . -exec *`, `docker run *`.
    Anything,
    /// The script or file the first argument names: `npm run *` is broad,
    /// `npm run build *` is not.
    Script,
    /// The project's own program, up to a `--`, which starts that program's
    /// arguments: `cargo run *` is broad, `cargo run --bin tool -- *` is not.
    Project,
    /// The command that follows, so the entry is judged by that command:
    /// `npx *` and `uv run python *` are broad, `npx prettier *` is not.
    Command,
}

/// Tools that run a file, a script or a container. An empty subcommand is the
/// tool itself; the others are the subcommands that run something. Any other
/// subcommand is narrower, as the page recommends with `docker compose *`.
const RUNNERS: &[(&str, &[(&str, Runs)])] = &[
    (
        "bun",
        &[
            ("exec", Runs::Anything),
            ("run", Runs::Script),
            ("x", Runs::Command),
        ],
    ),
    ("bunx", &[("", Runs::Command)]),
    ("cargo", &[("run", Runs::Project), ("script", Runs::Script)]),
    (
        "deno",
        &[
            ("eval", Runs::Anything),
            ("run", Runs::Script),
            ("task", Runs::Script),
        ],
    ),
    ("devbox", &[("run", Runs::Command)]),
    ("direnv", &[("exec", Runs::Anything)]),
    ("docker", CONTAINER_COMMANDS),
    (
        "dotnet",
        &[
            ("exec", Runs::Script),
            ("run", Runs::Project),
            ("script", Runs::Script),
        ],
    ),
    ("find", &[("", Runs::Anything)]),
    ("gmake", &[("", Runs::Anything)]),
    ("go", &[("generate", Runs::Anything), ("run", Runs::Script)]),
    ("gradle", &[("", Runs::Anything)]),
    ("gradlew", &[("", Runs::Anything)]),
    ("hatch", &[("run", Runs::Command)]),
    ("just", &[("", Runs::Anything)]),
    ("make", &[("", Runs::Anything)]),
    ("mise", &[("exec", Runs::Command), ("x", Runs::Command)]),
    ("mvn", &[("", Runs::Anything)]),
    ("mvnw", &[("", Runs::Anything)]),
    ("nerdctl", CONTAINER_COMMANDS),
    (
        "nix",
        &[
            ("develop", Runs::Anything),
            ("run", Runs::Command),
            ("shell", Runs::Anything),
        ],
    ),
    ("nix-shell", &[("", Runs::Anything)]),
    (
        "npm",
        &[
            ("exec", Runs::Command),
            ("run", Runs::Script),
            ("run-script", Runs::Script),
            ("x", Runs::Command),
        ],
    ),
    ("npx", &[("", Runs::Command)]),
    ("pdm", &[("run", Runs::Command)]),
    ("pipx", &[("run", Runs::Command)]),
    (
        "pnpm",
        &[
            ("dlx", Runs::Command),
            ("exec", Runs::Command),
            ("run", Runs::Script),
        ],
    ),
    ("pnpx", &[("", Runs::Command)]),
    ("podman", CONTAINER_COMMANDS),
    ("poetry", &[("run", Runs::Command)]),
    ("rake", &[("", Runs::Anything)]),
    ("uv", &[("run", Runs::Command)]),
    ("uvx", &[("", Runs::Command)]),
    (
        "yarn",
        &[
            ("dlx", Runs::Command),
            ("exec", Runs::Command),
            ("run", Runs::Script),
        ],
    ),
];

const CONTAINER_COMMANDS: &[(&str, Runs)] = &[("exec", Runs::Anything), ("run", Runs::Anything)];

/// Subcommands that only group others: `docker container run`, `uv tool run`.
const SUBCOMMAND_GROUPS: &[(&str, &str)] = &[
    ("docker", "container"),
    ("nerdctl", "container"),
    ("podman", "container"),
    ("uv", "tool"),
];

/// Programs that run code of the project, or read commands, without any
/// argument. "A pattern with no wildcard is an exact match", so for the other
/// tools an entry that is only the name runs nothing.
const RUN_WITHOUT_ARGUMENTS: &[&str] = &["gmake", "just", "make", "rake", "yarn"];

/// Programs that run the command that follows them, so the entry is judged by
/// that command: `env FOO=1 bash -c *` is `bash -c *`.
const WRAPPERS: &[&str] = &[
    "command", "env", "exec", "flock", "ionice", "nice", "nohup", "setsid", "stdbuf", "time",
    "timeout", "watch",
];

/// Tools that also run a file without a subcommand: `bun scripts/build.ts`.
const RUN_A_FILE_DIRECTLY: &[&str] = &["bun", "deno"];

/// The options of a program that take the next word as their value. The same
/// letter differs between programs (`nice -n 5`, but `flock -n`), so each has
/// its own list.
fn value_options(program: &str) -> &'static [&'static str] {
    match program {
        "ash" | "bash" | "csh" | "dash" | "fish" | "ksh" | "sh" | "tcsh" | "zsh" => {
            &["-o", "-O", "--init-file", "--rcfile"]
        }
        "awk" | "gawk" => &["-F", "-v"],
        "bun" => &["--cwd", "--filter", "-F"],
        "bunx" | "npx" | "pnpx" => &["-p", "--package", "--prefix", "-w", "--workspace"],
        "cargo" => &[
            "-C",
            "-F",
            "-j",
            "-p",
            "--config",
            "--features",
            "--manifest-path",
            "--package",
            "--profile",
            "--target",
            "--target-dir",
        ],
        "deno" => &["-c", "--config"],
        "docker" | "nerdctl" | "podman" => &["-c", "-H", "-l", "--config", "--context", "--host"],
        "dotnet" => &["-c", "-f", "--configuration", "--framework", "--project"],
        "env" => &["-C", "-u", "--chdir", "--unset"],
        "exec" => &["-a"],
        "flock" => &["-E", "-w", "--conflict-exit-code", "--timeout"],
        "go" => &["-C", "-tags"],
        "hatch" => &["-e", "-p", "--env", "--project"],
        "ionice" => &["-c", "-n", "--class", "--classdata"],
        "java" => &["-classpath", "-cp", "-p", "--class-path", "--module-path"],
        "lua" => &["-l"],
        "mise" => &["-C", "--cd"],
        "nice" => &["-n", "--adjustment"],
        "node" | "nodejs" | "ts-node" | "tsx" => &[
            "-C",
            "-P",
            "-r",
            "--conditions",
            "--experimental-loader",
            "--import",
            "--loader",
            "--project",
            "--require",
        ],
        "npm" => &["-C", "-p", "-w", "--package", "--prefix", "--workspace"],
        // `-w` is `--workspace-root` here and takes no value.
        "pnpm" => &["-C", "-F", "--dir", "--filter", "--package", "--prefix"],
        "yarn" => &["-p", "--cwd", "--package"],
        "osascript" => &["-l"],
        "pdm" => &["-p", "--project"],
        "perl" => &["-I"],
        "php" => &["-c", "-d"],
        "pipx" => &["--python", "--spec"],
        "poetry" => &["-C", "-P", "--directory", "--project"],
        "powershell" | "pwsh" => &["-ep", "-executionpolicy", "-wd", "-workingdirectory"],
        "python" | "pypy" => &["-W", "-X"],
        "ruby" => &["-C", "-I", "-r"],
        "stdbuf" => &["-e", "-i", "-o", "--error", "--input", "--output"],
        "time" => &["-f", "-o", "--format", "--output"],
        "timeout" => &["-k", "-s", "--kill-after", "--signal"],
        "uv" | "uvx" => &[
            "-p",
            "--directory",
            "--env-file",
            "--extra",
            "--from",
            "--group",
            "--package",
            "--project",
            "--python",
            "--with",
        ],
        "watch" => &["-n", "--interval"],
        _ => &[],
    }
}

/// Whether `option` of `program` takes the next word as its value.
fn takes_value(program: &str, option: &str) -> bool {
    let options = value_options(program);
    match program {
        "powershell" | "pwsh" => options.contains(&option.to_ascii_lowercase().as_str()),
        // `bash -euo pipefail`: joined letters, with the one that takes the
        // value last.
        "ash" | "bash" | "dash" | "ksh" | "sh" | "zsh" => {
            options.contains(&option) || (!option.starts_with("--") && option.ends_with(['o', 'O']))
        }
        _ => options.contains(&option),
    }
}

/// Whether `option` hands an interpreter its program on the command line:
/// `bash -lc`, `perl -ne`, `node --eval`.
fn is_inline_code_option(program: &str, option: &str) -> bool {
    // Short options can be joined, with the one that takes the code last.
    let short = |letters: &[char]| {
        option.strip_prefix('-').is_some_and(|flags| {
            flags.chars().all(|c| c.is_ascii_alphabetic()) && flags.ends_with(letters)
        })
    };
    match program {
        "ash" | "bash" | "csh" | "dash" | "fish" | "ksh" | "sh" | "tcsh" | "zsh" => {
            short(&['c']) || option == "--command"
        }
        "python" | "pypy" => short(&['c']),
        "node" | "nodejs" | "ts-node" | "tsx" => {
            short(&['e', 'p']) || matches!(option, "--eval" | "--print")
        }
        "perl" => short(&['e', 'E']),
        "ruby" | "lua" | "osascript" | "rscript" => short(&['e']),
        "php" => matches!(option, "-r" | "-B" | "-R" | "-E" | "--run"),
        "powershell" | "pwsh" => matches!(
            option.to_ascii_lowercase().as_str(),
            "-c" | "-command" | "-e" | "-ec" | "-encodedcommand"
        ),
        _ => false,
    }
}

/// Write targets where a written file later runs outside the sandbox. The
/// `allowWrite` entry says: "Avoid directories on `$PATH`, system
/// configuration, and shell startup files, because code written there can run
/// outside the sandbox later." The list holds those, plus the per-user files
/// that run a command the same way: login items, and the configuration of
/// ssh, git, npm and coding agents. An entry is risky when it is one of these,
/// lies inside one, or contains one.
const RISKY_WRITE_TARGETS: &[&str] = &[
    // Shell startup files.
    "~/.bashrc",
    "~/.bash_profile",
    "~/.bash_login",
    "~/.bash_logout",
    "~/.profile",
    "~/.zshrc",
    "~/.zprofile",
    "~/.zshenv",
    "~/.zlogin",
    "~/.zlogout",
    "~/.cargo/env",
    "~/.xprofile",
    "~/.config/fish",
    // Directories on `$PATH`.
    "~/bin",
    "~/.local/bin",
    "~/.cargo/bin",
    "~/go/bin",
    "~/.bun/bin",
    "~/.deno/bin",
    "~/.nvm",
    "~/.volta/bin",
    "~/.pyenv/shims",
    "~/.asdf/shims",
    "~/.npm-global/bin",
    "/home/linuxbrew/.linuxbrew/bin",
    "/home/linuxbrew/.linuxbrew/sbin",
    "/snap/bin",
    "/usr/local/bin",
    "/usr/local/sbin",
    "/usr/bin",
    "/usr/sbin",
    "/bin",
    "/sbin",
    "/opt/homebrew/bin",
    "/opt/homebrew/sbin",
    // Every user's home.
    "/home",
    "/Users",
    // System configuration.
    "/etc",
    "/Library/LaunchAgents",
    "/Library/LaunchDaemons",
    // What starts at login.
    "~/Library/LaunchAgents",
    "~/.config/systemd",
    "~/.config/autostart",
    "~/.config/environment.d",
    // Configuration that names a command to run.
    "~/.ssh",
    "~/.gitconfig",
    "~/.config/git",
    "~/.npmrc",
    "~/.gnupg",
    // Coding agents' own settings, hooks and skills.
    "~/.claude",
    "~/.claude.json",
    "~/.codex",
    "~/.cursor",
    "~/.gemini",
    "~/.kiro",
    "~/.config/opencode",
];

fn member_at<'a>(node: &'a JsonNode, dotted: &str) -> Option<&'a JsonMember> {
    let mut current = node;
    let mut found = None;
    for segment in dotted.split('.') {
        let member = current.value.get(segment)?;
        current = &member.value;
        found = Some(member);
    }
    found
}

fn string_items(member: &JsonMember) -> Vec<(&str, usize)> {
    member
        .value
        .value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_str().map(|s| (s, item.start)))
                .collect()
        })
        .unwrap_or_default()
}

/// The program an entry's first word names: without its directory, a trailing
/// wildcard, an `.exe` suffix or a version (`python3.12`, `tsx@4`), in lower
/// case.
fn program_name(word: &str) -> String {
    let word = word.trim_end_matches('*');
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    let lower = base.to_ascii_lowercase();
    let name = lower.split('@').next().unwrap_or(&lower);
    name.strip_suffix(".exe")
        .unwrap_or(name)
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-')
        .to_string()
}

fn has_wildcard(word: &str) -> bool {
    word.contains('*')
}

/// Whether `word` is `NAME=value`.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Skips leading options with their values. `None` when one of them holds a
/// wildcard, which then covers everything after it as well.
fn skip_options<'a, 'w>(program: &str, mut words: &'a [&'w str]) -> Option<&'a [&'w str]> {
    while let Some((first, rest)) = words.split_first() {
        // `+nightly` picks a cargo toolchain.
        if !first.starts_with('-') && !first.starts_with('+') {
            break;
        }
        if has_wildcard(first) {
            return None;
        }
        words = rest;
        if takes_value(program, first)
            && let Some((value, rest)) = words.split_first()
        {
            if has_wildcard(value) {
                return None;
            }
            words = rest;
        }
    }
    Some(words)
}

/// Whether an `excludedCommands` entry takes an interpreter, or a tool that
/// runs files, out of the sandbox. An entry has the syntax of a `Bash(...)`
/// permission rule: "an exact command, a prefix such as `docker *`, or a
/// wildcard pattern", where "the `:*` suffix is an equivalent way to write a
/// trailing wildcard".
fn excluded_command_is_broad(entry: &str) -> bool {
    let entry = entry.trim();
    let entry = match entry.strip_suffix(":*") {
        Some(prefix) => format!("{prefix} *"),
        None => entry.to_string(),
    };
    let words: Vec<&str> = entry.split_whitespace().collect();
    words_are_broad(&words)
}

fn words_are_broad(words: &[&str]) -> bool {
    let Some((first, rest)) = words.split_first() else {
        return false;
    };
    // `*`, `*.sh`, `/usr/bin/*`: any program, or any with that ending.
    if first
        .rsplit(['/', '\\'])
        .next()
        .is_some_and(|name| name.starts_with('*'))
    {
        return true;
    }
    if is_assignment(first) {
        return has_wildcard(first) || words_are_broad(rest);
    }
    // `./scripts/*`: Claude can create the file that the wildcard names.
    if has_wildcard(first) && first.contains('/') && !first.starts_with(['/', '~']) {
        return true;
    }
    let program = program_name(first);
    // `docker*` covers `docker` with any arguments.
    let any_arguments = first.ends_with('*');

    if WRAPPERS.contains(&program.as_str()) {
        return any_arguments || wrapped_command_is_broad(&program, rest);
    }
    if INTERPRETERS.contains(&program.as_str()) {
        return any_arguments || rest.is_empty() || interpreter_arguments_are_broad(&program, rest);
    }
    let Some((_, subcommands)) = RUNNERS.iter().find(|(name, _)| *name == program) else {
        return false;
    };
    if any_arguments {
        return true;
    }
    if rest.is_empty() {
        return RUN_WITHOUT_ARGUMENTS.contains(&program.as_str());
    }
    if let [("", runs)] = subcommands {
        return arguments_are_broad(&program, *runs, rest);
    }
    let Some(mut rest) = skip_options(&program, rest) else {
        return true;
    };
    if let Some((group, inner)) = rest.split_first()
        && SUBCOMMAND_GROUPS.contains(&(program.as_str(), *group))
    {
        let Some(inner) = skip_options(&program, inner) else {
            return true;
        };
        rest = inner;
    }
    let Some((subcommand, arguments)) = rest.split_first() else {
        return false;
    };
    if RUN_A_FILE_DIRECTLY.contains(&program.as_str())
        && has_wildcard(subcommand)
        && subcommand.contains('/')
    {
        return true;
    }
    // `docker ru*` covers `docker run`, and `docker *` every subcommand.
    if let Some((start, _)) = subcommand.split_once('*') {
        let start = start.to_ascii_lowercase();
        return start.is_empty()
            || subcommands
                .iter()
                .any(|(known, _)| known.starts_with(&start));
    }
    subcommands
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(subcommand))
        .is_some_and(|(_, runs)| arguments_are_broad(&program, *runs, arguments))
}

fn arguments_are_broad(program: &str, runs: Runs, arguments: &[&str]) -> bool {
    match runs {
        Runs::Anything => return arguments.iter().any(|word| has_wildcard(word)),
        Runs::Project => {
            return arguments
                .iter()
                .take_while(|word| **word != "--")
                .any(|word| has_wildcard(word));
        }
        Runs::Script | Runs::Command => {}
    }
    // `mise exec node@22 -- bash *`: the tools come first.
    let arguments = match arguments.iter().position(|word| *word == "--") {
        Some(end) if program == "mise" => &arguments[end..],
        _ => arguments,
    };
    let Some(rest) = skip_options(program, arguments) else {
        return true;
    };
    match (runs, rest.first()) {
        (_, None) => false,
        (Runs::Command, Some(_)) => words_are_broad(rest),
        (_, Some(script)) => has_wildcard(script),
    }
}

/// An interpreter's arguments are broad when the wildcard can be its script,
/// an option before it, or inline code.
fn interpreter_arguments_are_broad(program: &str, mut words: &[&str]) -> bool {
    while let Some((first, rest)) = words.split_first() {
        if has_wildcard(first) {
            return true;
        }
        if !first.starts_with('-') {
            return false;
        }
        if is_inline_code_option(program, first) {
            return rest.iter().any(|word| has_wildcard(word));
        }
        words = match rest.split_first() {
            Some((value, after)) if takes_value(program, first) && !has_wildcard(value) => after,
            _ => rest,
        };
    }
    false
}

/// Judges a wrapper by the command after its options, `NAME=value` settings,
/// and the duration or lock file it takes. The wrapper alone runs nothing.
fn wrapped_command_is_broad(wrapper: &str, words: &[&str]) -> bool {
    let Some(rest) = skip_options(wrapper, words) else {
        return true;
    };
    let rest = match rest.split_first() {
        Some((operand, after)) if matches!(wrapper, "timeout" | "flock") => {
            if has_wildcard(operand) {
                return true;
            }
            after
        }
        _ => rest,
    };
    match skip_options(wrapper, rest) {
        Some(command) => words_are_broad(command),
        None => true,
    }
}

/// An `allowWrite` entry as the path it grants: "`~/.aws` and `~/.aws/` match
/// the same directory", a trailing `/**` "covers the same directory", "the
/// `//path` prefix for absolute paths also works", and a home directory
/// written out is `~`.
/// The result is in lower case, as macOS does not tell `~/.SSH` from `~/.ssh`.
fn normalized_write_target(entry: &str) -> String {
    let entry = entry.trim().to_ascii_lowercase();
    let absolute = entry.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in entry.split('/') {
        match part {
            "" | "." => {}
            ".." if parts
                .last()
                .is_some_and(|last| !matches!(*last, ".." | "~")) =>
            {
                parts.pop();
            }
            ".." if absolute => {}
            _ => parts.push(part),
        }
    }
    while matches!(parts.last(), Some(&("*" | "**"))) {
        parts.pop();
    }
    match (absolute, parts.as_slice()) {
        (true, ["root", inside @ ..]) => home_path(inside),
        // Two directories beside the homes that are no user's own.
        (true, ["home" | "users", user, inside @ ..])
            if !matches!(*user, "shared" | "linuxbrew") =>
        {
            home_path(inside)
        }
        (true, _) => format!("/{}", parts.join("/")),
        // An entry that is only wildcards or dots is the project itself.
        (false, []) => ".".to_string(),
        (false, _) => parts.join("/"),
    }
}

fn home_path(inside: &[&str]) -> String {
    std::iter::once("~")
        .chain(inside.iter().copied())
        .collect::<Vec<_>>()
        .join("/")
}

fn risky_write_target(entry: &str) -> bool {
    let path = normalized_write_target(entry);
    // ssh appends the keys of new hosts here; the file runs nothing.
    if path == "~/.ssh/known_hosts" {
        return false;
    }
    // `~/..` holds every home.
    if path == "~" || path == "/" || path == "~/.." {
        return true;
    }
    let inside = |outer: &str, inner: &str| {
        inner
            .strip_prefix(outer)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    // `~/.z*` covers every name that starts like it. An entry without `/` or
    // `~` in front is inside the project.
    let covers_name = path
        .split_once('*')
        .map(|(literal, _)| literal)
        .filter(|literal| literal.starts_with(['/', '~']));
    RISKY_WRITE_TARGETS.iter().any(|target| {
        let target = target.to_ascii_lowercase();
        let target = target.as_str();
        covers_name.is_some_and(|literal| target.starts_with(literal))
            || inside(&path, target)
            // The homes are risky as a whole; what lies in them is judged above.
            || (!matches!(target, "/home" | "/users") && inside(target, &path))
    })
}

pub(super) fn check_sandbox_weakening(
    path: &Path,
    content: &str,
    root: &JsonNode,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(sandbox) = root.value.get("sandbox") else {
        return;
    };
    let sandbox = &sandbox.value;
    let lines = LineIndex::new(content);
    let mut push = |offset: usize, message: String, suggestion: String| {
        let (line, column) = lines.line_col(offset);
        diagnostics.push(
            Diagnostic::warning(path.to_path_buf(), line, column, "CC-SET-037", message)
                .with_suggestion(suggestion),
        );
    };

    for flag in WEAKENING_FLAGS {
        if let Some(member) = member_at(sandbox, flag)
            && member.value.value.as_bool() == Some(true)
        {
            push(
                member.key_start,
                t!("rules.cc_set_037.flag_message", key = *flag).to_string(),
                t!("rules.cc_set_037.flag_suggestion", key = *flag).to_string(),
            );
        }
    }

    if let Some(member) = member_at(sandbox, "network.allowUnixSockets") {
        for (socket, offset) in string_items(member) {
            if socket.contains("docker.sock") {
                push(
                    offset,
                    t!("rules.cc_set_037.docker_socket_message", socket = socket).to_string(),
                    t!("rules.cc_set_037.docker_socket_suggestion").to_string(),
                );
            }
        }
    }

    if let Some(member) = member_at(sandbox, "excludedCommands") {
        for (command, offset) in string_items(member) {
            if excluded_command_is_broad(command) {
                push(
                    offset,
                    t!("rules.cc_set_037.excluded_message", command = command).to_string(),
                    t!("rules.cc_set_037.excluded_suggestion").to_string(),
                );
            }
        }
    }

    if let Some(member) = member_at(sandbox, "filesystem.allowWrite") {
        for (target, offset) in string_items(member) {
            if risky_write_target(target) {
                push(
                    offset,
                    t!("rules.cc_set_037.allow_write_message", target = target).to_string(),
                    t!("rules.cc_set_037.allow_write_suggestion").to_string(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broad_excluded_commands() {
        assert!(excluded_command_is_broad("docker *"));
        assert!(excluded_command_is_broad("python*"));
        assert!(excluded_command_is_broad("bash"));
        assert!(excluded_command_is_broad("*"));
        assert!(!excluded_command_is_broad("docker compose *"));
        assert!(!excluded_command_is_broad("gh *"));
    }

    #[test]
    fn interpreter_with_a_wildcard_argument_is_broad() {
        for entry in [
            "bash -c *",
            "sh -c *",
            "python -c *",
            "python3 -c *",
            "python3 scripts/*",
            "python3 -m *",
            "perl -ne *",
            "bash -euo pipefail -c *",
            "bash -eo pipefail *",
            "pwsh -ExecutionPolicy Bypass -Command *",
            "powershell -ExecutionPolicy Bypass -File scripts/*",
            "node -e *",
            "node --eval *",
            "perl -e *",
            "ruby -e *",
            "php -r *",
            "pwsh -Command *",
            "osascript *",
            "tsx *",
            "java -jar *",
            "node -r ./hook.js *",
            "/usr/bin/*",
            "*.sh",
            "~/scripts/*.sh",
            "/bin/*",
            "/*",
            "bash -lc *",
            "python3 -W ignore *",
        ] {
            assert!(excluded_command_is_broad(entry), "{entry}");
        }
        // A fixed script, exact or with free arguments, is one thing.
        assert!(!excluded_command_is_broad("python3 scripts/release.py *"));
        assert!(!excluded_command_is_broad("node dist/cli.js *"));
        for entry in [
            "java -jar tool.jar *",
            "python3 -u tools/release.py *",
            "python3 -E tools/release.py *",
            "python3 -m pytest *",
            "bash -e scripts/ci.sh *",
            "bash -u scripts/ci.sh *",
            "bash -o pipefail scripts/ci.sh *",
            "bash -euo pipefail scripts/ci.sh *",
            "ruby -w tools/x.rb *",
            "node -r dotenv/config dist/cli.js *",
        ] {
            assert!(!excluded_command_is_broad(entry), "{entry}");
        }
        assert!(!excluded_command_is_broad("python3 scripts/release.py"));
        assert!(!excluded_command_is_broad("bash scripts/setup.sh --check"));
    }

    #[test]
    fn program_is_matched_by_name_whatever_its_path_case_or_version() {
        for entry in [
            "/bin/bash *",
            "/usr/bin/python3 *",
            "./node_modules/.bin/node *",
            "Bash",
            "PYTHON*",
            "python3.12 *",
            "python3.* *",
            "php8.4 *",
            "ruby3.3 *",
            "lua5.4 *",
            "C:\\Tools\\node.exe *",
        ] {
            assert!(excluded_command_is_broad(entry), "{entry}");
        }
        assert!(!excluded_command_is_broad("/usr/bin/gh *"));
    }

    #[test]
    fn runner_is_broad_whole_or_through_a_subcommand_that_runs_files() {
        for entry in [
            "uv run *",
            "uv run python *",
            "uv --directory app run *",
            "uv tool run *",
            "uvx *",
            "uvx --from *",
            "bun *",
            "bun run *",
            "bunx *",
            "deno run -A *",
            "docker*",
            "docker run*",
            "docker run --rm *",
            "docker --context remote run *",
            "docker container run *",
            "podman exec *",
            "npm run *",
            "npm run*",
            "npm --prefix web run *",
            "pnpm --prefix web run *",
            "npm exec *",
            "npx -y *",
            "npx tsx *",
            "npx tsx@4 *",
            "pnpm dlx *",
            "pnpm -w exec bash *",
            "go run *",
            "cargo run *",
            "cargo +nightly run *",
            "bun scripts/*",
            "deno scripts/*",
            "poetry run *",
            "pipx run *",
            "nix run *",
            "mise exec *",
            "mise exec node@22 -- bash *",
            "docker ru*",
            "npm r*",
            "docker container --debug run *",
            "make *",
            "make",
            "make -C app *",
            "make test *",
            "./gradlew *",
            "find *",
            "find . -exec *",
        ] {
            assert!(excluded_command_is_broad(entry), "{entry}");
        }
        for entry in [
            "docker compose *",
            "docker compose up",
            "docker ps *",
            "docker ps*",
            "mise exec node@22 -- prettier *",
            "docker",
            "cargo",
            "npx prettier *",
            "npx -y prettier *",
            "uv run pytest *",
            "npm run build *",
            "npm run -s build *",
            "pnpm run -w build *",
            "npm run build -- *",
            "uv run -s tools/release.py *",
            "cargo run --bin tool -- *",
            "cargo run -- *",
            "dotnet run -- *",
            "bun scripts/build.ts *",
            "bun install *",
            "npm test",
            "npm run build",
            "cargo build *",
            "go build *",
            "uv sync *",
            "make test",
            "kubectl *",
        ] {
            assert!(!excluded_command_is_broad(entry), "{entry}");
        }
    }

    #[test]
    fn colon_suffix_is_a_trailing_wildcard() {
        for entry in [
            "docker:*",
            "bash:*",
            "python3:*",
            "docker run:*",
            "npm run:*",
        ] {
            assert!(excluded_command_is_broad(entry), "{entry}");
        }
        assert!(!excluded_command_is_broad("docker compose:*"));
        assert!(!excluded_command_is_broad("gh:*"));
    }

    #[test]
    fn wildcard_in_a_project_path_is_broad() {
        assert!(excluded_command_is_broad("./*"));
        assert!(excluded_command_is_broad("./scripts/*"));
        assert!(excluded_command_is_broad("scripts/*.sh"));
        assert!(!excluded_command_is_broad("./scripts/release.sh *"));
        assert!(!excluded_command_is_broad("/usr/bin/gh*"));
    }

    #[test]
    fn wrapper_is_judged_by_the_command_it_runs() {
        assert!(excluded_command_is_broad("env *"));
        assert!(!excluded_command_is_broad("env"));
        assert!(excluded_command_is_broad("env FOO=1 bash -c *"));
        assert!(excluded_command_is_broad("timeout 30 python3 *"));
        assert!(excluded_command_is_broad("nohup node *"));
        assert!(excluded_command_is_broad("env*"));
        assert!(excluded_command_is_broad("env FOO=*"));
        assert!(excluded_command_is_broad("env -u FOO bash *"));
        assert!(excluded_command_is_broad("timeout -s KILL 30 bash *"));
        assert!(excluded_command_is_broad("ionice -c 2 -n 5 bash *"));
        assert!(excluded_command_is_broad("flock build.lock bash *"));
        assert!(excluded_command_is_broad("flock build.lock -c *"));
        assert!(!excluded_command_is_broad("flock -n build.lock gh *"));
        assert!(excluded_command_is_broad("watch -n 2 *"));
        assert!(excluded_command_is_broad("NODE_ENV=test node *"));
        assert!(!excluded_command_is_broad("env FOO=1 docker compose *"));
        assert!(!excluded_command_is_broad("timeout 30 gh *"));
    }

    #[test]
    fn risky_write_targets() {
        assert!(risky_write_target("~/.zshrc"));
        assert!(risky_write_target("/usr/local/bin/"));
        assert!(risky_write_target("~/.local/bin/**"));
        assert!(risky_write_target("~"));
        assert!(!risky_write_target("~/.kube"));
        assert!(!risky_write_target("/tmp/build"));
    }

    #[test]
    fn write_targets_that_run_a_command_later() {
        for target in [
            "~/.ssh",
            "~/.ssh/**",
            "~/.gitconfig",
            "~/.config/git",
            "~/.npmrc",
            "~/Library/LaunchAgents",
            "~/.config/systemd/user",
            "~/.claude",
            "~/.claude/settings.json",
            "~/.codex",
            "/sbin",
            "/usr/sbin",
        ] {
            assert!(risky_write_target(target), "{target}");
        }
    }

    #[test]
    fn write_target_inside_or_around_a_risky_one() {
        // Inside one.
        assert!(risky_write_target("~/.ssh/authorized_keys"));
        assert!(risky_write_target("/etc/profile.d"));
        assert!(risky_write_target("~/.config/fish/conf.d/"));
        // Containing one.
        assert!(risky_write_target("~/.config"));
        assert!(risky_write_target("~/.local"));
        assert!(risky_write_target("/usr"));
        assert!(risky_write_target("/opt/homebrew/**"));
        // The same path written another way.
        assert!(risky_write_target("//etc"));
        assert!(risky_write_target("~/./.ssh"));
        assert!(risky_write_target("~/projects/../.ssh"));
        assert!(risky_write_target("/usr//local/bin"));
        assert!(risky_write_target("/tmp/../etc"));
        assert!(risky_write_target("~/.SSH"));
        assert!(risky_write_target("~/../"));
        assert!(risky_write_target("/users/dev/.ssh"));
        assert!(risky_write_target("/home/dev/.ssh"));
        assert!(risky_write_target("/Users/dev/.claude/"));
        assert!(risky_write_target("/home/dev"));
        assert!(risky_write_target("/root/.bashrc"));
        // Every home at once, and wildcards.
        assert!(risky_write_target("/home"));
        assert!(risky_write_target("/Users/**"));
        assert!(risky_write_target("/home/*/.ssh"));
        assert!(risky_write_target("~/.z*"));
        assert!(risky_write_target("/home/linuxbrew/.linuxbrew/bin"));
        assert!(!risky_write_target("~/.cache/*/build"));
        assert!(!risky_write_target("*/build"));
        assert!(!risky_write_target("/Users/Shared"));
        assert!(!risky_write_target("~/.ssh/known_hosts"));
        // A name that only starts like a risky one is another path.
        assert!(!risky_write_target("~/.sshfs-cache"));
        assert!(!risky_write_target("~/binaries"));
        assert!(!risky_write_target("~/.cache/my-tool"));
        assert!(!risky_write_target("/home/dev/.cache/build"));
        assert!(!risky_write_target("./output"));
        assert!(!risky_write_target("."));
        assert!(!risky_write_target("**"));
        assert!(!risky_write_target("../sibling/build"));
        assert!(!risky_write_target("/etcetera"));
    }
}
