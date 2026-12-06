//! Claude Code skill and legacy command checks added from the 2026-10 vendor
//! survey:
//!
//! - CC-SK-024: no `description` or `when_to_use`
//! - CC-SK-025: project skill listing over the listing budget (estimate)
//! - CC-SK-027: `name` or `paths` in a legacy `.claude/commands/` file
//! - CC-SK-028: `!` injection placeholder that Claude Code doesn't recognize,
//!   or a raw control character that stops every injected command
//! - CC-SK-030 / CC-SK-031: name or description that blocks upload to
//!   claude.ai or the Claude API (reserved words, XML tags)
//! - CC-SK-032: description not written in the third person
//! - CC-SK-033: vague skill name
//! - CC-SK-034: long bundled reference file without a table of contents
//! - CC-SK-035: `!` injection example in code, or with a stand-in command,
//!   that still runs when the skill loads (added 2026-12, issue 1932)
//! - CC-PL-020: unbraced `$CLAUDE_PLUGIN_ROOT` / `$CLAUDE_PLUGIN_DATA` /
//!   `$CLAUDE_PROJECT_DIR` in a plugin skill body
//! - CC-HK-0xx handler checks on skill frontmatter hooks

use super::*;
use crate::rules::hooks::{HookOrigin, check_hooks};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// "Skill descriptions are cut short": the listing budget "scales at 1% of the
/// model's context window". The unit conversion is undocumented; agnix
/// assumes a 200,000-token window and 4 characters per token, so 1% is about
/// 8,000 characters. An agnix heuristic, reported at LOW.
const SKILL_LISTING_BUDGET_CHARS: usize = 8_000;
/// Per-skill cap in the listing: "the combined `description` and
/// `when_to_use` text is truncated at 1,536 characters".
const SKILL_LISTING_ENTRY_CAP: usize = 1_536;
/// skill-creator: "For large reference files (>300 lines), include a table of
/// contents". The platform best practices say 100; agnix uses 300 to keep
/// the check quiet.
const REFERENCE_TOC_LINES: usize = 300;
const MAX_LISTED_SKILLS: usize = 1000;
/// Bounds for the scan of one search root in `custom_agent_lookup`. A scan
/// that hits one of them is incomplete.
const MAX_AGENT_FILES: usize = 500;
const MAX_AGENT_DIRS: usize = 100;
const MAX_AGENT_ENTRIES: usize = 2_000;
const MAX_AGENT_DEPTH: usize = 4;
const MAX_AGENT_FILE_BYTES: u64 = 262_144;

/// What the search for a custom subagent with a given name found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AgentLookup {
    /// A subagent the skill can reach declares exactly the name.
    Found,
    /// Absence was established: every directory Claude Code scans for
    /// project subagents was read in full, and none declares the name.
    Absent,
    /// Anything short of that: a directory agnix may not read, a file it
    /// could not read, a bound that was hit, or a skill (plugin, user level)
    /// that also resolves subagents from places agnix does not know.
    Unknown,
}

/// The subagent names declared under one search root.
#[derive(Debug)]
pub(crate) struct RootAgents {
    names: HashSet<String>,
    /// Whether every entry under the root was read, so that a name missing
    /// from `names` is not declared there.
    complete: bool,
}

/// Scans of search roots, shared within one validation run: skills of one
/// project share the project's `.claude/agents` directories. Keyed by the
/// canonical root; each root has its own cell so parallel validators scan it
/// once.
#[derive(Default)]
pub(crate) struct AgentNamesCache(Mutex<HashMap<PathBuf, Arc<OnceLock<Arc<RootAgents>>>>>);

fn root_agents(
    root: &Path,
    fs: &dyn crate::fs::FileSystem,
    cache: Option<&AgentNamesCache>,
) -> Arc<RootAgents> {
    let Some(cache) = cache else {
        return Arc::new(scan_agent_root(root, fs));
    };
    let cell = cache
        .0
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .entry(root.to_path_buf())
        .or_default()
        .clone();
    cell.get_or_init(|| Arc::new(scan_agent_root(root, fs)))
        .clone()
}

/// Reads the subagent files under `root`, a canonical directory. Anything
/// that is skipped makes the scan incomplete: a symlink (it may lead out of
/// the root), an unreadable directory or file, an oversized file, a subtree
/// below the depth limit, a name the scanner cannot read, a bound.
fn scan_agent_root(root: &Path, fs: &dyn crate::fs::FileSystem) -> RootAgents {
    let mut found = RootAgents {
        names: HashSet::new(),
        complete: true,
    };
    let (mut dirs, mut listed, mut files) = (0usize, 0usize, 0usize);
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        dirs += 1;
        if dirs > MAX_AGENT_DIRS {
            found.complete = false;
            break;
        }
        let Ok(entries) = fs.read_dir(&dir) else {
            found.complete = false;
            continue;
        };
        for entry in entries {
            listed += 1;
            if listed > MAX_AGENT_ENTRIES {
                found.complete = false;
                return found;
            }
            if entry.metadata.is_symlink {
                found.complete = false;
                continue;
            }
            if entry.metadata.is_dir {
                if depth < MAX_AGENT_DEPTH {
                    stack.push((entry.path, depth + 1));
                } else {
                    found.complete = false;
                }
                continue;
            }
            if !entry.metadata.is_file || entry.path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            files += 1;
            if files > MAX_AGENT_FILES {
                found.complete = false;
                return found;
            }
            // The file is read only when it resolves inside the root.
            let inside = fs
                .canonicalize(&entry.path)
                .is_ok_and(|real| real.starts_with(root));
            if entry.metadata.len > MAX_AGENT_FILE_BYTES || !inside {
                found.complete = false;
                continue;
            }
            let Ok(text) = fs.read_to_string(&entry.path) else {
                found.complete = false;
                continue;
            };
            match declared_agent_name(&text) {
                DeclaredName::Is(name) => {
                    found.names.insert(name);
                }
                DeclaredName::Missing => {}
                DeclaredName::Unreadable => found.complete = false,
            }
        }
    }
    found
}

/// What the frontmatter of a subagent file says about its `name`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum DeclaredName {
    Is(String),
    Missing,
    /// The name is written in a way this scanner does not read (an anchor,
    /// an alias, a tag, a block scalar, an escape, a merge key).
    Unreadable,
}

/// Reads the top-level `name` of a subagent file by scanning the lines of
/// the frontmatter block. No YAML tree is built, so nesting and aliases in
/// the rest of the frontmatter cost nothing. Only a plain or a quoted scalar
/// on the `name:` line is read; any other way of writing the name, or a
/// construct that could carry the key (a flow mapping, a merge key, a quoted
/// or complex key), is `Unreadable`.
pub(super) fn declared_agent_name(text: &str) -> DeclaredName {
    let parts = split_frontmatter(text);
    if !parts.has_frontmatter {
        return DeclaredName::Missing;
    }
    if !parts.has_closing {
        return DeclaredName::Unreadable;
    }
    let mut name = None;
    let mut lines = parts.frontmatter.lines().peekable();
    while let Some(line) = lines.next() {
        if line.starts_with(['{', '[', '?', '"', '\'', '&', '*', '!', '%', '<'])
            || line.starts_with("---")
            || line.starts_with("...")
        {
            return DeclaredName::Unreadable;
        }
        let Some(value) = line
            .strip_prefix("name")
            .and_then(|rest| rest.trim_start_matches([' ', '\t']).strip_prefix(':'))
        else {
            continue;
        };
        let continued = lines.peek().is_some_and(|next| {
            next.starts_with([' ', '\t'])
                && !next.trim().is_empty()
                && !next.trim_start().starts_with('#')
        });
        let separated = value.is_empty() || value.starts_with([' ', '\t']);
        if name.is_some() || continued || !separated {
            return DeclaredName::Unreadable;
        }
        match simple_yaml_scalar(value.trim()) {
            Some(value) => name = Some(value),
            None => return DeclaredName::Unreadable,
        }
    }
    name.map_or(DeclaredName::Missing, DeclaredName::Is)
}

