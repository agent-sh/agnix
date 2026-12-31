//! Skill file validation

use crate::schemas::kiro_json::LineIndex;
use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, Fix},
    parsers::frontmatter::{FrontmatterParts, claude_code_yaml, split_frontmatter},
    regex_util::static_regex,
    rules::hooks::{event_known_to_pin, valid_events_for_pin},
    rules::per_client_skill::{SkillClient, claude_skill_rules_apply, resolve_skill_client},
    rules::{Validator, ValidatorMetadata},
    schemas::skill::{
        SkillSchema, VALID_EFFORT_LEVELS, VALID_SHELLS, deserialize_optional_bool_alias,
        is_bool_alias_value, is_valid_skill_model, parse_skill_name_parts,
    },
    validation::{is_valid_mcp_tool_format, split_tool_list},
};
use regex::Regex;
use rust_i18n::t;
use serde::{Deserialize, de::IgnoredAny};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod claude_ext;
mod helpers;
pub(crate) use claude_ext::{AgentNamesCache, is_claude_command_path, unbraced_plugin_var};
use helpers::*;
mod portable;
#[cfg(feature = "filesystem")]
pub(crate) use portable::skill_name;

/// Deserialize `allowed-tools` from either a space-separated string or a YAML
/// list (joined with spaces). Returns `None` when the field is absent or null.
fn de_string_or_space_seq<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrSeq {
        Str(String),
        Seq(Vec<String>),
    }
    let value = Option::<StringOrSeq>::deserialize(deserializer)?;
    Ok(value.map(|v| match v {
        StringOrSeq::Str(s) => s,
        StringOrSeq::Seq(items) => items.join(" "),
    }))
}

/// Deserialize `argument-hint` from a string or a YAML list. Claude Code
/// documents hints such as `[issue-number]`, and written unquoted
/// (`argument-hint: [issue-number]`) YAML reads that as a list; each item is
/// put back in brackets so the hint reads as written. Returns `None` when the
/// field is absent or null.
fn de_argument_hint<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Hint {
        Str(String),
        Seq(Vec<serde_yaml::Value>),
    }
    let value = Option::<Hint>::deserialize(deserializer)?;
    Ok(value.map(|hint| match hint {
        Hint::Str(s) => s,
        Hint::Seq(items) => items
            .iter()
            .map(|item| match item {
                serde_yaml::Value::String(s) => format!("[{s}]"),
                other => format!(
                    "[{}]",
                    serde_yaml::to_string(other).unwrap_or_default().trim()
                ),
            })
            .collect::<Vec<_>>()
            .join(" "),
    }))
}

/// True when `[tool_versions] opencode` pins OpenCode 2 or later. OpenCode 2
/// takes the skill ID from the file path ("The frontmatter name is only a
/// display label") and "does not enforce" the name pattern, the 1-64
/// character limit, a name-directory match or a description length; OpenCode
/// 1 enforces them, so an unpinned OpenCode skill keeps the spec checks.
fn opencode_2_pinned(config: &crate::config::LintConfig) -> bool {
    config
        .get_opencode_version()
        .and_then(|version| {
            version
                .trim()
                .trim_start_matches(['v', 'V'])
                .split(['.', '-', '+'])
                .next()?
                .parse::<u64>()
                .ok()
        })
        .is_some_and(|major| major >= 2)
}

fn de_metadata_value<'de, D>(deserializer: D) -> Result<Option<serde_yaml::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Preserve an explicitly null value so it still fails the map contract;
    // an omitted metadata field is optional.
    serde_yaml::Value::deserialize(deserializer).map(Some)
}

#[derive(Debug, Default, Deserialize)]
struct SkillFrontmatter {
    name: Option<String>,
    description: Option<String>,
    /// Claude Code: "Appended to `description` in the skill listing and
    /// counts toward the 1,536-character cap" (AS-008, AS-020).
    when_to_use: Option<String>,
    license: Option<String>,
    compatibility: Option<String>,
    // Claude Code accepts a free-form YAML map; the generic Agent Skills
    // schema requires string keys and values. Validate after client detection.
    #[serde(default, deserialize_with = "de_metadata_value")]
    metadata: Option<serde_yaml::Value>,
    // Claude Code accepts `allowed-tools` as a space-separated string OR a YAML
    // list; agentskills.io documents a space-separated string. Deserialize both
    // shapes (a list is joined with spaces) so a list never trips AS-016
    // (skill parse error).
    #[serde(
        rename = "allowed-tools",
        default,
        deserialize_with = "de_string_or_space_seq"
    )]
    allowed_tools: Option<String>,
    #[serde(
        rename = "disallowed-tools",
        default,
        deserialize_with = "de_string_or_space_seq"
    )]
    disallowed_tools: Option<String>,
    #[serde(
        rename = "argument-hint",
        default,
        deserialize_with = "de_argument_hint"
    )]
    argument_hint: Option<String>,
    #[serde(
        rename = "arguments",
        default,
        deserialize_with = "de_string_or_space_seq"
    )]
    arguments: Option<String>,
    #[serde(
        rename = "disable-model-invocation",
        default,
        deserialize_with = "deserialize_optional_bool_alias"
    )]
    disable_model_invocation: Option<bool>,
    #[serde(
        rename = "user-invocable",
        default,
        deserialize_with = "deserialize_optional_bool_alias"
    )]
    user_invocable: Option<bool>,
    model: Option<String>,
    context: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_bool_alias")]
    background: Option<bool>,
    agent: Option<String>,
    effort: Option<String>,
    paths: Option<serde_yaml::Value>,
    shell: Option<String>,
}

#[derive(Debug, Clone)]
struct PathMatch {
    path: String,
    start: usize,
}

static_regex!(fn name_format_regex, r"^[a-z0-9]+(-[a-z0-9]+)*$");
static_regex!(fn consecutive_hyphen_regex, r"-{2,}");
static_regex!(fn reference_path_regex, "(?i)\\b(?:references?|refs|scripts|assets)[/\\\\][^\\s)\\]}>\"'`]+");
#[cfg(test)]
static_regex!(fn plain_bash_regex, r"\bBash\b");
static_regex!(fn imperative_verb_regex, r"(?i)\b(run|execute|create|build|deploy|install|configure|update|delete|remove|add|write|read|check|test|validate|ensure|make|use|call|invoke|start|stop|send|fetch|generate|implement|fix|analyze|review|search|find|move|copy|replace|push|pull|commit|clean|format|lint|parse|process|handle|prepare|download|upload|export|import|open|save|load|connect|verify|apply|enable|disable)\b");
static_regex!(fn indexed_arguments_regex, r"\$ARGUMENTS\[\d+\]");
// `$N` shorthand for `$ARGUMENTS[N]`, e.g. `$0`. Restricted to a single digit,
// matching the documented examples (`$0` for the first argument, `$1` for the
// second): allowing `\d+` made prose dollar amounts like `$500` read as
// positional argument 500. A skill needing a tenth argument would use the
// explicit `$ARGUMENTS[N]` form. Requires a non-word, non-`$` char before the
// `$` so `x$3y` and `${CLAUDE_SKILL_DIR}` are not mistaken for it.
static_regex!(fn positional_shorthand_regex, r"(?:^|[^\w$])\$([0-9])\b");

/// Returns true if the byte at `pos` is preceded by an odd number of
/// backslashes, so `\$1` is escaped while `\\$1` is not.
fn is_backslash_escaped_at(bytes: &[u8], pos: usize) -> bool {
    bytes[..pos]
        .iter()
        .rev()
        .take_while(|&&b| b == b'\\')
        .count()
        % 2
        == 1
}

fn is_valid_name_segment(segment: &str) -> bool {
    segment.chars().count() <= 64 && name_format_regex().is_match(segment)
}

fn is_valid_skill_name(name: &str) -> bool {
    let Some(parts) = parse_skill_name_parts(name) else {
        return false;
    };

    parts.plugin.is_none_or(is_valid_name_segment) && is_valid_name_segment(parts.skill)
}

/// A character Claude Code refuses in a skill `name`, per the skills page:
/// zero-width or control characters, private-use characters, characters that
/// change text direction, blanks other than one plain space between words,
/// and `<` or `>`. Returns a short description of the first one found.
fn claude_refused_name_character(name: &str) -> Option<&'static str> {
    if name.starts_with(char::is_whitespace) || name.ends_with(char::is_whitespace) {
        return Some("a leading or trailing space");
    }
    if name.contains("  ") {
        return Some("two spaces in a row");
    }
    for ch in name.chars() {
        let code = ch as u32;
        if ch == '<' || ch == '>' {
            return Some("'<' or '>'");
        }
        if ch.is_control() || matches!(code, 0x200B..=0x200D | 0x2060 | 0xFEFF) {
            return Some("a zero-width or control character");
        }
        if matches!(code, 0x200E | 0x200F | 0x061C | 0x202A..=0x202E | 0x2066..=0x2069) {
            return Some("a character that changes text direction");
        }
        if matches!(code, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD) {
            return Some("a private-use character");
        }
        if ch.is_whitespace() && ch != ' ' {
            return Some("a blank other than a plain space");
        }
    }
    None
}

/// Claude Code's skill listing cap for `description` plus `when_to_use`:
/// `skillListingMaxDescChars` from the nearest `.claude/settings.local.json`
/// or `.claude/settings.json` above the skill (the key has "Scope: Any
/// file"), else the documented default of 1,536.
fn claude_skill_listing_cap(path: &Path, config: &crate::config::LintConfig) -> usize {
    const DEFAULT_CAP: usize = 1536;
    let fs = config.fs();
    let mut dirs: Vec<PathBuf> = path
        .ancestors()
        .skip(1)
        .filter_map(|dir| {
            if dir.file_name().and_then(|n| n.to_str()) == Some(".claude") {
                Some(dir.to_path_buf())
            } else {
                let candidate = dir.join(".claude");
                fs.is_dir(&candidate).then_some(candidate)
            }
        })
        .collect();
    dirs.dedup();
    for dir in dirs {
        for file in ["settings.local.json", "settings.json"] {
            let Ok(text) = fs.read_to_string(&dir.join(file)) else {
                continue;
            };
            if let Some(cap) = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v.get("skillListingMaxDescChars").and_then(|c| c.as_u64()))
                .and_then(|c| usize::try_from(c).ok())
                .filter(|c| *c > 0)
            {
                return cap;
            }
        }
    }
    DEFAULT_CAP
}

fn skill_name_has_edge_hyphen(name: &str) -> bool {
    let Some(parts) = parse_skill_name_parts(name) else {
        return name.starts_with('-') || name.ends_with('-');
    };

    parts
        .plugin
        .is_some_and(|plugin| plugin.starts_with('-') || plugin.ends_with('-'))
        || parts.skill.starts_with('-')
        || parts.skill.ends_with('-')
}

fn skill_name_has_consecutive_hyphen(name: &str) -> bool {
    let Some(parts) = parse_skill_name_parts(name) else {
        return name.contains("--");
    };

    parts.plugin.is_some_and(|plugin| plugin.contains("--")) || parts.skill.contains("--")
}

