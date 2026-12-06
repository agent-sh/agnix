//! Grok Build JavaScript workflows: the front-matter comment of
//! `.grok/workflows/<name>.js` and `$GROK_HOME/workflows/<name>.js`
//! (GRK-WF-001 to GRK-WF-004).
//!
//! The workflows guide (docs.grok.com/build/features/workflows): "The file
//! opens with the comment shown above. Only blank lines and a `#!` line may
//! come before it; an `import` or `"use strict";` above it stops the file
//! from loading." Its key table makes `name` and `description` required,
//! says of `name` "Lowercase letters and digits joined by single hyphens. It
//! must match the file name without `.js`", and of `phase` "Repeat the key
//! once per phase, in order, with a different title each time". "Any other
//! key, or a key other than `phase` given twice, stops the file from
//! loading".
//!
//! The guide bundled in the CLI (agent-host 2.0.13) adds the shape of the
//! comment and the size limits: "The first line is exactly `/**`, with no
//! spaces around it and no byte-order mark before it [...], every line up to
//! the closing ` */` starts with ` *`, and the keys sit between two `---`
//! lines", `name` "at most 64 bytes", `description` "at most 1024 bytes",
//! `when_to_use` "at most 2048 bytes", "At most 64 phases, with unique
//! titles", and "Each value is one line and can't contain `*/`". The loader's
//! own messages in that binary name the same refusals.
//!
//! Levels follow the source. What the public page states is an error. What
//! only the bundled guide and the loader messages of the 2.0.13 binary state
//! (the exact shape of the comment, the byte-order mark, a line with no
//! colon, the byte limits, the 64-phase cap, and that a repeated phase title
//! is refused) is a warning until a public page states it. A warning about
//! the shape of the comment does not end the check: the keys are still read
//! wherever the two `---` lines can be found, so a warning cannot hide an
//! error further down the same comment.

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, DiagnosticLevel},
    rules::config_json::JsonCx,
};
use rust_i18n::t;
use std::collections::HashSet;
use std::path::Path;

/// The public changelog introduces JavaScript workflows with Grok Build
/// 2.0.5. An older pinned CLI is not checked against this contract.
const WORKFLOWS_SINCE: &str = "2.0.5";

const NAME_MAX_BYTES: usize = 64;
const DESCRIPTION_MAX_BYTES: usize = 1024;
const WHEN_TO_USE_MAX_BYTES: usize = 2048;
const MAX_PHASES: usize = 64;

/// "Lowercase letters and digits joined by single hyphens."
fn is_workflow_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// A refusal the public workflows page states.
fn error(cx: &mut JsonCx<'_>, rule: &str, line: usize, message: &str, suggestion: &str) {
    if cx.enabled(rule) {
        cx.push_at(DiagnosticLevel::Error, rule, (line, 1), message, suggestion);
    }
}

/// A refusal read only in the 2.0.13 binary (its bundled guide and its loader
/// messages): a warning until a public page states it.
fn probe_only(cx: &mut JsonCx<'_>, rule: &str, line: usize, message: &str, suggestion: &str) {
    if cx.enabled(rule) {
        cx.push_at(
            DiagnosticLevel::Warning,
            rule,
            (line, 1),
            message,
            suggestion,
        );
    }
}

/// One `key: value` line between the two `---` lines.
struct Entry<'a> {
    line: usize,
    key: &'a str,
    value: &'a str,
}

pub(super) fn validate(
    path: &Path,
    content: &str,
    config: &PerFileLintConfig<'_>,
) -> Vec<Diagnostic> {
    let mut cx = JsonCx::new(path, content, config);
    if !super::grok::grok_at_least(&cx, WORKFLOWS_SINCE) {
        return cx.diagnostics;
    }
    let Some((block_line, lines)) = front_matter(&mut cx, content) else {
        return cx.diagnostics;
    };
    keys(&mut cx, &lines);
    name_and_description(&mut cx, path, block_line, &lines);
    phases(&mut cx, &lines);
    cx.diagnostics
}

/// The line of the opening `---` and the numbered lines between it and the
/// closing one.
type FrontMatter<'a> = (usize, Vec<(usize, &'a str)>);

