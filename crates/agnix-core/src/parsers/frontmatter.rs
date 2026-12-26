//! YAML frontmatter parser
//!
//! ## Security: YAML Bomb Protection
//!
//! YAML bombs (deeply nested structures that expand to disproportionate memory)
//! are mitigated by a layered defense:
//!
//! 1. **File Size Limit**: DEFAULT_MAX_FILE_SIZE (1 MiB) in file_utils.rs prevents
//!    extremely large YAML payloads from being read.
//!
//! 2. **Parser Library**: agnix's direct `serde_yaml` crate name is backed by
//!    the maintained `serde_norway` package, which preserves the YAML parser API.
//!    The parser is not treated as the nesting or expansion-bomb boundary; agnix's
//!    own size cap and depth guard below provide that protection.
//!
//! 3. **Memory Limit**: The entire file is bounded at 1 MiB, limiting total
//!    memory consumption regardless of structure complexity.
//!
//! 4. **Explicit Depth Check**: `check_yaml_depth` rejects frontmatter whose
//!    structural nesting (flow-style `[`/`{` or block-style leading `- ` /
//!    leading whitespace) exceeds [`MAX_YAML_DEPTH`]. This runs before
//!    `serde_yaml::from_str` so pathological inputs are refused cheaply
//!    without building the intermediate deserialization tree.
//!
//! **Known Limitation**: `check_yaml_depth` is a conservative syntactic
//! approximation, not a full YAML parser. It uses the maximum of three
//! signals (flow bracket depth, block dash-list depth, leading-whitespace
//! indent depth in 2-space units) and rejects anything above 32. Quoted
//! scalars (single- and double-quoted) are tracked across line boundaries
//! so brackets/dashes inside multi-line quoted strings are not miscounted
//! as structural depth. Block scalars (`|` / `>`) are not modeled; because
//! their contents are indented at or below the key's indent, they at worst
//! contribute to `max_indent_units` and cannot induce false positives
//! below the 32-unit cap on realistic frontmatter. False positives remain
//! possible on extreme but legitimate inputs; in that case raise
//! `MAX_YAML_DEPTH` rather than disabling the check.

use std::borrow::Cow;
use std::collections::HashMap;

use crate::diagnostics::{CoreError, LintResult, ValidationError};
use serde::de::{DeserializeOwned, IgnoredAny};

/// Normalize CRLF (`\r\n`) and lone CR (`\r`) line endings to LF (`\n`).
///
/// Returns `Cow::Borrowed` (zero allocation) when no `\r` is present.
/// When normalization is needed, uses a single-pass scan to avoid the double
/// allocation that would result from two sequential `replace` calls.
#[inline]
pub fn normalize_line_endings(s: &str) -> Cow<'_, str> {
    if !s.contains('\r') {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            // Consume a following '\n' so that \r\n becomes a single \n.
            chars.next_if_eq(&'\n');
            out.push('\n');
        } else {
            out.push(ch);
        }
    }
    Cow::Owned(out)
}

/// Maximum allowed YAML structural nesting depth.
///
/// Realistic agent-config frontmatter is almost never deeper than 5 - 6
/// levels; 32 leaves plenty of headroom for unusual-but-legitimate inputs
/// while still bounding pathological "YAML bomb" nesting that can cost
/// disproportionate memory in the YAML parser.
pub const MAX_YAML_DEPTH: usize = 32;

