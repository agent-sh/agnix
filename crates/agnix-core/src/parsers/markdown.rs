//! Markdown parser for extracting @imports, links, and checking XML tags
//!
//! ## Security
//!
//! This module includes size limits to prevent ReDoS (Regular Expression Denial
//! of Service) attacks. The `MAX_REGEX_INPUT_SIZE` constant limits the size of
//! content that will be processed by regex operations.

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::panic::{self, AssertUnwindSafe};

use crate::regex_util::static_regex;
use crate::schemas::kiro_json::LineIndex;

static_regex!(fn xml_tag_regex, r"<(/?)([a-zA-Z_][a-zA-Z0-9_-]*)(?:\s+[^>]*?)?(/?)>");

/// Maximum size (in bytes) for content processed by regex operations.
/// This prevents ReDoS attacks by limiting input size to 64KB.
/// Content larger than this will be processed without regex-based extraction.
///
/// **Design Decision**: 64KB was chosen as a balance between:
/// - Large enough to handle typical documentation files (most are <10KB)
/// - Small enough to prevent ReDoS on pathological regex input
/// - Matches typical page sizes for text processing
/// - 2^16 is a clean power-of-2 boundary
///
/// This limit applies to regex-guarded operations only. `extract_xml_tags` is guarded;
/// `extract_imports` uses byte-by-byte scanning and `extract_markdown_links` uses
/// linear-time regexes, so neither is subject to this limit.
/// Files larger than 1 MiB are rejected earlier by `DEFAULT_MAX_FILE_SIZE` in file_utils.rs.
pub const MAX_REGEX_INPUT_SIZE: usize = 65536; // 64KB

/// Extract @import references from markdown content (excluding code blocks/spans)
///
/// # Security
///
/// This function is NOT subject to `MAX_REGEX_INPUT_SIZE` limits because it uses
/// byte-by-byte scanning instead of regex. The limit only applies to
/// `extract_xml_tags`.
///
/// # Input sanitization
///
/// Control characters and non-standard line endings are sanitized before parsing
/// to prevent a known panic in `pulldown-cmark` triggered by C0 control bytes.
pub fn extract_imports(content: &str) -> Vec<Import> {
    // Sanitize before parsing: pulldown-cmark has a known panic triggered by C0
    // control characters combined with certain syntax. Sanitizing here ensures safe
    // input regardless of how the caller obtained the content.
    let content = sanitize_for_pulldown_cmark(content);
    // Upstream parser panicked; return empty result (callers handle gracefully)
    panic::catch_unwind(AssertUnwindSafe(|| extract_imports_inner(&content))).unwrap_or_default()
}

fn extract_imports_inner(content: &str) -> Vec<Import> {
    let lines = LineIndex::new(content);
    let mut imports = Vec::new();

    scan_non_code_spans(content, HtmlCommentMode::Skip, |span, span_start| {
        let range = span_start..span_start + span.len();
        scan_imports_in_text(span, range, &lines, &mut imports);
    });

    imports
}

/// Extract XML tags for balance checking (excluding code blocks/spans)
///
/// # Security
///
/// Returns early for content exceeding `MAX_REGEX_INPUT_SIZE` to prevent ReDoS.
///
/// # Input sanitization
///
/// Control characters and non-standard line endings are sanitized before parsing
/// to prevent a known panic in `pulldown-cmark` triggered by C0 control bytes.
pub fn extract_xml_tags(content: &str) -> Vec<XmlTag> {
    // Security: Skip regex processing for oversized content to prevent ReDoS
    if content.len() > MAX_REGEX_INPUT_SIZE {
        return Vec::new();
    }

    // Sanitize before parsing: pulldown-cmark has a known panic triggered by C0
    // control characters combined with certain syntax. Sanitizing here ensures safe
    // input regardless of how the caller obtained the content.
    let content = sanitize_for_pulldown_cmark(content);

    // Upstream parser panicked; return empty result (callers handle gracefully)
    panic::catch_unwind(AssertUnwindSafe(|| extract_xml_tags_inner(&content))).unwrap_or_default()
}

fn extract_xml_tags_inner(content: &str) -> Vec<XmlTag> {
    let line_starts = compute_line_starts(content);
    let lines = LineIndex::new(content);
    let mut tags = Vec::new();

    scan_non_code_spans(content, HtmlCommentMode::Skip, |span, span_start| {
        let range = span_start..span_start + span.len();
        scan_xml_tags_in_text(span, range, &lines, &mut tags);
    });
    let mut tags = drop_unclosed_type_and_path_names(content, tags);

    // A prose placeholder such as `ssh <host> 'df -h'`, `run_key=<date>)` or
    // `Result<Outcome>` sits between other text and a space, punctuation or the
    // line end, and the file never closes it. An opener that starts its line,
    // runs straight into content (`<thinking>Think`) or has a closing tag
    // somewhere in the file stays subject to balance checking.
    let closed: HashSet<String> = tags
        .iter()
        .filter(|tag| tag.is_closing)
        .map(|tag| tag.name.clone())
        .collect();
    tags.retain(|tag| {
        tag.is_closing
            || closed.contains(&tag.name)
            || !(has_prose_attributes(content, tag)
                || is_inline_placeholder(content, tag, &line_starts))
    });

    tags
}

/// Drops each opening tag that reads as a type parameter (`Vec<Item>`) or as a
/// part of a path (`features/<name>/data`), unless the file closes it:
/// `<Context>...</Context>` and `<path>/etc/hosts</path>` are tags.
///
/// A closing tag takes the last open tag of its name, but one that does not
/// read as such a name comes first: in `<name> src/<name>/ </name>` the path is
/// text, unless a second `</name>` follows. Another tag that is still open in
/// between keeps the pair inside it, as in
/// `<path><step><path>/a</path></step></path>`. A tag that the file never
/// closes, such as the placeholder in `ssh <host>`, holds no pair.
fn drop_unclosed_type_and_path_names(content: &str, mut tags: Vec<XmlTag>) -> Vec<XmlTag> {
    let is_text: Vec<bool> = tags
        .iter()
        .map(|tag| {
            !tag.is_closing
                && (is_likely_type_parameter(&tag.name)
                    || content[..tag.start_byte].ends_with('/')
                    || content[tag.end_byte..].starts_with('/'))
        })
        .collect();
    // The opening tags that have a closing tag, looking at one name at a time.
    let mut closed: HashSet<usize> = HashSet::new();
    let mut open_by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, tag) in tags.iter().enumerate() {
        let open = open_by_name.entry(&tag.name).or_default();
        if !tag.is_closing {
            open.push(index);
            continue;
        }
        let plain = open.iter().rposition(|&o| !is_text[o]);
        if let Some(partner) = plain.or(open.len().checked_sub(1)) {
            closed.insert(open.remove(partner));
        }
    }
    let mut open: Vec<usize> = Vec::new();
    let mut unclosed: HashSet<usize> = HashSet::new();
    for (index, tag) in tags.iter().enumerate() {
        if !tag.is_closing {
            open.push(index);
            continue;
        }
        let Some(last) = open.iter().rposition(|&o| tags[o].name == tag.name) else {
            continue;
        };
        let opener = open[..=last]
            .iter()
            .rposition(|&o| !is_text[o] && (closed.contains(&o) || tags[o].name == tag.name))
            .filter(|&plain| tags[open[plain]].name == tag.name)
            .unwrap_or(last);
        let inner = open.split_off(opener + 1);
        open.pop();
        for o in inner {
            if is_text[o] && tags[o].name != tag.name {
                unclosed.insert(o);
            } else {
                open.push(o);
            }
        }
    }
    unclosed.extend(open.into_iter().filter(|&o| is_text[o]));
    let mut index = 0..;
    tags.retain(|_| index.next().is_none_or(|index| !unclosed.contains(&index)));
    tags
}

/// Returns true if the text after the tag name is prose, as in `<output file>`
/// or `<brief description of bug>`: real attributes carry `=`. Only whitespace
/// (`<example >`) is not prose.
fn has_prose_attributes(content: &str, tag: &XmlTag) -> bool {
    let inner = &content[tag.start_byte + 1..tag.end_byte - 1];
    let rest = inner.trim_start_matches('/');
    let rest = rest.get(tag.name.len()..).unwrap_or("").trim();
    !rest.is_empty() && !rest.contains('=')
}

/// Returns true if the opening `tag` has no attributes and either runs into
/// closing punctuation (`'<x>'`, `<id>:`) or follows text on its line without
/// running into content.
fn is_inline_placeholder(content: &str, tag: &XmlTag, line_starts: &[usize]) -> bool {
    if content[tag.start_byte..tag.end_byte].contains('=') {
        return false;
    }
    let next = content[tag.end_byte..].chars().next();
    if next.is_some_and(|c| matches!(c, '"' | '\'' | ')' | ']' | '}' | ',' | ';' | ':')) {
        return true;
    }
    if next.is_some_and(|c| c.is_alphanumeric() || c == '<') {
        return false;
    }

    let line_start = match line_starts.binary_search(&tag.start_byte) {
        Ok(idx) => line_starts[idx],
        Err(idx) => line_starts[idx.saturating_sub(1)],
    };
    let mut prefix = content[line_start..tag.start_byte].trim();
    // Indentation and list or blockquote markers are not text.
    loop {
        let rest = prefix.strip_prefix(['-', '*', '+', '>']).or_else(|| {
            let digits = prefix.len()
                - prefix
                    .trim_start_matches(|c: char| c.is_ascii_digit())
                    .len();
            (digits > 0)
                .then(|| prefix[digits..].strip_prefix(['.', ')']))
                .flatten()
        });
        match rest {
            Some(rest) if rest.is_empty() || rest.starts_with(char::is_whitespace) => {
                prefix = rest.trim_start();
            }
            _ => break,
        }
    }
    // A tag directly before, as in `<outer><inner>`, is structure rather than
    // text.
    !prefix.is_empty() && !content[..tag.start_byte].ends_with('>')
}

/// Extract markdown links from content (excluding code blocks/spans)
///
/// This extracts regular links `[text](url)`, image links `![alt](url)` and
/// link reference definitions `[label]: url`. Inline code inside link text,
/// as in ``[`guide.md`](guide.md)``, does not hide the link.
///
/// `url` holds only the link destination: an optional title
/// (`[t](a.md "Title")`) is dropped and an angle-bracket destination
/// (`[t](<a b.md>)`) is unwrapped.
///
/// # Security
///
/// Uses a regex-based scan rather than a full markdown parser. The link regex
/// excludes nested brackets and parentheses, so it runs in linear time.
///
/// # Input sanitization
///
/// C0 control characters and non-standard line endings are sanitized (replaced with
/// spaces or LF) before scanning to ensure byte-offset alignment with the original
/// normalized content.
pub fn extract_markdown_links(content: &str) -> Vec<MarkdownLink> {
    // Sanitize C0 control characters and normalize CRLF before scanning.
    let content = sanitize_for_pulldown_cmark(content);
    // Upstream parser panicked; return empty result (callers handle gracefully)
    panic::catch_unwind(AssertUnwindSafe(|| extract_markdown_links_inner(&content)))
        .unwrap_or_default()
}