fn fixed_skill_name(name: &str) -> String {
    let Some(parts) = parse_skill_name_parts(name) else {
        return convert_to_kebab_case(name);
    };

    match parts.plugin {
        Some(plugin) => {
            let fixed_plugin = convert_to_kebab_case(plugin);
            let fixed_skill = convert_to_kebab_case(parts.skill);
            if fixed_plugin.is_empty() || fixed_skill.is_empty() {
                String::new()
            } else {
                format!("{}:{}", fixed_plugin, fixed_skill)
            }
        }
        None => convert_to_kebab_case(parts.skill),
    }
}

fn trim_skill_name_edge_hyphens(name: &str) -> String {
    let Some(parts) = parse_skill_name_parts(name) else {
        return name.trim_matches('-').to_string();
    };

    match parts.plugin {
        Some(plugin) => format!(
            "{}:{}",
            plugin.trim_matches('-'),
            parts.skill.trim_matches('-')
        ),
        None => parts.skill.trim_matches('-').to_string(),
    }
}

fn collapse_skill_name_hyphens(name: &str) -> String {
    let Some(parts) = parse_skill_name_parts(name) else {
        return consecutive_hyphen_regex()
            .replace_all(name, "-")
            .to_string();
    };

    match parts.plugin {
        Some(plugin) => format!(
            "{}:{}",
            consecutive_hyphen_regex().replace_all(plugin, "-"),
            consecutive_hyphen_regex().replace_all(parts.skill, "-")
        ),
        None => consecutive_hyphen_regex()
            .replace_all(parts.skill, "-")
            .to_string(),
    }
}

/// Valid model description for CC-SK-001 diagnostic messages
const VALID_MODELS_DESC: &str = "default, best, fable, sonnet, opus, haiku, opusplan, sonnet[1m], opus[1m], inherit, or claude-*";

/// Built-in agent types for CC-SK-005
const BUILTIN_AGENTS: &[&str] = &["Explore", "Plan", "general-purpose"];

/// Known Claude Code tool names for CC-SK-008. Union of the current built-in
/// tools reference (code.claude.com/docs/en/tools-reference, verified
/// 2026-12-23 - adds CodeHost, ListConnectors, McpEvents, ReadNotifications,
/// SearchMcpRegistry and SuggestConnectors) plus legacy/internal names kept
/// for version tolerance. Alphabetized; the lowercase propose_skills sorts
/// last.
const KNOWN_TOOLS: &[&str] = &[
    "Agent",
    "Artifact",
    "AskUserQuestion",
    "Bash",
    "CodeHost",
    "CronCreate",
    "CronDelete",
    "CronList",
    "Edit",
    "EndConversation",
    "EnterPlanMode",
    "EnterWorktree",
    "ExitPlanMode",
    "ExitWorktree",
    "Glob",
    "Grep",
    "LSP",
    "ListAgents",
    "ListConnectors",
    "ListMcpResourcesTool",
    "ListPlugins",
    "ListSkills",
    "McpEvents",
    "Monitor",
    "MultiTool",
    "NotebookEdit",
    "PowerShell",
    "PushNotification",
    "REPL",
    "Read",
    "ReadMcpResourceTool",
    "ReadNotifications",
    "RemoteTrigger",
    "ReportFindings",
    "ScheduleWakeup",
    "SearchMcpRegistry",
    "SearchPlugins",
    "SearchSkills",
    "SendFeedback",
    "SendMessage",
    "SendMessageTool",
    "SendUserFile",
    "ShareOnboardingGuide",
    "Skill",
    "StatusBarMessageTool",
    "SubagentHandback",
    "SuggestConnectors",
    "SuggestPluginInstall",
    "SuggestSkills",
    "Task",
    "TaskCreate",
    "TaskGet",
    "TaskList",
    "TaskOutput",
    "TaskStop",
    "TaskUpdate",
    "TeamCreate",
    "TeamDelete",
    "TodoRead",
    "TodoWrite",
    "ToolSearch",
    "WaitForMcpServers",
    "WebFetch",
    "WebSearch",
    "Workflow",
    "Write",
    "propose_skills",
];

/// Known top-level frontmatter fields for CC-SK-017
const KNOWN_FRONTMATTER_FIELDS: &[&str] = &[
    "name",
    "description",
    // Documented Claude Code skill fields (code.claude.com/docs/en/skills,
    // verified 2026-08-09): keep this list aligned with the documented table.
    "when_to_use",
    "arguments",
    // Claude Code v2.1.186 accepts kebab-case, snake_case, and camelCase for
    // these skill metadata fields.
    "display-name",
    "display_name",
    "displayName",
    "default-enabled",
    "default_enabled",
    "defaultEnabled",
    "fallback",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
    "disallowed-tools",
    "argument-hint",
    "disable-model-invocation",
    "user-invocable",
    "model",
    "context",
    "background",
    "agent",
    "hooks",
    "effort",
    "paths",
    "shell",
];

/// Whether Claude Code knows `field` as a skill frontmatter field (the
/// CC-SK-017 list). XP-SK-001 skips fields CC-SK-017 already reports.
pub(crate) fn is_known_claude_skill_field(field: &str) -> bool {
    KNOWN_FRONTMATTER_FIELDS.contains(&field)
}

/// Convert a name to kebab-case format.
/// - Lowercase the name
/// - Replace underscores with hyphens
/// - Remove invalid characters (not a-z, 0-9, or -)
/// - Collapse consecutive hyphens
/// - Trim leading/trailing hyphens
/// - Truncate to 64 characters
pub(crate) fn convert_to_kebab_case(name: &str) -> String {
    let mut kebab = String::with_capacity(name.len());
    let mut last_was_hyphen = true; // Use to trim leading hyphens and collapse consecutive ones

    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            kebab.push(c.to_ascii_lowercase());
            last_was_hyphen = false;
        } else if matches!(c, '_' | '-' | ' ') && !last_was_hyphen {
            kebab.push('-');
            last_was_hyphen = true;
        }
        // Other characters are skipped
    }

    // Trim trailing hyphen if it exists
    if last_was_hyphen && !kebab.is_empty() {
        kebab.pop();
    }

    // Truncate and re-trim if necessary
    if kebab.len() > 64 {
        kebab.truncate(64);
        while kebab.ends_with('-') {
            kebab.pop();
        }
    }

    kebab
}

/// Find byte positions of plain "Bash" (not scoped like "Bash(...)") in content
/// Returns Vec of (start_byte, end_byte) for each occurrence
///
/// No fix uses this: the word also occurs inside the parentheses of another
/// entry (`Bash(echo Bash)`). CC-SK-007 maps the tokens of the parsed value
/// to the file instead.
#[cfg(test)]
fn find_plain_bash_positions(content: &str, search_start: usize) -> Vec<(usize, usize)> {
    let re = plain_bash_regex();

    let search_content = &content[search_start..];
    re.find_iter(search_content)
        .filter_map(|m| {
            let end_pos = search_start + m.end();
            // Check if followed by '(' - if so, it's scoped Bash, skip it
            let next_char = content.get(end_pos..end_pos + 1);
            if next_char == Some("(") {
                None // Scoped Bash like Bash(git:*), skip
            } else {
                Some((search_start + m.start(), end_pos))
            }
        })
        .collect()
}

/// Check if an agent name is valid for CC-SK-005.
///
/// The skills page: "Options include built-in agents (`Explore`, `Plan`,
/// `general-purpose`) or any custom subagent from `.claude/agents/`." A
/// custom subagent's `name` is a "Unique identifier of at most 256
/// characters, such as `code-reviewer` or `reviewer-v2`", and Claude Code
/// skips an agent file with "A `name` that starts with `-`, contains
/// `:`, or is longer than 256 characters" (sub-agents page). So any other
/// name can be a subagent's, kebab-case or not. A colon is accepted here
/// because a plugin's agents carry a scoped name such as
/// `my-plugin:code-reviewer`; each part gets the same check.
fn is_valid_agent(agent: &str) -> bool {
    if BUILTIN_AGENTS.contains(&agent) {
        return true;
    }
    // Length and the leading hyphen are checked on the value as written, the
    // way CC-AG-020 counts a subagent's `name`; trimming only finds a part
    // that is nothing but space.
    agent.split(':').all(|part| {
        !part.trim().is_empty() && !part.starts_with('-') && part.chars().count() <= 256
    })
}

/// The built-in agent that `agent` differs from only by letter case, or by
/// `_` or a space where the name has `-` (`EXPLORE`, `general_purpose`).
///
/// Claude Code compares the value exactly. The 2.1.337 build (read
/// 2026-12-06) looks the agent up with
/// `e.find((n)=>n.agentType===t)??e.find((n)=>n.prefixedType===t)`, and when
/// nothing matches it runs the skill on
/// `R.find((Ut)=>Ut.agentType==="general-purpose")??R[0]`, logging "agent
/// '...' is not available as a fork base, running on '...'". So such a
/// spelling does not select the built-in agent.
fn builtin_agent_variant(agent: &str) -> Option<&'static str> {
    if BUILTIN_AGENTS.contains(&agent) {
        return None;
    }
    let fold = |name: &str| name.trim().to_ascii_lowercase().replace(['_', ' '], "-");
    let folded = fold(agent);
    BUILTIN_AGENTS
        .iter()
        .copied()
        .find(|builtin| fold(builtin) == folded)
}

/// Validation context holding shared state for skill validation.
/// Groups related validation methods and avoids passing many parameters.
struct ValidationContext<'a> {
    /// Path to the skill file being validated
    path: &'a Path,
    /// Raw file content
    content: &'a str,
    /// Per-file lint configuration view (rule enablement, filesystem access).
    ///
    /// This MUST stay a [`PerFileLintConfig`] rather than the `&LintConfig` it
    /// derefs to: `is_rule_enabled` differs between the two, and storing the
    /// bare config here silently dropped every `[[overrides]]` block for the
    /// whole AS-*/CC-SK-* family (upstream issue #1277).
    config: &'a PerFileLintConfig<'a>,
    /// Parsed frontmatter sections (header, body, byte positions)
    parts: FrontmatterParts,
    /// Byte offsets of line starts for position tracking
    lines: LineIndex<'a>,
    /// Parsed frontmatter YAML (populated by validate_frontmatter_structure, consumed after)
    frontmatter: Option<SkillFrontmatter>,
    /// Parsed generic YAML frontmatter (lazily populated when rules need key-level access)
    frontmatter_yaml: Option<serde_yaml::Value>,
    /// Accumulated diagnostics (errors, warnings)
    diagnostics: Vec<Diagnostic>,
    /// Owning client (Claude Code, Codex, ... or Unknown for the generic
    /// agentskills.io baseline). Resolved from the path + configured target;
    /// used to scope rules that diverge per client (AS-008 length, AS-009
    /// angle brackets).
    client: SkillClient,
}

impl<'a> ValidationContext<'a> {
    fn new(path: &'a Path, content: &'a str, config: &'a PerFileLintConfig<'a>) -> Self {
        let client = resolve_skill_client(path, config);
        let parts = if client == SkillClient::Gemini {
            crate::parsers::frontmatter::split_gemini_frontmatter(content)
        } else {
            split_frontmatter(content)
        };
        let lines = LineIndex::new(content);
        Self {
            path,
            content,
            config,
            parts,
            lines,
            frontmatter: None,
            frontmatter_yaml: None,
            diagnostics: Vec::new(),
            client,
        }
    }

    fn line_col_at(&self, offset: usize) -> (usize, usize) {
        self.lines.line_col(offset)
    }

    fn frontmatter_key_line_col(&self, key: &str) -> (usize, usize) {
        frontmatter_key_line_col(&self.parts, key, &self.lines)
    }