/// Reject YAML frontmatter whose structural nesting depth exceeds
/// [`MAX_YAML_DEPTH`]. Runs in O(n) over the input without allocating.
///
/// This is a conservative pre-parse guard: we track three independent
/// approximations of depth and reject if any of them exceeds the limit.
///
/// 1. **Flow-style bracket depth**: max concurrent `[` / `{` open.
/// 2. **Block-style dash depth**: max consecutive `- ` prefixes on one line
///    (e.g. `- - - - value` opens four list levels).
/// 3. **Indentation depth**: deepest leading-whitespace indent on any
///    non-blank line, measured in 2-space units (tabs count as one unit).
///
/// # Errors
///
/// Returns `ValidationError::Other` with a descriptive message if depth
/// exceeds the limit.
pub(crate) fn check_yaml_depth(yaml: &str) -> LintResult<()> {
    let mut flow_depth: usize = 0;
    let mut max_flow: usize = 0;
    let mut max_dash: usize = 0;
    let mut max_indent_units: usize = 0;
    // Quote state is tracked ACROSS lines: YAML single- and double-quoted
    // scalars are permitted to span multiple lines, so brackets inside a
    // multi-line quoted scalar must not be counted as structural depth.
    let mut in_single: bool = false;
    let mut in_double: bool = false;

    for line in yaml.lines() {
        // When we're mid quoted-scalar (carried over from a previous line),
        // the whole line is part of the scalar value until the closing quote;
        // indent/dash-list signals don't apply. Scan only for the quote
        // terminator (and bracket chars, which we ignore inside quotes).
        if in_single || in_double {
            let bytes = line.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                let b = bytes[i];
                if in_single {
                    if b == b'\'' {
                        // '' inside a single-quoted string is a literal apostrophe (escape).
                        if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                            i += 2;
                            continue;
                        }
                        in_single = false;
                    }
                } else if in_double {
                    if b == b'\\' {
                        // Skip escaped char in double-quoted scalar.
                        i += 2;
                        continue;
                    }
                    if b == b'"' {
                        in_double = false;
                    }
                }
                i += 1;
            }
            // Line was (wholly or partly) a scalar continuation; no
            // structural accounting for this line.
            continue;
        }

        // Count leading whitespace as indentation units (2 spaces = 1 unit,
        // tab = 1 unit). Skip blank lines.
        let leading_ws = line
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        let trimmed = &line[leading_ws..];
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Count each leading space and each leading tab as one indent unit.
        // A previous draft used `spaces / 2 + tabs` to match YAML's typical
        // 2-space indent convention, but that lets 1-space-indented YAML
        // (still valid) hide from the cap — 63 nested maps at 1 space each
        // yield `indent_units == 63 / 2 == 31` and slip past `MAX_YAML_DEPTH`.
        // Counting raw columns guarantees pathological depth is flagged no
        // matter which indent width the attacker chose.
        let spaces = line.bytes().take_while(|b| *b == b' ').count();
        let tabs = line[spaces..].bytes().take_while(|b| *b == b'\t').count();
        let indent_units = spaces + tabs;
        if indent_units > max_indent_units {
            max_indent_units = indent_units;
        }

        // Count consecutive "- " dash-list prefixes at the start of the
        // content (after indentation). Example: "- - - value" = 3 levels.
        let mut rest = trimmed;
        let mut dashes: usize = 0;
        while let Some(after) = rest.strip_prefix("- ") {
            dashes += 1;
            rest = after;
        }
        if dashes > max_dash {
            max_dash = dashes;
        }

        // Track flow-style bracket depth, respecting single/double quoted
        // strings so brackets inside quotes don't inflate the count. Quote
        // state can persist to the next line if a scalar is unterminated.
        let bytes = rest.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if in_single {
                if b == b'\'' {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                        i += 2;
                        continue;
                    }
                    in_single = false;
                }
            } else if in_double {
                if b == b'\\' {
                    i += 2;
                    continue;
                }
                if b == b'"' {
                    in_double = false;
                }
            } else {
                match b {
                    b'\'' => in_single = true,
                    b'"' => in_double = true,
                    b'#' => break, // YAML line comment
                    b'[' | b'{' => {
                        flow_depth += 1;
                        if flow_depth > max_flow {
                            max_flow = flow_depth;
                        }
                    }
                    b']' | b'}' => {
                        flow_depth = flow_depth.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        // Quote state intentionally persists to the next line so multi-line
        // quoted scalars are handled correctly.
    }

    let observed = max_flow.max(max_dash).max(max_indent_units);
    if observed > MAX_YAML_DEPTH {
        return Err(CoreError::Validation(ValidationError::Other(
            anyhow::anyhow!(
                "YAML frontmatter nesting depth {} exceeds maximum {} (possible YAML bomb)",
                observed,
                MAX_YAML_DEPTH
            ),
        )));
    }
    Ok(())
}

/// Reject duplicate top-level YAML mapping keys before serde's default
/// last-wins behavior can collapse them.
pub(crate) fn check_yaml_duplicate_top_level_keys(yaml: &str) -> LintResult<()> {
    let mut seen: HashMap<&str, usize> = HashMap::new();

    for (idx, line) in yaml.lines().enumerate() {
        let line_no = idx + 1;
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }

        let Some(key) = top_level_yaml_key(line) else {
            continue;
        };

        if let Some(first_line) = seen.insert(key, line_no) {
            return Err(CoreError::Validation(ValidationError::Other(
                anyhow::anyhow!(
                    "Duplicate YAML frontmatter key '{}' at line {} (first defined at line {})",
                    key,
                    line_no,
                    first_line
                ),
            )));
        }
    }

    Ok(())
}

fn top_level_yaml_key(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let key = if let Some(stripped) = trimmed.strip_suffix(':') {
        stripped
    } else {
        let idx = trimmed.find(": ")?;
        &trimmed[..idx]
    };
    let key = key.trim();
    if key.is_empty() || key.starts_with('-') || key.starts_with('?') {
        return None;
    }
    let key = strip_matching_yaml_key_quotes(key);
    if key.is_empty() {
        return None;
    }
    Some(key)
}