fn extract_markdown_links_inner(content: &str) -> Vec<MarkdownLink> {
    let lines = LineIndex::new(content);
    let mut links = Vec::new();

    // Regex for inline links: optional `!` (image), then [text](destination)
    // Uses a simple pattern that avoids nested brackets/parens (sufficient for
    // real-world agent config files).
    static_regex!(
        fn link_re,
        r"(!?)\[([^\[\]]*)\]\(([^()]*)\)"
    );
    // Link reference definition: up to three spaces of indent, `[label]:`,
    // then the rest of the line, which must be a destination and an optional
    // title. `[^...]` labels are footnotes, not links.
    static_regex!(
        fn reference_definition_re,
        r"(?m)^ {0,3}\[([^\]\[^][^\]\[]*)\]:[ \t]*([^\n]*)$"
    );

    // Fill code with a byte that is not link syntax rather than splitting the
    // text at code spans. Links inside code stay hidden, while inline code
    // inside link text keeps the brackets around it in one piece.
    let masked = mask_code(content, HtmlCommentMode::Skip, b'x');

    for cap in link_re().captures_iter(&masked) {
        let full = cap.get(0).unwrap();
        let text = cap.get(2).unwrap();
        let Some(url) = link_destination(cap.get(3).unwrap().as_str()) else {
            continue;
        };
        let (line, column) = lines.line_col(full.start());
        links.push(MarkdownLink {
            url: url.to_string(),
            text: content[text.range()].to_string(),
            is_image: cap.get(1).is_some_and(|m| m.as_str() == "!"),
            line,
            column,
            start_byte: full.start(),
            end_byte: full.end(),
        });
    }

    for cap in reference_definition_re().captures_iter(&masked) {
        let full = cap.get(0).unwrap();
        let label = cap.get(1).unwrap();
        let Some(url) = link_destination(cap.get(2).unwrap().as_str()) else {
            continue;
        };
        // Report the position of the `[`, past any indentation.
        let start = label.start() - 1;
        let (line, column) = lines.line_col(start);
        links.push(MarkdownLink {
            url: url.to_string(),
            text: content[label.range()].to_string(),
            is_image: false,
            line,
            column,
            start_byte: start,
            end_byte: full.end(),
        });
    }

    links.sort_by_key(|link| link.start_byte);
    links
}

/// Return the destination part of a link target, without the optional title.
///
/// Returns `None` when the target is not a CommonMark link destination, such
/// as the prose in `[name](redis.io link)` or `[Note]: e.g. run setup first`:
/// only a title in quotes or parentheses may follow the destination.
fn link_destination(raw: &str) -> Option<&str> {
    let raw = raw.trim();
    let (destination, rest) = match raw.strip_prefix('<') {
        Some(inner) => inner.split_once('>')?,
        None => raw.split_once(char::is_whitespace).unwrap_or((raw, "")),
    };
    let title = rest.trim();
    let valid_title = title.is_empty()
        || (title.len() >= 2
            && ((title.starts_with('"') && title.ends_with('"'))
                || (title.starts_with('\'') && title.ends_with('\''))
                || (title.starts_with('(') && title.ends_with(')'))));
    valid_title.then_some(destination)
}

/// Return `content` with every byte inside a code block or inline code span
/// replaced by a space.
///
/// Line breaks are kept, so byte offsets, line numbers and columns in the
/// result match the input. Line-oriented validators can run their existing
/// per-line logic on the masked text and skip code the same way the
/// `scan_non_code_spans`-based extractors do.
/// HTML comments remain intact because validators can use them as directives,
/// such as cross-platform guards in AGENTS.md.
pub(crate) fn mask_code_spans(content: &str) -> String {
    mask_code(content, HtmlCommentMode::Preserve, b' ')
}

/// Like [`mask_code_spans`], but HTML comments are masked too. Claude Code
/// strips block-level HTML comments from CLAUDE.md before Claude reads it, so
/// prose checks on memory files look at neither code nor comments.
pub(crate) fn mask_code_and_html_comments(content: &str) -> String {
    mask_code(content, HtmlCommentMode::Skip, b' ')
}

/// Return `content` with every byte inside code, and inside HTML comments when
/// `comment_mode` is `Skip`, replaced by the ASCII byte `fill`. Line breaks are
/// kept, so offsets, lines and columns match the input.
fn mask_code(content: &str, comment_mode: HtmlCommentMode, fill: u8) -> String {
    debug_assert!(fill.is_ascii());
    let mut masked: Vec<u8> = content
        .bytes()
        .map(|b| if b == b'\n' || b == b'\r' { b } else { fill })
        .collect();
    scan_non_code_spans(content, comment_mode, |span, span_start| {
        masked[span_start..span_start + span.len()].copy_from_slice(span.as_bytes());
    });
    // Non-code spans are `&str` slices, so they start and end on char
    // boundaries, and every other byte is ASCII.
    String::from_utf8(masked).expect("masked content is valid UTF-8")
}

/// Check if XML tags are balanced
#[allow(dead_code)] // used in cfg(test) and __internal; not yet used by production validators
pub fn check_xml_balance(tags: &[XmlTag]) -> Vec<XmlBalanceError> {
    check_xml_balance_with_content_end(tags, None)
}

/// Check if XML tags are balanced, with optional content length for auto-fix byte positions
pub fn check_xml_balance_with_content_end(
    tags: &[XmlTag],
    content_len: Option<usize>,
) -> Vec<XmlBalanceError> {
    let mut stack: Vec<&XmlTag> = Vec::new();
    let mut errors = Vec::new();

    for tag in tags {
        if tag.is_closing {
            if let Some(last) = stack.last() {
                if last.name == tag.name {
                    stack.pop();
                } else {
                    errors.push(XmlBalanceError::Mismatch {
                        expected: last.name.clone(),
                        found: tag.name.clone(),
                        line: tag.line,
                        column: tag.column,
                    });
                    // Crossed tags (`<a><b></a></b>`): the closing tag closes
                    // its own opening tag deeper in the stack, out of order.
                    // Taking that tag off the stack keeps the one mistake from
                    // also being reported as an unclosed `<a>` (XML-001).
                    if let Some(index) = stack.iter().rposition(|open| open.name == tag.name) {
                        stack.remove(index);
                    }
                }
            } else {
                errors.push(XmlBalanceError::UnmatchedClosing {
                    tag: tag.name.clone(),
                    line: tag.line,
                    column: tag.column,
                });
            }
        } else {
            stack.push(tag);
        }
    }

    // Unclosed tags - compute content_end_byte for auto-fix
    // For each unclosed tag, the closing tag should be inserted at the end of content
    // (or at the start of the next tag at the same/lower nesting level)
    let content_end = content_len.unwrap_or_else(|| tags.last().map(|t| t.end_byte).unwrap_or(0));

    for tag in stack {
        errors.push(XmlBalanceError::Unclosed {
            tag: tag.name.clone(),
            line: tag.line,
            column: tag.column,
            open_tag_end_byte: tag.end_byte,
            content_end_byte: content_end,
        });
    }

    errors
}

#[derive(Debug, Clone)]
pub struct Import {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

/// A markdown link extracted from content
#[derive(Debug, Clone)]
pub struct MarkdownLink {
    /// The URL/path of the link
    pub url: String,
    /// The link text (alt text for images)
    #[allow(dead_code)] // parsed but not yet consumed by validators
    pub text: String,
    /// Whether this is an image link (![alt](url))
    #[allow(dead_code)] // parsed but not yet consumed by validators
    pub is_image: bool,
    /// Line number (1-indexed)
    pub line: usize,
    /// Column number (1-indexed)
    pub column: usize,
    /// Byte offset of link start
    #[allow(dead_code)] // parsed but not yet consumed by validators
    pub start_byte: usize,
    /// Byte offset of link end
    #[allow(dead_code)] // parsed but not yet consumed by validators
    pub end_byte: usize,
}

#[derive(Debug, Clone)]
pub struct XmlTag {
    pub name: String,
    pub is_closing: bool,
    pub line: usize,
    pub column: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Debug, Clone)]
pub enum XmlBalanceError {
    Unclosed {
        tag: String,
        line: usize,
        column: usize,
        /// Byte position of the opening tag (for auto-fix)
        #[allow(dead_code)] // parsed but not yet consumed by validators
        open_tag_end_byte: usize,
        /// Byte position where the closing tag should be inserted (content end)
        content_end_byte: usize,
    },
    UnmatchedClosing {
        tag: String,
        line: usize,
        column: usize,
    },
    Mismatch {
        expected: String,
        found: String,
        line: usize,
        column: usize,
    },
}

/// Sanitize content to prevent parser panics from C0 control characters.
///
/// `pulldown-cmark` 0.13.0 has a known panic triggered by inputs that contain C0
/// control characters (U+0001..=U+0008, U+000B, U+000C, U+000E..=U+001F) combined
/// with certain CommonMark syntax. These characters do not appear in real markdown
/// files and are not meaningful to the markdown spec.
///
/// This function:
/// - Normalizes CRLF and lone CR to LF
/// - Converts VT (U+000B) and FF (U+000C) to LF (they are whitespace line-endings)
/// - Replaces remaining C0 control characters with spaces (U+0020) to preserve byte
///   offsets; stripping would shift all subsequent positions and break fix ranges
///
/// Returns `Cow::Borrowed` when the input is already clean (zero allocation).
pub fn sanitize_for_pulldown_cmark(s: &str) -> std::borrow::Cow<'_, str> {
    // Fast path: check whether any sanitization is needed.
    // The most common case (LF-only content with no control chars) takes one scan.
    let needs_work = s
        .bytes()
        .any(|b| b == b'\r' || (b < 0x20 && b != b'\t' && b != b'\n'));
    if !needs_work {
        return std::borrow::Cow::Borrowed(s);
    }

    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                // Normalize CRLF and lone CR to LF
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            '\x0b' | '\x0c' => {
                // VT and FF are line-ending whitespace - treat as LF
                out.push('\n');
            }
            c if c < '\x20' && c != '\t' && c != '\n' => {
                // Replace with a space rather than stripping. Stripping would shorten the
                // string and shift all subsequent byte offsets, making XmlTag start/end
                // spans misalign with the (CRLF-normalized) content the fix engine uses.
                // A space is 1 byte → 1 byte and is harmless to pulldown-cmark.
                out.push(' ');
            }
            c => out.push(c),
        }
    }
    std::borrow::Cow::Owned(out)
}

#[derive(Clone, Copy)]
enum HtmlCommentMode {
    Skip,
    Preserve,
}

/// Call `callback(span, span_start_byte)` for each text span in `content` that
/// lies outside a fenced code block or inline code span. HTML comments are
/// yielded intact or skipped according to `comment_mode`.
///
/// This is a panic-free replacement for the `pulldown-cmark` event iterator used
/// in `extract_xml_tags_inner` and `extract_imports_inner`.  `pulldown-cmark`
/// 0.13.0 contains an internal invariant bug (unwrap on None) that is triggered
/// by certain link-reference-definition / tight-paragraph combinations.  Because
/// `libfuzzer-sys` installs an aborting panic hook, `catch_unwind` cannot catch
/// the panic in fuzz builds, so we must prevent the panic from occurring at all.
///
/// ### What we handle
///
/// * **Fenced code blocks** – lines whose first non-space content is a run of
///   three or more `` ` `` or `~` characters open a fence; a subsequent line
///   with the same fence character and at least the same run length closes it.
///   Up to three leading spaces are allowed before the fence (per CommonMark),
///   plus the indentation of an enclosing Markdown list item.
/// * **Inline code spans** – backtick-delimited spans can wrap across lines
///   within a paragraph. We match runs of the same length, and escaped
///   opening backticks remain literal text.
/// * **HTML comments** – comments are skipped or preserved as a whole, including
///   line breaks and syntax that would otherwise open a code block.
/// * **Indented code blocks** – lines indented to four or more columns are
///   skipped when they start at the beginning of a document, follow a blank
///   line, or continue an existing indented code block. Tabs expand to the next
///   four-column stop.
///
/// ### What we do NOT handle
///
/// * Other HTML block scanning. Raw tags outside comments are still yielded.
fn scan_non_code_spans(
    content: &str,
    comment_mode: HtmlCommentMode,
    callback: impl FnMut(&str, usize),
) {
    scan_markdown_spans(content, comment_mode, callback, |_| {});
}