    fn frontmatter_value_byte_range(&self, key: &str) -> Option<(usize, usize)> {
        frontmatter_value_byte_range(self.content, &self.parts, key)
    }

    fn frontmatter_key_line_byte_range(&self, key: &str) -> Option<(usize, usize)> {
        frontmatter_key_line_byte_range(self.content, &self.parts, key)
    }

    /// True when replacing `start..end` with `replacement` changes exactly
    /// the top-level frontmatter `key` to the string `value`, checked by
    /// re-parsing the edited file.
    fn edit_sets_frontmatter_string(
        &self,
        (start, end): (usize, usize),
        replacement: &str,
        key: &str,
        value: &str,
    ) -> bool {
        crate::rules::frontmatter_edit_sets_key(
            self.content,
            start,
            end,
            replacement,
            key,
            serde_yaml::Value::String(value.to_string()),
        )
    }

    /// The edit that sets the top-level frontmatter `key` to the string
    /// `value`: `(start, end, replacement)`. The range of the line scan
    /// above is used when re-parsing confirms it; the scan can land on a
    /// nested key of the same name, on text inside a block scalar, or on the
    /// first line of a multi-line value, and then the value is located from
    /// the top-level entries. `None` when no edit changes that key alone.
    fn frontmatter_string_fix(&self, key: &str, value: &str) -> Option<(usize, usize, String)> {
        let scanned = self
            .frontmatter_value_byte_range(key)
            .map(|(start, end)| (start, end, value.to_string()));
        crate::rules::frontmatter_scalar_fix(
            self.content,
            key,
            value,
            &serde_yaml::Value::String(value.to_string()),
            scanned,
        )
    }

    fn parsed_frontmatter_yaml(&mut self) -> Option<&serde_yaml::Value> {
        if self.frontmatter_yaml.is_none() {
            self.frontmatter_yaml = serde_yaml::from_str(&self.client_yaml()).ok();
        }
        self.frontmatter_yaml.as_ref()
    }

