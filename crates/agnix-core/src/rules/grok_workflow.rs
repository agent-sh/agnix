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

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, DiagnosticLevel},
    rules::config_json::JsonCx,
};
use rust_i18n::t;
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

fn error(cx: &mut JsonCx<'_>, rule: &str, line: usize, message: &str, suggestion: &str) {
    if cx.enabled(rule) {
        cx.push_at(DiagnosticLevel::Error, rule, (line, 1), message, suggestion);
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
/// lines between them, or `None` after reporting why Grok does not load the
/// file.
fn front_matter<'a>(cx: &mut JsonCx<'_>, content: &'a str) -> Option<FrontMatter<'a>> {
    const RULE: &str = "GRK-WF-001";
    if content.starts_with('\u{FEFF}') {
        error(
            cx,
            RULE,
            1,
            t!("rules.grk_wf_001.bom").as_ref(),
            t!("rules.grk_wf_001.bom_suggestion").as_ref(),
        );
        return None;
    }
    let mut lines = content
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .enumerate()
        .map(|(index, line)| (index + 1, line));

    // Only blank lines and a first-line `#!` may come before `/**`.
    let opening = lines.find(|(number, line)| {
        !(line.trim().is_empty() || (*number == 1 && line.starts_with("#!")))
    });
    let Some((opening_line, opening)) = opening else {
        error(
            cx,
            RULE,
            1,
            t!("rules.grk_wf_001.no_front_matter").as_ref(),
            t!("rules.grk_wf_001.no_front_matter_suggestion").as_ref(),
        );
        return None;
    };
    if opening != "/**" {
        if opening.trim_start().starts_with("/**") {
            error(
                cx,
                RULE,
                opening_line,
                t!("rules.grk_wf_001.first_line").as_ref(),
                t!("rules.grk_wf_001.first_line_suggestion").as_ref(),
            );
        } else {
            error(
                cx,
                RULE,
                opening_line,
                t!("rules.grk_wf_001.no_front_matter").as_ref(),
                t!("rules.grk_wf_001.no_front_matter_suggestion").as_ref(),
            );
        }
        return None;
    }

    // The comment body, up to the bare ` */` line.
    let mut body = Vec::new();
    let mut closed = false;
    for (number, line) in lines {
        if line == " */" {
            closed = true;
            break;
        }
        if line.contains("*/") {
            error(
                cx,
                RULE,
                number,
                t!("rules.grk_wf_001.close").as_ref(),
                t!("rules.grk_wf_001.close_suggestion").as_ref(),
            );
            return None;
        }
        let Some(text) = line.strip_prefix(" *") else {
            error(
                cx,
                RULE,
                number,
                t!("rules.grk_wf_001.line_prefix").as_ref(),
                t!("rules.grk_wf_001.line_prefix_suggestion").as_ref(),
            );
            return None;
        };
        body.push((number, text.trim()));
    }
    if !closed {
        error(
            cx,
            RULE,
            opening_line,
            t!("rules.grk_wf_001.close").as_ref(),
            t!("rules.grk_wf_001.close_suggestion").as_ref(),
        );
        return None;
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
        error(
            cx,
            RULE,
            opening_line,
            t!("rules.grk_wf_001.delimiters").as_ref(),
            t!("rules.grk_wf_001.delimiters_suggestion").as_ref(),
        );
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
/// stops the file from loading".
fn keys(cx: &mut JsonCx<'_>, lines: &[(usize, &str)]) {
    const RULE: &str = "GRK-WF-002";
    for (line, text) in lines {
        if !text.is_empty() && !text.contains(':') {
            error(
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
/// file name, and the size limits.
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
            error(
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
/// title each time", and at most 64 phases.
fn phases(cx: &mut JsonCx<'_>, lines: &[(usize, &str)]) {
    const RULE: &str = "GRK-WF-004";
    let phases: Vec<Entry<'_>> = entries(lines)
        .into_iter()
        .filter(|entry| entry.key == "phase")
        .collect();
    let mut titles: Vec<&str> = Vec::new();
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
        if titles.contains(&title) {
            error(
                cx,
                RULE,
                phase.line,
                t!("rules.grk_wf_004.duplicate_title", title = title).as_ref(),
                t!("rules.grk_wf_004.duplicate_title_suggestion").as_ref(),
            );
        } else {
            titles.push(title);
        }
    }
    if phases.len() > MAX_PHASES {
        error(
            cx,
            RULE,
            phases[MAX_PHASES].line,
            t!("rules.grk_wf_004.too_many", count = phases.len()).as_ref(),
            t!("rules.grk_wf_004.too_many_suggestion").as_ref(),
        );
    }
}