/// Contents and source offsets of closed executable fences, using the same
/// Markdown structure as prose scanning (including lists and code examples).
pub(crate) fn injected_command_fences(content: &str) -> Vec<(&str, usize)> {
    let mut commands = Vec::new();
    scan_markdown_spans(
        content,
        HtmlCommentMode::Skip,
        |_, _| {},
        |region| {
            if let CodeRegion::Fence {
                backtick: true,
                info,
                text,
                start,
                closed: true,
            } = region
                && info.trim() == "!"
            {
                commands.push((text, start));
            }
        },
    );
    commands
}

/// A fenced code block or inline code span found by the Markdown scanner.
/// Indented code blocks are not reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodeRegion<'a> {
    /// A fenced block. `text` is everything between the fence lines and
    /// starts at byte `start`; `info` is the trimmed info string. `closed`
    /// is false for a fence that runs to the end of the content.
    Fence {
        backtick: bool,
        info: &'a str,
        text: &'a str,
        start: usize,
        closed: bool,
    },
    /// An inline code span with its backtick delimiters: bytes `start..end`.
    Inline { start: usize, end: usize },
}

/// The fenced code blocks and inline code spans of `content` in source
/// order, read with the same Markdown structure as [`mask_code_spans`].
pub(crate) fn code_regions(content: &str) -> Vec<CodeRegion<'_>> {
    let mut regions = Vec::new();
    scan_markdown_spans(
        content,
        HtmlCommentMode::Preserve,
        |_, _| {},
        |region| regions.push(region),
    );
    regions
}

/// The code fence that `line`, given without its indentation, opens: the fence
/// byte, its run length and the trimmed info string.
///
/// The info string of a backtick fence cannot hold a backtick, so a line such
/// as "```make test``` runs the tests" is a paragraph with inline code
/// (CommonMark, "Fenced code blocks").
pub(crate) fn opening_fence(line: &str) -> Option<(u8, usize, &str)> {
    let fence = *line.as_bytes().first()?;
    if !matches!(fence, b'`' | b'~') {
        return None;
    }
    let run = line.bytes().take_while(|&b| b == fence).count();
    let info = line[run..].trim();
    (run >= 3 && (fence == b'~' || !info.contains('`'))).then_some((fence, run, info))
}

/// Follows fenced code blocks for a check that reads line by line. It takes a
/// fence at any indentation, so a block nested deep in a list counts too.
#[derive(Default)]
pub(crate) struct FenceTracker<'a> {
    open: Option<(u8, usize, &'a str)>,
    /// The line just read closed the block.
    closing: bool,
}

impl<'a> FenceTracker<'a> {
    /// Read the next line. True when it belongs to a fenced block: a line
    /// inside one, or one of its two fence lines.
    pub(crate) fn is_code(&mut self, line: &'a str) -> bool {
        if std::mem::take(&mut self.closing) {
            self.open = None;
        }
        let line = line.trim();
        match self.open {
            Some((fence, len, _)) => {
                self.closing = line.len() >= len && line.bytes().all(|b| b == fence);
                true
            }
            None => {
                self.open = opening_fence(line);
                self.open.is_some()
            }
        }
    }

    /// The info string of the block the line just read belongs to.
    pub(crate) fn info(&self) -> &'a str {
        self.open.map_or("", |(_, _, info)| info)
    }

    /// True when the line just read closed a block.
    pub(crate) fn closes(&self) -> bool {
        self.closing
    }
}

fn scan_markdown_spans<'a>(
    content: &'a str,
    comment_mode: HtmlCommentMode,
    mut callback: impl FnMut(&str, usize),
    mut code_callback: impl FnMut(CodeRegion<'a>),
) {
    let bytes = content.as_bytes();
    let len = bytes.len();

    let mut pos: usize = 0;
    // State for fenced code block
    let mut in_fence = false;
    let mut fence_char: u8 = b'`';
    let mut fence_min_len: usize = 3;
    let mut fence_indent: usize = 0;
    let mut fence_info = "";
    let mut fence_start = 0;
    let mut in_indented_code = false;
    let mut can_start_indented_code = true;
    // The indentation at which the content of the current list item starts.
    // CommonMark measures a nested fence relative to that container, so an
    // ordered-list fence commonly has four leading spaces even though a
    // top-level fence may have at most three.
    let mut active_list_content_indent: Option<usize> = None;
    // A code span or comment can end on a later line. Keep visiting lines so
    // the existing block scanner retains its source offsets, but ignore block
    // syntax within the span itself.
    let mut inline_skip_until = 0;
    let mut paragraph_end = 0;

    while pos < len {
        // Find the end of the current line (pos..line_end) where line_end points
        // at the byte *after* the newline (or at `len` for the last line).
        let newline_pos = memchr_newline(bytes, pos).unwrap_or(len);
        // line_end is the start of the next line
        let line_end = if newline_pos < len {
            newline_pos + 1
        } else {
            len
        };
        let line = &content[pos..line_end];
        let line_start = pos;
        let line_trimmed = trim_line_ending(line);
        let n_leading = line_trimmed.bytes().take_while(|&b| b == b' ').count();
        let is_blank_line = is_markdown_blank_line(line);
        let continuing_inline_span = inline_skip_until > line_start;
        if inline_skip_until >= line_end {
            pos = line_end;
            continue;
        }

        if !in_fence && !continuing_inline_span {
            if let Some(content_indent) = markdown_list_content_indent(line_trimmed) {
                active_list_content_indent = Some(content_indent);
            } else if is_blank_line {
                active_list_content_indent = None;
            } else if let Some(content_indent) = active_list_content_indent
                && n_leading < content_indent
            {
                // A non-indented block ends the list-item container for the
                // purposes of the lightweight scanner. This keeps a later
                // four-space code block from being mistaken for a nested fence.
                active_list_content_indent = None;
            }
        }

        if in_fence {
            // Check whether this line closes the fence.
            // A closing fence is: up to three optional spaces relative to its
            // container, then >= fence_min_len fence_char bytes, then optional
            // spaces, then end-of-line. For a fence nested in a list, the
            // container itself contributes the recorded indentation.
            if n_leading <= fence_indent.max(3) {
                let after = &line_trimmed[n_leading..];
                let run = after.bytes().take_while(|&b| b == fence_char).count();
                if run >= fence_min_len {
                    let rest = &after[run..];
                    if rest.bytes().all(|b| matches!(b, b' ' | b'\t')) {
                        code_callback(CodeRegion::Fence {
                            backtick: fence_char == b'`',
                            info: fence_info,
                            text: &content[fence_start..line_start],
                            start: fence_start,
                            closed: true,
                        });
                        // Closing fence found - exit fenced mode
                        in_fence = false;
                        can_start_indented_code = true;
                        pos = line_end;
                        continue;
                    }
                }
            }
            // Inside fenced block: skip the line entirely
            pos = line_end;
            continue;
        }

        let is_indented_line = is_indented_code_line(line);

        if in_indented_code {
            if is_blank_line || is_indented_line {
                can_start_indented_code = true;
                pos = line_end;
                continue;
            }

            in_indented_code = false;
        }

        if !continuing_inline_span && can_start_indented_code && is_indented_line {
            in_indented_code = true;
            can_start_indented_code = true;
            pos = line_end;
            continue;
        }

        // Not in a fenced block. Check whether this line opens a fence. A
        // fence nested under a list may have more than three spaces in the
        // source, but no more than three beyond the list content indent.
        let list_fence = active_list_content_indent.is_some_and(|content_indent| {
            n_leading >= content_indent && n_leading <= content_indent.saturating_add(3)
        });
        if !continuing_inline_span
            && (n_leading <= 3 || list_fence)
            && let Some((ch, run, info)) = opening_fence(&line_trimmed[n_leading..])
        {
            // Opening fence: skip this line, enter fenced mode.
            in_fence = true;
            fence_char = ch;
            fence_min_len = run;
            fence_indent = n_leading;
            fence_info = info;
            fence_start = line_end;
            pos = line_end;
            continue;
        }

        // Non-code-block line: yield non-inline-code sub-spans.
        // We walk through the line looking for backtick runs that open/close
        // inline code spans.
        let mut cursor = line_start.max(inline_skip_until);
        let mut i = cursor;
        while i < line_end {
            if bytes[i..].starts_with(b"<!--") && !is_backslash_escaped(bytes, i) {
                // An unclosed comment at the beginning of a line is an HTML
                // block extending to EOF. An unclosed inline opener is literal.
                let block_comment = line_trimmed[..i - line_start]
                    .bytes()
                    .all(|b| matches!(b, b' ' | b'\t'));
                let search_end = if block_comment {
                    len
                } else {
                    if paragraph_end <= line_start {
                        paragraph_end = inline_paragraph_end(content, line_start, line_end);
                    }
                    paragraph_end
                };
                // Search from the first dash to include CommonMark's short
                // comments `<!-->` and `<!--->` as well as ordinary comments.
                let comment_end = content[i + 2..search_end]
                    .find("-->")
                    .map(|end| i + 2 + end + 3);
                if let Some(end) = comment_end.or_else(|| block_comment.then_some(len)) {
                    if i > cursor {
                        callback(&content[cursor..i], cursor);
                    }
                    if matches!(comment_mode, HtmlCommentMode::Preserve) {
                        callback(&content[i..end], i);
                    }
                    inline_skip_until = end;
                    i = end;
                    cursor = end;
                    continue;
                }
                i += 4;
            } else if bytes[i] == b'`' && !is_backslash_escaped(bytes, i) {
                // Measure the length of this backtick run
                let tick_start = i;
                while i < line_end && bytes[i] == b'`' {
                    i += 1;
                }
                let tick_len = i - tick_start;
                // Yield the text before this backtick run
                if tick_start > cursor {
                    callback(&content[cursor..tick_start], cursor);
                }
                // Find the matching closing backtick run (same length)
                let search_from = i;
                if paragraph_end <= line_start {
                    paragraph_end = inline_paragraph_end(content, line_start, line_end);
                }
                let close = find_closing_backtick(bytes, search_from, paragraph_end, tick_len);
                match close {
                    Some(close_start) => {
                        code_callback(CodeRegion::Inline {
                            start: tick_start,
                            end: close_start + tick_len,
                        });
                        // Skip from cursor past the closing run
                        i = close_start + tick_len;
                        inline_skip_until = i;
                        cursor = i;
                    }
                    None => {
                        // No matching close in this paragraph: treat the backtick run as
                        // literal text and continue scanning from after the opening run.
                        // Yield the backtick run itself as part of the normal text so
                        // that the caller sees everything except a real closed span.
                        // Reset cursor to after the tick run and keep scanning.
                        cursor = tick_start; // include the ticks in next yield
                        // i is already past the tick run; continue
                    }
                }
            } else {
                i += 1;
            }
        }
        // Yield any remaining text on this line
        if cursor < line_end {
            callback(&content[cursor..line_end], cursor);
        }

        can_start_indented_code = is_blank_line;
        pos = line_end;
    }

    if in_fence {
        code_callback(CodeRegion::Fence {
            backtick: fence_char == b'`',
            info: fence_info,
            text: &content[fence_start..],
            start: fence_start,
            closed: false,
        });
    }
}