    /// The frontmatter as the owning client parses it. Claude Code recovers
    /// some invalid YAML; the other clients get the text as written.
    fn client_yaml(&self) -> Cow<'_, str> {
        if self.client == SkillClient::ClaudeCode {
            claude_code_yaml(&self.parts.frontmatter)
        } else {
            Cow::Borrowed(&self.parts.frontmatter)
        }
    }

    /// AS-001, AS-016: Validate frontmatter structure and parse
    fn validate_frontmatter_structure(&mut self) {
        let (frontmatter_line, frontmatter_col) = self.line_col_at(self.parts.frontmatter_start);

        // AS-001: Missing frontmatter
        if self.config.is_rule_enabled("AS-001")
            && (!self.parts.has_frontmatter || !self.parts.has_closing)
        {
            let mut diagnostic = Diagnostic::error(
                self.path.to_path_buf(),
                frontmatter_line,
                frontmatter_col,
                "AS-001",
                t!("rules.as_001.message"),
            )
            .with_suggestion(t!("rules.as_001.suggestion"));

            // Insert empty frontmatter block at position 0
            diagnostic = diagnostic.with_fix(Fix::insert(
                0,
                "---\n---\n".to_string(),
                "Insert empty frontmatter block",
                false,
            ));

            self.diagnostics.push(diagnostic);
        }

        if self.parts.has_frontmatter && self.parts.has_closing {
            let yaml = self.client_yaml();
            // Claude Code reads this skill, but only because it quotes the
            // value itself. Every other reader of the file rejects it.
            let recovered_from = match &yaml {
                Cow::Owned(_) => serde_yaml::from_str::<IgnoredAny>(&self.parts.frontmatter).err(),
                Cow::Borrowed(_) => None,
            };
            let parsed =
                parse_frontmatter_fields(&yaml, self.client, self.path).and_then(|frontmatter| {
                    if let Some(metadata) = &frontmatter.metadata {
                        let serde_yaml::Value::Mapping(entries) = metadata else {
                            return Err("metadata must be a YAML map".to_string());
                        };
                        // Claude Code takes a free-form map, and the Kiro V3
                        // engine checks only that `metadata` is an object, so
                        // only the Agent Skills baseline requires strings.
                        if !matches!(self.client, SkillClient::ClaudeCode | SkillClient::Kiro)
                            && entries.iter().any(|(key, value)| {
                                !matches!(key, serde_yaml::Value::String(_))
                                    || !matches!(value, serde_yaml::Value::String(_))
                            })
                        {
                            return Err("metadata must be a map from string keys to string values"
                                .to_string());
                        }
                    }
                    Ok(frontmatter)
                });
            match parsed {
                Ok(frontmatter) => {
                    self.frontmatter = Some(frontmatter);
                    if let Some(error) = recovered_from
                        && self.config.is_rule_enabled("AS-016")
                    {
                        let line = error
                            .location()
                            .map_or(frontmatter_line, |at| frontmatter_line + at.line() - 1);
                        self.diagnostics.push(
                            Diagnostic::warning(
                                self.path.to_path_buf(),
                                line,
                                1,
                                "AS-016",
                                t!(
                                    "rules.as_016.claude_recovers_yaml",
                                    error = error.to_string()
                                ),
                            )
                            .with_suggestion(t!("rules.as_016.claude_recovers_yaml_suggestion")),
                        );
                    }
                }
                Err(e) => {
                    if self.config.is_rule_enabled("AS-016") {
                        let recovers_yaml = self.client == SkillClient::Kiro
                            && crate::rules::kiro_engine::kiro_371_or_newer(self.config)
                            && serde_yaml::from_str::<serde_yaml::Value>(&self.parts.frontmatter)
                                .is_err();
                        let diagnostic = if recovers_yaml {
                            Diagnostic::warning(
                                self.path.to_path_buf(),
                                frontmatter_line,
                                frontmatter_col,
                                "AS-016",
                                t!("rules.as_016.kiro_recovers_yaml", error = e.as_str()),
                            )
                        } else {
                            Diagnostic::error(
                                self.path.to_path_buf(),
                                frontmatter_line,
                                frontmatter_col,
                                "AS-016",
                                t!("rules.as_016.message", error = e.as_str()),
                            )
                        };
                        self.diagnostics
                            .push(diagnostic.with_suggestion(t!("rules.as_016.suggestion")));
                    }
                }
            }
        }
    }

    /// AS-002, AS-003: Validate required name and description fields
    fn validate_required_fields(&mut self, frontmatter: &SkillFrontmatter) {
        // Claude Code treats every frontmatter field as optional: `name`
        // defaults from the skill location, and `description` falls back to
        // the first paragraph. AS-002/003 encode the stricter Agent Skills
        // baseline and remain applicable to generic and other-client skills.
        if matches!(self.client, SkillClient::ClaudeCode | SkillClient::Grok) {
            return;
        }

        let (name_line, name_col) = self.frontmatter_key_line_col("name");
        let (description_line, description_col) = self.frontmatter_key_line_col("description");

        // AS-002: Missing name field
        if self.config.is_rule_enabled("AS-002")
            && frontmatter.name.is_none()
            && !matches!(self.client, SkillClient::Pi | SkillClient::Antigravity)
        {
            let mut diagnostic = Diagnostic::error(
                self.path.to_path_buf(),
                name_line,
                name_col,
                "AS-002",
                t!("rules.as_002.message"),
            )
            .with_suggestion(t!("rules.as_002.suggestion"));

            // Insert name field derived from filename
            let derived_name = self
                .path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(convert_to_kebab_case)
                .unwrap_or_default();
            // Offered only when re-parsing shows the frontmatter with `name`
            // added: not next to an empty `name:` key.
            if !derived_name.is_empty()
                && let Some((insert_pos, line)) = crate::rules::frontmatter_key_insertion(
                    self.content,
                    "name",
                    &derived_name,
                    serde_yaml::Value::String(derived_name.clone()),
                )
            {
                diagnostic = diagnostic.with_fix(Fix::insert(
                    insert_pos,
                    line,
                    format!("Insert name: {}", derived_name),
                    false,
                ));
            }

            self.diagnostics.push(diagnostic);
        }

        // AS-003: Missing description field
        if self.config.is_rule_enabled("AS-003") && frontmatter.description.is_none() {
            let mut diagnostic = Diagnostic::error(
                self.path.to_path_buf(),
                description_line,
                description_col,
                "AS-003",
                t!("rules.as_003.message"),
            )
            .with_suggestion(t!("rules.as_003.suggestion"));

            // Offered only when re-parsing shows the frontmatter with
            // `description` added: not next to an empty `description:` key.
            let placeholder = "TODO - add skill description";
            if let Some((insert_pos, line)) = crate::rules::frontmatter_key_insertion(
                self.content,
                "description",
                placeholder,
                serde_yaml::Value::String(placeholder.to_string()),
            ) {
                diagnostic = diagnostic.with_fix(Fix::insert(
                    insert_pos,
                    line,
                    "Insert description placeholder",
                    false,
                ));
            }

            self.diagnostics.push(diagnostic);
        }
    }

    /// AS-004, AS-005, AS-006: Validate name format and rules
    fn validate_name_rules(&mut self, name: &str) {
        let normalized;
        let name = if self.client == SkillClient::Grok {
            normalized = name.replace([' ', '_'], "-");
            normalized.as_str()
        } else {
            name
        };
        let (name_line, name_col) = self.frontmatter_key_line_col("name");
        let name_trimmed = name.trim();

        // AS-004: Invalid name format. The Agent Skills spec allows only
        // lowercase letters, digits and hyphens. Claude Code is laxer: it
        // refuses only specific characters (an error), and a non-kebab name
        // it loads is still rejected by Claude API and claude.ai uploads (a
        // warning). The `<plugin>:<skill>` form is a Claude Code plugin
        // convention, so other clients get the plain spec check.
        if self.config.is_rule_enabled("AS-004") {
            let claude = self.client == SkillClient::ClaudeCode;
            let refused = if claude {
                claude_refused_name_character(name)
            } else {
                None
            };
            // The colon form is accepted where the skill may be Claude Code's
            // (a Claude skill, or an unscoped one).
            let spec_valid = if claude_skill_rules_apply(self.client, self.config) {
                is_valid_skill_name(name_trimmed)
            } else {
                is_valid_name_segment(name_trimmed)
            };
            if let Some(what) = refused {
                self.diagnostics.push(
                    Diagnostic::error(
                        self.path.to_path_buf(),
                        name_line,
                        name_col,
                        "AS-004",
                        t!(
                            "rules.as_004.claude_refused",
                            name = name_trimmed,
                            what = what
                        ),
                    )
                    .with_suggestion(t!("rules.as_004.suggestion")),
                );
            } else if !spec_valid {
                let fixed_name = fixed_skill_name(name_trimmed);
                let mut diagnostic = if claude {
                    Diagnostic::warning(
                        self.path.to_path_buf(),
                        name_line,
                        name_col,
                        "AS-004",
                        t!("rules.as_004.claude_upload", name = name_trimmed),
                    )
                } else if self.client == SkillClient::OpenCode && opencode_2_pinned(self.config) {
                    Diagnostic::warning(
                        self.path.to_path_buf(),
                        name_line,
                        name_col,
                        "AS-004",
                        t!("rules.as_004.opencode_2", name = name_trimmed),
                    )
                } else {
                    Diagnostic::error(
                        self.path.to_path_buf(),
                        name_line,
                        name_col,
                        "AS-004",
                        t!("rules.as_004.message", name = name_trimmed),
                    )
                }
                .with_suggestion(t!("rules.as_004.suggestion"));

                // Add auto-fix if we can find the byte range and the fixed name
                // is valid. A `plugin:skill` name outside Claude Code needs a
                // manual rename.
                if name_trimmed.is_ascii()
                    && (claude_skill_rules_apply(self.client, self.config)
                        || !name_trimmed.contains(':'))
                    && !fixed_name.is_empty()
                    && is_valid_skill_name(&fixed_name)
                {
                    if let Some((start, end, replacement)) =
                        self.frontmatter_string_fix("name", &fixed_name)
                    {
                        // Determine if fix is safe: only case changes are safe
                        let has_structural_changes = name_trimmed.contains('_')
                            || name_trimmed.contains(' ')
                            || name_trimmed
                                .chars()
                                .any(|c| !c.is_ascii_alphanumeric() && c != '-' && c != ':');
                        let is_case_only =
                            !has_structural_changes && name_trimmed.to_lowercase() == fixed_name;
                        let fix = Fix::replace(
                            start,
                            end,
                            replacement,
                            t!("rules.as_004.fix", name = fixed_name.clone()),
                            is_case_only,
                        );
                        diagnostic = diagnostic.with_fix(fix);
                    }
                }

                self.diagnostics.push(diagnostic);
            }
        }

        // AS-005: Name cannot start or end with hyphen
        // Claude Code loads names with edge or doubled hyphens (and so do
        // API uploads), so these spec checks are warnings for Claude skills.
        // OpenCode 2 "does not enforce this pattern" either.
        let name_level = if self.client == SkillClient::ClaudeCode
            || (self.client == SkillClient::OpenCode && opencode_2_pinned(self.config))
        {
            Diagnostic::warning
        } else {
            Diagnostic::error
        };
        if self.config.is_rule_enabled("AS-005") && skill_name_has_edge_hyphen(name_trimmed) {
            let mut diagnostic = name_level(
                self.path.to_path_buf(),
                name_line,
                name_col,
                "AS-005",
                t!("rules.as_005.message", name = name_trimmed),
            )
            .with_suggestion(t!("rules.as_005.suggestion"));

            // Safe auto-fix: trim leading/trailing hyphens.
            let fixed_name = trim_skill_name_edge_hyphens(name_trimmed);
            if !fixed_name.is_empty()
                && fixed_name != name_trimmed
                && is_valid_skill_name(&fixed_name)
                && let Some((start, end, replacement)) =
                    self.frontmatter_string_fix("name", &fixed_name)
            {
                diagnostic = diagnostic.with_fix(Fix::replace(
                    start,
                    end,
                    replacement,
                    "Remove leading/trailing hyphens from skill name",
                    true,
                ));
            }

            self.diagnostics.push(diagnostic);
        }

        // AS-006: Name cannot contain consecutive hyphens
        if self.config.is_rule_enabled("AS-006") && skill_name_has_consecutive_hyphen(name_trimmed)
        {
            let mut diagnostic = name_level(
                self.path.to_path_buf(),
                name_line,
                name_col,
                "AS-006",
                t!("rules.as_006.message", name = name_trimmed),
            )
            .with_suggestion(t!("rules.as_006.suggestion"));

            // Safe auto-fix: collapse repeated hyphens.
            let fixed_name = collapse_skill_name_hyphens(name_trimmed);
            if !fixed_name.is_empty()
                && fixed_name != name_trimmed
                && is_valid_skill_name(&fixed_name)
                && let Some((start, end, replacement)) =
                    self.frontmatter_string_fix("name", &fixed_name)
            {
                diagnostic = diagnostic.with_fix(Fix::replace(
                    start,
                    end,
                    replacement,
                    "Collapse consecutive hyphens in skill name",
                    true,
                ));
            }

            self.diagnostics.push(diagnostic);
        }
    }

    /// AS-017: Validate frontmatter name matches parent directory
    fn validate_name_directory_match(&mut self, name: &str) {
        if !self.config.is_rule_enabled("AS-017") {
            return;
        }

        // Claude Code decouples `name` from the directory: "In a personal or
        // project skill, `name` sets only the display label shown in skill
        // listings, and the command still comes from the directory or file
        // name", and in a plugin skill `name` deliberately replaces the last
        // command segment - the reference's own example is `name: fancy` inside
        // `my-plugin/skills/review/`, which this rule used to reject.
        //
        // The agentskills.io baseline still requires the match ("Must match the
        // parent directory name"), so the rule is scoped by owning client the
        // same way AS-008's length cap is.
        if matches!(
            self.client,
            SkillClient::ClaudeCode
                | SkillClient::Pi
                | SkillClient::Antigravity
                | SkillClient::Grok
        ) {
            return;
        }

        // Applies to canonical skill files in named directories.
        if self.path.file_name().and_then(|n| n.to_str()) != Some("SKILL.md") {
            return;
        }

        let Some(parent_name) = self
            .path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        else {
            return;
        };

        let name_trimmed = name.trim();
        let skill_name = parse_skill_name_parts(name_trimmed)
            .map(|parts| parts.skill)
            .unwrap_or(name_trimmed);

        if skill_name.is_empty() || parent_name == skill_name {
            return;
        }

        let (name_line, name_col) = self.frontmatter_key_line_col("name");
        // OpenCode 2 takes the ID from the directory and shows `name` as a
        // label, so a mismatch only hurts portability there.
        let diagnostic = if self.client == SkillClient::OpenCode && opencode_2_pinned(self.config) {
            Diagnostic::warning(
                self.path.to_path_buf(),
                name_line,
                name_col,
                "AS-017",
                t!(
                    "rules.as_017.opencode_2",
                    name = name_trimmed,
                    directory = parent_name
                ),
            )
        } else {
            Diagnostic::error(
                self.path.to_path_buf(),
                name_line,
                name_col,
                "AS-017",
                t!(
                    "rules.as_017.message",
                    name = name_trimmed,
                    directory = parent_name
                ),
            )
        };
        self.diagnostics
            .push(diagnostic.with_suggestion(t!("rules.as_017.suggestion")));
    }

    /// AS-008, AS-009: Validate description format and rules
    fn validate_description_rules(&mut self, description: &str, when_to_use: Option<&str>) {
        let (description_line, description_col) = self.frontmatter_key_line_col("description");
        let description_trimmed = description.trim();

        // AS-008: Description length. The Agent Skills spec requires 1-1024
        // characters. Claude Code does not reject longer text: "the combined
        // `description` and `when_to_use` text is truncated at 1,536
        // characters in the skill listing" (`skillListingMaxDescChars`), so a
        // Claude skill gets a truncation warning, plus a note when the
        // description alone passes the 1,024-character limit of Claude API and
        // claude.ai uploads.
        if self.config.is_rule_enabled("AS-008") {
            let len = description_trimmed.chars().count();
            if self.client == SkillClient::ClaudeCode {
                let when_to_use_len = when_to_use.map_or(0, |text| text.trim().chars().count());
                let cap = claude_skill_listing_cap(self.path, self.config);
                let combined = len + when_to_use_len;
                if combined > cap {
                    self.diagnostics.push(
                        Diagnostic::warning(
                            self.path.to_path_buf(),
                            description_line,
                            description_col,
                            "AS-008",
                            t!("rules.as_008.claude_truncated", len = combined, max = cap),
                        )
                        .with_suggestion(t!("rules.as_008.claude_truncated_suggestion", max = cap)),
                    );
                } else if len > 1024 {
                    self.diagnostics.push(
                        Diagnostic::info(
                            self.path.to_path_buf(),
                            description_line,
                            description_col,
                            "AS-008",
                            t!("rules.as_008.claude_api", len = len),
                        )
                        .with_suggestion(t!("rules.as_008.suggestion", max = 1024)),
                    );
                }
            } else if !(1..=1024).contains(&len) {
                // OpenCode 2 enforces no maximum description length.
                let level = if len > 1024
                    && self.client == SkillClient::OpenCode
                    && opencode_2_pinned(self.config)
                {
                    Diagnostic::warning
                } else {
                    Diagnostic::error
                };
                self.diagnostics.push(
                    level(
                        self.path.to_path_buf(),
                        description_line,
                        description_col,
                        "AS-008",
                        t!("rules.as_008.message", len = len, max = 1024),
                    )
                    .with_suggestion(t!("rules.as_008.suggestion", max = 1024)),
                );
            }
        }

        // AS-009: angle brackets in description. Only Codex forbids them, and
        // its bundled quick_validate.py rejects ANY `<` or `>` (not just
        // tag-shaped `<...>` pairs) - `if "<" in description or ">" in
        // description`. agentskills.io and Claude Code impose no such
        // restriction. Fire only for Codex skills, matching the upstream check.
        if self.client == SkillClient::Codex
            && self.config.is_rule_enabled("AS-009")
            && description.bytes().any(|b| b == b'<' || b == b'>')
        {
            let mut diagnostic = Diagnostic::error(
                self.path.to_path_buf(),
                description_line,
                description_col,
                "AS-009",
                t!("rules.as_009.message"),
            )
            .with_suggestion(t!("rules.as_009.suggestion"));

            // Strip every angle bracket (matching the upstream prohibition).
            let stripped = description.replace(['<', '>'], "").trim().to_string();
            if !stripped.is_empty() && stripped != description {
                // Not offered for a description the edit cannot rewrite as
                // a whole: a block scalar, a value that continues on the
                // next lines, or a quoted value with escapes.
                if let Some((start, end, replacement)) =
                    self.frontmatter_string_fix("description", &stripped)
                {
                    diagnostic = diagnostic.with_fix(Fix::replace(
                        start,
                        end,
                        replacement,
                        "Strip angle brackets from description",
                        false,
                    ));
                }
            }

            self.diagnostics.push(diagnostic);
        }
    }

    /// AS-011: Validate compatibility field length
    fn validate_compatibility(&mut self, frontmatter: &SkillFrontmatter) {
        if self.config.is_rule_enabled("AS-011") {
            if let Some(compat) = frontmatter.compatibility.as_deref() {
                let (compat_line, compat_col) = self.frontmatter_key_line_col("compatibility");
                let len = compat.trim().chars().count();
                if len == 0 || len > 500 {
                    self.diagnostics.push(
                        Diagnostic::error(
                            self.path.to_path_buf(),
                            compat_line,
                            compat_col,
                            "AS-011",
                            t!("rules.as_011.message", len = len),
                        )
                        .with_suggestion(t!("rules.as_011.suggestion")),
                    );
                }
            }
        }
    }

    /// CC-SK-001, CC-SK-002, CC-SK-004: Model and context validation
    fn validate_cc_model_context(&mut self, schema: &SkillSchema) {
        let (model_line, model_col) = self.frontmatter_key_line_col("model");
        let (context_line, context_col) = self.frontmatter_key_line_col("context");
        let (agent_line, agent_col) = self.frontmatter_key_line_col("agent");

        // CC-SK-001: Invalid model value
        if self.config.is_rule_enabled("CC-SK-001") {
            if let Some(model) = &schema.model {
                if !is_valid_skill_model(model.as_str()) {
                    let mut diagnostic = Diagnostic::error(
                        self.path.to_path_buf(),
                        model_line,
                        model_col,
                        "CC-SK-001",
                        t!(
                            "rules.cc_sk_001.message",
                            model = model.as_str(),
                            valid = VALID_MODELS_DESC
                        ),
                    )
                    .with_suggestion(t!("rules.cc_sk_001.suggestion", valid = VALID_MODELS_DESC));

                    // Unsafe auto-fix: default invalid model to sonnet.
                    if let Some((start, end, replacement)) =
                        self.frontmatter_string_fix("model", "sonnet")
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            replacement,
                            "Replace invalid model with 'sonnet'",
                            false,
                        ));
                    }

                    self.diagnostics.push(diagnostic);
                }
            }
        }

        // CC-SK-002: Invalid context value
        if self.config.is_rule_enabled("CC-SK-002") {
            if let Some(context) = &schema.context {
                if context != "fork" {
                    let mut diagnostic = Diagnostic::error(
                        self.path.to_path_buf(),
                        context_line,
                        context_col,
                        "CC-SK-002",
                        t!("rules.cc_sk_002.message", context = context.as_str()),
                    )
                    .with_suggestion(t!("rules.cc_sk_002.suggestion"));

                    // Unsafe auto-fix: normalize context to fork.
                    if let Some((start, end, replacement)) =
                        self.frontmatter_string_fix("context", "fork")
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            replacement,
                            "Replace invalid context with 'fork'",
                            false,
                        ));
                    }

                    self.diagnostics.push(diagnostic);
                }
            }
        }

        // CC-SK-004: Agent without context
        if self.config.is_rule_enabled("CC-SK-004")
            && schema.agent.is_some()
            && schema.context.as_deref() != Some("fork")
        {
            let mut diagnostic = Diagnostic::error(
                self.path.to_path_buf(),
                agent_line,
                agent_col,
                "CC-SK-004",
                t!("rules.cc_sk_004.message"),
            )
            .with_suggestion(t!("rules.cc_sk_004.suggestion"));

            // Unsafe auto-fix:
            // - if context exists, normalize to fork
            // - otherwise insert context before agent key
            // Either edit is offered only when re-parsing shows that it sets
            // the top-level `context` to `fork` and changes nothing else.
            if let Some((start, end, replacement)) = self.frontmatter_string_fix("context", "fork")
            {
                diagnostic = diagnostic.with_fix(Fix::replace(
                    start,
                    end,
                    replacement,
                    "Set context to 'fork' when agent is configured",
                    false,
                ));
            } else if let Some((at, line)) = self
                // The first `agent:` line of the scan, then the line of the
                // top-level `agent` entry with its indentation.
                .frontmatter_key_line_byte_range("agent")
                .map(|(at, _)| (at, "context: fork\n".to_string()))
                .into_iter()
                .chain(
                    crate::rules::frontmatter_top_level_key_line(self.content, "agent")
                        .map(|(at, indent)| (at, format!("{indent}context: fork\n"))),
                )
                .find(|(at, line)| {
                    self.edit_sets_frontmatter_string((*at, *at), line, "context", "fork")
                })
            {
                diagnostic = diagnostic.with_fix(Fix::insert(
                    at,
                    line,
                    "Add required 'context: fork' for agent usage",
                    false,
                ));
            }

            self.diagnostics.push(diagnostic);
        }
    }

    /// CC-SK-005: Validate agent type
    fn validate_cc_agent(&mut self, schema: &SkillSchema) {
        if self.config.is_rule_enabled("CC-SK-005") {
            if let Some(agent) = &schema.agent {
                if !is_valid_agent(agent) {
                    let (agent_line, agent_col) = self.frontmatter_key_line_col("agent");
                    let mut diagnostic = Diagnostic::error(
                        self.path.to_path_buf(),
                        agent_line,
                        agent_col,
                        "CC-SK-005",
                        t!("rules.cc_sk_005.message", agent = agent.as_str()),
                    )
                    .with_suggestion(t!("rules.cc_sk_005.suggestion"));

                    // Unsafe auto-fix: replace invalid agent with 'general-purpose'.
                    if let Some((start, end, replacement)) =
                        self.frontmatter_string_fix("agent", "general-purpose")
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            replacement,
                            t!("rules.cc_sk_005.fix"),
                            false,
                        ));
                    }

                    self.diagnostics.push(diagnostic);
                } else if let Some(builtin) = builtin_agent_variant(agent)
                    && claude_ext::custom_agent_lookup(
                        self.path,
                        agent,
                        self.config.fs().as_ref(),
                        self.config.root_dir().map(PathBuf::as_path),
                        crate::file_types::native::home_dir().as_deref(),
                        self.config.agent_names_cache(),
                    ) == claude_ext::AgentLookup::Absent
                {
                    // Reported only when absence of a subagent with exactly
                    // this name was established: a project skill whose
                    // `.claude/agents` directories up to the repository
                    // root were all read in full. User-level agents can't
                    // be seen, which is why this is a warning.
                    let (agent_line, agent_col) = self.frontmatter_key_line_col("agent");
                    let mut diagnostic = Diagnostic::warning(
                        self.path.to_path_buf(),
                        agent_line,
                        agent_col,
                        "CC-SK-005",
                        t!(
                            "rules.cc_sk_005.variant_message",
                            agent = agent.as_str(),
                            builtin = builtin
                        ),
                    )
                    .with_suggestion(t!("rules.cc_sk_005.variant_suggestion", builtin = builtin));
                    if let Some((start, end, replacement)) =
                        self.frontmatter_string_fix("agent", builtin)
                    {
                        diagnostic = diagnostic.with_fix(Fix::replace(
                            start,
                            end,
                            replacement,
                            t!("rules.cc_sk_005.variant_fix", builtin = builtin),
                            false,
                        ));
                    }
                    self.diagnostics.push(diagnostic);
                }
            }
        }
    }

    /// CC-SK-018, CC-SK-019, CC-SK-020: Validate effort, paths, and shell fields
    fn validate_cc_effort_paths_shell(&mut self, schema: &SkillSchema) {
        // CC-SK-018: Invalid effort value
        if self.config.is_rule_enabled("CC-SK-018") {
            if let Some(effort) = &schema.effort {
                if !VALID_EFFORT_LEVELS.contains(&effort.as_str()) {
                    let (effort_line, effort_col) = self.frontmatter_key_line_col("effort");
                    self.diagnostics.push(
                        Diagnostic::warning(
                            self.path.to_path_buf(),
                            effort_line,
                            effort_col,
                            "CC-SK-018",
                            format!(
                                "Invalid effort '{}'. Must be one of: {}",
                                effort,
                                VALID_EFFORT_LEVELS.join(", ")
                            ),
                        )
                        .with_suggestion(format!(
                            "Use one of the valid effort values: {}",
                            VALID_EFFORT_LEVELS.join(", ")
                        )),
                    );
                }
            }
        }

        // CC-SK-019: Invalid paths format
        if self.config.is_rule_enabled("CC-SK-019") {
            if let Some(paths) = &schema.paths {
                let is_empty = match paths {
                    serde_yaml::Value::String(s) => s.trim().is_empty(),
                    serde_yaml::Value::Sequence(seq) => seq.is_empty(),
                    serde_yaml::Value::Null => true,
                    _ => false,
                };
                if is_empty {
                    let (paths_line, paths_col) = self.frontmatter_key_line_col("paths");
                    self.diagnostics.push(
                        Diagnostic::info(
                            self.path.to_path_buf(),
                            paths_line,
                            paths_col,
                            "CC-SK-019",
                            "paths field is empty".to_string(),
                        )
                        .with_suggestion(
                            "Provide at least one glob pattern or file path".to_string(),
                        ),
                    );
                }
            }
        }

        // CC-SK-020: Invalid shell value
        if self.config.is_rule_enabled("CC-SK-020") {
            if let Some(shell) = &schema.shell {
                if !VALID_SHELLS.contains(&shell.as_str()) {
                    let (shell_line, shell_col) = self.frontmatter_key_line_col("shell");
                    self.diagnostics.push(
                        Diagnostic::warning(
                            self.path.to_path_buf(),
                            shell_line,
                            shell_col,
                            "CC-SK-020",
                            format!(
                                "Invalid shell '{}'. Must be one of: {}",
                                shell,
                                VALID_SHELLS.join(", ")
                            ),
                        )
                        .with_suggestion(format!(
                            "Use one of the valid shell values: {}",
                            VALID_SHELLS.join(", ")
                        )),
                    );
                }
            }
        }
    }

    /// CC-SK-007, CC-SK-008: Validate allowed tools
    fn validate_cc_tools(&mut self, schema: &SkillSchema) {
        let (allowed_tools_line, allowed_tools_col) =
            self.frontmatter_key_line_col("allowed-tools");
        let (disallowed_tools_line, disallowed_tools_col) =
            self.frontmatter_key_line_col("disallowed-tools");

        // Claude Code accepts comma- or space-separated entries in both tool
        // fields, and scoped matchers can contain spaces inside parentheses
        // like `Bash(git add *)`.
        let allowed_tool_list: Option<Vec<&str>> = schema
            .allowed_tools
            .as_ref()
            .map(|tools| split_tool_list(tools));
        let disallowed_tool_list: Option<Vec<&str>> = schema
            .disallowed_tools
            .as_ref()
            .map(|tools| split_tool_list(tools));

        if self.config.is_rule_enabled("CC-SK-036")
            && let Some(tools) = &allowed_tool_list
            && schema.context.as_deref() != Some("fork")
            && schema.agent.is_none()
        {
            let body = &self.content[self.parts.body_start..];
            for tool in unmentioned_grants(body, tools) {
                self.diagnostics.push(Diagnostic::info(
                    self.path.to_path_buf(),
                    allowed_tools_line,
                    allowed_tools_col,
                    "CC-SK-036",
                    t!("rules.cc_sk_036.message", tool = tool),
                ));
            }
        }

        // CC-SK-007: Unrestricted Bash warning
        if self.config.is_rule_enabled("CC-SK-007") {
            if let Some(ref tools) = allowed_tool_list {
                // Where the parsed value starts in the file: the scalar of
                // the top-level `allowed-tools` entry (also of a frontmatter
                // whose keys are all indented alike), when its text is the
                // parsed value. The tokens of the detection are slices of
                // that value, so each one maps to its own place in the file.
                // A search for the word "Bash" does not: it finds the one
                // inside `Bash(echo Bash)`, in other fields and in the body.
                // No fix when the text is not the value (escapes, a value on
                // several lines).
                let value = schema.allowed_tools.as_deref().unwrap_or_default();
                let value_in_file: Option<usize> =
                    crate::rules::frontmatter_top_level_scalar(self.content, "allowed-tools")
                        .and_then(|(start, end)| {
                            let written = self.content.get(start..end)?;
                            let (inner_start, inner) = match written.chars().next()? {
                                quote @ ('"' | '\'')
                                    if written.len() >= 2 && written.ends_with(quote) =>
                                {
                                    (start + 1, &written[1..written.len() - 1])
                                }
                                _ => (start, written),
                            };
                            (inner == value).then_some(inner_start)
                        });

                for &tool in tools {
                    if tool == "Bash" {
                        let mut diagnostic = Diagnostic::warning(
                            self.path.to_path_buf(),
                            allowed_tools_line,
                            allowed_tools_col,
                            "CC-SK-007",
                            t!("rules.cc_sk_007.message"),
                        )
                        .with_suggestion(t!("rules.cc_sk_007.suggestion"));

                        // Attach a fix to this bare Bash, at its own offset
                        // in the value.
                        if let Some(value_in_file) = value_in_file {
                            let start =
                                value_in_file + (tool.as_ptr() as usize - value.as_ptr() as usize);
                            let end = start + tool.len();
                            // Default replacement: Bash(git:*) as a common use case
                            // safe=false because we don't know what scope the user wants
                            let fix = Fix::replace(
                                start,
                                end,
                                "Bash(git:*)",
                                t!("rules.cc_sk_007.fix"),
                                false,
                            );
                            diagnostic = diagnostic.with_fix(fix);
                        }

                        self.diagnostics.push(diagnostic);
                    }
                }
            }
        }

        // CC-SK-008: Unknown tool name. KNOWN_TOOLS is Claude Code's tool set;
        // the whole CC-SK family is gated to Claude Code skills at the dispatch.
        if self.config.is_rule_enabled("CC-SK-008") {
            // Compute known tools list once outside both loops.
            static KNOWN_TOOLS_LIST: OnceLock<String> = OnceLock::new();
            let known_tools_str = KNOWN_TOOLS_LIST.get_or_init(|| KNOWN_TOOLS.join(", "));

            for (tools, line, col) in [
                (
                    allowed_tool_list.as_ref(),
                    allowed_tools_line,
                    allowed_tools_col,
                ),
                (
                    disallowed_tool_list.as_ref(),
                    disallowed_tools_line,
                    disallowed_tools_col,
                ),
            ] {
                let Some(tools) = tools else {
                    continue;
                };
                for &tool in tools {
                    let base_name = tool.split('(').next().unwrap_or(tool);
                    if !is_valid_skill_tool_name(base_name) {
                        self.diagnostics.push(
                            Diagnostic::error(
                                self.path.to_path_buf(),
                                line,
                                col,
                                "CC-SK-008",
                                t!(
                                    "rules.cc_sk_008.message",
                                    tool = base_name,
                                    known = known_tools_str.as_str()
                                ),
                            )
                            .with_suggestion(t!(
                                "rules.cc_sk_008.suggestion",
                                known = known_tools_str.as_str()
                            )),
                        );
                    }
                }
            }
        }
    }

    /// CC-SK-006: Dangerous automatic invocation.
    fn validate_cc_safety(&mut self, schema: &SkillSchema, frontmatter: &SkillFrontmatter) {
        let (name_line, name_col) = self.frontmatter_key_line_col("name");
        // CC-SK-006: Dangerous auto-invocation check
        if self.config.is_rule_enabled("CC-SK-006") {
            // "Use this for workflows with side effects or that you want to
            // control timing, like `/commit`, `/deploy`, or
            // `/send-slack-message`." The vendor's own examples include commit
            // and send; the other words are agnix's.
            // Words match whole name segments, so `deployment-triage` and
            // `ownership` don't count, and a read-only qualifier such as
            // `commit-style` or `release-notes` drops the match.
            const DANGEROUS_NAMES: &[&str] = &[
                "deploy", "ship", "publish", "delete", "release", "push", "commit", "send",
            ];
            const READ_ONLY_QUALIFIERS: &[&str] = &[
                "style",
                "guide",
                "guidelines",
                "conventions",
                "format",
                "triage",
                "analysis",
                "analyzer",
                "summary",
                "report",
                "review",
                "status",
                "check",
                "docs",
                "notes",
                "history",
                "lookup",
                "search",
            ];
            let name_lower = schema.name.to_lowercase();
            let segments: Vec<&str> = name_lower
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|s| !s.is_empty())
                .collect();
            if segments.iter().any(|s| DANGEROUS_NAMES.contains(s))
                && !segments.iter().any(|s| READ_ONLY_QUALIFIERS.contains(s))
                && !frontmatter.disable_model_invocation.unwrap_or(false)
            {
                let mut diagnostic = Diagnostic::warning(
                    self.path.to_path_buf(),
                    name_line,
                    name_col,
                    "CC-SK-006",
                    t!("rules.cc_sk_006.message", name = schema.name.as_str()),
                )
                .with_suggestion(t!("rules.cc_sk_006.suggestion"));

                // Insert disable-model-invocation: true in frontmatter, only
                // when re-parsing shows the frontmatter with that key added
                // (not next to a `disable-model-invocation: false`).
                if let Some((insert_pos, line)) = crate::rules::frontmatter_key_insertion(
                    self.content,
                    "disable-model-invocation",
                    "true",
                    serde_yaml::Value::Bool(true),
                ) {
                    diagnostic = diagnostic.with_fix(Fix::insert(
                        insert_pos,
                        line,
                        "Add disable-model-invocation: true",
                        false, // unsafe: changes runtime behavior by disabling model invocation
                    ));
                }

                self.diagnostics.push(diagnostic);
            }
        }
    }

    /// CC-SK-010: Validate hooks field in skill frontmatter
    fn validate_cc_hooks(&mut self) {
        if !self.config.is_rule_enabled("CC-SK-010") {
            return;
        }

        // Check if hooks key exists in raw frontmatter
        let frontmatter = &self.parts.frontmatter;
        let has_hooks = frontmatter.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("hooks:") || trimmed == "hooks:"
        });

        if !has_hooks {
            return;
        }

        let (hooks_line, hooks_col) = self.frontmatter_key_line_col("hooks");

        // Parse once and share with other key-based rules.
        let Some(yaml_value) = self.parsed_frontmatter_yaml().cloned() else {
            return;
        };

        let hooks_value = match yaml_value.get("hooks") {
            Some(v) => v,
            None => return,
        };

        // hooks must be a mapping (object)
        let hooks_map = match hooks_value.as_mapping() {
            Some(m) => m,
            None => {
                self.diagnostics.push(
                    Diagnostic::error(
                        self.path.to_path_buf(),
                        hooks_line,
                        hooks_col,
                        "CC-SK-010",
                        t!(
                            "rules.cc_sk_010.message",
                            error = "hooks must be a mapping of event names to hook arrays"
                        ),
                    )
                    .with_suggestion(t!("rules.cc_sk_010.suggestion")),
                );
                return;
            }
        };

        // Validate each event key
        for (key, value) in hooks_map {
            let event = match key.as_str() {
                Some(s) => s,
                None => {
                    self.diagnostics.push(
                        Diagnostic::error(
                            self.path.to_path_buf(),
                            hooks_line,
                            hooks_col,
                            "CC-SK-010",
                            t!(
                                "rules.cc_sk_010.message",
                                error = "hook event key must be a string"
                            ),
                        )
                        .with_suggestion(t!("rules.cc_sk_010.suggestion")),
                    );
                    continue;
                }
            };

            // Validate event name
            if !event_known_to_pin(self.config, event) {
                self.diagnostics.push(
                    Diagnostic::error(
                        self.path.to_path_buf(),
                        hooks_line,
                        hooks_col,
                        "CC-SK-010",
                        t!(
                            "rules.cc_sk_010.message",
                            error = format!(
                                "invalid hook event '{}', valid events: {}",
                                event,
                                valid_events_for_pin(self.config).join(", ")
                            )
                        ),
                    )
                    .with_suggestion(t!("rules.cc_sk_010.suggestion")),
                );
            }

            // Validate value is a sequence
            if !value.is_sequence() {
                self.diagnostics.push(
                    Diagnostic::error(
                        self.path.to_path_buf(),
                        hooks_line,
                        hooks_col,
                        "CC-SK-010",
                        t!(
                            "rules.cc_sk_010.message",
                            error = format!("hooks for event '{}' must be an array", event)
                        ),
                    )
                    .with_suggestion(t!("rules.cc_sk_010.suggestion")),
                );
            }
        }
    }

    /// CC-SK-023: `$N` inside code in a skill that declares no arguments.
    /// Claude Code substitutes `$N` everywhere in the body, code included, so
    /// shell or awk syntax such as `awk '{print $1}'` receives the second skill
    /// argument whenever the skill is invoked with two or more. A skill with an
    /// `argument-hint` or `arguments` likely means the placeholder, so it is
    /// left alone.
    fn validate_cc_positional_placeholder_in_code(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-023")
            || frontmatter.argument_hint.is_some()
            || frontmatter.arguments.is_some()
        {
            return;
        }

        let body = if self.parts.body_start <= self.content.len() {
            &self.content[self.parts.body_start..]
        } else {
            ""
        };
        let prose = crate::parsers::markdown::mask_code_spans(body);
        let mut in_code = positional_shorthand_regex()
            .captures_iter(body)
            .filter_map(|cap| {
                let digit = cap.get(1)?;
                let dollar = digit.start() - 1;
                // Masked bytes are code; prose keeps the `$`.
                let masked = prose.as_bytes()[dollar] != b'$';
                (masked && !is_backslash_escaped_at(body.as_bytes(), dollar))
                    .then(|| (dollar, digit.as_str().to_string()))
            });
        let Some((dollar, digit)) = in_code.next() else {
            return;
        };
        let token = format!("${digit}");
        let (line, col) = self.line_col_at(self.parts.body_start + dollar);
        self.diagnostics.push(
            Diagnostic::warning(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-023",
                t!(
                    "rules.cc_sk_023.message",
                    token = token.as_str(),
                    index = digit.as_str()
                ),
            )
            .with_suggestion(t!("rules.cc_sk_023.suggestion", token = token.as_str())),
        );
    }

    /// CC-SK-016: Validate indexed $ARGUMENTS[n] has argument-hint
    fn validate_cc_indexed_arguments(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-016") || frontmatter.argument_hint.is_some() {
            return;
        }

        let body = if self.parts.body_start <= self.content.len() {
            &self.content[self.parts.body_start..]
        } else {
            ""
        };

        // `$N` is documented as shorthand for `$ARGUMENTS[N]`, so a body using
        // `$0` without an argument-hint has the same gap the rule targets.
        // Only prose counts as that use: in code, `$1` is almost always shell or
        // awk syntax (`awk '{print $1}'`), where an argument-hint is no remedy.
        // A backslash-escaped `\$1` is documented as a literal dollar sign.
        let indexed_at = indexed_arguments_regex().find(body).map(|m| m.start());
        let prose = crate::parsers::markdown::mask_code_spans(body);
        let shorthand_at = positional_shorthand_regex()
            .find_iter(&prose)
            .map(|m| m.start() + m.as_str().find('$').unwrap_or(0))
            .find(|&dollar| !is_backslash_escaped_at(prose.as_bytes(), dollar));
        let Some(match_start) = (match (indexed_at, shorthand_at) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }) else {
            return;
        };

        let (line, col) = self.line_col_at(self.parts.body_start + match_start);
        // The skills reference defines `argument-hint` only as an autocomplete
        // hint, so this is an agnix suggestion, reported at LOW.
        self.diagnostics.push(
            Diagnostic::info(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-016",
                t!("rules.cc_sk_016.message"),
            )
            .with_suggestion(t!("rules.cc_sk_016.suggestion")),
        );
    }

    /// CC-SK-017: Validate unknown frontmatter keys. KNOWN_FRONTMATTER_FIELDS
    /// is Claude Code's field set; the CC-SK family is gated to Claude Code
    /// skills at the dispatch (other clients use the per-client skill validator).
    fn validate_cc_unknown_frontmatter_fields(&mut self) {
        if !self.config.is_rule_enabled("CC-SK-017")
            || !crate::rules::per_client_skill::claude_field_rule_applies(self.client, self.config)
        {
            return;
        }

        let Some(yaml_value) = self.parsed_frontmatter_yaml().cloned() else {
            return;
        };

        let Some(map) = yaml_value.as_mapping() else {
            return;
        };

        for key in map.keys() {
            let Some(field_name) = key.as_str() else {
                continue;
            };

            if !KNOWN_FRONTMATTER_FIELDS.contains(&field_name) {
                let (line, col) = self.frontmatter_key_line_col(field_name);
                self.diagnostics.push(
                    Diagnostic::warning(
                        self.path.to_path_buf(),
                        line,
                        col,
                        "CC-SK-017",
                        t!("rules.cc_sk_017.message", field = field_name),
                    )
                    .with_suggestion(t!("rules.cc_sk_017.suggestion")),
                );
            }
        }
    }

    /// CC-SK-022: Claude Code skips locally defined skills with names
    /// reserved for skills synced from claude.ai.
    fn validate_cc_reserved_skill_name(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-022") {
            return;
        }
        if self
            .config
            .get_claude_code_version()
            .and_then(|version| semver::Version::parse(version.trim_start_matches('v')).ok())
            .is_some_and(|version| version < semver::Version::new(2, 1, 282))
        {
            return;
        }

        let components: Vec<_> = self
            .path
            .components()
            .filter_map(|component| component.as_os_str().to_str())
            .collect();
        let is_local_claude_skill = components
            .windows(2)
            .any(|pair| pair[0] == ".claude" && pair[1] == "skills");
        if !is_local_claude_skill {
            return;
        }

        // A skill folder can itself be a plugin. Claude explicitly allows a
        // plugin named anthropic-skills, so its root SKILL.md is exempt.
        if self.path.parent().is_some_and(|folder| {
            self.config
                .fs()
                .is_file(&folder.join(".claude-plugin/plugin.json"))
        }) {
            return;
        }

        let folder = self
            .path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let name = frontmatter.name.as_deref().unwrap_or(folder);
        let reserved_namespace = |value: &str| {
            let value = value.to_ascii_lowercase();
            value == "anthropic-skills" || value.starts_with("anthropic-skills:")
        };
        let reserved_folder = folder.eq_ignore_ascii_case("synced") || reserved_namespace(folder);
        if !reserved_folder && !reserved_namespace(name) {
            return;
        }
        let reported_name = if reserved_folder { folder } else { name };

        let (line, col) = self.frontmatter_key_line_col("name");
        self.diagnostics.push(
            Diagnostic::error(
                self.path.to_path_buf(),
                line,
                col,
                "CC-SK-022",
                t!("rules.cc_sk_022.message", name = reported_name),
            )
            .with_suggestion(t!("rules.cc_sk_022.suggestion")),
        );
    }

    /// CC-SK-013: Validate context: fork has actionable instructions
    fn validate_cc_fork_instructions(&mut self, frontmatter: &SkillFrontmatter) {
        if !self.config.is_rule_enabled("CC-SK-013") {
            return;
        }

        if frontmatter.context.as_deref() != Some("fork") {
            return;
        }

        let body = if self.parts.body_start <= self.content.len() {
            &self.content[self.parts.body_start..]
        } else {
            ""
        };

        // Check if the body is empty or lacks imperative verbs
        if body.trim().is_empty() || !imperative_verb_regex().is_match(body) {
            let (line, col) = self.frontmatter_key_line_col("context");
            self.diagnostics.push(
                Diagnostic::warning(
                    self.path.to_path_buf(),
                    line,
                    col,
                    "CC-SK-013",
                    t!("rules.cc_sk_013.message"),
                )
                .with_suggestion(t!("rules.cc_sk_013.suggestion")),
            );
        }
    }

    /// CC-SK-014, CC-SK-015: Validate Claude Code boolean aliases from the YAML
    /// that Claude Code reads.
    fn validate_cc_boolean_types(&mut self) {
        self.validate_boolean_field("disable-model-invocation", "CC-SK-014", "cc_sk_014");
        self.validate_boolean_field("user-invocable", "CC-SK-015", "cc_sk_015");
    }

    /// Helper to report values outside Claude Code's accepted boolean aliases.
    fn validate_boolean_field(&mut self, field_name: &str, rule_id: &str, i18n_key: &str) {
        if !self.config.is_rule_enabled(rule_id) {
            return;
        }

        let Some(value) = self
            .parsed_frontmatter_yaml()
            .and_then(|yaml| yaml.get(field_name))
            .cloned()
        else {
            return;
        };
        if is_bool_alias_value(&value) {
            return;
        }

        let (line_num, col) = self.frontmatter_key_line_col(field_name);
        let msg_key = format!("rules.{}.message", i18n_key);
        let sug_key = format!("rules.{}.suggestion", i18n_key);
        self.diagnostics.push(
            Diagnostic::error(
                self.path.to_path_buf(),
                line_num,
                col,
                rule_id,
                t!(&msg_key, value = format!("{value:?}")),
            )
            .with_suggestion(t!(&sug_key)),
        );
    }

    /// AS-012, AS-013: Validate body content
    fn validate_body_rules(&mut self) {
        let body_raw = if self.parts.body_start <= self.content.len() {
            &self.content[self.parts.body_start..]
        } else {
            ""
        };
        let (body_line, body_col) = self.line_col_at(self.parts.body_start);

        // AS-012: Content exceeds 500 lines
        if self.config.is_rule_enabled("AS-012") {
            let line_count = body_raw.lines().count();
            if line_count > 500 {
                self.diagnostics.push(
                    Diagnostic::warning(
                        self.path.to_path_buf(),
                        body_line,
                        body_col,
                        "AS-012",
                        t!("rules.as_012.message", count = line_count),
                    )
                    .with_suggestion(t!("rules.as_012.suggestion")),
                );
            }
        }

        // AS-013: reference chains (see `portable`).
        self.validate_reference_chains();
    }

    /// AS-015: Validate directory size
    fn validate_directory(&mut self) {
        // The Claude API upload cap is 30 MB. Local Claude Code skills have
        // no documented directory-size limit, so this is an upload warning.
        if claude_skill_rules_apply(self.client, self.config)
            && self.config.is_rule_enabled("AS-015")
            && self.path.is_file()
        {
            if let Some(dir) = self.path.parent() {
                let (frontmatter_line, frontmatter_col) =
                    self.line_col_at(self.parts.frontmatter_start);
                const MAX_BYTES: u64 = 30 * 1024 * 1024;
                let size =
                    directory_size_until(dir, MAX_BYTES, self.config.fs().as_ref(), self.config);
                if size > MAX_BYTES {
                    self.diagnostics.push(
                        Diagnostic::warning(
                            self.path.to_path_buf(),
                            frontmatter_line,
                            frontmatter_col,
                            "AS-015",
                            t!("rules.as_015.message", size = size),
                        )
                        .with_suggestion(t!("rules.as_015.suggestion")),
                    );
                }
            }
        }
    }

    /// CC-SK-021 / XP-SK-002: Hardcoded user-home paths in bundled skill
    /// content. Walks the skill directory and scans the SKILL.md body, sibling
    /// `.md` bodies, and bundled scripts (whole file). Diagnostics attach to the
    /// offending file. Claude Code and unscoped skills report CC-SK-021; skills
    /// owned by any other client report the client-neutral XP-SK-002, so the
    /// same path is never reported twice.
    fn validate_hardcoded_user_paths(&mut self) {
        let rule = if claude_skill_rules_apply(self.client, self.config) {
            "CC-SK-021"
        } else {
            "XP-SK-002"
        };
        if !self.config.is_rule_enabled(rule) || !self.path.is_file() {
            return;
        }
        let Some(dir) = self.path.parent() else {
            return;
        };

        let patterns = crate::pipeline::compile_excludes_lenient(self.config);
        let root = self.config.pattern_root().unwrap_or(dir);
        // Collect in-scope files first (FS-only), then scan (mutates diagnostics).
        let mut stack = vec![dir.to_path_buf()];
        let mut files: Vec<PathBuf> = Vec::new();
        while let Some(current) = stack.pop() {
            let Ok(entries) = self.config.fs().read_dir(&current) else {
                continue;
            };
            for entry in entries {
                if entry.metadata.is_symlink {
                    continue;
                }
                let relative = crate::pipeline::normalize_rel_path(&entry.path, root);
                if entry.metadata.is_dir && crate::pipeline::should_prune_dir(&relative, &patterns)
                    || entry.metadata.is_file
                        && crate::pipeline::is_excluded_file(&relative, &patterns)
                {
                    continue;
                }
                if entry.metadata.is_dir {
                    // Skip hidden subdirectories (.git, .github, vendored caches)
                    // to avoid scanning irrelevant files. The skill directory
                    // itself is the walk root, so it is never filtered here.
                    let hidden = entry
                        .path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|s| s.starts_with('.') || s == "node_modules");
                    if !hidden {
                        stack.push(entry.path.clone());
                    }
                } else if entry.metadata.is_file {
                    files.push(entry.path.clone());
                }
            }
        }
        files.sort();
        for file in files {
            self.scan_file_for_user_paths(&file, rule);
        }
    }

    fn scan_file_for_user_paths(&mut self, file: &Path, rule: &'static str) {
        let filename = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_md = filename.ends_with(".md");

        // Reuse the in-memory content for the SKILL.md under validation.
        let owned;
        let content: &str = if file == self.path {
            self.content
        } else {
            if is_md {
                if SKIP_MD_FILENAMES.contains(&filename.as_str()) {
                    return;
                }
            } else {
                // Only read recognized scripts or extensionless files (which may
                // carry a shebang). Skip files with an unrecognized extension
                // (binaries, datasets, images) without reading them from disk.
                let readable = match file.extension().and_then(|e| e.to_str()) {
                    Some(ext) => SCRIPT_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()),
                    None => true,
                };
                if !readable {
                    return;
                }
            }
            match self.config.fs().read_to_string(file) {
                Ok(c) => {
                    owned = c;
                    &owned
                }
                Err(_) => return,
            }
        };

        let (region_start, region): (usize, &str) = if is_md {
            let parts = split_frontmatter(content);
            let start = parts.body_start.min(content.len());
            (start, &content[start..])
        } else if is_script_path(file, content) {
            (0, content)
        } else {
            return;
        };

        let hits = find_hardcoded_user_paths(region);
        if hits.is_empty() {
            return;
        }
        let lines = LineIndex::new(content);
        for hit in hits {
            let (line, col) = lines.line_col(region_start + hit.offset);
            self.diagnostics.push(
                Diagnostic::warning(
                    file.to_path_buf(),
                    line,
                    col,
                    rule,
                    if rule == "CC-SK-021" {
                        t!("rules.cc_sk_021.message", path = hit.text)
                    } else {
                        t!("rules.xp_sk_002.message", path = hit.text)
                    },
                )
                .with_suggestion(if rule == "CC-SK-021" {
                    t!("rules.cc_sk_021.suggestion")
                } else {
                    t!("rules.xp_sk_002.suggestion")
                }),
            );
        }
    }
}