/// GRK-WF-001: the front-matter comment and its two `---` lines. Returns the
/// lines between them, or `None` when they cannot be read. A probe-only
/// warning about the shape of the comment does not end the check.
fn front_matter<'a>(cx: &mut JsonCx<'_>, content: &'a str) -> Option<FrontMatter<'a>> {
    const RULE: &str = "GRK-WF-001";
    // Probe only ("no byte-order mark before it"). The mark sits on line 1,
    // so the rest of the file is still checked against the public page.
    let content = match content.strip_prefix('\u{FEFF}') {
        Some(rest) => {
            probe_only(
                cx,
                RULE,
                1,
                t!("rules.grk_wf_001.bom").as_ref(),
                t!("rules.grk_wf_001.bom_suggestion").as_ref(),
            );
            rest
        }
        None => content,
    };
    let lines: Vec<(usize, &str)> = content
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .collect();

    // The opening. Only blank lines and a first-line `#!` may come before
    // `/**`. The two probe-only cases are reported and the check goes on, so
    // that a warning does not hide an error further down the same comment.
    let mut next = 0;
    let mut shebang_reported = false;
    loop {
        let Some(&(number, line)) = lines.get(next) else {
            error(
                cx,
                RULE,
                1,
                t!("rules.grk_wf_001.no_front_matter").as_ref(),
                t!("rules.grk_wf_001.no_front_matter_suggestion").as_ref(),
            );
            return None;
        };
        next += 1;
        if line.trim().is_empty() || (number == 1 && line.starts_with("#!")) {
            continue;
        }
        if line.starts_with("#!") {
            // Probe only: the public page allows "a `#!` line" before the
            // comment, the bundled guide "a `#!` first line".
            if !shebang_reported {
                probe_only(
                    cx,
                    RULE,
                    number,
                    t!("rules.grk_wf_001.shebang_line").as_ref(),
                    t!("rules.grk_wf_001.shebang_line_suggestion").as_ref(),
                );
                shebang_reported = true;
            }
            continue;
        }
        if line == "/**" {
            break;
        }
        if let Some(rest) = line.trim_start().strip_prefix("/**") {
            // Probe only: "The first line is exactly `/**`".
            probe_only(
                cx,
                RULE,
                number,
                t!("rules.grk_wf_001.first_line").as_ref(),
                t!("rules.grk_wf_001.first_line_suggestion").as_ref(),
            );
            if rest.contains("*/") {
                // The comment ends on its first line: it holds no keys.
                return None;
            }
            break;
        }
        error(
            cx,
            RULE,
            number,
            t!("rules.grk_wf_001.no_front_matter").as_ref(),
            t!("rules.grk_wf_001.no_front_matter_suggestion").as_ref(),
        );
        return None;
    }
    let opening_line = lines[next - 1].0;
    let rest = &lines[next..];

    // The comment ends at the first line that holds `*/`; the 2.0.13 loader
    // wants that line to be a bare ` */`. The shape of the comment (the bare
    // close, the ` *` prefix, the two `---` lines) is probe only, and each
    // problem is reported once. The keys are still checked wherever the
    // two `---` lines can be read.
    let end = rest.iter().position(|(_, line)| line.contains("*/"));
    let bare_close = end.is_some_and(|end| rest[end].1 == " */");
    let body_lines = match end {
        Some(end) => {
            if !bare_close {
                probe_only(
                    cx,
                    RULE,
                    rest[end].0,
                    t!("rules.grk_wf_001.close").as_ref(),
                    t!("rules.grk_wf_001.close_suggestion").as_ref(),
                );
            }
            &rest[..end]
        }
        None => {
            // No close at all: the comment is read as far as its lines keep
            // the ` *` prefix, and the finding sits where it breaks off.
            let prefixed = rest
                .iter()
                .take_while(|(_, line)| line.starts_with(" *"))
                .count();
            let line = rest
                .get(prefixed)
                .or(rest.last())
                .map_or(opening_line, |(number, _)| *number);
            probe_only(
                cx,
                RULE,
                line,
                t!("rules.grk_wf_001.close").as_ref(),
                t!("rules.grk_wf_001.close_suggestion").as_ref(),
            );
            &rest[..prefixed]
        }
    };

    // A line without the prefix is read as the line it would be with it.
    let unprefixed = |line: &'a str| {
        let text = line.trim_start();
        text.strip_prefix('*').unwrap_or(text).trim()
    };
    let mut body = Vec::with_capacity(body_lines.len() + 1);
    let mut prefix_reported = false;
    for &(number, line) in body_lines {
        let text = match line.strip_prefix(" *") {
            Some(text) => text.trim(),
            None => {
                if !prefix_reported {
                    probe_only(
                        cx,
                        RULE,
                        number,
                        t!("rules.grk_wf_001.line_prefix").as_ref(),
                        t!("rules.grk_wf_001.line_prefix_suggestion").as_ref(),
                    );
                    prefix_reported = true;
                }
                unprefixed(line)
            }
        };
        body.push((number, text));
    }
    // ` * --- */`: the closing `---` shares the line of a close that is not
    // bare. Any other text on that line is not read as a key.
    if let Some(end) = end
        && !bare_close
        && let Some((before, _)) = rest[end].1.split_once("*/")
        && unprefixed(before) == "---"
    {
        body.push((rest[end].0, "---"));
    }

    // "The keys sit between two `---` lines." Text after the closing `---`
    // is ordinary comment text (the built-in deep-research workflow has
    // some), and text before the opening one is left alone.
    let mut delimiters = body
        .iter()
        .enumerate()
        .filter(|(_, (_, text))| *text == "---")
        .map(|(index, _)| index);
    let (Some(first), Some(second)) = (delimiters.next(), delimiters.next()) else {
        // Without a bare close the `---` lines may sit past the point where
        // the comment was cut off, and that is already reported.
        if bare_close {
            probe_only(
                cx,
                RULE,
                opening_line,
                t!("rules.grk_wf_001.delimiters").as_ref(),
                t!("rules.grk_wf_001.delimiters_suggestion").as_ref(),
            );
        }
        return None;
    };
    Some((body[first].0, body[first + 1..second].to_vec()))
}