/// CommonMark escapes punctuation with an odd run of backslashes. An even
/// run escapes the backslashes themselves and leaves the following byte active.
fn is_backslash_escaped(bytes: &[u8], pos: usize) -> bool {
    bytes[..pos]
        .iter()
        .rev()
        .take_while(|&&b| b == b'\\')
        .count()
        % 2
        == 1
}

/// Limit multiline backtick matching to the current paragraph. Blank lines and
/// block starts take precedence over inline syntax in CommonMark; a backtick in
/// a later paragraph or fenced block cannot close an earlier inline opener.
fn inline_paragraph_end(content: &str, line_start: usize, line_end: usize) -> usize {
    let current = trim_line_ending(&content[line_start..line_end]).trim_start_matches(' ');
    // ATX headings have inline content confined to their own line.
    if is_atx_heading(current) {
        return line_end;
    }
    let mut pos = line_end;
    while pos < content.len() {
        let end =
            memchr_newline(content.as_bytes(), pos).map_or(content.len(), |newline| newline + 1);
        let line = &content[pos..end];
        let trimmed = trim_line_ending(line).trim_start_matches(' ');
        let fence = opening_fence(trimmed).is_some();
        let underline = !trimmed.is_empty()
            && (trimmed.bytes().all(|b| b == b'=') || trimmed.bytes().all(|b| b == b'-'));
        if is_markdown_blank_line(line)
            || fence
            || underline
            || is_atx_heading(trimmed)
            || markdown_list_content_indent(trim_line_ending(line)).is_some()
            || trimmed.starts_with("<!--")
        {
            return pos;
        }
        pos = end;
    }
    content.len()
}

fn is_atx_heading(line: &str) -> bool {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    (1..=6).contains(&hashes)
        && line
            .as_bytes()
            .get(hashes)
            .is_none_or(|b| matches!(b, b' ' | b'\t'))
}

fn trim_line_ending(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

fn is_markdown_blank_line(line: &str) -> bool {
    trim_line_ending(line)
        .bytes()
        .all(|b| matches!(b, b' ' | b'\t'))
}

/// Return the source indentation at which a Markdown list item's content
/// begins, if `line` starts a list item. Ordered markers are limited to the
/// CommonMark maximum of nine digits; bullets may be `-`, `+`, or `*`.
fn markdown_list_content_indent(line: &str) -> Option<usize> {
    let leading = line.bytes().take_while(|&b| b == b' ').count();
    if leading > 3 {
        return None;
    }

    let bytes = line.as_bytes();
    let mut index = leading;
    if matches!(bytes.get(index), Some(b'-' | b'+' | b'*')) {
        index += 1;
    } else {
        let digits_start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) && index - digits_start < 9 {
            index += 1;
        }
        if index == digits_start || !matches!(bytes.get(index), Some(b'.' | b')')) {
            return None;
        }
        index += 1;
    }

    // A list marker must be followed by at least one whitespace character.
    if !matches!(bytes.get(index), Some(b' ' | b'\t')) {
        return None;
    }
    while matches!(bytes.get(index), Some(b' ' | b'\t')) {
        index += 1;
    }
    Some(index)
}

fn is_indented_code_line(line: &str) -> bool {
    let mut width = 0;
    for b in line.bytes().take_while(|&b| b == b' ' || b == b'\t') {
        width += if b == b' ' { 1 } else { 4 - (width % 4) };
        if width >= 4 {
            return true;
        }
    }
    false
}

/// Return the byte position of the start of the first backtick run of exactly
/// `tick_len` within `bytes[start..end]`.
fn find_closing_backtick(bytes: &[u8], start: usize, end: usize, tick_len: usize) -> Option<usize> {
    let mut i = start;
    while i + tick_len <= end {
        if bytes[i] == b'`' {
            let run_start = i;
            while i < end && bytes[i] == b'`' {
                i += 1;
            }
            let run_len = i - run_start;
            if run_len == tick_len {
                return Some(run_start);
            }
            // Wrong length run; continue scanning
        } else {
            i += 1;
        }
    }
    None
}

/// Find the position of the next `\n` byte in `bytes[start..]`.
/// Returns `None` if no newline is found.
fn memchr_newline(bytes: &[u8], start: usize) -> Option<usize> {
    bytes[start..]
        .iter()
        .position(|&b| b == b'\n')
        .map(|p| start + p)
}

fn compute_line_starts(content: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, ch) in content.char_indices() {
        if ch == '\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

/// True when an `@` after `c` starts an import. Claude Code 2.1.358 loads
/// imports after whitespace, after an emphasis marker (`**@a.md**`) and after
/// an HTML tag. After any other character the `@` is plain text: a quote, a
/// bracket, a letter, or the backslash of `\@`.
fn can_precede_import(c: char) -> bool {
    c.is_whitespace() || matches!(c, '*' | '>' | '\u{feff}')
}

/// Length of the import path at the start of `text`, `\ ` escapes included.
///
/// The path runs to whitespace or to an ASCII character no import path has
/// here (`)`, `,`, `#`, a quote). Letters outside ASCII belong to it, as in
/// `docs/\u{fc}ber.md`, but not when they follow the file extension: in
/// `docs/a.md\u{2014}then` or `docs/a.md\u{3002}` the path is `docs/a.md`.
fn import_path_len(text: &str) -> usize {
    let mut len = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        // Claude Code: "To import a file whose path contains spaces, put a
        // backslash before each space."
        if c == '\\'
            && let Some((space, _)) = chars.next_if(|&(_, next)| next == ' ')
        {
            len = space + 1;
            continue;
        }
        if c.is_whitespace()
            || c.is_ascii()
                && !c.is_ascii_alphanumeric()
                && !matches!(c, '_' | '-' | '.' | '/' | '\\' | ':' | '~')
        {
            break;
        }
        len = at + c.len_utf8();
    }

    let trim = |path: &str| path.trim_end_matches(['.', ':']).len();
    let path = &text[..trim(&text[..len])];
    let name = path.rfind(['/', '\\']).map_or(0, |at| at + 1);
    let extension = path[name..].rfind('.').map_or(0, |dot| name + dot);
    match path[extension..].find(|c: char| !c.is_ascii()) {
        Some(at) => trim(&path[..extension + at]),
        None => path.len(),
    }
}

fn scan_imports_in_text(
    text: &str,
    range: Range<usize>,
    lines: &LineIndex<'_>,
    imports: &mut Vec<Import>,
) {
    let mut from = 0;
    while let Some(found) = text[from..].find('@') {
        let at = from + found;
        from = at + 1;
        // next_back() decodes the preceding char in O(1) from the end.
        // chars().last() would rescan the whole prefix, making this loop
        // O(n^2) on inputs with many '@' bytes (up to the 1 MiB file cap).
        if text[..at]
            .chars()
            .next_back()
            .is_some_and(|c| !can_precede_import(c))
        {
            continue;
        }
        let end = from + import_path_len(&text[from..]);
        let path = text[from..end].replace("\\ ", " ");
        from = end;
        if path.is_empty() || !is_probable_import_path(&path) {
            continue;
        }
        let start_byte = range.start + at;
        let (line, column) = lines.line_col(start_byte);
        imports.push(Import {
            path,
            line,
            column,
            start_byte,
            end_byte: range.start + end,
        });
    }
}

/// Returns true if the tag name is an HTML5 void element.
/// Void elements are elements that cannot have child nodes and never
/// need closing tags (e.g., `<br>`, `<img>`, `<hr>`).
/// See: https://html.spec.whatwg.org/multipage/syntax.html#void-elements
fn is_html5_void_element(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Returns true if the tag name looks like a programming language type parameter
/// rather than an XML/HTML tag. Common in TypeScript, Rust, Java, C# code examples.
fn is_likely_type_parameter(name: &str) -> bool {
    // Single uppercase letter: <T>, <K>, <V>, <E>, <R>
    if name.len() == 1 && name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        return true;
    }
    // Common generic type parameter names (PascalCase, all start with uppercase)
    if matches!(
        name,
        "Key"
            | "Value"
            | "Item"
            | "Element"
            | "Result"
            | "Error"
            | "Input"
            | "Output"
            | "State"
            | "Props"
            | "Args"
            | "Return"
            | "Option"
            | "Type"
            | "Param"
            | "Config"
            | "Context"
            | "TableName"
            | "DeviceID"
            | "FieldName"
            | "HashMap"
            | "HashSet"
            | "Vec"
            | "List"
            | "Array"
            | "Map"
            | "Set"
    ) {
        return true;
    }
    // Lowercase primitive-type names that appear in parametric type
    // signatures like `list<string>`, `map<string, int>`, `Vec<&str>`.
    // These are never valid HTML element names, so treating them as
    // type parameters is always safe — real HTML requires tag names
    // from the HTML5 element list (handled via is_markdown_safe_html
    // and is_html5_void_element above; any real HTML tag has already
    // short-circuited before we reach here).
    //
    // Reported in agnix #798: `list<string>` in Markdown table cells.
    // Rather than list every primitive, accept any bare lowercase
    // identifier of plausible length that isn't a known HTML tag.
    if is_lowercase_primitive_or_type_name(name) {
        return true;
    }
    false
}

/// Returns true for `str`, `string`, `int`, `bool`, `float`, `char`,
/// `byte`, `double`, `long`, `short`, `i32`, `u64`, `f32` etc. — the
/// primitive-type names that appear inside parametric types in doc
/// tables.
///
/// Deliberately EXCLUDES names that collide with real HTML elements.
/// For example, `map` is `<map>` in HTML (image maps) and `set` is a
/// valid SVG element; adding them would hide an unclosed `<map>`,
/// because a name on this list counts as a tag only when the file
/// closes it. So `map` / `set` / `var` / `output` / etc. stay off
/// this list even though they appear in generic-type signatures
/// sometimes.
fn is_lowercase_primitive_or_type_name(name: &str) -> bool {
    if matches!(
        name,
        "str"
            | "string"
            | "bool"
            | "char"
            | "int"
            | "integer"
            | "float"
            | "double"
            | "long"
            | "short"
            | "byte"
            | "bytes"
            | "number"
            | "uint"
            | "usize"
            | "isize"
            | "void"
            | "any"
            | "never"
            | "null"
            | "none"
            | "unit"
            | "list"
            | "dict"
            | "tuple"
            | "array"
            | "vec"
            | "slice"
            | "ref"
            | "box"
            | "arc"
            | "rc"
            | "cell"
            | "mutex"
            | "rwlock"
    ) {
        return true;
    }
    // Rust sized integer/float: i8/i16/i32/i64/i128 / u8..u128 / f32/f64
    if (name.starts_with('i') || name.starts_with('u') || name.starts_with('f'))
        && name.len() >= 2
        && name.len() <= 4
        && name[1..].chars().all(|c| c.is_ascii_digit())
    {
        return true;
    }
    false
}