const RULE_IDS: &[&str] = &[
    "AS-001",
    "AS-002",
    "AS-003",
    "AS-004",
    "AS-005",
    "AS-006",
    "AS-008",
    "AS-009",
    "AS-011",
    "AS-012",
    "AS-013",
    "AS-015",
    "AS-016",
    "AS-017",
    "AS-020",
    "AS-021",
    "AS-022",
    "AS-023",
    "AS-024",
    "AS-026",
    "AS-027",
    "AS-028",
    "PI-SK-001",
    "CC-SK-001",
    "CC-SK-002",
    "CC-SK-004",
    "CC-SK-005",
    "CC-SK-006",
    "CC-SK-007",
    "CC-SK-008",
    "CC-SK-010",
    "CC-SK-013",
    "CC-SK-014",
    "CC-SK-015",
    "CC-SK-016",
    "CC-SK-017",
    "CC-SK-018",
    "CC-SK-019",
    "CC-SK-020",
    "CC-SK-021",
    "CC-SK-022",
    "CC-SK-023",
    "CC-SK-024",
    "CC-SK-025",
    "CC-SK-027",
    "CC-SK-028",
    "CC-SK-030",
    "CC-SK-031",
    "CC-SK-032",
    "CC-SK-033",
    "CC-SK-034",
    "CC-SK-035",
    "CC-SK-036",
    "CC-PL-020",
    "XP-SK-002",
    "XP-SK-003",
    "XP-SK-004",
];