fn strip_matching_yaml_key_quotes(key: &str) -> &str {
    let Some(unquoted) = key.strip_prefix('"').and_then(|key| key.strip_suffix('"')) else {
        return key
            .strip_prefix('\'')
            .and_then(|key| key.strip_suffix('\''))
            .unwrap_or(key);
    };
    unquoted
}

/// The YAML that Claude Code reads fields from, given raw frontmatter.
///
/// When frontmatter does not parse, Claude Code quotes its one-line values and
/// parses once more, so `description: Use when: asked` and `paths: **/*.ts`
/// keep their meaning. Returns that quoted text when it is the one that
/// parses, and `yaml` itself otherwise: when it needs no recovery, and when
/// recovery does not help and Claude Code drops every field. Quoting keeps
/// line numbers but moves columns.
///
/// Other clients need strict YAML. Use this for Claude Code files only.
pub(crate) fn claude_code_yaml(yaml: &str) -> Cow<'_, str> {
    let parses = |yaml: &str| serde_yaml::from_str::<IgnoredAny>(yaml).is_ok();
    if parses(yaml) {
        return Cow::Borrowed(yaml);
    }
    let quoted = yaml
        .lines()
        .map(quote_one_line_value)
        .collect::<Vec<_>>()
        .join("\n");
    if parses(&quoted) {
        Cow::Owned(quoted)
    } else {
        Cow::Borrowed(yaml)
    }
}

/// `line` with its value quoted, when Claude Code quotes it.
///
/// Observed with `claude plugin validate` and sessions of Claude Code 2.1.358:
/// the line is `key: value` without indentation, the key has only ASCII
/// letters, `_` and `-`, and the value holds `: ` or a character with a meaning
/// in YAML and is not already in quotes. List items, nested values and wrapped
/// lines stay as they are, and so do a `[a, b]` list and a quoted value with a
/// comment after it.
fn quote_one_line_value(line: &str) -> Cow<'_, str> {
    const SPECIAL: &[char] = &[
        '{', '}', '[', ']', '*', '&', '#', '!', '|', '>', '%', '@', '`',
    ];
    let Some((key, rest)) = line.split_once(':') else {
        return Cow::Borrowed(line);
    };
    let value = rest.trim_start();
    let in_quotes = |quote: char| value.starts_with(quote) && value.ends_with(quote);
    if key.is_empty()
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || matches!(b, b'_' | b'-'))
        || value.len() == rest.len()
        || in_quotes('"')
        || in_quotes('\'')
        || !(value.contains(SPECIAL) || value.contains(": "))
    {
        return Cow::Borrowed(line);
    }
    let reads_as_written = value.starts_with(['[', '"', '\''])
        && matches!(
            serde_yaml::from_str(value),
            Ok(serde_yaml::Value::Sequence(_) | serde_yaml::Value::String(_))
        );
    if reads_as_written {
        return Cow::Borrowed(line);
    }
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    Cow::Owned(format!("{key}: \"{escaped}\""))
}

/// Parse YAML frontmatter from markdown content
///
/// Expects content in format:
/// ```markdown
/// ---
/// key: value
/// ---
/// body content
/// ```
///
/// # Security
///
/// Protected against YAML bombs by a layered defense: the 1 MiB file size
/// cap, an explicit pre-parse depth check ([`check_yaml_depth`], limit
/// [`MAX_YAML_DEPTH`]), and the parser's internal protections. See module
/// documentation for details.
#[allow(dead_code)] // used in cfg(test) and __internal; not yet used by production validators
pub fn parse_frontmatter<T: DeserializeOwned>(content: &str) -> LintResult<(T, String)> {
    let parts = split_frontmatter(content);
    // Pre-parse depth check to bound memory use on pathological inputs.
    check_yaml_depth(&parts.frontmatter)?;
    check_yaml_duplicate_top_level_keys(&parts.frontmatter)?;
    let parsed: T = serde_yaml::from_str(&parts.frontmatter)
        .map_err(|e| CoreError::Validation(ValidationError::Other(e.into())))?;
    Ok((parsed, parts.body.trim_start().to_string()))
}

/// Extract frontmatter and body from content with offsets.
#[derive(Debug, Clone)]
pub struct FrontmatterParts {
    pub has_frontmatter: bool,
    pub has_closing: bool,
    pub frontmatter: String,
    pub body: String,
    pub frontmatter_start: usize,
    pub body_start: usize,
}

/// Split frontmatter and body from content.
pub fn split_frontmatter(content: &str) -> FrontmatterParts {
    split_frontmatter_inner(content, false)
}