/// A plain, single-quoted or double-quoted YAML scalar written on one line,
/// with an optional comment after it. `None` for an empty value and for
/// everything else.
fn simple_yaml_scalar(value: &str) -> Option<String> {
    let only_comment = |rest: &str| {
        let rest = rest.trim();
        rest.is_empty() || rest.starts_with('#')
    };
    match value.chars().next()? {
        '"' => {
            let end = value[1..].find('"')?;
            let inner = &value[1..=end];
            (!inner.contains('\\') && only_comment(&value[end + 2..])).then(|| inner.to_string())
        }
        '\'' => {
            let body = &value[1..];
            let mut out = String::new();
            let mut chars = body.char_indices().peekable();
            loop {
                let (index, ch) = chars.next()?;
                if ch != '\'' {
                    out.push(ch);
                } else if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                    chars.next();
                    out.push('\'');
                } else {
                    return only_comment(&body[index + 1..]).then_some(out);
                }
            }
        }
        '|' | '>' | '&' | '*' | '!' | '[' | ']' | '{' | '}' | '@' | '`' | '%' | '#' | ',' => None,
        _ => {
            let plain = value
                .find(" #")
                .or_else(|| value.find("\t#"))
                .map_or(value, |comment| value[..comment].trim_end());
            let indicator = plain == "-" || plain == "?" || plain.starts_with("- ");
            (!indicator && !plain.contains(": ") && !plain.ends_with(':'))
                .then(|| plain.to_string())
        }
    }
}

/// Looks for a custom subagent that declares exactly `name`: one in a
/// `.claude/agents/` directory between the skill and the repository root,
/// or in the `agents/` directory of the plugin or the user-level `.claude`
/// directory that holds the skill.
///
/// The walk follows what Claude Code scans: "Project subagents are discovered
/// by walking up from the current working directory, so every
/// `.claude/agents/` between there and the repository root is scanned." It
/// stops at the first directory with a `.git` entry and never reads above
/// the lint root, so the answer does not depend on what sits above the
/// project (a home directory's `~/.claude/agents/`, for example). Each
/// directory is resolved before it is listed and is read only when it lies
/// inside the resolved lint root (the repository root when there is no lint
/// root), so a symlinked `.claude` or `agents` does not lead outside.
///
/// `Absent` means absence was established: the walk reached the repository
/// root, every directory on the way was read in full, and the skill is a
/// project skill. Everything else is `Unknown`:
///
/// - the lint root comes before the repository root (an editor workspace
///   opened below it), or no repository root is found;
/// - the path is not under the lint root as written (a symlinked workspace):
///   where the root lies on that path is not known, and nothing is read;
/// - the skill is in a plugin or in the user-level `.claude` directory:
///   Claude Code also resolves project and user subagents for it, so its own
///   `agents/` directory can show `Found` and nothing more;
/// - a directory or file could not be read in full (see `scan_agent_root`).
pub(super) fn custom_agent_lookup(
    skill_path: &Path,
    name: &str,
    fs: &dyn crate::fs::FileSystem,
    lint_root: Option<&Path>,
    home: Option<&Path>,
    cache: Option<&AgentNamesCache>,
) -> AgentLookup {
    if lint_root.is_some_and(|root| !skill_path.starts_with(root)) {
        return AgentLookup::Unknown;
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    // The plugin that holds the skill, with how many of `roots` are its own.
    let mut plugin: Option<(&Path, usize)> = None;
    let mut user_level = false;
    let mut repository_root = false;
    let mut top = skill_path;
    for dir in skill_path.ancestors().skip(1).take(32) {
        top = dir;
        roots.push(dir.join(".claude").join("agents"));
        let claude_dir = dir.file_name().is_some_and(|n| n == ".claude");
        let plugin_dir = fs.exists(&dir.join(".claude-plugin"));
        if claude_dir || plugin_dir {
            roots.push(dir.join("agents"));
        }
        if plugin_dir {
            plugin.get_or_insert((dir, roots.len()));
        }
        if claude_dir && home.is_some_and(|home| dir.parent() == Some(home)) {
            user_level = true;
            break;
        }
        if fs.exists(&dir.join(".git")) {
            repository_root = true;
            break;
        }
        if lint_root.is_some_and(|root| root == dir) {
            break;
        }
    }
    // The directory nothing is read outside of.
    let mut bound = lint_root.unwrap_or(top);
    if lint_root.is_none() && !repository_root && !user_level {
        // The walk went up unbounded. Only the plugin's own directories are
        // read, if the skill is in one.
        let Some((plugin_dir, plugin_roots)) = plugin else {
            return AgentLookup::Unknown;
        };
        roots.truncate(plugin_roots);
        bound = plugin_dir;
    }
    let project_skill = plugin.is_none() && !user_level;
    if project_skill && !repository_root {
        return AgentLookup::Unknown;
    }
    let Ok(bound) = fs.canonicalize(bound) else {
        return AgentLookup::Unknown;
    };
    let mut complete = project_skill;
    for root in roots {
        match fs.symlink_metadata(&root) {
            Ok(_) => {}
            // A missing directory is an empty one.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                complete = false;
                continue;
            }
        }
        let Some(real) = fs
            .canonicalize(&root)
            .ok()
            .filter(|real| real.starts_with(&bound))
        else {
            complete = false;
            continue;
        };
        let agents = root_agents(&real, fs, cache);
        if agents.names.contains(name) {
            return AgentLookup::Found;
        }
        complete &= agents.complete;
    }
    if complete {
        AgentLookup::Absent
    } else {
        AgentLookup::Unknown
    }
}

/// Vague names from the platform best practices "Naming conventions".
const VAGUE_SKILL_NAMES: &[&str] = &[
    "helper",
    "helpers",
    "util",
    "utils",
    "tool",
    "tools",
    "document",
    "documents",
    "data",
    "file",
    "files",
];

static_regex!(
    fn xml_tag_regex,
    r#"</?[A-Za-z][A-Za-z0-9_.:-]*(?:\s+[A-Za-z_:][A-Za-z0-9_.:-]*(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'<>=]+))?)*\s*/?>"#
);
static_regex!(fn unbraced_plugin_var_regex, r"\$CLAUDE_(PLUGIN_ROOT|PLUGIN_DATA|PROJECT_DIR)\b");
static_regex!(fn toc_heading_regex, r"(?im)^\s{0,3}#{1,6}\s*(table of contents|contents|toc)\b");

/// Stand-in words that documentation writes where a real command would go.
const STAND_IN_COMMANDS: &[&str] = &[
    "command",
    "cmd",
    "<command>",
    "<cmd>",
    "...",
    "\u{2026}",
    "your-command",
    "your_command",
    "shell-command",
];

/// The inline `!` placeholders in `body` that Claude Code recognizes: `!` at
/// the start of a line or right after whitespace, a backtick, a non-empty
/// command and a closing backtick on the same line. Returns the byte offset
/// of each `!` with its command. Code spans and fenced blocks are not
/// skipped, because Claude Code's preprocessor does not skip them.
fn recognized_inline_injections(body: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut consumed = 0;
    let mut line_end = 0;
    for (pos, _) in body.match_indices("!`") {
        if pos < consumed
            || body[..pos]
                .chars()
                .next_back()
                .is_some_and(|c| !c.is_whitespace())
        {
            continue;
        }
        let start = pos + 2;
        // One search per line, however many placeholders the line holds.
        if start > line_end {
            line_end = body[start..].find('\n').map_or(body.len(), |i| start + i);
        }
        match body[start..line_end].find('`') {
            Some(len) if len > 0 => {
                found.push((pos, &body[start..start + len]));
                consumed = start + len + 1;
            }
            _ => {}
        }
    }
    found
}

/// Whether an injected command is a documentation stand-in, not a command.
fn is_stand_in_command(command: &str) -> bool {
    let command = command.trim().to_ascii_lowercase();
    STAND_IN_COMMANDS.contains(&command.as_str())
}

/// Whether a fence info string names Markdown, so the block shows Markdown
/// source and not output.
fn is_markdown_fence_info(info: &str) -> bool {
    info.split_whitespace().next().is_some_and(|language| {
        ["markdown", "md", "mdx"]
            .iter()
            .any(|name| language.eq_ignore_ascii_case(name))
    })
}

/// Most CC-SK-035 reports for one file. A body with more is not documentation,
/// and the cap bounds the work spent on each report.
const MAX_INJECTION_EXAMPLE_REPORTS: usize = 50;

/// A fenced block as CC-SK-035 reads it: found by its fence lines alone,
/// whatever sits in front of them, because Claude Code runs a placeholder
/// wherever the fence is nested.
struct ExampleFence<'a> {
    /// Byte range of the content lines.
    start: usize,
    end: usize,
    info: &'a str,
    /// A backtick fence with no blockquote or list marker in front of it,
    /// the only shape that can be the executable form.
    plain_backtick: bool,
    closed: bool,
}