pub struct SkillValidator;

/// Helper to check if a tool name is valid for skills (either known or properly formatted MCP tool).
fn is_valid_skill_tool_name(tool: &str) -> bool {
    is_valid_mcp_tool_format(tool, KNOWN_TOOLS)
}

/// Look for evidence of use, without interpreting shell syntax or reading scripts.
fn unmentioned_grants<'a>(body: &str, tools: &[&'a str]) -> Vec<&'a str> {
    use crate::parsers::markdown::{CodeRegion, code_regions};
    use std::collections::HashSet;
    let words: HashSet<_> = body
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .collect();
    if words
        .iter()
        .any(|w| w.eq_ignore_ascii_case("subagent") || w.eq_ignore_ascii_case("subagents"))
        || tools
            .iter()
            .any(|t| matches!(t.split('(').next(), Some("Agent" | "Task")))
    {
        return Vec::new();
    }
    let mut commands = HashSet::new();
    for region in code_regions(body) {
        let text = match region {
            CodeRegion::Inline { start, end } => &body[start..end],
            CodeRegion::Fence { info, text, .. }
                if matches!(
                    info.split_whitespace().next(),
                    None | Some("sh" | "bash" | "zsh" | "shell" | "console")
                ) =>
            {
                text
            }
            _ => continue,
        };
        commands.extend(
            text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-' | '.' | '+')),
        );
    }
    tools
        .iter()
        .copied()
        .filter(|tool| {
            if let Some(cmd) = tool
                .strip_prefix("Bash(")
                .and_then(|s| s.strip_suffix(":*)"))
            {
                return !cmd.is_empty()
                    && cmd
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '+'))
                    && !commands.contains(cmd);
            }
            KNOWN_TOOLS.contains(tool)
                && !matches!(*tool, "Bash" | "PowerShell")
                && !words.contains(*tool)
        })
        .collect()
}