/// Gemini CLI 0.66 accepts horizontal whitespace after both delimiters.
/// Keep that client-specific behavior separate from the generic parser.
pub(crate) fn split_gemini_frontmatter(content: &str) -> FrontmatterParts {
    split_frontmatter_inner(content, true)
}

fn split_frontmatter_inner(content: &str, delimiter_whitespace: bool) -> FrontmatterParts {
    let (content, bom_offset) = match content.strip_prefix('\u{FEFF}') {
        Some(content) => (content, '\u{FEFF}'.len_utf8()),
        None => (content, 0),
    };
    let trimmed = content.trim_start();
    let trim_offset = bom_offset + content.len() - trimmed.len();

    // Check for opening ---
    if !trimmed.starts_with("---") {
        return FrontmatterParts {
            has_frontmatter: false,
            has_closing: false,
            frontmatter: String::new(),
            body: trimmed.to_string(),
            frontmatter_start: trim_offset,
            body_start: trim_offset,
        };
    }

    let rest = &trimmed[3..];

    // Skip the newline that follows the opening --- delimiter so that
    // the extracted frontmatter starts at the first content character.
    let newline_len = if delimiter_whitespace {
        rest.find('\n')
            .filter(|end| {
                rest[..*end]
                    .bytes()
                    .all(|b| matches!(b, b' ' | b'\t' | b'\r'))
            })
            .map_or(0, |end| end + 1)
    } else if rest.starts_with("\r\n") {
        2
    } else if rest.starts_with('\n') {
        1
    } else {
        0
    };

    let frontmatter_start = trim_offset + 3 + newline_len;

    // Find closing ---
    let closing = rest.match_indices("\n---").find(|(pos, _)| {
        !delimiter_whitespace
            || rest[pos + 4..]
                .split('\n')
                .next()
                .unwrap_or_default()
                .bytes()
                .all(|b| matches!(b, b' ' | b'\t' | b'\r'))
    });
    if let Some((end_pos, _)) = closing {
        let frontmatter = rest.get(newline_len..end_pos).unwrap_or("");
        let closing_whitespace = if delimiter_whitespace {
            rest[end_pos + 4..]
                .bytes()
                .take_while(|b| matches!(b, b' ' | b'\t'))
                .count()
        } else {
            0
        };
        let body = &rest[end_pos + 4 + closing_whitespace..];
        FrontmatterParts {
            has_frontmatter: true,
            has_closing: true,
            frontmatter: frontmatter.to_string(),
            body: body.to_string(),
            frontmatter_start,
            // end_pos is relative to `rest` (= trimmed[trim_offset+3..]), so body_start
            // does not include newline_len - it accounts for the full \n--- (4 bytes).
            body_start: trim_offset + 3 + end_pos + 4 + closing_whitespace,
        }
    } else {
        // No closing marker - treat entire file as body
        let body = &rest[newline_len..];
        FrontmatterParts {
            has_frontmatter: true,
            has_closing: false,
            frontmatter: String::new(),
            body: body.to_string(),
            frontmatter_start,
            body_start: frontmatter_start,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestFrontmatter {
        name: String,
        description: String,
    }

    #[test]
    fn test_parse_frontmatter() {
        let content = r#"---
name: test-skill
description: A test skill
---
Body content here"#;

        let (fm, body): (TestFrontmatter, String) = parse_frontmatter(content).unwrap();
        assert_eq!(fm.name, "test-skill");
        assert_eq!(fm.description, "A test skill");
        assert_eq!(body, "Body content here");
    }

    #[test]
    fn test_duplicate_top_level_frontmatter_key_rejected() {
        let content = r#"---
name: first-name
description: A test skill
name: second-name
---
Body content here"#;

        let result: LintResult<(TestFrontmatter, String)> = parse_frontmatter(content);
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("Duplicate YAML frontmatter key 'name'"),
            "expected duplicate-key error, got: {err}"
        );
        assert!(err.contains("line 3"));
    }

    #[test]
    fn test_nested_same_key_does_not_trip_top_level_duplicate_guard() {
        let yaml = r#"
name: test-skill
description: A test skill
metadata:
  name: nested-name
"#;

        assert!(check_yaml_duplicate_top_level_keys(yaml).is_ok());
    }

    #[test]
    fn test_colon_in_top_level_key_does_not_trip_duplicate_guard() {
        let yaml = r#"
rdf:type: agent-config
rdf: namespace
"http://example.com/schema": value
http://example.com: bare-url-key
"#;

        assert!(check_yaml_duplicate_top_level_keys(yaml).is_ok());
    }

    #[test]
    fn test_quoted_duplicate_top_level_key_rejected() {
        let yaml = r#"
name: first-name
"name": second-name
'description': first-description
description: second-description
"#;

        let err = check_yaml_duplicate_top_level_keys(yaml)
            .expect_err("quoted and unquoted copies should be duplicate keys")
            .to_string();
        assert!(
            err.contains("Duplicate YAML frontmatter key 'name'"),
            "expected normalized duplicate-key error, got: {err}"
        );
    }

    /// Each case is what Claude Code 2.1.358 does with the file: `claude plugin
    /// validate` accepts the first list and rejects the second.
    #[test]
    fn test_claude_code_yaml_recovers_what_claude_code_recovers() {
        let value = |yaml: &str| -> Option<String> {
            let parsed: serde_yaml::Value = serde_yaml::from_str(&claude_code_yaml(yaml)).ok()?;
            parsed.get("k")?.as_str().map(str::to_string)
        };
        for text in [
            "a: b: c",
            "a: b:",
            "[beta] reads files",
            "[filename] [format]",
            "[open",
            "{a} b",
            "] a",
            "**/*.ts",
            "&a &b c",
            "!a!b c",
            "|a",
            ">a",
            "%a",
            "@a b: c",
            "`rg` wrapper",
            "\"Q\" then: x",
            "\"Q\" then # x",
            "\"unclosed: x",
            "say \"a: b\" now: c",
            "a\\b: c\\d \\n",
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}: \u{1f600} [x]",
        ] {
            assert_eq!(value(&format!("k: {text}")).as_deref(), Some(text));
        }
        for key in ["k_a", "k-a", "-k", "_k", "Kab"] {
            assert!(matches!(
                claude_code_yaml(&format!("{key}: a: b")),
                Cow::Owned(_)
            ));
        }
        // The other lines keep their types unless they hold such a character.
        assert_eq!(
            claude_code_yaml("a: true\nb: [x, y]\nc: \"q: r\"\nk:   a: b"),
            "a: true\nb: [x, y]\nc: \"q: r\"\nk: \"a: b\""
        );
        // A list, or a quoted value with a comment, is read as it is written.
        // Anything else that holds such a character is quoted whole.
        for (value, quoted) in [
            ("[Read, Grep]", false),
            (
                "[Read, \"\u{5e9}\u{5dc}\u{5d5}\u{5dd}: \u{1f600}\"] # note",
                false,
            ),
            ("\"Read\" # note", false),
            ("'Read' # a: b", false),
            ("{a: Read}", true),
            ("Read # only", true),
            ("[Read] [Grep]", true),
            ("[*, Read]", true),
            ("[Read, Grep", true),
        ] {
            let yaml = claude_code_yaml(&format!("k: a: b\nv: {value}")).into_owned();
            let line = if quoted {
                format!("v: \"{value}\"")
            } else {
                format!("v: {value}")
            };
            assert_eq!(yaml, format!("k: \"a: b\"\n{line}"));
        }

        for yaml in [
            "k: a:",
            "k: - a",
            "k: \"Q\" then",
            "k: \"Q\" and \"R\"",
            "k: 'it's a: b'",
            "k: \"Q\" then:x",
            "k1: a: b",
            "k.a: a: b",
            "k a: a: b",
            "\"k\": a: b",
            "k : a: b",
            "\u{5d0}\u{5d1}: a: b",
            " k: a: b\nz: 1",
            "k:\n  - a: b: c",
            "k:\n- [a] b",
            "k: a: b\n  more text",
            "k: a: b\n\tx: y",
            "k: a: b\njunk",
            "z: |\n  text\nk: a: b",
            "z: [a,\n b]\nk: a: b",
        ] {
            assert!(matches!(claude_code_yaml(yaml), Cow::Borrowed(_)), "{yaml}");
            assert!(
                serde_yaml::from_str::<IgnoredAny>(yaml).is_err(),
                "still an error for Claude Code: {yaml}"
            );
        }
        // Valid YAML is never changed.
        for yaml in ["k: [a, b]", "k: \"a: b\"", "k: a # b: c", ""] {
            assert!(matches!(claude_code_yaml(yaml), Cow::Borrowed(_)), "{yaml}");
        }
    }

    #[test]
    fn test_no_frontmatter() {
        let content = "Just body content";
        let result: LintResult<(TestFrontmatter, String)> = parse_frontmatter(content);
        assert!(result.is_err()); // Should fail to deserialize empty frontmatter
    }

    #[test]
    fn test_split_frontmatter_basic() {
        let content = "---\nname: test\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert_eq!(parts.frontmatter, "name: test");
        assert_eq!(parts.body, "\nbody");
        // frontmatter_start points past "---\n" (4 bytes)
        assert_eq!(parts.frontmatter_start, 4);
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_accepts_utf8_bom() {
        let content = "\u{FEFF}---\nname: test\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert_eq!(parts.frontmatter, "name: test");
        assert_eq!(parts.frontmatter_start, 7);
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_no_closing() {
        let content = "---\nname: test";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(!parts.has_closing);
        assert!(parts.frontmatter.is_empty());
        assert_eq!(parts.body, "name: test");
        assert_eq!(parts.body_start, 4); // past ---\n
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_no_closing_crlf() {
        let content = "---\r\nname: test";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(!parts.has_closing);
        assert!(parts.frontmatter.is_empty());
        assert_eq!(parts.body, "name: test");
        assert_eq!(parts.body_start, 5); // past ---\r\n
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_empty() {
        let content = "";
        let parts = split_frontmatter(content);
        assert!(!parts.has_frontmatter);
        assert!(!parts.has_closing);
    }

    #[test]
    fn test_split_frontmatter_empty_body_lf() {
        // --- immediately followed by closing --- with LF
        let content = "---\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert_eq!(parts.frontmatter, "");
        assert_eq!(parts.body, "\nbody");
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_empty_body_crlf() {
        // --- immediately followed by closing --- with CRLF
        let content = "---\r\n---\r\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert_eq!(parts.frontmatter, "");
        assert_eq!(parts.body, "\r\nbody");
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_whitespace_prefix() {
        let content = "  \n---\nkey: val\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
    }

    #[test]
    fn test_split_frontmatter_multiple_dashes() {
        let content = "---\nfirst: 1\n---\nmiddle\n---\nlast";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        // Should split at first closing ---
        assert!(parts.body.contains("middle"));
    }

    // ===== Edge Case Tests =====

    // Note: split_frontmatter itself does not normalize CRLF line endings.
    // The pipeline normalizes content before calling it (see pipeline.rs).
    // These tests document the raw parser behavior with CRLF input.
    #[test]
    fn test_split_frontmatter_crlf() {
        let content = "---\r\nname: test\r\n---\r\nbody";
        let parts = split_frontmatter(content);
        // find("\n---") matches at "\r\n---" since \n is contained in \r\n
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(parts.body.contains("body"));
    }

    // See comment above test_split_frontmatter_crlf for why this tests raw
    // (un-normalized) CRLF behavior.
    #[test]
    fn test_split_frontmatter_crlf_byte_offsets() {
        let content = "---\r\nname: test\r\n---\r\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);

        // Verify offsets are within bounds
        assert!(parts.frontmatter_start <= content.len());
        assert!(parts.body_start <= content.len());

        // frontmatter_start is at byte 5 (after "---\r\n")
        assert_eq!(parts.frontmatter_start, 5);

        // The leading \r\n after "---" is stripped from frontmatter.
        // Content after "---": "\r\nname: test\r\n---\r\nbody"
        // newline_len = 2 (CRLF)
        // find("\n---") matches at index 13 in rest ("\r\nname: test\r" = 13 chars)
        // frontmatter = rest[2..13] = "name: test\r"
        assert_eq!(parts.frontmatter, "name: test\r");
    }

    #[test]
    fn test_split_frontmatter_no_newline_after_opener() {
        // --- immediately followed by content (no newline), newline_len = 0
        let content = "---key: val\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert_eq!(parts.frontmatter_start, 3); // newline_len = 0
        assert_eq!(parts.frontmatter, "key: val");
        assert_eq!(&content[parts.body_start..], parts.body);
    }

    #[test]
    fn test_split_frontmatter_unicode_values() {
        let content = "---\nname: \u{4f60}\u{597d}\ndescription: caf\u{00e9}\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(
            parts.frontmatter.contains("\u{4f60}\u{597d}"),
            "Frontmatter should contain CJK characters"
        );
        assert!(
            parts.frontmatter.contains("caf\u{00e9}"),
            "Frontmatter should contain accented character"
        );
    }

    #[test]
    fn test_split_frontmatter_escaped_quotes() {
        let content = "---\nname: \"test\\\"skill\"\ndescription: test\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(
            parts.frontmatter.contains("test\\\"skill"),
            "Frontmatter should preserve escaped quotes"
        );
    }

    #[test]
    fn test_split_frontmatter_long_lines() {
        let long_value = "x".repeat(5000);
        let content = format!("---\nname: {}\n---\nbody", long_value);
        let parts = split_frontmatter(&content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(parts.frontmatter.contains(&long_value));
    }

    #[test]
    fn test_split_frontmatter_empty_values() {
        let content = "---\nname:\ndescription: test\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        // Parser splits without validating values
        assert!(parts.frontmatter.contains("name:"));
    }

    #[test]
    fn test_split_frontmatter_nested_yaml() {
        let content = "---\nmetadata:\n  key1: val1\n  key2: val2\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(parts.frontmatter.contains("key1: val1"));
        assert!(parts.frontmatter.contains("key2: val2"));
    }

    #[test]
    fn test_split_frontmatter_mixed_line_endings() {
        let content = "---\nname: test\r\ndescription: val\n---\nbody";
        let parts = split_frontmatter(content);
        // Should not panic and should detect frontmatter
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
    }

    #[test]
    fn test_split_frontmatter_emoji_in_yaml_keys() {
        // Emoji characters (4-byte UTF-8) in YAML keys should be handled without panic
        let content = "---\n\u{1f525}fire: hot\n\u{1f680}rocket: fast\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(parts.frontmatter.contains("\u{1f525}fire"));
        assert!(parts.frontmatter.contains("\u{1f680}rocket"));
        // Verify byte offsets are valid char boundaries
        assert!(content.is_char_boundary(parts.frontmatter_start));
        assert!(content.is_char_boundary(parts.body_start));
    }

    #[test]
    fn test_split_frontmatter_emoji_in_yaml_values() {
        let content = "---\nstatus: \u{2705} done\nmood: \u{1f60a}\n---\nbody";
        let parts = split_frontmatter(content);
        assert!(parts.has_frontmatter);
        assert!(parts.has_closing);
        assert!(parts.frontmatter.contains("\u{2705}"));
        assert!(parts.frontmatter.contains("\u{1f60a}"));
    }

    // ===== normalize_line_endings Tests =====

    #[test]
    fn test_normalize_lf_only_returns_borrowed() {
        let input = "hello\nworld\n";
        let result = normalize_line_endings(input);
        assert!(
            matches!(result, Cow::Borrowed(_)),
            "LF-only input should return Cow::Borrowed"
        );
        assert_eq!(&*result, input);
    }

    #[test]
    fn test_normalize_crlf_returns_owned() {
        let input = "hello\r\nworld\r\n";
        let result = normalize_line_endings(input);
        assert!(
            matches!(result, Cow::Owned(_)),
            "CRLF input should return Cow::Owned"
        );
        assert_eq!(&*result, "hello\nworld\n");
    }

    #[test]
    fn test_normalize_lone_cr() {
        let input = "hello\rworld\r";
        let result = normalize_line_endings(input);
        assert_eq!(&*result, "hello\nworld\n");
    }

    #[test]
    fn test_normalize_mixed_line_endings() {
        let input = "line1\r\nline2\rline3\nline4";
        let result = normalize_line_endings(input);
        assert_eq!(&*result, "line1\nline2\nline3\nline4");
        assert!(!result.contains('\r'));
    }

    #[test]
    fn test_normalize_empty_string() {
        let input = "";
        let result = normalize_line_endings(input);
        assert!(
            matches!(result, Cow::Borrowed(_)),
            "Empty string should return Cow::Borrowed"
        );
        assert_eq!(&*result, "");
    }

    #[test]
    fn test_check_yaml_depth_accepts_typical_frontmatter() {
        let yaml = "name: foo\ndescription: bar\ntags: [a, b, c]\n";
        assert!(check_yaml_depth(yaml).is_ok());
    }

    #[test]
    fn test_check_yaml_depth_accepts_realistic_nesting() {
        // Five levels of nesting, well under the 32 cap.
        let yaml = "a:\n  b:\n    c:\n      d:\n        e: value\n";
        assert!(check_yaml_depth(yaml).is_ok());
    }

    #[test]
    fn test_check_yaml_depth_rejects_deep_flow_brackets() {
        // 100 nested flow-style lists: [[[[...]]]]
        let depth = 100;
        let open = "[".repeat(depth);
        let close = "]".repeat(depth);
        let yaml = format!("data: {}v{}\n", open, close);
        let err = check_yaml_depth(&yaml).expect_err("deep nesting must be rejected");
        let msg = format!("{}", err);
        assert!(
            msg.contains("nesting depth") && msg.contains("exceeds maximum"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn test_check_yaml_depth_rejects_deep_indent() {
        // Build 100 levels of indented mappings (2 spaces per level).
        let mut yaml = String::new();
        for i in 0..100 {
            for _ in 0..i {
                yaml.push_str("  ");
            }
            yaml.push_str(&format!("k{}:\n", i));
        }
        assert!(check_yaml_depth(&yaml).is_err());
    }

    #[test]
    fn test_check_yaml_depth_rejects_deep_one_space_indent() {
        // Regression: previously `spaces / 2 + tabs` let 1-space-indented YAML
        // bypass the cap (63 levels would yield units=31 <= MAX_YAML_DEPTH).
        // Now each leading space counts as one indent unit, so pathological
        // 1-space nesting is flagged.
        let mut yaml = String::new();
        for i in 0..60 {
            for _ in 0..i {
                yaml.push(' ');
            }
            yaml.push_str(&format!("k{}:\n", i));
        }
        assert!(check_yaml_depth(&yaml).is_err());
    }

    #[test]
    fn test_check_yaml_depth_ignores_brackets_in_quotes() {
        // The flow-depth counter must not be tricked by brackets in strings.
        let yaml = "note: \"[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[not real]]]]\"\n";
        assert!(check_yaml_depth(yaml).is_ok());
    }

    #[test]
    fn test_check_yaml_depth_multiline_double_quoted_scalar_with_brackets() {
        // A double-quoted scalar that spans multiple lines and contains many
        // '[' / '{' characters inside its value. Brackets inside the scalar
        // must NOT count as structural depth. Real structural depth here is
        // 1 (top-level mapping), well under MAX_YAML_DEPTH.
        let yaml = "description: \"line one with [[[[ brackets\n\
                    still quoted [[[[ on line two\n\
                    and [[[[ line three ending here\"\n\
                    name: ok\n";
        assert!(
            check_yaml_depth(yaml).is_ok(),
            "multi-line double-quoted scalar containing '[' must not be rejected"
        );
    }

    #[test]
    fn test_check_yaml_depth_multiline_single_quoted_scalar_with_brackets() {
        // Single-quoted multi-line scalar; '' is the escape for a literal
        // apostrophe and must not prematurely close the quote.
        let yaml = "description: 'line one with [[[[ brackets and it''s fine\n\
                    still quoted [[[[ on line two\n\
                    and [[[[ line three'\n\
                    name: ok\n";
        assert!(
            check_yaml_depth(yaml).is_ok(),
            "multi-line single-quoted scalar containing '[' must not be rejected"
        );
    }

    #[test]
    fn test_check_yaml_depth_multiline_scalar_ignores_dash_list_prefix() {
        // Inside a quoted scalar continuation, a line starting with "- " is
        // literal text, not a block-list entry, so max_dash should stay 0.
        let yaml = "note: \"start\n\
                    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - end\"\n\
                    name: ok\n";
        assert!(
            check_yaml_depth(yaml).is_ok(),
            "dashes inside a multi-line quoted scalar must not count as list depth"
        );
    }

    #[test]
    fn test_parse_frontmatter_rejects_yaml_bomb() {
        #[derive(Debug, serde::Deserialize)]
        struct Any {
            #[allow(dead_code)]
            data: serde_yaml::Value,
        }

        let open = "[".repeat(100);
        let close = "]".repeat(100);
        let content = format!("---\ndata: {}v{}\n---\nbody\n", open, close);

        let result: LintResult<(Any, String)> = parse_frontmatter(&content);
        assert!(
            result.is_err(),
            "pathologically nested YAML must be rejected before serde_yaml"
        );
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn split_frontmatter_never_panics(content in ".*") {
            // split_frontmatter should never panic on any input
            let _ = split_frontmatter(&content);
        }

        #[test]
        fn split_frontmatter_valid_offsets(content in ".*") {
            let parts = split_frontmatter(&content);
            // Offsets should be within content bounds
            prop_assert!(parts.frontmatter_start <= content.len());
            prop_assert!(parts.body_start <= content.len());
        }

        #[test]
        fn frontmatter_with_dashes_detected(
            yaml in "[a-z]+: [a-z]+",
        ) {
            let content = format!("---\n{}\n---\nbody", yaml);
            let parts = split_frontmatter(&content);
            prop_assert!(parts.has_frontmatter);
            prop_assert!(parts.has_closing);
        }

        #[test]
        fn no_frontmatter_without_leading_dashes(
            content in "[^-].*"
        ) {
            let parts = split_frontmatter(&content);
            prop_assert!(!parts.has_frontmatter);
        }

        #[test]
        fn unclosed_frontmatter_has_empty_frontmatter(
            yaml in "[a-z]+: [a-z]+"
        ) {
            // Content with --- but no closing ---
            let content = format!("---\n{}", yaml);
            let parts = split_frontmatter(&content);
            prop_assert!(parts.has_frontmatter);
            prop_assert!(!parts.has_closing);
            prop_assert!(parts.frontmatter.is_empty());
        }

        #[test]
        fn normalize_line_endings_never_contains_cr(content in ".*") {
            let normalized = normalize_line_endings(&content);
            prop_assert!(
                !normalized.contains('\r'),
                "Normalized output must not contain \\r"
            );
        }
    }
}