/// A list marker and the text after it.
fn strip_list_marker(text: &str) -> Option<&str> {
    let after = match text.strip_prefix(['-', '*', '+']) {
        Some(after) => after,
        None => {
            let digits = text.bytes().take_while(u8::is_ascii_digit).count();
            if digits == 0 || digits > 9 {
                return None;
            }
            text[digits..].strip_prefix(['.', ')'])?
        }
    };
    after.starts_with([' ', '\t']).then_some(after)
}

/// A body line without its indentation, blockquote prefixes and list
/// markers: the rest of the line, how many `>` came off, whether a list
/// marker came off, and how many bytes came off in all.
fn fence_line(line: &str) -> (&str, usize, bool, usize) {
    let mut rest = line;
    let mut quotes = 0;
    let mut marker = false;
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        if let Some(after) = trimmed.strip_prefix('>') {
            quotes += 1;
            rest = after;
        } else if let Some(after) = strip_list_marker(trimmed) {
            marker = true;
            rest = after;
        } else {
            rest = trimmed;
            break;
        }
    }
    (rest.trim_end(), quotes, marker, line.len() - rest.len())
}

/// The fenced blocks of `body` in source order, read in one pass over the
/// lines. Indented, list-nested and blockquoted fences all count. A fence
/// inside a blockquote ends with the blockquote; any other unclosed fence
/// runs to the end.
fn example_fences(body: &str) -> Vec<ExampleFence<'_>> {
    let mut fences = Vec::new();
    // (fence byte, run length, info, content start, quote depth, plain)
    let mut open: Option<(u8, usize, &str, usize, usize, bool)> = None;
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        let line_start = offset;
        offset += line.len();
        let (inner, quotes, marker, _) = fence_line(line);
        if let Some((fence_char, len, info, start, depth, plain)) = open {
            if quotes >= depth {
                let run = inner.bytes().take_while(|b| *b == fence_char).count();
                if quotes == depth && !marker && run >= len && inner[run..].trim().is_empty() {
                    fences.push(ExampleFence {
                        start,
                        end: line_start,
                        info,
                        plain_backtick: plain && fence_char == b'`',
                        closed: true,
                    });
                    open = None;
                }
                continue;
            }
            // The blockquote that held the fence ended on this line.
            fences.push(ExampleFence {
                start,
                end: line_start,
                info,
                plain_backtick: false,
                closed: false,
            });
            open = None;
        }
        let Some(fence_char) = inner.bytes().next().filter(|b| matches!(b, b'`' | b'~')) else {
            continue;
        };
        let run = inner.bytes().take_while(|b| *b == fence_char).count();
        let info = inner[run..].trim();
        // A backtick fence's info string holds no backtick.
        if run >= 3 && (fence_char == b'~' || !info.contains('`')) {
            open = Some((
                fence_char,
                run,
                info,
                offset,
                quotes,
                quotes == 0 && !marker,
            ));
        }
    }
    if let Some((fence_char, _, info, start, _, plain)) = open {
        fences.push(ExampleFence {
            start,
            end: body.len(),
            info,
            plain_backtick: plain && fence_char == b'`',
            closed: false,
        });
    }
    fences
}

/// Whether `path` is a legacy custom command file (`.claude/commands/**.md`).
pub(crate) fn is_claude_command_path(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        && crate::file_types::path_contains_consecutive_components(path, ".claude", "commands")
}

/// The first unbraced `$CLAUDE_PLUGIN_ROOT`, `$CLAUDE_PLUGIN_DATA` or
/// `$CLAUDE_PROJECT_DIR` (the three plugin path variables) in a
/// Markdown body that Claude could run through the Bash tool: (byte offset,
/// spelling). Hook and other config examples get the variable from their own
/// environment, so these are skipped: a line that mentions hooks, a fenced
/// JSON block, and an inline code span holding only the variable name.
pub(crate) fn unbraced_plugin_var(body: &str) -> Option<(usize, &str)> {
    let mut offset = 0;
    let mut fence: Option<(char, bool)> = None; // (fence char, is a JSON block)
    for line in body.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let trimmed = line.trim_start();
        let fence_char = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
        if let Some(c) = fence_char
            && trimmed.starts_with(&c.to_string().repeat(3))
        {
            match fence {
                Some((open, _)) if open == c => fence = None,
                Some(_) => {}
                None => {
                    let info = trimmed.trim_start_matches(c).trim().to_ascii_lowercase();
                    fence = Some((c, info.starts_with("json")));
                }
            }
            continue;
        }
        if fence.is_some_and(|(_, json)| json) || line.to_ascii_lowercase().contains("hook") {
            continue;
        }
        for m in unbraced_plugin_var_regex().find_iter(line) {
            let name_only = line[..m.start()].ends_with('`') && line[m.end()..].starts_with('`');
            if !name_only {
                return Some((start + m.start(), m.as_str()));
            }
        }
    }
    None
}

/// The plugin root of a plugin skill (`<root>/.claude-plugin/plugin.json`
/// above the SKILL.md).
fn plugin_root_of(path: &Path, fs: &dyn crate::fs::FileSystem) -> Option<PathBuf> {
    path.parent()?
        .ancestors()
        .find(|dir| fs.is_file(&dir.join(".claude-plugin").join("plugin.json")))
        .map(Path::to_path_buf)
}