fn entries<'a>(lines: &[(usize, &'a str)]) -> Vec<Entry<'a>> {
    lines
        .iter()
        .filter_map(|(line, text)| {
            let (key, value) = text.split_once(':')?;
            Some(Entry {
                line: *line,
                key: key.trim(),
                value: value.trim(),
            })
        })
        .collect()
}

/// GRK-WF-002: "Any other key, or a key other than `phase` given twice,
/// stops the file from loading". A line with no colon is probe only (the
/// loader message "front-matter lines must be `key: value`").
fn keys(cx: &mut JsonCx<'_>, lines: &[(usize, &str)]) {
    const RULE: &str = "GRK-WF-002";
    for (line, text) in lines {
        if !text.is_empty() && !text.contains(':') {
            probe_only(
                cx,
                RULE,
                *line,
                t!("rules.grk_wf_002.not_key_value").as_ref(),
                t!("rules.grk_wf_002.not_key_value_suggestion").as_ref(),
            );
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for entry in entries(lines) {
        match entry.key {
            "phase" => {}
            "name" | "description" | "when_to_use" => {
                if seen.contains(&entry.key) {
                    error(
                        cx,
                        RULE,
                        entry.line,
                        t!("rules.grk_wf_002.duplicate_key", key = entry.key).as_ref(),
                        t!("rules.grk_wf_002.duplicate_key_suggestion", key = entry.key).as_ref(),
                    );
                } else {
                    seen.push(entry.key);
                }
            }
            unknown => error(
                cx,
                RULE,
                entry.line,
                t!("rules.grk_wf_002.unknown_key", key = unknown).as_ref(),
                t!("rules.grk_wf_002.unknown_key_suggestion").as_ref(),
            ),
        }
    }
}

/// GRK-WF-003: the required `name` and `description`, the name's form and
/// file name (public page), and the size limits (probe only).
fn name_and_description(
    cx: &mut JsonCx<'_>,
    path: &Path,
    block_line: usize,
    lines: &[(usize, &str)],
) {
    const RULE: &str = "GRK-WF-003";
    let entries = entries(lines);
    let first = |key: &str| entries.iter().find(|entry| entry.key == key);

    for key in ["name", "description"] {
        if first(key).is_none() {
            error(
                cx,
                RULE,
                block_line,
                t!("rules.grk_wf_003.missing", key = key).as_ref(),
                t!("rules.grk_wf_003.missing_suggestion", key = key).as_ref(),
            );
        }
    }
    if let Some(name) = first("name") {
        if !is_workflow_name(name.value) {
            error(
                cx,
                RULE,
                name.line,
                t!("rules.grk_wf_003.name_format", name = name.value).as_ref(),
                t!("rules.grk_wf_003.name_format_suggestion").as_ref(),
            );
        } else if let Some(file) = path.file_name().and_then(|file| file.to_str())
            && file.strip_suffix(".js") != Some(name.value)
        {
            error(
                cx,
                RULE,
                name.line,
                t!("rules.grk_wf_003.name_file", name = name.value, file = file).as_ref(),
                t!("rules.grk_wf_003.name_file_suggestion").as_ref(),
            );
        }
    }
    for (key, max) in [
        ("name", NAME_MAX_BYTES),
        ("description", DESCRIPTION_MAX_BYTES),
        ("when_to_use", WHEN_TO_USE_MAX_BYTES),
    ] {
        if let Some(entry) = first(key)
            && entry.value.len() > max
        {
            probe_only(
                cx,
                RULE,
                entry.line,
                t!(
                    "rules.grk_wf_003.too_long",
                    key = key,
                    len = entry.value.len(),
                    max = max
                )
                .as_ref(),
                t!("rules.grk_wf_003.too_long_suggestion").as_ref(),
            );
        }
    }
}

/// GRK-WF-004: "Repeat the key once per phase, in order, with a different
/// title each time", and at most 64 phases. The public page asks for
/// different titles without saying what a repeated one does; that it is
/// refused, and the cap, are probe only.
fn phases(cx: &mut JsonCx<'_>, lines: &[(usize, &str)]) {
    const RULE: &str = "GRK-WF-004";
    let phases: Vec<Entry<'_>> = entries(lines)
        .into_iter()
        .filter(|entry| entry.key == "phase")
        .collect();
    // A set: a file can hold tens of thousands of phase lines.
    let mut titles: HashSet<&str> = HashSet::with_capacity(phases.len());
    for phase in &phases {
        // `<title> -- <detail>`; the detail is optional.
        let title = phase
            .value
            .split_once(" -- ")
            .map_or(phase.value, |(title, _)| title)
            .trim();
        if title.is_empty() {
            continue;
        }
        if !titles.insert(title) {
            probe_only(
                cx,
                RULE,
                phase.line,
                t!("rules.grk_wf_004.duplicate_title", title = title).as_ref(),
                t!("rules.grk_wf_004.duplicate_title_suggestion").as_ref(),
            );
        }
    }
    if phases.len() > MAX_PHASES {
        probe_only(
            cx,
            RULE,
            phases[MAX_PHASES].line,
            t!("rules.grk_wf_004.too_many", count = phases.len()).as_ref(),
            t!("rules.grk_wf_004.too_many_suggestion").as_ref(),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::config::LintConfig;
    use crate::diagnostics::DiagnosticLevel::{self, Error, Warning};
    use crate::rules::Validator;
    use crate::rules::grok::GrokValidator;
    use std::path::Path;
    use std::time::{Duration, Instant};

    const PATH: &str = ".grok/workflows/survey.js";
    const HEAD: &str = " * name: survey\n * description: Survey a topic\n";

    /// A workflow file whose front matter holds the given key lines.
    fn with(front: &str) -> String {
        format!("/**\n * ---\n{front} * ---\n */\nexport default async function survey() {{}}\n")
    }

    fn found(path: &str, content: &str) -> Vec<(String, DiagnosticLevel, usize)> {
        GrokValidator
            .validate(Path::new(path), content, &LintConfig::default())
            .into_iter()
            .map(|diagnostic| (diagnostic.rule, diagnostic.level, diagnostic.line))
            .collect()
    }

    fn one(
        rule: &str,
        level: DiagnosticLevel,
        line: usize,
    ) -> Vec<(String, DiagnosticLevel, usize)> {
        vec![(rule.to_string(), level, line)]
    }

    #[test]
    fn what_the_public_page_states_is_an_error() {
        let valid = with(HEAD);
        assert!(found(PATH, &valid).is_empty());

        // "an import or "use strict"; above it stops the file from loading",
        // "Only blank lines and a #! line may come before it".
        for content in [
            format!("import fs from 'node:fs';\n{valid}"),
            format!("\"use strict\";\n{valid}"),
            format!("// @ts-check\n{valid}"),
            "export default async function survey() {}\n".to_string(),
        ] {
            assert_eq!(
                found(PATH, &content),
                one("GRK-WF-001", Error, 1),
                "{content:?}"
            );
        }
        // "Any other key, or a key other than phase given twice, stops the
        // file from loading".
        for front in [
            format!("{HEAD} * model: grok-build\n"),
            format!("{HEAD} * description: Again\n"),
        ] {
            assert_eq!(
                found(PATH, &with(&front)),
                one("GRK-WF-002", Error, 5),
                "{front:?}"
            );
        }
        // name and description are "Required: Yes"; the name is "Lowercase
        // letters and digits joined by single hyphens. It must match the
        // file name without .js".
        for (front, line) in [
            (" * description: Survey a topic\n", 2),
            (" * name: survey\n", 2),
            (" * name: Survey\n * description: Survey a topic\n", 3),
            (" * name: review\n * description: Survey a topic\n", 3),
        ] {
            assert_eq!(
                found(PATH, &with(front)),
                one("GRK-WF-003", Error, line),
                "{front:?}"
            );
        }
    }

    #[test]
    fn what_only_the_binary_states_is_a_warning() {
        let valid = with(HEAD);
        // GRK-WF-001: the byte-order mark and the exact shape of the comment.
        for (content, line) in [
            (format!("\u{FEFF}{valid}"), 1),
            (valid.replacen("/**", "/** survey", 1), 1),
            (valid.replacen("/**", " /**", 1), 1),
            // The public page allows "a #! line", the bundled guide "a #!
            // first line".
            (format!("\n#!/usr/bin/env node\n{valid}"), 2),
            (valid.replacen(" * name: survey", "name: survey", 1), 3),
            (valid.replacen(" */", " * closes here */", 1), 6),
            (valid.replacen("Survey a topic", "Survey */ a topic", 1), 4),
            (valid.replacen(" */\n", "", 1), 6),
            (valid.replacen(" * ---\n", "", 1), 1),
            (
                "/**\n * Survey a topic.\n */\nexport default async function survey() {}\n"
                    .to_string(),
                1,
            ),
        ] {
            assert_eq!(
                found(PATH, &content),
                one("GRK-WF-001", Warning, line),
                "{content:?}"
            );
        }
        // GRK-WF-002: a line with no colon.
        let front = format!("{HEAD} * just words\n");
        assert_eq!(found(PATH, &with(&front)), one("GRK-WF-002", Warning, 5));

        // GRK-WF-003: the byte limits. The limit itself is accepted.
        let name = "a".repeat(65);
        let front = format!(" * name: {name}\n * description: Survey a topic\n");
        assert_eq!(
            found(&format!(".grok/workflows/{name}.js"), &with(&front)),
            one("GRK-WF-003", Warning, 3)
        );
        for (length, expected) in [(1024, vec![]), (1025, one("GRK-WF-003", Warning, 4))] {
            let front = format!(" * name: survey\n * description: {}\n", "d".repeat(length));
            assert_eq!(found(PATH, &with(&front)), expected, "{length} bytes");
        }
        let front = format!("{HEAD} * when_to_use: {}\n", "w".repeat(2049));
        assert_eq!(found(PATH, &with(&front)), one("GRK-WF-003", Warning, 5));

        // GRK-WF-004: the public page asks for "a different title each
        // time" and does not say a repeated one is refused; the cap of 64.
        let front = format!("{HEAD} * phase: Explore -- Read the code\n * phase: Explore\n");
        assert_eq!(found(PATH, &with(&front)), one("GRK-WF-004", Warning, 6));
        let phases = |count: usize| {
            (1..=count)
                .map(|index| format!(" * phase: Step {index}\n"))
                .collect::<String>()
        };
        assert!(found(PATH, &with(&format!("{HEAD}{}", phases(64)))).is_empty());
        assert_eq!(
            found(PATH, &with(&format!("{HEAD}{}", phases(65)))),
            one("GRK-WF-004", Warning, 69)
        );
    }

    #[test]
    fn a_byte_order_mark_does_not_hide_what_the_public_page_refuses() {
        let content = format!("\u{FEFF}{}", with(&format!("{HEAD} * model: grok-build\n")));
        assert_eq!(
            found(PATH, &content),
            vec![
                ("GRK-WF-001".to_string(), Warning, 1),
                ("GRK-WF-002".to_string(), Error, 5),
            ]
        );
    }

    #[test]
    fn a_shape_warning_does_not_end_the_check() {
        let w = |line: usize| ("GRK-WF-001".to_string(), Warning, line);
        let e = |rule: &str, line: usize| (rule.to_string(), Error, line);
        // model is refused by the public page, on line 5.
        let unknown_key = with(&format!("{HEAD} * model: grok-build\n"));
        for (content, expected) in [
            // A #! line below line 1.
            (
                format!("\n#!/usr/bin/env node\n{unknown_key}"),
                vec![w(2), e("GRK-WF-002", 7)],
            ),
            // An opening that is not exactly /**.
            (
                unknown_key.replacen("/**", "/** survey", 1),
                vec![w(1), e("GRK-WF-002", 5)],
            ),
            (
                unknown_key.replacen("/**", " /**", 1),
                vec![w(1), e("GRK-WF-002", 5)],
            ),
            // Both.
            (
                format!(
                    "\n#!/usr/bin/env node\n{}",
                    unknown_key.replacen("/**", "/**  ", 1)
                ),
                vec![w(2), w(3), e("GRK-WF-002", 7)],
            ),
            // A key line without the " *" prefix is read as the key it
            // would be with it.
            (
                unknown_key.replacen(" * model:", "model:", 1),
                vec![w(5), e("GRK-WF-002", 5)],
            ),
            // A close that is not bare, after both --- lines.
            (
                unknown_key.replacen(" */", " * end */", 1),
                vec![w(7), e("GRK-WF-002", 5)],
            ),
            (
                unknown_key.replacen(" * ---\n */", " * --- */", 1),
                vec![w(6), e("GRK-WF-002", 5)],
            ),
            // No close at all: the finding sits where the comment breaks off.
            (
                unknown_key.replacen(" */\n", "", 1),
                vec![w(7), e("GRK-WF-002", 5)],
            ),
        ] {
            assert_eq!(found(PATH, &content), expected, "{content:?}");
        }

        // A missing required key and a later warning are reported too.
        let no_name = with(" * description: Survey a topic\n").replacen("/**", "/** survey", 1);
        assert_eq!(found(PATH, &no_name), vec![w(1), e("GRK-WF-003", 2)]);
        let repeated = with(&format!("{HEAD} * phase: Explore\n * phase: Explore\n"))
            .replacen("/**", " /**", 1);
        assert_eq!(
            found(PATH, &repeated),
            vec![w(1), ("GRK-WF-004".to_string(), Warning, 6)]
        );

        // Each shape problem is reported once.
        let valid = with(HEAD);
        let two_lines =
            valid
                .replacen(" * name:", "name:", 1)
                .replacen(" * description:", "description:", 1);
        assert_eq!(found(PATH, &two_lines), vec![w(3)]);
        let two_shebangs = format!("\n#!/usr/bin/env node\n#!/usr/bin/env node\n{valid}");
        assert_eq!(found(PATH, &two_shebangs), vec![w(2)]);

        // Where the two --- lines cannot be read the check stops, with no
        // second finding: a value that holds */ cuts the comment before the
        // closing ---, and a comment that ends on its first line has no keys.
        let cut = unknown_key.replacen("Survey a topic", "Survey */ a topic", 1);
        assert_eq!(found(PATH, &cut), vec![w(4)]);
        let one_line = "/** Survey a topic. */\nexport default async function survey() {}\n";
        assert_eq!(found(PATH, one_line), vec![w(1)]);
    }

    #[test]
    fn many_phase_lines_are_checked_in_linear_time() {
        // 200,000 distinct titles, about 4 MiB. Comparing each title with
        // every earlier one is 2 * 10^10 comparisons, which takes minutes;
        // a set takes well under a second.
        let mut front = String::from(HEAD);
        for index in 0..200_000 {
            front.push_str(&format!(" * phase: Step {index}\n"));
        }
        let content = with(&front);
        assert!(content.len() > 4 * 1024 * 1024);
        let start = Instant::now();
        let diagnostics = found(PATH, &content);
        let elapsed = start.elapsed();
        // One finding, for the 65th phase line (file line 69).
        assert_eq!(diagnostics, one("GRK-WF-004", Warning, 69));
        assert!(elapsed < Duration::from_secs(60), "took {elapsed:?}");

        // The same when every line repeats one title: one finding per
        // repeated line and one for the count.
        let mut front = String::from(HEAD);
        for _ in 0..20_000 {
            front.push_str(" * phase: Explore\n");
        }
        let start = Instant::now();
        let diagnostics = found(PATH, &with(&front));
        let elapsed = start.elapsed();
        assert_eq!(diagnostics.len(), 20_000);
        assert!(
            diagnostics
                .iter()
                .all(|(rule, level, _)| rule == "GRK-WF-004" && *level == Warning)
        );
        assert!(elapsed < Duration::from_secs(60), "took {elapsed:?}");
    }
}