/// Returns true if the HTML element is commonly used in markdown
/// without proper closing tags and rendered correctly by GitHub/GitLab.
/// These are NOT void elements but are frequently unpaired in practice.
fn is_markdown_safe_html(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "details" | "summary" | "picture" | "video" | "audio" | "figure" | "figcaption"
    )
}

fn scan_xml_tags_in_text(
    text: &str,
    range: Range<usize>,
    lines: &LineIndex<'_>,
    tags: &mut Vec<XmlTag>,
) {
    // Regex to match XML/HTML tags:
    // - Group 1: "/" if closing tag (e.g., </tag>)
    // - Group 2: tag name
    // - Group 3: "/" if self-closing tag (e.g., <br/> or <img src="..." />)
    // The (?:\s+[^>]*?)? handles attributes like <a id="foo"> or <img src="bar">
    let re = xml_tag_regex();

    for cap in re.captures_iter(text) {
        if is_backslash_escaped(text.as_bytes(), cap.get(0).unwrap().start()) {
            continue;
        }
        let is_closing = cap.get(1).is_some_and(|m| m.as_str() == "/");
        let is_self_closing = cap.get(3).is_some_and(|m| m.as_str() == "/");

        // Skip self-closing tags - they don't need balance checking
        // Examples: <br/>, <hr />, <img src="..." />
        if is_self_closing {
            continue;
        }

        if let Some(name_match) = cap.get(2) {
            let name = name_match.as_str().to_string();

            // Skip HTML5 void elements - they never need closing tags.
            // In markdown, these are commonly written without self-closing syntax
            // (e.g., <br> instead of <br/>, <img src="..."> instead of <img ... />)
            // Also skip HTML elements commonly used in markdown without closing tags
            // (e.g., <details> for collapsible sections on GitHub)
            // Skip both opening AND closing tags for void elements and markdown-safe elements
            if is_html5_void_element(&name) || is_markdown_safe_html(&name) {
                continue;
            }

            let start = cap.get(0).unwrap().start();
            let end = cap.get(0).unwrap().end();
            let start_byte = range.start + start;
            let end_byte = range.start + end;
            let (line, column) = lines.line_col(start_byte);
            tags.push(XmlTag {
                name,
                is_closing,
                line,
                column,
                start_byte,
                end_byte,
            });
        }
    }
}

/// Returns true if the name matches a known file that has no extension.
/// These are common in project roots and are valid @import targets.
fn is_known_extensionless_file(name: &str) -> bool {
    matches!(
        name,
        "Dockerfile"
            | "Makefile"
            | "Jenkinsfile"
            | "Vagrantfile"
            | "Procfile"
            | "Gemfile"
            | "Rakefile"
            | "Brewfile"
            | "Justfile"
            | "Taskfile"
            | "Earthfile"
            | "Containerfile"
            | "Tiltfile"
            | "Snakefile"
            | "LICENSE"
            | "LICENCE"
    )
}