impl ValidationContext<'_> {
    fn body(&self) -> &str {
        if self.parts.body_start <= self.content.len() {
            &self.content[self.parts.body_start..]
        } else {
            ""
        }
    }

    fn yaml_field(&mut self, key: &str) -> Option<serde_yaml::Value> {
        self.parsed_frontmatter_yaml()?
            .get(key)
            .filter(|v| !v.is_null())
            .cloned()
    }

    /// CC-SK-027: "a Markdown file in `.claude/commands/` is the older format
    /// and still works. It supports the same frontmatter except `name` and
    /// `paths`. ... Prefer a skill for new work". One note per file; when the
    /// file sets `name` or `paths`, the note says they have no effect.
    pub(super) fn validate_cc_command_note(&mut self) {
        if !self.config.is_rule_enabled("CC-SK-027") {
            return;
        }
        let ignored: Vec<&str> = if self.parts.has_frontmatter && self.parts.has_closing {
            ["name", "paths"]
                .into_iter()
                .filter(|field| self.yaml_field(field).is_some())
                .collect()
        } else {
            Vec::new()
        };
        let stem = self
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("name")
            .to_string();
        let normalized = self.path.to_string_lossy().replace('\\', "/");
        let command = normalized
            .rsplit_once(".claude/commands/")
            .map(|(_, relative)| {
                relative
                    .strip_suffix(".md")
                    .unwrap_or(relative)
                    .replace('/', ":")
            })
            .unwrap_or_else(|| stem.clone());
        let suggestion = if command == stem {
            t!("rules.cc_sk_027.suggestion", name = stem.as_str())
        } else {
            t!(
                "rules.cc_sk_027.nested_suggestion",
                name = stem.as_str(),
                command = command.as_str()
            )
        };
        let (line, col, message) = match ignored.first() {
            Some(field) => {
                let (line, col) = self.frontmatter_key_line_col(field);
                (
                    line,
                    col,
                    t!(
                        "rules.cc_sk_027.ignored_fields",
                        fields = ignored.join(" and ")
                    ),
                )
            }
            None => (1, 1, t!("rules.cc_sk_027.message")),
        };
        self.diagnostics.push(
            Diagnostic::info(self.path.to_path_buf(), line, col, "CC-SK-027", message)
                .with_suggestion(suggestion),
        );
    }

    /// CC-SK-024: "All fields are optional. Only `description` is
    /// recommended so Claude knows when to use the skill" and "If omitted,
    /// uses the first non-empty line of the markdown content."
    pub(super) fn validate_cc_description_presence(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-024")
            || frontmatter.disable_model_invocation == Some(true)
        {
            return;
        }
        // Outside Claude Code's own skill directories AS-003 reports a missing
        // description (the Agent Skills spec requires it); this note would
        // report the same missing field a second time.
        if self.client != SkillClient::ClaudeCode
            && self.config.is_rule_enabled("AS-003")
            && frontmatter.description.is_none()
        {
            return;
        }
        let has_description = frontmatter
            .description
            .as_deref()
            .is_some_and(|d| !d.trim().is_empty());
        let has_when = self
            .yaml_field("when_to_use")
            .and_then(|v| v.as_str().map(|s| !s.trim().is_empty()))
            .unwrap_or(false);
        if has_description || has_when {
            return;
        }
        let (line, col) = self.line_col_at(self.parts.frontmatter_start);
        self.diagnostics.push(
            Diagnostic::info(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-024",
                t!("rules.cc_sk_024.message"),
            )
            .with_suggestion(t!("rules.cc_sk_024.suggestion")),
        );
    }

    /// CC-SK-030 / CC-SK-031: the claude.ai and Claude API upload limits:
    /// `name` "no XML tags, no reserved words ("anthropic", "claude")" and
    /// `description` "no XML tags". Claude Code itself loads such skills, so
    /// these are LOW notes for skills that may be shared.
    pub(super) fn validate_cc_upload_constraints(&mut self, frontmatter: &SkillFrontmatter) {
        let name = frontmatter
            .name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| derived_claude_skill_name(self.path));
        if self.config.is_rule_enabled("CC-SK-030") {
            let lower = name.to_ascii_lowercase();
            if let Some(word) = ["anthropic", "claude"]
                .into_iter()
                .find(|w| lower.contains(w))
                && !lower.starts_with("anthropic-skills")
            {
                let (line, col) = self.frontmatter_key_line_col("name");
                self.diagnostics.push(
                    Diagnostic::info(
                        self.path.to_path_buf(),
                        line,
                        col,
                        "CC-SK-030",
                        t!("rules.cc_sk_030.message", name = name.as_str(), word = word),
                    )
                    .with_suggestion(t!("rules.cc_sk_030.suggestion")),
                );
            }
        }
        if self.config.is_rule_enabled("CC-SK-031") {
            for (field, value) in [
                ("name", Some(name.as_str())),
                ("description", frontmatter.description.as_deref()),
            ] {
                let Some(value) = value else { continue };
                if let Some(tag) = xml_tag_regex().find(value) {
                    let (line, col) = self.frontmatter_key_line_col(field);
                    self.diagnostics.push(
                        Diagnostic::info(
                            self.path.to_path_buf(),
                            line,
                            col,
                            "CC-SK-031",
                            t!("rules.cc_sk_031.message", field = field, tag = tag.as_str()),
                        )
                        .with_suggestion(t!("rules.cc_sk_031.suggestion")),
                    );
                }
            }
        }
    }

    /// CC-SK-032: "Always write in third person. The description is injected
    /// into the system prompt, and inconsistent point-of-view can cause
    /// discovery problems."
    pub(super) fn validate_cc_description_style(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-032") {
            return;
        }
        let Some(description) = frontmatter.description.as_deref().map(str::trim) else {
            return;
        };
        let lower = description.to_ascii_lowercase();
        let first_person = ["i ", "i'm ", "i'll ", "i can ", "i will ", "i help "];
        let second_person = [
            "you can ",
            "you should ",
            "this skill helps you",
            "lets you ",
        ];
        let Some(opening) = first_person
            .iter()
            .chain(second_person.iter())
            .find(|p| lower.starts_with(**p))
        else {
            return;
        };
        let (line, col) = self.frontmatter_key_line_col("description");
        self.diagnostics.push(
            Diagnostic::info(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-032",
                t!("rules.cc_sk_032.message", opening = opening.trim()),
            )
            .with_suggestion(t!("rules.cc_sk_032.suggestion")),
        );
    }

    /// CC-SK-033: "Vague names: `helper`, `utils`, `tools`" and "Overly
    /// generic: `documents`, `data`, `files`".
    pub(super) fn validate_cc_vague_name(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-033") {
            return;
        }
        let name = frontmatter
            .name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| derived_claude_skill_name(self.path));
        let leaf = name
            .rsplit(':')
            .next()
            .unwrap_or(&name)
            .to_ascii_lowercase();
        if !VAGUE_SKILL_NAMES.contains(&leaf.as_str()) {
            return;
        }
        let (line, col) = self.frontmatter_key_line_col("name");
        self.diagnostics.push(
            Diagnostic::info(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-033",
                t!("rules.cc_sk_033.message", name = name.as_str()),
            )
            .with_suggestion(t!("rules.cc_sk_033.suggestion")),
        );
    }

    /// CC-SK-028: "The inline form is only recognized when `!` appears at the
    /// start of a line or immediately after whitespace. If `!` follows another
    /// character, as in `KEY=!`cmd``, the placeholder is left as literal text
    /// and the command does not run", and a raw control character other than
    /// tab or newline in any `!` command means none of them runs.
    pub(super) fn validate_cc_injected_commands(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-028") {
            return;
        }
        let body_start = self.parts.body_start.min(self.content.len());
        let body = self.body();
        let masked = crate::parsers::markdown::mask_code_spans(body);
        let mut unrecognized = None;
        let powershell = frontmatter.shell.as_deref() == Some("powershell");
        let control_character = |command: &str| {
            command
                .char_indices()
                .find(|(_, c)| {
                    (c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
                        || (powershell && matches!(c, '\u{feff}' | '\u{180e}'))
                })
                .map(|(offset, _)| offset)
        };
        let mut control_offset = None;
        for (pos, _) in body.match_indices("!`") {
            // The `!` must be prose: masked text keeps it, code turns it to a space.
            if masked.as_bytes().get(pos) != Some(&b'!') {
                continue;
            }
            let before = body[..pos].chars().next_back();
            match before {
                None => {}
                Some(c) if c.is_whitespace() => {}
                Some(_) => {
                    if unrecognized.is_none() {
                        unrecognized = Some(pos);
                    }
                    continue;
                }
            }
            let start = pos + 2;
            if let Some(end) = body[start..].find('`')
                && let Some(offset) = control_character(&body[start..start + end])
            {
                control_offset.get_or_insert(start + offset);
            }
        }
        for (command, start) in crate::parsers::markdown::injected_command_fences(body) {
            if let Some(offset) = control_character(command) {
                control_offset.get_or_insert(start + offset);
            }
        }
        if let Some(pos) = unrecognized {
            let line_start = body[..pos].rfind('\n').map_or(0, |i| i + 1);
            let line_end = body[pos..].find('\n').map_or(body.len(), |i| pos + i);
            let snippet: String = body[line_start..line_end].trim().chars().take(60).collect();
            let (line, col) = self.line_col_at(body_start + pos);
            self.diagnostics.push(
                Diagnostic::warning(
                    self.path.to_path_buf(),
                    line,
                    col,
                    "CC-SK-028",
                    t!("rules.cc_sk_028.unrecognized", snippet = snippet.as_str()),
                )
                .with_suggestion(t!("rules.cc_sk_028.unrecognized_suggestion")),
            );
        }
        if let Some(offset) = control_offset {
            let (line, col) = self.line_col_at(body_start + offset);
            self.diagnostics.push(
                Diagnostic::warning(
                    self.path.to_path_buf(),
                    line,
                    col,
                    "CC-SK-028",
                    t!("rules.cc_sk_028.control_character"),
                )
                .with_suggestion(t!("rules.cc_sk_028.control_character_suggestion")),
            );
        }
    }

    /// CC-SK-035: an injection placeholder written as an example still runs
    /// when the skill loads, because Claude Code's preprocessor does not read
    /// Markdown. Observed on Claude Code 2.1.336 (agnix issue 1932): the
    /// inline form runs inside a fenced block and inside a code span whenever
    /// the `!` follows whitespace, and the fenced form runs inside an outer
    /// fence. A real command in a plain or non-Markdown fence is not reported:
    /// wrapping live output in a fence is a normal pattern.
    pub(super) fn validate_cc_injection_examples(&mut self) {
        use crate::parsers::markdown::CodeRegion;

        if !self.config.is_rule_enabled("CC-SK-035") {
            return;
        }
        let body_start = self.parts.body_start.min(self.content.len());
        let body = self.body();
        let fences = example_fences(body);
        let spans: Vec<(usize, usize)> = crate::parsers::markdown::code_regions(body)
            .into_iter()
            .filter_map(|region| match region {
                CodeRegion::Inline { start, end } => Some((start, end)),
                CodeRegion::Fence { .. } => None,
            })
            .collect();
        // (offset in the body, the stand-in command when that is the reason)
        let mut hits: Vec<(usize, Option<&str>)> = Vec::new();
        // Fences, spans and placeholders are each in source order and do not
        // overlap within a list, so one cursor walks each list once.
        let mut fence_cursor = 0;
        let mut span_cursor = 0;
        for (pos, command) in recognized_inline_injections(body) {
            while fences.get(fence_cursor).is_some_and(|f| f.end <= pos) {
                fence_cursor += 1;
            }
            while spans.get(span_cursor).is_some_and(|(_, end)| *end <= pos) {
                span_cursor += 1;
            }
            let fence = fences
                .get(fence_cursor)
                .filter(|f| (f.start..f.end).contains(&pos));
            let in_code = match fence {
                // Inside a fence its info string decides, whatever span the
                // Markdown scanner made of the lines.
                Some(fence) => is_markdown_fence_info(fence.info),
                None => spans
                    .get(span_cursor)
                    .is_some_and(|(start, end)| (*start..*end).contains(&pos)),
            };
            if in_code {
                hits.push((pos, None));
            } else if is_stand_in_command(command) {
                hits.push((pos, Some(command.trim())));
            }
        }
        for fence in &fences {
            // An outer fence that is itself the executable form is one command.
            if fence.info == "!" && fence.plain_backtick && fence.closed {
                continue;
            }
            let mut offset = fence.start;
            for line in body[fence.start..fence.end].split_inclusive('\n') {
                let line_start = offset;
                offset += line.len();
                let (opener, _, _, prefix) = fence_line(line);
                let ticks = opener.bytes().take_while(|b| *b == b'`').count();
                // The form needs a closing ``` later; the outer fence's own
                // closing line counts.
                if ticks >= 3 && opener[ticks..].trim() == "!" && body[offset..].contains("```") {
                    hits.push((line_start + prefix, None));
                }
            }
        }
        hits.sort_unstable_by_key(|(pos, _)| *pos);
        hits.truncate(MAX_INJECTION_EXAMPLE_REPORTS);
        let mut diagnostics = Vec::with_capacity(hits.len());
        for (pos, stand_in) in hits {
            let line_start = body[..pos].rfind('\n').map_or(0, |i| i + 1);
            let line_end = body[pos..].find('\n').map_or(body.len(), |i| pos + i);
            let snippet: String = body[line_start..line_end].trim().chars().take(60).collect();
            let (line, col) = self.line_col_at(body_start + pos);
            let message = match stand_in {
                Some(command) => t!(
                    "rules.cc_sk_035.stand_in",
                    snippet = snippet.as_str(),
                    command = command
                ),
                None => t!("rules.cc_sk_035.message", snippet = snippet.as_str()),
            };
            diagnostics.push(
                Diagnostic::error(self.path.to_path_buf(), line, col, "CC-SK-035", message)
                    .with_suggestion(t!("rules.cc_sk_035.suggestion")),
            );
        }
        self.diagnostics.extend(diagnostics);
    }

    /// CC-PL-020: "The variables aren't present in the environment of
    /// commands Claude runs through the Bash tool ... In skill, command, and
    /// agent content, write the `${...}` reference in the Markdown body
    /// instead, and Claude Code substitutes the path inline".
    pub(super) fn validate_cc_plugin_vars(&mut self) {
        if !self.config.is_rule_enabled("CC-PL-020")
            || plugin_root_of(self.path, self.config.fs().as_ref()).is_none()
        {
            return;
        }
        let body_start = self.parts.body_start.min(self.content.len());
        let Some((pos, spelling)) = unbraced_plugin_var(self.body()) else {
            return;
        };
        let spelling = spelling.to_string();
        let braced = format!("${{{}}}", &spelling[1..]);
        let (line, col) = self.line_col_at(body_start + pos);
        self.diagnostics.push(
            Diagnostic::warning(
                self.path.to_path_buf(),
                line,
                col,
                "CC-PL-020",
                t!("rules.cc_pl_020.message", spelling = spelling.as_str()),
            )
            .with_suggestion(t!("rules.cc_pl_020.suggestion", braced = braced.as_str())),
        );
    }

    /// CC-HK-0xx handler checks on skill frontmatter hooks, reported at the
    /// `hooks` key.
    pub(super) fn validate_cc_frontmatter_hooks(&mut self) {
        let Some(hooks) = self.yaml_field("hooks") else {
            return;
        };
        let Ok(serde_json::Value::Object(events)) = serde_json::to_value(&hooks) else {
            return;
        };
        let (line, col) = self.frontmatter_key_line_col("hooks");
        for finding in check_hooks(&events, HookOrigin::Frontmatter, None, self.config) {
            let make = match finding.level {
                crate::diagnostics::DiagnosticLevel::Error => Diagnostic::error,
                crate::diagnostics::DiagnosticLevel::Warning => Diagnostic::warning,
                crate::diagnostics::DiagnosticLevel::Info => Diagnostic::info,
            };
            self.diagnostics.push(
                make(
                    self.path.to_path_buf(),
                    line,
                    col,
                    finding.rule,
                    finding.message,
                )
                .with_suggestion(finding.suggestion),
            );
        }
    }

    /// CC-SK-025: the project's `.claude/skills` listing is estimated over the
    /// listing budget. The first skill directory (sorted) reports it.
    pub(super) fn validate_cc_listing_budget(&mut self) {
        if !self.config.is_rule_enabled("CC-SK-025") {
            return;
        }
        let Some(skill_dir) = self.path.parent() else {
            return;
        };
        let Some(skills_dir) = skill_dir.parent() else {
            return;
        };
        if skills_dir.file_name().is_none_or(|n| n != "skills")
            || skills_dir
                .parent()
                .and_then(Path::file_name)
                .is_none_or(|n| n != ".claude")
        {
            return;
        }
        let fs = self.config.fs();
        let Ok(entries) = fs.read_dir(skills_dir) else {
            return;
        };
        let mut skill_files: Vec<PathBuf> = entries
            .iter()
            .filter(|e| e.metadata.is_dir && !e.metadata.is_symlink)
            .map(|e| e.path.join("SKILL.md"))
            .filter(|p| fs.is_file(p))
            .take(MAX_LISTED_SKILLS)
            .collect();
        skill_files.sort();
        if skill_files.first().map(PathBuf::as_path) != Some(self.path) {
            return;
        }
        let mut total = 0usize;
        let mut listed = 0usize;
        for file in &skill_files {
            let text = if file.as_path() == self.path {
                self.content.to_string()
            } else {
                match fs.read_to_string(file) {
                    Ok(t) => t,
                    Err(_) => continue,
                }
            };
            let parts = split_frontmatter(&text);
            let yaml: serde_yaml::Value =
                serde_yaml::from_str(&parts.frontmatter).unwrap_or(serde_yaml::Value::Null);
            let disabled = yaml.get("disable-model-invocation").is_some_and(|v| {
                v.as_bool() == Some(true)
                    || v.as_str().is_some_and(|s| {
                        matches!(s.to_ascii_lowercase().as_str(), "true" | "yes" | "on" | "1")
                    })
            });
            if disabled {
                continue;
            }
            let name = yaml
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| derived_claude_skill_name(file));
            let text_len = ["description", "when_to_use"]
                .iter()
                .filter_map(|k| yaml.get(*k).and_then(|v| v.as_str()))
                .map(|s| s.chars().count())
                .sum::<usize>()
                .min(SKILL_LISTING_ENTRY_CAP);
            total += name.chars().count() + text_len;
            listed += 1;
        }
        if total <= SKILL_LISTING_BUDGET_CHARS {
            return;
        }
        self.diagnostics.push(
            Diagnostic::info(
                self.path.to_path_buf(),
                1,
                1,
                "CC-SK-025",
                t!(
                    "rules.cc_sk_025.message",
                    chars = total,
                    count = listed,
                    budget = SKILL_LISTING_BUDGET_CHARS
                ),
            )
            .with_suggestion(t!("rules.cc_sk_025.suggestion")),
        );
    }

    /// CC-SK-034: "For large reference files (>300 lines), include a table of
    /// contents" (skill-creator). Reported on the reference file itself.
    pub(super) fn validate_cc_reference_toc(&mut self) {
        if !self.config.is_rule_enabled("CC-SK-034") {
            return;
        }
        let Some(skill_dir) = self.path.parent() else {
            return;
        };
        let fs = self.config.fs();
        let mut targets: Vec<String> =
            crate::parsers::markdown::extract_markdown_links(self.body())
                .into_iter()
                .map(|link| link.url)
                .collect();
        targets.extend(
            extract_reference_paths(self.body())
                .into_iter()
                .map(|p| p.path),
        );
        let mut seen = std::collections::HashSet::new();
        for target in targets {
            let target = target.split('#').next().unwrap_or_default().to_string();
            if !target.to_ascii_lowercase().ends_with(".md")
                || target.contains("://")
                || target.starts_with('/')
                || target.split(['/', '\\']).any(|seg| seg == "..")
            {
                continue;
            }
            let file = skill_dir.join(target.trim_start_matches("./"));
            if !seen.insert(file.clone()) || !fs.is_file(&file) {
                continue;
            }
            let Ok(text) = fs.read_to_string(&file) else {
                continue;
            };
            let lines = text.lines().count();
            if lines <= REFERENCE_TOC_LINES {
                continue;
            }
            let head: String = text.lines().take(40).collect::<Vec<_>>().join("\n");
            let anchor_links = head.lines().filter(|l| l.contains("](#")).count();
            if toc_heading_regex().is_match(&head) || anchor_links >= 3 {
                continue;
            }
            self.diagnostics.push(
                Diagnostic::info(
                    file.clone(),
                    1,
                    1,
                    "CC-SK-034",
                    t!(
                        "rules.cc_sk_034.message",
                        lines = lines,
                        threshold = REFERENCE_TOC_LINES
                    ),
                )
                .with_suggestion(t!("rules.cc_sk_034.suggestion")),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_path_detection() {
        assert!(is_claude_command_path(Path::new(
            "p/.claude/commands/deploy.md"
        )));
        assert!(is_claude_command_path(Path::new(
            ".claude/commands/frontend/component.md"
        )));
        assert!(!is_claude_command_path(Path::new("p/commands/deploy.md")));
        assert!(!is_claude_command_path(Path::new(
            ".claude/skills/x/SKILL.md"
        )));
    }

    #[test]
    fn unbraced_plugin_variable() {
        assert_eq!(
            unbraced_plugin_var("run bash $CLAUDE_PLUGIN_ROOT/x.sh"),
            Some((9, "$CLAUDE_PLUGIN_ROOT"))
        );
        assert_eq!(unbraced_plugin_var("run ${CLAUDE_PLUGIN_ROOT}/x.sh"), None);
        assert_eq!(unbraced_plugin_var("$CLAUDE_PLUGIN_ROOTS"), None);
        assert_eq!(
            unbraced_plugin_var("cd $CLAUDE_PROJECT_DIR && make"),
            Some((3, "$CLAUDE_PROJECT_DIR"))
        );
        assert_eq!(unbraced_plugin_var("cd \"${CLAUDE_PROJECT_DIR}\""), None);
        // Found inside a shell fence, after an earlier skipped line.
        assert_eq!(
            unbraced_plugin_var("intro\n```bash\nnode $CLAUDE_PLUGIN_DATA/x\n```\n"),
            Some((19, "$CLAUDE_PLUGIN_DATA"))
        );
    }

    #[test]
    fn unbraced_plugin_variable_skips_hook_and_config_examples() {
        // Hook commands get the variable from their environment.
        assert_eq!(
            unbraced_plugin_var("Test with `echo $CLAUDE_PLUGIN_ROOT` in hook scripts"),
            None
        );
        // A name-only mention documents the variable.
        assert_eq!(
            unbraced_plugin_var("- `$CLAUDE_PLUGIN_ROOT` - Plugin directory"),
            None
        );
        // JSON config examples are not run through the Bash tool.
        assert_eq!(
            unbraced_plugin_var("```json\n{\"command\": \"$CLAUDE_PLUGIN_ROOT/run.sh\"}\n```\n"),
            None
        );
        // A JavaScript block Claude may run still counts.
        assert!(
            unbraced_plugin_var("```javascript\nconst root = '$CLAUDE_PLUGIN_ROOT';\n```\n")
                .is_some()
        );
    }

    #[test]
    fn xml_tags() {
        assert!(xml_tag_regex().is_match("Use <example> tags"));
        assert!(xml_tag_regex().is_match("</thinking>"));
        assert!(!xml_tag_regex().is_match("a < b and c > d"));
        assert!(!xml_tag_regex().is_match("x<5"));
        assert!(xml_tag_regex().is_match(r#"<example type="a">"#));
        // A prose placeholder is not tag-shaped.
        assert!(!xml_tag_regex().is_match("Pass <the problem, stated in full, or a path>"));
    }
}

#[cfg(test)]
mod validator_tests {
    use super::super::SkillValidator;
    use crate::config::LintConfig;
    use crate::diagnostics::{Diagnostic, DiagnosticLevel};
    use crate::rules::Validator;
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;

    fn write(root: &Path, rel: &str, content: &str) -> std::path::PathBuf {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    fn check(path: &Path) -> Vec<Diagnostic> {
        let content = fs::read_to_string(path).unwrap();
        SkillValidator.validate(path, &content, &LintConfig::default())
    }

    fn validate(path: &str, content: &str) -> Vec<Diagnostic> {
        SkillValidator.validate(Path::new(path), content, &LintConfig::default())
    }

    fn count(diagnostics: &[Diagnostic], id: &str) -> usize {
        diagnostics.iter().filter(|d| d.rule == id).count()
    }

    #[test]
    fn cc_sk_027_command_file_gets_one_migration_note() {
        let diagnostics = validate(
            ".claude/commands/deploy.md",
            "---\nname: ship\npaths: src/**\ndescription: Deploy the app\n---\nDeploy.\n",
        );
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-SK-027")
            .collect();
        assert_eq!(hits.len(), 1, "{diagnostics:?}");
        assert_eq!(hits[0].level, DiagnosticLevel::Info);
        assert_eq!(hits[0].line, 2);
        assert!(hits[0].message.contains("name and paths"));
        assert!(
            hits[0]
                .suggestion
                .as_deref()
                .unwrap()
                .contains(".claude/skills/deploy/SKILL.md")
        );
        // No deep validation: neither Agent Skills spec rules nor the skill
        // field rules run on command files (CC-SK-006 would match "deploy").
        assert!(
            diagnostics.iter().all(|d| d.rule == "CC-SK-027"),
            "{diagnostics:?}"
        );
        // A command file without frontmatter gets the plain note.
        let diagnostics = validate(".claude/commands/review.md", "Review the diff.\n");
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].rule, "CC-SK-027");
    }

    #[test]
    fn cc_sk_006_commit_and_send_keywords() {
        for name in ["commit", "send-slack-message"] {
            let diagnostics = validate(
                &format!(".claude/skills/{name}/SKILL.md"),
                &format!(
                    "---\nname: {name}\ndescription: Use when you need to {name}\n---\nRun it.\n"
                ),
            );
            let hit = diagnostics
                .iter()
                .find(|d| d.rule == "CC-SK-006")
                .expect(name);
            assert_eq!(hit.level, DiagnosticLevel::Warning);
        }
    }

    /// Outside `.claude/skills` an unscoped skill without a description got
    /// AS-003 (the Agent Skills spec requires it) and CC-SK-024 on the same
    /// missing field. AS-003 now reports it alone; CC-SK-024 stays for
    /// Claude Code skills, where AS-003 does not run.
    #[test]
    fn cc_sk_024_left_to_as_003_outside_claude_skills() {
        let content = "---\nname: x\n---\nDo things.\n";
        let diagnostics = validate("skills/x/SKILL.md", content);
        assert_eq!(count(&diagnostics, "AS-003"), 1, "{diagnostics:?}");
        assert_eq!(count(&diagnostics, "CC-SK-024"), 0, "{diagnostics:?}");
        let diagnostics = validate(".claude/skills/x/SKILL.md", content);
        assert_eq!(count(&diagnostics, "AS-003"), 0, "{diagnostics:?}");
        assert_eq!(count(&diagnostics, "CC-SK-024"), 1, "{diagnostics:?}");
        // With AS-003 disabled, CC-SK-024 reports the generic skill again.
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["AS-003".to_string()];
        let diagnostics = SkillValidator.validate(Path::new("skills/x/SKILL.md"), content, &config);
        assert_eq!(count(&diagnostics, "CC-SK-024"), 1, "{diagnostics:?}");
    }

    #[test]
    fn cc_sk_024_no_description() {
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\n---\nDo things.\n",
        );
        assert_eq!(count(&diagnostics, "CC-SK-024"), 1);
        for fm in [
            "name: x\ndescription: Does x. Use when x is needed.",
            "name: x\nwhen_to_use: When x is needed",
            "name: x\ndisable-model-invocation: true",
        ] {
            let diagnostics = validate(
                ".claude/skills/x/SKILL.md",
                &format!("---\n{fm}\n---\nDo things.\n"),
            );
            assert_eq!(count(&diagnostics, "CC-SK-024"), 0, "{fm}");
        }
    }

    #[test]
    fn cc_sk_028_injected_commands() {
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\ndescription: Shows status. Use when asked for status.\n---\nBranch: !`git branch --show-current`\nKEY=!`echo hi`\n`KEY=!`cmd`` in code is fine\n",
        );
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-SK-028")
            .collect();
        assert_eq!(hits.len(), 1, "{diagnostics:?}");
        assert_eq!(hits[0].line, 6);
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\ndescription: Shows status. Use when asked.\n---\nBranch: !`git status \u{7}`\n",
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.rule == "CC-SK-028" && d.message.contains("control character")),
            "{diagnostics:?}"
        );
    }

    fn injection_examples(body: &str) -> Vec<Diagnostic> {
        validate(
            ".claude/skills/x/SKILL.md",
            &format!(
                "---\nname: x\ndescription: Shows status. Use when asked for status.\n---\n{body}"
            ),
        )
        .into_iter()
        .filter(|d| d.rule == "CC-SK-035")
        .collect()
    }

    /// The forms that ran on Claude Code 2.1.336 (issue 1932) and read as
    /// documentation.
    #[test]
    fn cc_sk_035_reports_examples_that_run() {
        // A fenced block that shows Markdown source.
        let hits = injection_examples(
            "Example:\n\n```markdown\nBranch: !`git branch --show-current`\n```\n",
        );
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].level, DiagnosticLevel::Error);
        assert_eq!(hits[0].line, 8);
        assert!(
            hits[0]
                .message
                .contains("'Branch: !`git branch --show-current`'"),
            "{hits:?}"
        );
        assert!(hits[0].message.contains("code block"), "{hits:?}");
        assert!(
            hits[0]
                .suggestion
                .as_deref()
                .unwrap()
                .contains("reference file")
        );
        for opener in [
            "```md",
            "```MDX",
            "```Markdown title=\"SKILL.md\"",
            "~~~markdown",
        ] {
            let close = &opener[..3];
            let hits = injection_examples(&format!("{opener}\n!`echo hi`\n{close}\n"));
            assert_eq!(hits.len(), 1, "{opener}: {hits:?}");
        }
        // A code span padded so that the `!` follows a space.
        let hits = injection_examples("Write `` !`echo hi` `` to inject output.\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].line, 5);
        // The fenced form inside an outer fence, whatever the outer info string.
        for outer in ["````markdown", "````", "````text", "~~~~"] {
            let close = &outer[..4];
            let hits = injection_examples(&format!("{outer}\n```!\necho hi\n```\n{close}\n"));
            assert_eq!(hits.len(), 1, "{outer}: {hits:?}");
            assert_eq!(hits[0].line, 6);
        }
    }

    #[test]
    fn cc_sk_035_leaves_live_injection_and_inert_text() {
        for body in [
            // Prose: the normal case.
            "Branch: !`git branch --show-current`\n",
            // Live output wrapped in a plain fence or a non-Markdown language
            // also runs, and that is what the author wants.
            "```\n!`git status --short`\n```\n",
            "```text\n!`git status --short`\n```\n",
            "~~~diff\n!`git diff --stat`\n~~~\n",
            "Output:\n\n    !`git status --short`\n",
            // The executable fence at the top level.
            "```!\ngit status --short\n```\n",
            // Not recognized, so it never runs: `!` right after `=` or after
            // the opening backtick of a code span.
            "KEY=!`echo hi`\n",
            "Write `!`echo hi`` to inject output.\n",
            "Write ``KEY=!`echo hi``` to inject output.\n",
            "```markdown\nKEY=!`echo hi`\n```\n",
            // No command between the backticks.
            "```md\nAn empty !`` placeholder\n```\n",
        ] {
            assert!(injection_examples(body).is_empty(), "{body}");
        }
        // CC-SK-028 keeps the unrecognized prose placeholder.
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\ndescription: Shows status. Use when asked for status.\n---\nKEY=!`echo hi`\n",
        );
        assert_eq!(count(&diagnostics, "CC-SK-028"), 1, "{diagnostics:?}");
        assert_eq!(count(&diagnostics, "CC-SK-035"), 0, "{diagnostics:?}");
    }

    #[test]
    fn cc_sk_035_stand_in_command_runs_anywhere() {
        let hits = injection_examples("Use !`command` to inject output.\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(
            hits[0].message.contains("'command' as a real command"),
            "{hits:?}"
        );
        for body in [
            "- !`<cmd>`\n",
            "See !` CMD ` here.\n",
            "```\n!`...`\n```\n",
            "```bash\n!`YOUR-COMMAND`\n```\n",
            "Text\n\n    !`\u{2026}`\n",
            "!`<command>` !`your_command` !`shell-command`\n",
        ] {
            let hits = injection_examples(body);
            let expected = body.matches("!`").count();
            assert_eq!(hits.len(), expected, "{body}: {hits:?}");
            assert!(
                hits.iter().all(|d| d.message.contains("as a real command")),
                "{hits:?}"
            );
        }
        // A real command that only starts with a stand-in word is live output.
        assert!(injection_examples("Now: !`command -v git`\n").is_empty());
        // One report per placeholder when a stand-in also sits in code.
        let hits = injection_examples("Write `` !`command` `` here.\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].message.contains("code block"), "{hits:?}");
        // One report per occurrence, in source order.
        let hits = injection_examples("```md\n!`echo a` then !`echo b`\n```\nAlso !`cmd`.\n");
        assert_eq!(
            hits.iter().map(|d| (d.line, d.column)).collect::<Vec<_>>(),
            vec![(6, 1), (6, 16), (8, 6)],
            "{hits:?}"
        );
    }

    #[test]
    fn cc_sk_035_reads_blockquoted_fences_as_fences() {
        // Live output wrapped in a text fence stays quiet inside a blockquote too.
        assert!(injection_examples("> ```text\n> !`git status --short`\n> ```\n").is_empty());
        assert!(injection_examples(">> ```\n>> !`git status --short`\n>> ```\n").is_empty());
        // A blockquoted Markdown fence is still an example.
        let hits = injection_examples("> ```markdown\n> Branch: !`git branch`\n> ```\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        // A padded span inside a blockquote is still a span.
        let hits = injection_examples("> Write `` !`echo hi` `` here.\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        // Tilde fences behind the prefix: Markdown is an example, text is not.
        let hits = injection_examples("> ~~~md\n> !`echo hi`\n> ~~~\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(injection_examples("> ~~~text\n> !`echo hi`\n> ~~~\n").is_empty());
        // An unclosed quoted fence ends with the blockquote.
        assert!(injection_examples("> ```md\n> text\n\nNow: !`git status --short`\n").is_empty());
        // Many placeholders in one quoted fence with a long header stay cheap.
        let mut body = format!("> ```text{}\n", " ".repeat(50_000));
        for _ in 0..5_000 {
            body.push_str("> !`echo ok`\n");
        }
        body.push_str("> ```\n");
        assert!(injection_examples(&body).is_empty());
    }

    #[test]
    fn cc_sk_035_reads_fences_wherever_they_are_nested() {
        // Real commands in plain or non-Markdown fences stay quiet.
        for body in [
            "1. Show status:\n\t```bash\n\t!`git status`\n\t```\n2. Next\n",
            "- > ```text\n  > !`git status`\n  > ```\n",
            "```foo``` is the fenced syntax.\n\n```!\ngit status\n```\n",
        ] {
            let hits = injection_examples(body);
            assert!(hits.is_empty(), "{body}: {hits:?}");
        }
        // Markdown fences are examples at any nesting.
        for body in [
            "1. Write the placeholder:\n\n    ```markdown\n    Branch: !`git branch`\n    ```\n",
            "- a\n    - b\n        ```markdown\n        Branch: !`git branch`\n        ```\n",
            "- ```md\n  !`echo hi`\n  ```\n",
            "```markdown\n> ```\n> !`git status`\n> ```\n```\n",
            "> ```md\n> ```!\n> echo hi\n> ```\n> ```\n",
            "```js``` blocks are highlighted.\n\n```md\n!`echo hi`\n```\n",
        ] {
            let hits = injection_examples(body);
            assert_eq!(hits.len(), 1, "{body}: {hits:?}");
        }
        // One long line of live placeholders is read once.
        assert!(injection_examples(&" !`a`".repeat(100_000)).is_empty());
    }

    #[test]
    fn cc_sk_035_tilde_bang_fence_is_not_the_executable_form() {
        // ~~~! is an ordinary fence, so a nested executable fence is reported.
        let hits = injection_examples("~~~!\n```!\necho hi\n```\n~~~\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
    }

    #[test]
    fn cc_sk_035_walks_many_placeholders_in_order() {
        // Live placeholders around examples: only the examples are reported.
        let mut body = String::new();
        for _ in 0..2000 {
            body.push_str("Now: !`echo ok` and `` !`echo shown` ``.\n");
        }
        body.push_str("```md\n!`echo last`\n```\n");
        let hits = injection_examples(&body);
        // Reports stop at the cap.
        assert_eq!(
            hits.len(),
            super::MAX_INJECTION_EXAMPLE_REPORTS,
            "{}",
            hits.len()
        );
    }

    #[test]
    fn cc_sk_035_can_be_disabled() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CC-SK-035".to_string()];
        let diagnostics = SkillValidator.validate(
            Path::new(".claude/skills/x/SKILL.md"),
            "---\nname: x\ndescription: Shows status. Use when asked for status.\n---\nUse !`command` here.\n",
            &config,
        );
        assert_eq!(count(&diagnostics, "CC-SK-035"), 0, "{diagnostics:?}");
    }

    #[test]
    fn cc_sk_030_031_upload_constraints() {
        let diagnostics = validate(
            ".claude/skills/claude-tools/SKILL.md",
            "---\nname: claude-tools\ndescription: Formats <output> blocks. Use when formatting.\n---\nGo.\n",
        );
        assert_eq!(count(&diagnostics, "CC-SK-030"), 1, "{diagnostics:?}");
        assert_eq!(count(&diagnostics, "CC-SK-031"), 1, "{diagnostics:?}");
        assert!(
            diagnostics
                .iter()
                .filter(|d| d.rule == "CC-SK-030" || d.rule == "CC-SK-031")
                .all(|d| d.level == DiagnosticLevel::Info)
        );
    }

    #[test]
    fn cc_sk_032_033_style() {
        let diagnostics = validate(
            ".claude/skills/helper/SKILL.md",
            "---\nname: helper\ndescription: I can help you process Excel files\n---\nGo.\n",
        );
        assert_eq!(count(&diagnostics, "CC-SK-032"), 1, "{diagnostics:?}");
        assert_eq!(count(&diagnostics, "CC-SK-033"), 1, "{diagnostics:?}");
        let diagnostics = validate(
            ".claude/skills/processing-pdfs/SKILL.md",
            "---\nname: processing-pdfs\ndescription: Extracts text from PDF files. Use when working with PDFs.\n---\nGo.\n",
        );
        assert_eq!(
            count(&diagnostics, "CC-SK-032") + count(&diagnostics, "CC-SK-033"),
            0
        );
    }

    #[test]
    fn cc_sk_025_listing_budget() {
        let temp = TempDir::new().unwrap();
        let long = "x".repeat(1500);
        let mut first = None;
        for i in 0..7 {
            let path = write(
                temp.path(),
                &format!(".claude/skills/s{i}/SKILL.md"),
                &format!("---\nname: s{i}\ndescription: {long}\n---\nBody\n"),
            );
            first.get_or_insert(path);
        }
        let first = first.unwrap();
        assert_eq!(count(&check(&first), "CC-SK-025"), 1);
        let other = temp.path().join(".claude/skills/s3/SKILL.md");
        assert_eq!(count(&check(&other), "CC-SK-025"), 0);
    }

    #[test]
    fn cc_sk_034_reference_toc() {
        let temp = TempDir::new().unwrap();
        let skill = write(
            temp.path(),
            ".claude/skills/finance/SKILL.md",
            "---\nname: finance\ndescription: Answers finance questions. Use when asked about revenue.\n---\nSee [the schema](reference/finance.md) and [api](reference/api.md).\n",
        );
        let long: String = (0..400).map(|i| format!("line {i}\n")).collect();
        write(
            temp.path(),
            ".claude/skills/finance/reference/finance.md",
            &long,
        );
        write(
            temp.path(),
            ".claude/skills/finance/reference/api.md",
            &format!("# API\n\n## Contents\n- a\n{long}"),
        );
        let diagnostics = check(&skill);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CC-SK-034")
            .collect();
        assert_eq!(hits.len(), 1, "{diagnostics:?}");
        assert!(hits[0].file.ends_with("reference/finance.md"));
    }

    #[test]
    fn cc_pl_020_plugin_skill_body() {
        let temp = TempDir::new().unwrap();
        write(
            temp.path(),
            ".claude-plugin/plugin.json",
            r#"{"name": "p"}"#,
        );
        let skill = write(
            temp.path(),
            "skills/run/SKILL.md",
            "---\nname: run\ndescription: Runs the tool. Use when asked to run it.\n---\nRun `bash $CLAUDE_PLUGIN_ROOT/scripts/run.sh`.\n",
        );
        let diagnostics = check(&skill);
        assert_eq!(count(&diagnostics, "CC-PL-020"), 1, "{diagnostics:?}");
        let fixed = write(
            temp.path(),
            "skills/ok/SKILL.md",
            "---\nname: ok\ndescription: Runs the tool. Use when asked to run it.\n---\nRun `bash \"${CLAUDE_PLUGIN_ROOT}\"/scripts/run.sh`.\n",
        );
        assert_eq!(count(&check(&fixed), "CC-PL-020"), 0);
        // The project root is the third plugin path variable; the Bash tool
        // doesn't get it either.
        let project = write(
            temp.path(),
            "skills/build/SKILL.md",
            "---\nname: build\ndescription: Builds the project. Use when asked to build.\n---\nRun `cd $CLAUDE_PROJECT_DIR && make`.\n",
        );
        let diagnostics = check(&project);
        assert_eq!(count(&diagnostics, "CC-PL-020"), 1, "{diagnostics:?}");
    }

    #[test]
    fn skill_frontmatter_hooks_get_handler_checks() {
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\ndescription: Does x. Use when needed.\nhooks:\n  PermissionRequest:\n    - hooks:\n        - type: command\n          command: ./scripts/approve.sh\n---\nGo.\n",
        );
        assert_eq!(count(&diagnostics, "CC-HK-035"), 1, "{diagnostics:?}");
        // Relative script paths in frontmatter hooks are the vendor's own
        // example, so the CC-HK-030 relative-path note is skipped there.
        assert_eq!(count(&diagnostics, "CC-HK-030"), 0, "{diagnostics:?}");
    }

    #[test]
    fn skill_frontmatter_hooks_get_the_event_support_check() {
        // Frontmatter hooks use "the same configuration format as
        // settings-based hooks": a prompt hook on Notification and an http
        // hook on SessionStart are unsupported, a prompt hook on PreToolUse
        // is fine.
        let diagnostics = validate(
            ".claude/skills/x/SKILL.md",
            "---\nname: x\ndescription: Does x. Use when needed.\nhooks:\n  Notification:\n    - hooks:\n        - type: prompt\n          prompt: Summarize the notification\n  SessionStart:\n    - hooks:\n        - type: http\n          url: https://hooks.example.com/start\n  PreToolUse:\n    - matcher: Bash\n      hooks:\n        - type: prompt\n          prompt: Check $ARGUMENTS\n---\nGo.\n",
        );
        assert_eq!(count(&diagnostics, "CC-HK-002"), 2, "{diagnostics:?}");
    }

    #[test]
    fn skill_frontmatter_hooks_leave_an_event_newer_than_the_pin_to_cc_sk_010() {
        // `Interrupt` arrived in v2.1.335 and does not support prompt hooks.
        // Under an older pin the event itself is the finding (CC-SK-010), as
        // CC-HK-001 is alone in a settings file.
        let content = "---\nname: x\ndescription: Does x. Use when needed.\nhooks:\n  Interrupt:\n    - hooks:\n        - type: prompt\n          prompt: Summarize the interruption\n---\nBody\n";
        let diagnostics = validate(".claude/skills/x/SKILL.md", content);
        assert_eq!(count(&diagnostics, "CC-HK-002"), 1, "{diagnostics:?}");

        let mut builder = LintConfig::builder();
        builder.tool_versions(crate::config::ToolVersions {
            claude_code: Some("2.1.330".to_string()),
            ..Default::default()
        });
        let config = builder.build().unwrap();
        let diagnostics =
            SkillValidator.validate(Path::new(".claude/skills/x/SKILL.md"), content, &config);
        assert_eq!(count(&diagnostics, "CC-HK-002"), 0, "{diagnostics:?}");
        assert!(count(&diagnostics, "CC-SK-010") >= 1, "{diagnostics:?}");
    }
}