/// Derive Claude Code's command name when frontmatter omits `name`.
///
/// Directory-based skills use the directory name, including plugin-root
/// `SKILL.md` files. Legacy command files use their Markdown file stem.
fn derived_claude_skill_name(path: &Path) -> String {
    if path.file_name().and_then(|name| name.to_str()) == Some("SKILL.md") {
        return path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();
    }

    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_string()
}

/// A legacy `.claude/commands/` file gets one migration note (CC-SK-027),
/// not the skill field rules: Claude Code still loads command files, and its
/// docs say to prefer skills for new work.
fn validate_claude_command(mut ctx: ValidationContext<'_>) -> Vec<Diagnostic> {
    ctx.validate_cc_command_note();
    ctx.diagnostics
}

impl Validator for SkillValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: RULE_IDS,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        if !config.rules().frontmatter_validation {
            return Vec::new();
        }

        let mut ctx = ValidationContext::new(path, content, config);
        // A legacy `.claude/commands/*.md` file is a Claude Code command, not
        // an Agent Skill: it gets a migration note only.
        let is_command = is_claude_command_path(path);
        if is_command {
            ctx.client = SkillClient::ClaudeCode;
            return validate_claude_command(ctx);
        }

        // Phase 0: Raw YAML type checks (CC-SK-014, CC-SK-015)
        // Run before serde parsing since string booleans cause parse failures
        if ctx.parts.has_frontmatter
            && ctx.parts.has_closing
            && claude_skill_rules_apply(ctx.client, ctx.config)
        {
            ctx.validate_cc_boolean_types();
        }

        // Phase 1: Structure validation (AS-001, AS-016)
        ctx.validate_frontmatter_structure();

        // Early return if frontmatter couldn't be parsed
        let Some(frontmatter) = ctx.frontmatter.take() else {
            return ctx.diagnostics;
        };

        // Phase 2: Required fields (AS-002, AS-003)
        ctx.validate_required_fields(&frontmatter);

        // Phase 3: Name validation (AS-004, AS-005, AS-006, AS-017)
        if let Some(name) = frontmatter.name.as_deref() {
            ctx.validate_name_rules(name);
            ctx.validate_name_directory_match(name);
        }

        // Phase 4: Description validation (AS-008, AS-009)
        if let Some(description) = frontmatter.description.as_deref() {
            ctx.validate_description_rules(description, frontmatter.when_to_use.as_deref());
        }

        // Phase 5: Compatibility validation (AS-011)
        ctx.validate_compatibility(&frontmatter);

        if ctx.client == SkillClient::Pi
            && ctx.config.is_rule_enabled("PI-SK-001")
            && let Some(value) = frontmatter.allowed_tools.as_deref()
        {
            // Pi extensions may register more tools. This is advisory only.
            const BUILTINS: &[&str] = &[
                "read",
                "bash",
                "powershell",
                "edit",
                "write",
                "grep",
                "find",
                "ls",
            ];
            let (line, col) = ctx.frontmatter_key_line_col("allowed-tools");
            for tool in split_tool_list(value) {
                let name = tool.split('(').next().unwrap_or(tool);
                if !BUILTINS.contains(&name) {
                    ctx.diagnostics.push(Diagnostic::warning(
                        path.to_path_buf(),
                        line,
                        col,
                        "PI-SK-001",
                        t!("rules.pi_sk_001.message", tool = name),
                    ));
                }
            }
        }

        // Phases 6-15: Claude Code skill rules (CC-SK-*). These encode Claude
        // Code's skill schema (Claude-only fields, tool list, model values,
        // hooks, fork/argument semantics). They run for Claude Code skills and
        // for unscoped skills (Unknown client), but are suppressed for skills
        // owned by another known tool (Codex/OpenCode/…), which are covered by
        // the generic AS-* rules above and the per-client skill validator.
        if claude_skill_rules_apply(ctx.client, ctx.config) {
            // Phase 6: CC-SK-010 (hooks in frontmatter)
            ctx.validate_cc_hooks();

            // CC-SK-011 is retired: inline user permission can invoke a skill
            // with both user-invocable=false and disable-model-invocation=true.

            // Phase 9: CC-SK-016 ($ARGUMENTS[n] without argument-hint)
            ctx.validate_cc_indexed_arguments(&frontmatter);

            // Phase 9b: CC-SK-023 ($N inside code in a skill without arguments)
            ctx.validate_cc_positional_placeholder_in_code(&frontmatter);

            // Phase 10: CC-SK-013 (fork without actionable instructions)
            ctx.validate_cc_fork_instructions(&frontmatter);

            // Phase 11: CC-SK-017 (unknown frontmatter fields)
            ctx.validate_cc_unknown_frontmatter_fields();
            ctx.validate_cc_reserved_skill_name(&frontmatter);

            // Phase 12-15: Claude Code rules (CC-SK-001-009). Claude Code
            // allows name and description to be omitted, but the remaining
            // frontmatter fields still need validation.
            let schema = SkillSchema {
                name: frontmatter
                    .name
                    .as_deref()
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| derived_claude_skill_name(path)),
                description: frontmatter
                    .description
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                license: frontmatter.license.clone(),
                compatibility: frontmatter.compatibility.clone(),
                // SkillSchema represents the generic string-map contract.
                // Claude-only metadata values have no validation semantics;
                // retain the string entries needed by the generic schema.
                metadata: frontmatter.metadata.as_ref().and_then(|value| {
                    value.as_mapping().map(|entries| {
                        entries
                            .iter()
                            .filter_map(|(key, value)| {
                                Some((key.as_str()?.to_string(), value.as_str()?.to_string()))
                            })
                            .collect()
                    })
                }),
                allowed_tools: frontmatter.allowed_tools.clone(),
                disallowed_tools: frontmatter.disallowed_tools.clone(),
                argument_hint: frontmatter.argument_hint.clone(),
                disable_model_invocation: frontmatter.disable_model_invocation,
                user_invocable: frontmatter.user_invocable,
                model: frontmatter.model.clone(),
                context: frontmatter.context.clone(),
                background: frontmatter.background,
                agent: frontmatter.agent.clone(),
                effort: frontmatter.effort.clone(),
                paths: frontmatter.paths.clone(),
                shell: frontmatter.shell.clone(),
            };

            // CC-SK-006 (dangerous auto-invocation) and CC-SK-009 (too many injections)
            ctx.validate_cc_safety(&schema, &frontmatter);

            // CC-SK-007 (unrestricted Bash) and CC-SK-008 (unknown tools)
            ctx.validate_cc_tools(&schema);

            // CC-SK-001-004 (model/context validation)
            ctx.validate_cc_model_context(&schema);

            // CC-SK-005 (agent type)
            ctx.validate_cc_agent(&schema);

            // CC-SK-018 (effort), CC-SK-019 (paths), CC-SK-020 (shell)
            ctx.validate_cc_effort_paths_shell(&schema);

            // CC-SK-024, CC-SK-025, CC-SK-028, CC-SK-030..035, CC-PL-020 and
            // handler checks on frontmatter hooks.
            ctx.validate_cc_description_presence(&frontmatter);
            ctx.validate_cc_upload_constraints(&frontmatter);
            ctx.validate_cc_description_style(&frontmatter);
            ctx.validate_cc_vague_name(&frontmatter);
            ctx.validate_cc_injected_commands(&frontmatter);
            ctx.validate_cc_injection_examples();
            ctx.validate_cc_plugin_vars();
            ctx.validate_cc_frontmatter_hooks();
            ctx.validate_cc_listing_budget();
            ctx.validate_cc_reference_toc();
        } // end Claude Code skill rules (CC-SK-*)

        // Phase 16: Body validation (AS-012, AS-013)
        ctx.validate_body_rules();

        // Phase 17: Directory validation (AS-015)
        ctx.validate_directory();

        // Phase 18: Bundled-content scan (CC-SK-021 / XP-SK-002)
        ctx.validate_hardcoded_user_paths();

        // Phase 19: client-neutral skill checks (AS-020..AS-024, AS-026,
        // AS-027, XP-SK-003, XP-SK-004)
        ctx.validate_portable_rules(&frontmatter);

        ctx.diagnostics
    }
}

#[cfg(test)]
mod tests;