fn is_probable_import_path(path: &str) -> bool {
    // Absolute paths (start with / or \) are always considered imports
    // (they will be rejected later in validation)
    if path.starts_with('/') || path.starts_with('\\') {
        return true;
    }

    // If path contains directory separator, require a file extension
    // to avoid false positives like "@import/reference" (a label, not a file)
    if path.contains('/') || path.contains('\\') {
        // Must have a file extension (.md, .txt, etc.)
        let has_extension = path.rfind('.').is_some_and(|dot_pos| {
            let after_dot = &path[dot_pos + 1..];
            let last_sep = path.rfind('/').or_else(|| path.rfind('\\'));
            // Extension must come after the last separator
            last_sep.is_none_or(|sep| dot_pos > sep) && !after_dot.is_empty()
        });
        return has_extension;
    }

    // For paths without separators, require a file extension or tilde prefix.
    // This prevents @mentions like @MashTimeBot from being treated as imports.
    if path.starts_with('~') {
        return true;
    }

    // Known extensionless files that are valid import targets
    if is_known_extensionless_file(path) {
        return true;
    }

    // Exclude email-like patterns (multiple dots with no file extension structure)
    // e.g., "users.noreply.github.com" is an email domain, not a file
    if path.matches('.').count() >= 2 && !path.contains('/') {
        // If the last segment after the last dot looks like a TLD, it's likely a domain
        if let Some(last_dot) = path.rfind('.') {
            let ext = &path[last_dot + 1..];
            if matches!(
                ext,
                "com" | "org" | "net" | "io" | "dev" | "ai" | "co" | "edu" | "gov"
            ) {
                return false;
            }
        }
    }

    // Must have a file extension to be considered a file reference. Prose like
    // "every @mcp.tool-decorated function" has a dot but no real extension.
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| !ext.is_empty() && ext.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_patterns_compile() {
        let _ = xml_tag_regex();
    }

    #[test]
    fn test_code_regions_reports_fences_and_inline_spans() {
        let content = "a `b` c\n\n```md\nx\n```\n\n~~~\ny\n";
        assert_eq!(
            code_regions(content),
            vec![
                CodeRegion::Inline { start: 2, end: 5 },
                CodeRegion::Fence {
                    backtick: true,
                    info: "md",
                    text: "x\n",
                    start: 15,
                    closed: true,
                },
                CodeRegion::Fence {
                    backtick: false,
                    info: "",
                    text: "y\n",
                    start: 26,
                    closed: false,
                },
            ]
        );
        // Executable fences stay the closed backtick ones.
        assert_eq!(
            injected_command_fences("```!\na\n```\n~~~!\nb\n~~~\n```!\nc\n"),
            vec![("a\n", 5)]
        );
    }

    #[test]
    fn test_mask_code_spans_blanks_code_and_keeps_offsets() {
        let content = "a `b` c\r\n```\n@x.md \u{e9}\n```\nd \u{e9}\n";
        let masked = mask_code_spans(content);
        assert_eq!(masked.len(), content.len());
        assert_eq!(masked.lines().count(), content.lines().count());
        assert_eq!(masked, "a     c\r\n   \n        \n   \nd \u{e9}\n");
    }

    #[test]
    fn test_extract_imports() {
        let content = "See @docs/guide.md and @README.md";
        let imports = extract_imports(content);
        assert_eq!(imports.len(), 2);
        assert_eq!(imports[0].path, "docs/guide.md");
        assert_eq!(imports[1].path, "README.md");
    }

    #[test]
    fn test_extract_imports_backslash_escaped_spaces() {
        // Claude Code memory "Import additional files": "To import a file whose
        // path contains spaces, put a backslash before each space."
        let imports = extract_imports("- API conventions @Design\\ Docs/api-conventions.md\n");
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].path, "Design Docs/api-conventions.md");
        // Without the backslash the path ends at the first space.
        let imports = extract_imports("- see @docs/a.md now\n");
        assert_eq!(imports[0].path, "docs/a.md");
    }

    #[test]
    fn test_extract_imports_ignores_inline_code() {
        let content = "Use `@not-an-import.md` but see @real.md";
        let imports = extract_imports(content);
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].path, "real.md");
    }

    #[test]
    fn test_extract_imports_ignores_code_block() {
        let content = "```\nimport x from '@pkg/name'\n```\nSee @actual.md";
        let imports = extract_imports(content);
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].path, "actual.md");
    }

    /// CommonMark: the info string of a backtick fence cannot hold a backtick,
    /// so a line that starts with an inline span in three backticks opens no
    /// fence. Claude Code 2.1.358 loads the import after such a line and skips
    /// the one in the fence below it.
    #[test]
    fn test_inline_code_in_three_backticks_does_not_open_a_fence() {
        let paths = |first: &str| -> Vec<String> {
            let content = format!(
                "{first} runs the tests.\n\nSee @docs/before.md first.\n\n```\n@docs/in-fence.md\n```\n\nThen @docs/after.md last.\n"
            );
            extract_imports(&content)
                .into_iter()
                .map(|i| i.path)
                .collect()
        };
        assert_eq!(paths("`make test`"), ["docs/before.md", "docs/after.md"]);
        assert_eq!(
            paths("Here ```make test```"),
            ["docs/before.md", "docs/after.md"]
        );
        assert_eq!(
            paths("```make test```"),
            ["docs/before.md", "docs/after.md"]
        );
    }

    #[test]
    fn test_fence_tracker_follows_commonmark_fences() {
        let code = |content: &str| -> Vec<usize> {
            let mut fences = FenceTracker::default();
            content
                .lines()
                .enumerate()
                .filter(|(_, line)| fences.is_code(line))
                .map(|(index, _)| index)
                .collect()
        };
        // Inline code in three backticks opens nothing.
        assert_eq!(code("```a``` b\ntext\n```\nx\n```\ntext"), [2, 3, 4]);
        // The closing fence has the same character, is at least as long and
        // stands alone on its line.
        assert_eq!(
            code("````md\n```\nx\n```\n~~~~\n````\ntext"),
            [0, 1, 2, 3, 4, 5]
        );
        assert_eq!(code("```\n```js\nx\n`````  \ntext"), [0, 1, 2, 3]);
        assert_eq!(code("~~~ a`b`\nx\n~~~\ntext"), [0, 1, 2]);
        assert_eq!(code("      ```\n      x\n      ```\ntext"), [0, 1, 2]);
        assert_eq!(
            code("``` \u{5e7}\u{5d5}\u{5d3}\n\u{1f600}\n```\n\u{5e9}```"),
            [0, 1, 2]
        );
        assert_eq!(code("``\nx"), Vec::<usize>::new());

        let mut fences = FenceTracker::default();
        assert!(fences.is_code("```json title"));
        assert_eq!((fences.info(), fences.closes()), ("json title", false));
        assert!(fences.is_code("```"));
        assert_eq!((fences.info(), fences.closes()), ("json title", true));
        assert!(!fences.is_code("text"));
        assert_eq!((fences.info(), fences.closes()), ("", false));
    }

    #[test]
    fn test_extract_imports_ignores_plain_mentions() {
        let content = "Use @import and @imports in docs";
        let imports = extract_imports(content);
        assert!(imports.is_empty());
    }

    /// What Claude Code 2.1.358 loads. "A path wrapped in quotes isn't imported
    /// at all". An `@` starts an import after whitespace or an emphasis marker,
    /// not after a quote, a bracket or a word. The path may hold any letter;
    /// trailing punctuation and a `#fragment` are not part of it.
    #[test]
    fn test_extract_imports_reads_the_paths_claude_loads() {
        let paths = |content: &str| -> Vec<String> {
            extract_imports(content)
                .into_iter()
                .map(|i| i.path)
                .collect()
        };
        for content in [
            "- see @docs/a.md, then go on",
            "see @docs/a.md: the rest",
            "(see @docs/a.md)",
            "**@docs/a.md** first",
            "| @docs/a.md |",
            "> @docs/a.md#top",
        ] {
            assert_eq!(paths(content), ["docs/a.md"], "{content}");
        }

        let none = Vec::<String>::new();
        let wrong: Vec<_> = [
            ("the \"@babel/plugin.js\" entry", none.clone()),
            ("the '@docs/a.md' entry", none.clone()),
            ("(@docs/a.md)", none.clone()),
            ("mail foo+@bar.md", none.clone()),
            ("escaped \\@docs/a.md", none.clone()),
            ("in ~~@docs/a.md~~", none.clone()),
            ("node_modules/@babel/plugin.js", none.clone()),
            (
                "see @docs/v1.2-\u{fc}ber.md now",
                vec!["docs/v1.2-\u{fc}ber.md".to_string()],
            ),
        ]
        .into_iter()
        .filter(|(content, expected)| paths(content) != *expected)
        .map(|(content, _)| (content, paths(content)))
        .collect();
        assert!(
            wrong.is_empty(),
            "text and the imports read from it: {wrong:#?}"
        );
    }

    /// A name with a colon and no file extension is a label, like `@username`.
    #[test]
    fn test_is_probable_import_path_rejects_colon_labels() {
        assert!(is_probable_import_path("C:/Users/me/docs/api.md"));
        assert!(!is_probable_import_path("claude:review"));
        assert!(!is_probable_import_path("param:string"));
    }

    #[test]
    fn test_extract_imports_after_multibyte_char() {
        // The char immediately preceding '@' can be multibyte; the
        // preceding-char check must decode it correctly across the UTF-8
        // prefix. Claude Code 2.1.358 loads the import after a no-break or an
        // ideographic space and not after punctuation or a letter.
        for space in ['\u{a0}', '\u{3000}'] {
            let imports = extract_imports(&format!("\u{5e8}\u{5d0}\u{5d4}{space}@real.md"));
            assert_eq!(imports.len(), 1, "{space:?}");
            assert_eq!(imports[0].path, "real.md");
        }
        for text in ["\u{bb}@real.md", "\u{2014}@real.md", "\u{5d1}@real.md"] {
            assert!(extract_imports(text).is_empty(), "{text}");
        }
    }

    /// Text glued to the file name is not part of the path, whatever script it
    /// is in, and every cut is on a character boundary.
    #[test]
    fn test_extract_imports_ends_the_path_at_the_extension() {
        for (text, expected) in [
            (
                "@docs/\u{5e9}\u{5dc}\u{5d5}\u{5dd}.md",
                "docs/\u{5e9}\u{5dc}\u{5d5}\u{5dd}.md",
            ),
            ("@docs/\u{1f600}.md, x", "docs/\u{1f600}.md"),
            (
                "@\u{5ea}\u{5d9}\u{5e7}/a-\u{5e9}.md.",
                "\u{5ea}\u{5d9}\u{5e7}/a-\u{5e9}.md",
            ),
            ("@docs/u\u{308}ber.md", "docs/u\u{308}ber.md"),
            ("@docs/a.md\u{2014}then", "docs/a.md"),
            ("@docs/a.md\u{3002}", "docs/a.md"),
            ("@docs/a.md\u{2026}.", "docs/a.md"),
            ("@docs/a.md\u{3092}\u{8aad}\u{3080}", "docs/a.md"),
            ("\u{201c}see @docs/a.md\u{201d}", "docs/a.md"),
            ("@docs/a.md's", "docs/a.md"),
            (
                "@Design\\ \u{5de}\u{5e1}\u{5de}\u{5db}\u{5d9}\u{5dd}/a.md\u{1f600}",
                "Design \u{5de}\u{5e1}\u{5de}\u{5db}\u{5d9}\u{5dd}/a.md",
            ),
        ] {
            let imports = extract_imports(text);
            assert_eq!(imports.len(), 1, "{text}");
            assert_eq!(imports[0].path, expected, "{text}");
            let written = &text[imports[0].start_byte..imports[0].end_byte];
            assert_eq!(written.replace("\\ ", " "), format!("@{expected}"));
        }
        for text in [
            "@",
            "@\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
            "@\u{1f600}",
            "@...\u{2026}",
        ] {
            assert!(extract_imports(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn test_xml_balance() {
        let content = "<example>test</example>";
        let tags = extract_xml_tags(content);
        let errors = check_xml_balance(&tags);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_xml_ignores_code_block() {
        let content = "```\n<example>test</example>\n```\n";
        let tags = extract_xml_tags(content);
        assert!(tags.is_empty());
    }

    #[test]
    fn test_xml_ignores_fenced_code_block_indented_under_ordered_list() {
        // CommonMark measures a nested fence relative to the list item's
        // content container. Four source spaces are therefore valid for the
        // common `1. ` marker even though a top-level fence allows at most
        // three spaces.
        let content = "1. Move the message:\n    ```bash\n    himalaya message move \"Trash\" <idC> -a fastmail\n    ```\n";
        let tags = extract_xml_tags(content);
        assert!(
            tags.is_empty(),
            "nested fenced code must be ignored: {tags:?}"
        );
    }

    #[test]
    fn test_xml_scans_four_space_fence_like_text_outside_list() {
        // Four-space indentation after an ordinary paragraph is not a nested
        // fence. Keep scanning its contents so a real XML tag is still found.
        let content = "A paragraph continues:\n    ```bash\n    <example>real\n    ```\n";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_ignores_indented_code_block() {
        let content = "    {\n      \"feature_directory\": \"<resolved feature dir>\"\n    }\n";
        let tags = extract_xml_tags(content);
        assert!(tags.is_empty());
    }

    #[test]
    fn test_xml_ignores_tab_indented_code_block() {
        let content = "\t<resolved feature dir>\n<example>real";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_ignores_mixed_space_tab_indented_code_block() {
        let content = " \t<resolved feature dir>\n<example>real";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_scans_indented_paragraph_continuation() {
        let content = "A paragraph wraps onto\n    <example>real";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_scans_indented_list_item_continuation() {
        let content = "- A list item continues with\n    <example>real";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_unclosed() {
        let content = "<example>test";
        let tags = extract_xml_tags(content);
        let errors = check_xml_balance(&tags);
        assert_eq!(errors.len(), 1);
        assert!(matches!(errors[0], XmlBalanceError::Unclosed { .. }));
    }

    #[test]
    fn test_xml_tags_with_attributes() {
        // HTML anchor tags with id attribute should be properly balanced
        let content = r#"<a id="test"></a>"#;
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2);
        assert!(!tags[0].is_closing); // <a id="test">
        assert!(tags[1].is_closing); // </a>
        let errors = check_xml_balance(&tags);
        assert!(errors.is_empty(), "Tags with attributes should balance");
    }

    #[test]
    fn test_xml_tags_with_multiple_attributes() {
        let content = r#"<div class="foo" id="bar">content</div>"#;
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2);
        let errors = check_xml_balance(&tags);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_xml_self_closing_tags() {
        // Self-closing tags like <br/> should not cause balance errors
        let content = "<br/>";
        let tags = extract_xml_tags(content);
        assert!(tags.is_empty(), "Self-closing tags should be skipped");
    }

    #[test]
    fn test_xml_self_closing_with_space() {
        // Self-closing tags with space like <br /> should also be skipped
        let content = "<br />";
        let tags = extract_xml_tags(content);
        assert!(
            tags.is_empty(),
            "Self-closing tags with space should be skipped"
        );
    }

    #[test]
    fn test_xml_self_closing_with_attributes() {
        // Self-closing tags with attributes should be skipped
        let content = r#"<img src="test.png" />"#;
        let tags = extract_xml_tags(content);
        assert!(
            tags.is_empty(),
            "Self-closing tags with attributes should be skipped"
        );
    }

    #[test]
    fn test_xml_mixed_tags_and_self_closing() {
        // Mix of regular tags and self-closing tags
        let content = r#"<div><br/><span>text</span><hr /></div>"#;
        let tags = extract_xml_tags(content);
        // Should have: <div>, <span>, </span>, </div> (br and hr are self-closing)
        assert_eq!(tags.len(), 4);
        let errors = check_xml_balance(&tags);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_xml_unclosed_with_content_end() {
        let content = "<example>test content here";
        let tags = extract_xml_tags(content);
        let errors = check_xml_balance_with_content_end(&tags, Some(content.len()));
        assert_eq!(errors.len(), 1);
        match &errors[0] {
            XmlBalanceError::Unclosed {
                tag,
                content_end_byte,
                open_tag_end_byte,
                ..
            } => {
                assert_eq!(tag, "example");
                assert_eq!(*content_end_byte, content.len());
                assert_eq!(*open_tag_end_byte, 9); // Length of "<example>"
            }
            _ => panic!("Expected Unclosed error"),
        }
    }

    #[test]
    fn test_xml_balance_multiple_unclosed() {
        let content = "<outer><inner>content";
        let tags = extract_xml_tags(content);
        let errors = check_xml_balance_with_content_end(&tags, Some(content.len()));
        // Both <outer> and <inner> are unclosed
        assert_eq!(errors.len(), 2);
        for err in &errors {
            match err {
                XmlBalanceError::Unclosed {
                    content_end_byte, ..
                } => {
                    assert_eq!(*content_end_byte, content.len());
                }
                _ => panic!("Expected Unclosed error"),
            }
        }
    }

    // ===== Markdown Link Extraction Tests =====

    #[test]
    fn test_extract_markdown_links_basic() {
        let content = "See [guide](docs/guide.md) for more info.";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "docs/guide.md");
        assert_eq!(links[0].text, "guide");
        assert!(!links[0].is_image);
    }

    #[test]
    fn test_extract_markdown_links_multiple() {
        let content = "See [one](a.md) and [two](b.md) files.";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url, "a.md");
        assert_eq!(links[1].url, "b.md");
    }

    #[test]
    fn test_extract_markdown_links_image() {
        let content = "Here is ![logo](images/logo.png) image.";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "images/logo.png");
        assert_eq!(links[0].text, "logo");
        assert!(links[0].is_image);
    }

    #[test]
    fn test_extract_markdown_links_ignores_code_block() {
        let content = "```\n[link](skip.md)\n```\n[real](keep.md)";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "keep.md");
    }

    #[test]
    fn test_extract_markdown_links_ignores_inline_code() {
        let content = "Use `[not](skip.md)` but see [real](keep.md)";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "keep.md");
    }

    #[test]
    fn test_extract_markdown_links_with_fragment() {
        let content = "See [section](docs/guide.md#section) for details.";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "docs/guide.md#section");
    }

    #[test]
    fn test_extract_markdown_links_external() {
        let content = "Visit [GitHub](https://github.com) site.";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "https://github.com");
    }

    #[test]
    fn test_extract_markdown_links_anchor_only() {
        let content = "Jump to [section](#section-name).";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "#section-name");
    }

    #[test]
    fn test_extract_markdown_links_line_column() {
        let content = "Line one\n[link](file.md)\nLine three";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].line, 2);
        assert_eq!(links[0].column, 1);
    }

    #[test]
    fn test_extract_markdown_links_inline_code_in_text() {
        let content = "Guides live in [`docs/RECIPES.md`](docs/RECIPES.md) and [why `//` fails](docs/RECIPES.md#flags).";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url, "docs/RECIPES.md");
        assert_eq!(links[0].text, "`docs/RECIPES.md`");
        assert_eq!(links[0].column, 16);
        assert_eq!(links[1].url, "docs/RECIPES.md#flags");
        assert_eq!(links[1].text, "why `//` fails");
    }

    #[test]
    fn test_extract_markdown_links_inline_code_with_brackets_in_text() {
        let content = "See [`args[0]` handling](args.md).";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "args.md");
    }

    #[test]
    fn test_extract_markdown_links_drops_title() {
        let content = r#"See [guide](docs/guide.md "The guide") and [other](a.md 'Other')."#;
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url, "docs/guide.md");
        assert_eq!(links[1].url, "a.md");
    }

    #[test]
    fn test_extract_markdown_links_angle_bracket_destination() {
        let content = r#"See [notes](<my notes.md> "Title")."#;
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "my notes.md");
    }

    #[test]
    fn test_extract_markdown_links_rejects_prose_after_destination() {
        let content =
            r#"Follow the "Support for [`X`](redis.io link)" pattern; [ok](a.md "Title")."#;
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1, "{links:?}");
        assert_eq!(links[0].url, "a.md");
    }

    #[test]
    fn test_extract_markdown_links_reference_definitions() {
        let content = "See [the guide][guide].\n\n[guide]: docs/guide.md \"Guide\"\n  [spaced]: <my notes.md>\n[^1]: A footnote, not a link.\n";
        let links = extract_markdown_links(content);
        let urls: Vec<_> = links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(urls, ["docs/guide.md", "my notes.md"]);
        assert_eq!(links[0].text, "guide");
        assert_eq!((links[0].line, links[0].column), (3, 1));
        assert_eq!((links[1].line, links[1].column), (4, 3));
    }

    #[test]
    fn test_extract_markdown_links_rejects_prose_reference_definitions() {
        let content = "[Note]: e.g. run setup first\n[Optional]: config.yaml is read on start\n[guide]: docs/guide.md (The guide)\n";
        let links = extract_markdown_links(content);
        let urls: Vec<_> = links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(urls, ["docs/guide.md"]);
    }

    #[test]
    fn test_extract_markdown_links_reference_definition_in_code_ignored() {
        let content = "```\n[guide]: missing.md\n```\n    [indented]: missing.md\n";
        let links = extract_markdown_links(content);
        assert!(links.is_empty(), "{links:?}");
    }

    #[test]
    fn test_extract_markdown_links_ignores_html_comment() {
        let content = "<!-- [old](removed.md) -->\n[kept](kept.md)";
        let links = extract_markdown_links(content);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "kept.md");
    }

    // ===== Security: Regex DoS Protection Tests =====

    #[test]
    fn test_xml_tags_skipped_for_oversized_content() {
        // Create content larger than MAX_REGEX_INPUT_SIZE
        let large_content = "a".repeat(MAX_REGEX_INPUT_SIZE + 1000);
        let content_with_tags = format!("<example>{}</example>", large_content);

        let tags = extract_xml_tags(&content_with_tags);
        // Tags should be empty because content exceeds size limit
        // This prevents potential ReDoS attacks
        assert!(
            tags.is_empty(),
            "Oversized content should skip XML tag extraction for security"
        );
    }

    #[test]
    fn test_xml_tags_processed_for_normal_sized_content() {
        // Content just under the limit should still be processed
        let content = "<example>test</example>";
        assert!(content.len() < MAX_REGEX_INPUT_SIZE);

        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2, "Normal sized content should be processed");
    }

    #[test]
    fn test_max_regex_input_size_constant() {
        // Verify the constant is set to 64KB as documented
        assert_eq!(MAX_REGEX_INPUT_SIZE, 65536);
    }

    // ===== Precise Boundary Tests for MAX_REGEX_INPUT_SIZE =====

    #[test]
    fn test_extract_xml_tags_exactly_at_64kb_limit() {
        let open = "<example>";
        let close = "</example>";
        let overhead = open.len() + close.len(); // 9 + 10 = 19 bytes
        let content = format!(
            "{}{}{}",
            open,
            "a".repeat(MAX_REGEX_INPUT_SIZE - overhead),
            close
        );
        assert_eq!(
            content.len(),
            MAX_REGEX_INPUT_SIZE,
            "Content must be exactly at the limit"
        );
        let tags = extract_xml_tags(&content);
        assert!(
            !tags.is_empty(),
            "Content at exactly the limit should be processed"
        );
    }

    #[test]
    fn test_extract_xml_tags_one_byte_over_limit() {
        let open = "<example>";
        let close = "</example>";
        let overhead = open.len() + close.len(); // 9 + 10 = 19 bytes
        let content = format!(
            "{}{}{}",
            open,
            "a".repeat(MAX_REGEX_INPUT_SIZE + 1 - overhead),
            close
        );
        assert_eq!(
            content.len(),
            MAX_REGEX_INPUT_SIZE + 1,
            "Content must be one byte over the limit"
        );
        let tags = extract_xml_tags(&content);
        assert!(
            tags.is_empty(),
            "Content one byte over the limit should be skipped"
        );
    }

    #[test]
    fn test_extract_imports_processes_above_64kb_limit() {
        // No exactly-at-64kb companion: extract_imports has no size guard and always
        // processes content of any size.
        // extract_imports uses byte-by-byte scanning (not regex) inside pulldown-cmark
        // token callbacks, so MAX_REGEX_INPUT_SIZE does not apply.
        let imports_prefix = "@styles.css\n";
        let needed = MAX_REGEX_INPUT_SIZE - imports_prefix.len() + 1;
        let content = format!("{}{}", imports_prefix, "a".repeat(needed));
        assert!(
            content.len() > MAX_REGEX_INPUT_SIZE,
            "Content must exceed the limit"
        );
        let imports = extract_imports(&content);
        assert!(
            !imports.is_empty(),
            "extract_imports should process content beyond the regex size limit"
        );
    }

    #[test]
    fn test_extract_markdown_links_processes_above_64kb_limit() {
        // No exactly-at-64kb companion: extract_markdown_links has no size guard and
        // always processes content of any size.
        // extract_markdown_links uses pulldown-cmark event iteration (not regex),
        // so MAX_REGEX_INPUT_SIZE does not apply.
        let link = "[example](https://example.com)\n";
        let needed = MAX_REGEX_INPUT_SIZE - link.len() + 1;
        let content = format!("{}{}", link, "a".repeat(needed));
        assert!(
            content.len() > MAX_REGEX_INPUT_SIZE,
            "Content must exceed the limit"
        );
        let links = extract_markdown_links(&content);
        assert!(
            !links.is_empty(),
            "extract_markdown_links should process content beyond the regex size limit"
        );
    }

    // ===== Tests for new helper functions =====

    #[test]
    fn test_is_markdown_safe_html() {
        // Should return true for commonly unpaired HTML elements in markdown
        assert!(is_markdown_safe_html("details"));
        assert!(is_markdown_safe_html("summary"));
        assert!(is_markdown_safe_html("picture"));
        assert!(is_markdown_safe_html("video"));
        assert!(is_markdown_safe_html("audio"));
        assert!(is_markdown_safe_html("figure"));
        assert!(is_markdown_safe_html("figcaption"));
        assert!(is_markdown_safe_html("DETAILS")); // case-insensitive
        assert!(is_markdown_safe_html("Summary")); // case-insensitive
    }

    #[test]
    fn test_is_markdown_safe_html_negative() {
        // Should return false for other HTML elements
        assert!(!is_markdown_safe_html("div"));
        assert!(!is_markdown_safe_html("span"));
        assert!(!is_markdown_safe_html("p"));
        assert!(!is_markdown_safe_html("table"));
        assert!(!is_markdown_safe_html("example"));
    }

    #[test]
    fn test_is_known_extensionless_file() {
        // Should return true for known files without extensions
        assert!(is_known_extensionless_file("Dockerfile"));
        assert!(is_known_extensionless_file("Makefile"));
        assert!(is_known_extensionless_file("Jenkinsfile"));
        assert!(is_known_extensionless_file("LICENSE"));
        assert!(is_known_extensionless_file("LICENCE"));
        assert!(is_known_extensionless_file("Gemfile"));
        assert!(is_known_extensionless_file("Rakefile"));
    }

    #[test]
    fn test_is_known_extensionless_file_negative() {
        // Should return false for other files
        assert!(!is_known_extensionless_file("README"));
        assert!(!is_known_extensionless_file("dockerfile")); // case-sensitive
        assert!(!is_known_extensionless_file("main"));
        assert!(!is_known_extensionless_file("test"));
    }

    #[test]
    fn test_xml_path_template_placeholder_filtering_inline() {
        // Test that tags immediately adjacent to slashes in inline text are filtered
        // This works when the entire path is in a single text node
        let content = "`lib/features/<feature>/data/`";
        let tags = extract_xml_tags(content);
        // Tags in code blocks/spans should not be extracted at all
        assert_eq!(tags.len(), 0, "Tags in code should be ignored");
    }

    #[test]
    fn test_xml_path_template_detection_logic() {
        // The filtering logic applies within text chunks that the markdown parser provides
        // When a tag has a slash immediately before or after it in the SAME text chunk,
        // it gets filtered. This test verifies the behavior matches expectations.

        // Real XML tag without slashes should be detected
        let content = "Some <example>tag here";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1, "Real XML tags should be detected");
        assert_eq!(tags[0].name, "example");

        // Tag in actual path context (markdown may split this differently)
        let content2 = "The path is: `/<folder>/`";
        let tags2 = extract_xml_tags(content2);
        // In code context, should be filtered anyway
        assert_eq!(tags2.len(), 0, "Tags in code should be filtered");
    }

    #[test]
    fn test_xml_non_path_tags_not_filtered() {
        // Real XML tags not adjacent to slashes should not be filtered
        let content = "Some <example>tag here";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 1, "Real XML tags should not be filtered");
        assert_eq!(tags[0].name, "example");
    }

    #[test]
    fn test_xml_skips_unclosed_inline_placeholders() {
        let content = "ssh <build-host> 'df -h'\n\
            ProcedureRun(scope_id, run_key=<date>) runs.\n\
            (\"status is '<x>', not active\")\n\
            - Supports Set<HostAndPort> initialization\n\
            1. <brief description of bug>\n\
            URL: elmo-op-<region>.amazon.com/ops\n\
            | e.g. dead node | redisinfo host <HOST_ID> |\n\
            **#<n>** (@<author>)\n\
            Put the result in <answer> tags.\n\
            - **CLIENT.KILL <eid> <gid>:** kills a client\n\
            <pkg>\", wrapped from the line above\n";
        let tags = extract_xml_tags(content);
        assert!(tags.is_empty(), "{tags:?}");
    }

    #[test]
    fn test_xml_keeps_structural_unclosed_tags() {
        let content = "<instructions>\n\
            - <structure>\n\
            Body with <thinking>unclosed\n\
            Use <b>bold text\n\
            See <example id=\"1\"> here\n";
        let names: Vec<_> = extract_xml_tags(content)
            .into_iter()
            .map(|tag| tag.name)
            .collect();
        assert_eq!(
            names,
            ["instructions", "structure", "thinking", "b", "example"]
        );
    }

    #[test]
    fn test_xml_whitespace_and_boolean_attributes_stay_balanced() {
        for content in [
            "<example >body</example>",
            "<example>body</example >",
            "<section hidden>body</section>",
        ] {
            let tags = extract_xml_tags(content);
            assert_eq!(tags.len(), 2, "{content:?}: {tags:?}");
            let errors = check_xml_balance(&tags);
            assert!(errors.is_empty(), "{content:?}: {errors:?}");
        }
    }

    #[test]
    fn test_xml_type_and_path_names_count_only_when_closed() {
        let names = |content: &str| -> Vec<String> {
            let tags = extract_xml_tags(content);
            assert!(check_xml_balance(&tags).is_empty(), "{content:?}: {tags:?}");
            tags.into_iter().map(|tag| tag.name).collect()
        };
        assert_eq!(names("<Context>\nA repo.\n</Context>"), ["Context"; 2]);
        assert_eq!(names("<path>/etc/hosts</path>"), ["path"; 2]);
        assert_eq!(
            names("<list>\u{5e9}\u{5dc}\u{5d5}\u{5dd}\u{1f600}</list>"),
            ["list"; 2]
        );
        // Prose with the same name, before, inside and after the pair.
        let prose = "Returns Vec<Context> from src/<Context>/\u{1f600}.\n";
        assert!(names(prose).is_empty());
        assert_eq!(
            names(&format!(
                "{prose}<Context>\n<a>\n{prose}</a>\n</Context>\n{prose}"
            )),
            ["Context", "a", "a", "Context"]
        );
        // The tag is the one outside the path, wherever the path stands.
        let path = "Files are in lib/<feature>/data.\n";
        assert_eq!(
            names(&format!("{path}<feature>\n{path}</feature>\n{path}")),
            ["feature"; 2]
        );
        // Unless the file needs both to balance.
        assert_eq!(
            names("<path>\n<step>\n<path>/etc/hosts</path>\n</step>\n</path>"),
            ["path", "step", "path", "path", "step", "path"]
        );
        assert_eq!(names("<path>\n<path>/a</path>\n</path>"), ["path"; 4]);
        // Crossed tags are one finding.
        let tags = extract_xml_tags("<path>\nsrc/<path>/x\n<step>\n</path>\n</step>\n");
        assert_eq!(check_xml_balance(&tags).len(), 1, "{tags:?}");
        // A closing tag alone is still unmatched.
        let tags = extract_xml_tags("text\n</Context>\nVec<Context>\n");
        assert_eq!(check_xml_balance(&tags).len(), 1, "{tags:?}");
    }

    #[test]
    fn test_xml_keeps_inline_mention_of_a_closed_tag() {
        // The file closes `<example>` elsewhere, so the mention stays in the
        // balance check instead of being guessed away.
        let content = "Verify <example> blocks.\n<example>One</example>\n";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 3, "{tags:?}");
    }

    #[test]
    fn test_is_probable_import_path_requires_real_extension() {
        // Prose about decorators has a dot but no file extension.
        assert!(!is_probable_import_path("mcp.tool-decorated"));
        assert!(is_probable_import_path("package.json"));
        assert!(is_probable_import_path(".env"));
        assert!(is_probable_import_path("archive.tar.gz"));
    }

    #[test]
    fn test_is_probable_import_path_email_domain_filtering() {
        // Email-like patterns should be rejected
        assert!(!is_probable_import_path("users.noreply.github.com"));
        assert!(!is_probable_import_path("foo.bar.example.com"));
        assert!(!is_probable_import_path("test.example.org"));
        assert!(!is_probable_import_path("api.service.io"));
    }

    #[test]
    fn test_is_probable_import_path_valid_files() {
        // Valid file paths should be accepted
        assert!(is_probable_import_path("docs/guide.md"));
        assert!(is_probable_import_path("README.md"));
        assert!(is_probable_import_path("config.json"));
        assert!(is_probable_import_path("Dockerfile"));
        assert!(is_probable_import_path("~/docs/file.txt"));
        assert!(is_probable_import_path("./relative/path.md"));
    }

    #[test]
    fn test_is_probable_import_path_rejects_mentions() {
        // Plain @mentions should be rejected
        assert!(!is_probable_import_path("username"));
        assert!(!is_probable_import_path("MashTimeBot"));
        assert!(!is_probable_import_path("import"));
    }

    #[test]
    fn test_xml_extraction_with_emoji_in_tag_content() {
        // Emoji in content between tags should not affect tag extraction
        let content = "<example>\u{1f525} fire content \u{1f680}</example>";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].name, "example");
        assert!(!tags[0].is_closing);
        assert_eq!(tags[1].name, "example");
        assert!(tags[1].is_closing);
        let errors = check_xml_balance(&tags);
        assert!(
            errors.is_empty(),
            "Emoji in tag content should not cause balance errors"
        );
    }

    #[test]
    fn test_xml_extraction_with_emoji_adjacent_to_tags() {
        // Emoji characters adjacent to tags should not break parsing
        let content = "\u{1f4dd}<note>text</note>\u{2705}";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].name, "note");
        assert_eq!(tags[1].name, "note");
        let errors = check_xml_balance(&tags);
        assert!(errors.is_empty());
    }

    // ===== Regression tests for pulldown-cmark panic with control characters =====

    #[test]
    fn test_extract_xml_tags_no_panic_on_fuzz_crash_input() {
        // Regression test: pulldown-cmark 0.13.0 panics on inputs containing C0
        // control characters combined with certain CommonMark syntax. The sanitize
        // step must prevent the panic before the parser runs.
        // Input: "*\t [m>\x02\t\x02@&]:+<>\r\x0b" (fuzz crash artifact)
        let crash_input = "*\t [m>\x02\t\x02@&]:+<>\r\x0b";
        // None of these should panic
        let _ = extract_xml_tags(crash_input);
        let _ = extract_imports(crash_input);
        let _ = extract_markdown_links(crash_input);
    }

    #[test]
    fn test_extract_xml_tags_no_panic_on_c0_control_chars() {
        // C0 control characters (0x01-0x08, 0x0e-0x1f) combined with markdown
        // syntax must not cause panics.
        let inputs = [
            "*\x01[a]:+<>\r\x0b", // SOH
            "*\x07[a]:+<>\r\x0b", // BEL
            "*\x08[a]:+<>\r\x0b", // BS
            "*\x0c[a]:+<>\r\x0c", // FF (form feed)
            "*\x0e[a]:+<>\r\x0b", // SO
            "*\x1f[a]:+<>\r\x0b", // US
        ];
        for input in &inputs {
            let _ = extract_xml_tags(input);
            let _ = extract_imports(input);
            let _ = extract_markdown_links(input);
        }
    }

    #[test]
    fn test_sanitize_for_pulldown_cmark_normalizes_crlf() {
        // Verify that CRLF content produces the same results as LF content
        let lf_content = "Some <example> text\nmore content\n";
        let crlf_content = "Some <example> text\r\nmore content\r\n";
        let tags_lf = extract_xml_tags(lf_content);
        let tags_crlf = extract_xml_tags(crlf_content);
        assert_eq!(
            tags_lf.len(),
            tags_crlf.len(),
            "CRLF should produce same tags as LF"
        );
    }

    #[test]
    fn test_sanitize_for_pulldown_cmark_replaces_control_chars() {
        // Control characters are replaced with spaces (not stripped) to preserve
        // byte offsets. Tags should still be detected.
        let content_with_control = "<example>\x02content\x03</example>";
        let tags = extract_xml_tags(content_with_control);
        assert_eq!(
            tags.len(),
            2,
            "Tags should be found after control char replacement"
        );
        assert_eq!(tags[0].name, "example");
        assert!(tags[1].is_closing);
    }

    #[test]
    fn test_sanitize_preserves_tab_and_newline() {
        // Tab and LF must be preserved (they are whitespace in CommonMark)
        let content = "<example>\tcontent\nnext line</example>";
        let tags = extract_xml_tags(content);
        assert_eq!(tags.len(), 2, "Tags with tab/newline should be extracted");
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        // ===== extract_xml_tags() invariants =====

        #[test]
        fn extract_xml_tags_never_panics(content in ".*") {
            // Should never panic on any input
            let _ = extract_xml_tags(&content);
        }

        #[test]
        fn extract_xml_tags_valid_offsets(content in "[a-zA-Z0-9<>/\\-_ ]{0,1000}") {
            let tags = extract_xml_tags(&content);
            for tag in &tags {
                // Byte offsets must be within bounds
                prop_assert!(tag.start_byte <= content.len());
                prop_assert!(tag.end_byte <= content.len());
                prop_assert!(tag.start_byte <= tag.end_byte);

                // Line/column must be positive (1-indexed)
                prop_assert!(tag.line >= 1);
                prop_assert!(tag.column >= 1);
            }
        }

        #[test]
        fn check_xml_balance_never_panics(content in ".*") {
            let tags = extract_xml_tags(&content);
            // Should never panic on any input
            let _ = check_xml_balance(&tags);
            let _ = check_xml_balance_with_content_end(&tags, Some(content.len()));
        }

        // ===== extract_imports() invariants =====

        #[test]
        fn extract_imports_never_panics(content in ".*") {
            // Should never panic on any input
            let _ = extract_imports(&content);
        }

        #[test]
        fn extract_imports_valid_offsets(content in "[a-zA-Z0-9@./\\-_ ]{0,1000}") {
            let imports = extract_imports(&content);
            for import in &imports {
                // Byte offsets must be within bounds
                prop_assert!(import.start_byte <= content.len());
                prop_assert!(import.end_byte <= content.len());
                prop_assert!(import.start_byte <= import.end_byte);

                // Line/column must be positive (1-indexed)
                prop_assert!(import.line >= 1);
                prop_assert!(import.column >= 1);
            }
        }

        // ===== extract_markdown_links() invariants =====

        #[test]
        fn extract_markdown_links_never_panics(content in ".*") {
            // Should never panic on any input
            let _ = extract_markdown_links(&content);
        }

        #[test]
        fn extract_markdown_links_valid_offsets(content in "[a-zA-Z0-9\\[\\]()./\\-_ ]{0,1000}") {
            let links = extract_markdown_links(&content);
            for link in &links {
                // Byte offsets must be within bounds
                prop_assert!(link.start_byte <= content.len());
                prop_assert!(link.end_byte <= content.len());
                prop_assert!(link.start_byte <= link.end_byte);

                // Line/column must be positive (1-indexed)
                prop_assert!(link.line >= 1);
                prop_assert!(link.column >= 1);
            }
        }

        // ===== Well-formed input generation =====

        #[test]
        fn xml_tags_balanced_detected(
            tag in "[a-z]+",
            content in "[a-zA-Z0-9 ]{0,100}"
        ) {
            // Skip HTML5 void elements - they are intentionally excluded from balance checking
            prop_assume!(!is_html5_void_element(&tag));
            prop_assume!(!is_likely_type_parameter(&tag));
            let input = format!("<{}>{}</{}>", tag, content, tag);
            let tags = extract_xml_tags(&input);
            let errors = check_xml_balance(&tags);

            // Well-formed tags should have no balance errors
            prop_assert!(
                errors.is_empty(),
                "Well-formed XML should have no balance errors: {:?}",
                errors
            );
        }

        #[test]
        fn xml_unclosed_detected(tag in "[a-z]+") {
            // Skip elements intentionally excluded from balance checking
            prop_assume!(!is_html5_void_element(&tag));
            prop_assume!(!is_markdown_safe_html(&tag));
            prop_assume!(!is_likely_type_parameter(&tag));
            let input = format!("<{}>content", tag);
            let tags = extract_xml_tags(&input);
            let errors = check_xml_balance(&tags);

            // Unclosed tag should be detected
            prop_assert!(
                errors.len() == 1,
                "Unclosed tag should be detected"
            );
        }

        #[test]
        fn import_with_extension_detected(
            dir in "[a-z]+",
            file in "[a-z]+",
            ext in "(md|txt|json|yaml)"
        ) {
            let input = format!("See @{}/{}.{} for details", dir, file, ext);
            let imports = extract_imports(&input);

            prop_assert!(
                !imports.is_empty(),
                "Import with extension should be detected"
            );
            prop_assert_eq!(
                &imports[0].path,
                &format!("{}/{}.{}", dir, file, ext)
            );
        }
    }
}
