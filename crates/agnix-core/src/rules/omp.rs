//! Oh My Pi (OMP) configuration contracts, qualified against
//! `can1357/oh-my-pi` v19.9.1.
//!
//! OMP is YAML-first: `config.yml`, `models.yml` and `keybindings.yml` are
//! parsed with `serde_yaml` and bridged to `serde_json::Value` for the
//! shared schema checks; `mcp.json` and plugin manifests are JSON.
//! Settings constraints are derived from the upstream `register({...})`
//! declarations (`packages/coding-agent/src/config/*`) and models
//! constraints from `models-config-schema-bundle.ts`; both live in
//! `schemas/omp-*.json` and are never fetched at runtime. YAML spans come
//! from `granit_parser` (`config_span::YamlSpans`) and JSON spans from
//! `schemas::kiro_json`, falling back to the file start.

use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, DiagnosticLevel},
    rules::{
        Validator, ValidatorMetadata,
        config_span::{Seg as SpanSeg, YamlSpans, json_entry_offset, json_offset, line_col},
        tool_contract::Schema,
    },
    schemas::kiro_json::{JsonDocument, parse_json_document},
};
use rust_i18n::t;
use serde_json::{Map, Value};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::LazyLock,
};

const RULES: &[&str] = &[
    "OMP-CFG-001",
    "OMP-CFG-002",
    "OMP-CFG-003",
    "OMP-CFG-004",
    "OMP-MDL-001",
    "OMP-MDL-002",
    "OMP-MDL-003",
    "OMP-KB-001",
    "OMP-KB-002",
    "OMP-KB-003",
    "OMP-MCP-001",
    "OMP-MCP-002",
    "OMP-PL-001",
    "OMP-PL-002",
];

pub struct OmpValidator;

impl Validator for OmpValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: RULES,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        let mut cx = YamlCx::new(path, content, config);
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        match filename {
            "config.yml" | "config.yaml" => {
                if let Some(value) = cx.yaml_object("OMP-CFG-001", "rules.omp_cfg_001") {
                    check_settings(&mut cx, &value);
                }
            }
            "models.yml" | "models.yaml" => {
                if let Some(value) = cx.yaml_object("OMP-MDL-001", "rules.omp_mdl_001") {
                    check_models(&mut cx, &value);
                }
            }
            "keybindings.yml" | "keybindings.yaml" => {
                if let Some(value) = cx.yaml_object("OMP-KB-002", "rules.omp_kb_002") {
                    check_keybindings(&mut cx, &value);
                }
            }
            "mcp.json" => {
                if let Some(value) = cx.json_value("OMP-MCP-001", "rules.omp_mcp_001") {
                    check_mcp(&mut cx, &value);
                }
            }
            "plugin.json" => {
                if let Some(value) = cx.json_value("OMP-PL-001", "rules.omp_pl_001") {
                    check_plugin_manifest(&mut cx, &value);
                }
            }
            "marketplace.json" => {
                if let Some(value) = cx.json_value("OMP-PL-002", "rules.omp_pl_002") {
                    check_marketplace(&mut cx, &value);
                }
            }
            _ => {}
        }
        cx.diagnostics
    }
}

/// Diagnostics for one OMP YAML or JSON file, anchored by AST spans.
pub(crate) struct YamlCx<'a> {
    pub path: &'a Path,
    content: &'a str,
    pub config: &'a PerFileLintConfig<'a>,
    pub diagnostics: Vec<Diagnostic>,
    yaml_spans: Option<YamlSpans<'a>>,
    json_doc: Option<JsonDocument>,
}

impl<'a> YamlCx<'a> {
    pub fn new(path: &'a Path, content: &'a str, config: &'a PerFileLintConfig<'a>) -> Self {
        Self {
            path,
            content,
            config,
            diagnostics: Vec::new(),
            yaml_spans: None,
            json_doc: None,
        }
    }

    pub fn enabled(&self, rule: &str) -> bool {
        self.config.is_rule_enabled(rule)
    }

    fn push_at(
        &mut self,
        level: DiagnosticLevel,
        rule: &str,
        line: usize,
        column: usize,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) {
        let path = self.path.to_path_buf();
        let diagnostic = match level {
            DiagnosticLevel::Error => Diagnostic::error(path, line, column, rule, message),
            DiagnosticLevel::Warning => Diagnostic::warning(path, line, column, rule, message),
            DiagnosticLevel::Info => Diagnostic::info(path, line, column, rule, message),
        };
        self.diagnostics
            .push(diagnostic.with_suggestion(suggestion));
    }

    fn pos_for_path(&self, path: &[Seg]) -> (usize, usize) {
        if path.is_empty() {
            return (1, 1);
        }
        let segs = as_span_segs(path);
        if let Some(doc) = &self.json_doc {
            return json_offset(&doc.root, &segs)
                .map_or((1, 1), |offset| line_col(self.content, offset));
        }
        if let Some(spans) = &self.yaml_spans {
            return spans.pos(&segs);
        }
        (1, 1)
    }

    fn pos_for_entry(&self, array_path: &[Seg], index: usize) -> (usize, usize) {
        let mut segs = as_span_segs(array_path);
        if let Some(doc) = &self.json_doc {
            return json_entry_offset(&doc.root, &segs, index)
                .map_or((1, 1), |offset| line_col(self.content, offset));
        }
        segs.push(SpanSeg::Index(index));
        if let Some(spans) = &self.yaml_spans {
            return spans.pos(&segs);
        }
        (1, 1)
    }

    /// Parse JSON, emitting `rule` with the parser's line/column on error.
    /// `prefix` selects the locale block (e.g. `rules.omp_mcp_001`) so
    /// plugin and marketplace parse errors name their own file kind.
    fn json_value(&mut self, rule: &str, prefix: &str) -> Option<Value> {
        // Blank a leading 3-byte UTF-8 BOM with three spaces so byte offsets
        // stay identical to `self.content` for `parse_json_document`.
        let normalized;
        let input = if let Some(rest) = self.content.strip_prefix('\u{feff}') {
            normalized = format!("   {rest}");
            normalized.as_str()
        } else {
            self.content
        };
        match serde_json::from_str(input) {
            Ok(value) => {
                self.json_doc = parse_json_document(input, false).ok();
                Some(value)
            }
            Err(error) => {
                if self.enabled(rule) {
                    let message_key = format!("{prefix}.parse_error");
                    let suggestion_key = format!("{prefix}.parse_suggestion");
                    self.push_at(
                        DiagnosticLevel::Error,
                        rule,
                        error.line().max(1),
                        error.column().max(1),
                        t!(message_key.as_str()).as_ref(),
                        t!(suggestion_key.as_str()).as_ref(),
                    );
                }
                None
            }
        }
    }

    fn push_at_key(
        &mut self,
        level: DiagnosticLevel,
        rule: &str,
        key: &str,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) {
        self.push_at_key_path(level, rule, &seg_keys(&[key]), 0, message, suggestion);
    }

    /// Anchor at the full key `path` so repeated leaf names under
    /// different parents or array entries point at the entry diagnosed.
    fn push_at_key_path(
        &mut self,
        level: DiagnosticLevel,
        rule: &str,
        path: &[Seg],
        _occurrence: usize,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) {
        let (line, column) = self.pos_for_path(path);
        self.push_at(level, rule, line, column, message, suggestion);
    }

    /// Anchor a missing-field diagnostic at entry `index` of the
    /// array at `array_path`.
    fn push_at_entry(
        &mut self,
        level: DiagnosticLevel,
        rule: &str,
        array_path: &[Seg],
        index: usize,
        message: impl Into<String>,
        suggestion: impl Into<String>,
    ) {
        let (line, column) = self.pos_for_entry(array_path, index);
        self.push_at(level, rule, line, column, message, suggestion);
    }

    /// Parse YAML to a JSON object. Emits `rule` on syntax errors or a
    /// non-object root; an empty document is an empty object. `prefix`
    /// selects the locale block so each file kind names its own surface.
    fn yaml_object(&mut self, rule: &str, prefix: &str) -> Option<Value> {
        let input = self
            .content
            .strip_prefix('\u{feff}')
            .unwrap_or(self.content);
        let parsed: Result<serde_yaml::Value, _> = serde_yaml::from_str(input);
        let value = match parsed {
            Ok(value) => {
                self.yaml_spans = YamlSpans::parse(self.content);
                yaml_to_json(value)
            }
            Err(error) => {
                if self.enabled(rule) {
                    let (line, column) = error
                        .location()
                        .map_or((1, 1), |loc| (loc.line().max(1), loc.column().max(1)));
                    let message_key = format!("{prefix}.parse_error");
                    let suggestion_key = format!("{prefix}.parse_suggestion");
                    self.push_at(
                        DiagnosticLevel::Error,
                        rule,
                        line,
                        column,
                        t!(message_key.as_str()).as_ref(),
                        t!(suggestion_key.as_str()).as_ref(),
                    );
                }
                return None;
            }
        };
        match value {
            Value::Null => Some(Value::Object(Map::new())),
            Value::Object(_) => Some(value),
            _ => {
                if self.enabled(rule) {
                    let message_key = format!("{prefix}.root_object");
                    let suggestion_key = format!("{prefix}.root_object_suggestion");
                    self.push_at(
                        DiagnosticLevel::Error,
                        rule,
                        1,
                        1,
                        t!(message_key.as_str()).as_ref(),
                        t!(suggestion_key.as_str()).as_ref(),
                    );
                }
                None
            }
        }
    }
}

/// One step in a key path used to anchor a diagnostic: a mapping key
/// or an array item index.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Seg {
    Key(String),
    Index(usize),
}

fn as_span_segs(path: &[Seg]) -> Vec<SpanSeg<'_>> {
    path.iter()
        .map(|seg| match seg {
            Seg::Key(key) => SpanSeg::Key(key.as_str()),
            Seg::Index(index) => SpanSeg::Index(*index),
        })
        .collect()
}

fn seg_keys(parts: &[&str]) -> Vec<Seg> {
    parts
        .iter()
        .map(|part| Seg::Key((*part).to_string()))
        .collect()
}

fn yaml_key_to_string(key: serde_yaml::Value) -> String {
    use serde_yaml::Value as Yaml;
    match key {
        Yaml::String(value) => value,
        Yaml::Bool(value) => value.to_string(),
        Yaml::Number(number) => number.to_string(),
        Yaml::Null => "null".to_string(),
        Yaml::Tagged(tagged) => yaml_key_to_string(tagged.value),
        other => serde_yaml::to_string(&other)
            .map(|text| text.trim().to_string())
            .unwrap_or_default(),
    }
}

fn yaml_to_json(value: serde_yaml::Value) -> Value {
    use serde_yaml::Value as Yaml;
    match value {
        Yaml::Null => Value::Null,
        Yaml::Bool(value) => Value::Bool(value),
        Yaml::Number(number) => {
            if let Some(value) = number.as_i64() {
                Value::Number(value.into())
            } else if let Some(value) = number.as_u64() {
                Value::Number(value.into())
            } else if let Some(value) = number.as_f64() {
                serde_json::Number::from_f64(value)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            } else {
                Value::Null
            }
        }
        Yaml::String(value) => Value::String(value),
        Yaml::Sequence(items) => Value::Array(items.into_iter().map(yaml_to_json).collect()),
        Yaml::Mapping(mapping) => {
            let mut object = Map::new();
            for (key, value) in mapping {
                object.insert(yaml_key_to_string(key), yaml_to_json(value));
            }
            Value::Object(object)
        }
        Yaml::Tagged(tagged) => yaml_to_json(tagged.value),
    }
}

struct SettingEntry {
    kind: String,
    enum_values: Option<Vec<String>>,
    credential: bool,
}

static SETTINGS: LazyLock<HashMap<String, SettingEntry>> = LazyLock::new(|| {
    let raw: Value = serde_json::from_str(include_str!("../schemas/omp-settings.json"))
        .expect("bundled omp-settings.json must be valid JSON");
    raw["settings"]
        .as_object()
        .expect("omp-settings.json must have a settings object")
        .iter()
        .map(|(id, entry)| {
            let enum_values = entry["enum"].as_array().map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            });
            (
                id.clone(),
                SettingEntry {
                    kind: entry["type"].as_str().unwrap_or("string").to_string(),
                    enum_values,
                    credential: entry["credential"].as_bool().unwrap_or(false),
                },
            )
        })
        .collect()
});

static RUNTIME_KEYS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let raw: Value = serde_json::from_str(include_str!("../schemas/omp-settings.json"))
        .expect("bundled omp-settings.json must be valid JSON");
    raw["runtime_keys"]
        .as_array()
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
});

static KEYBINDING_ACTIONS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let raw: Value = serde_json::from_str(include_str!("../schemas/omp-keybindings.json"))
        .expect("bundled omp-keybindings.json must be valid JSON");
    raw["actions"]
        .as_array()
        .expect("omp-keybindings.json must have an actions array")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
});

fn type_matches(kind: &str, value: &Value) -> bool {
    match kind {
        "string" | "enum" => value.is_string(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "array" => value.is_array(),
        "record" => value.is_object(),
        _ => true,
    }
}

fn is_command_config_value(value: &str) -> bool {
    value
        .strip_prefix('!')
        .is_some_and(|command| !command.trim().is_empty())
}

fn is_bare_env_var_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !(first.is_ascii_uppercase() || first == b'_') {
        return false;
    }
    if !bytes.all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') {
        return false;
    }
    if !value.bytes().any(|b| b.is_ascii_uppercase()) {
        return false;
    }
    // AWS access key IDs are 20 uppercase alphanumeric characters without underscores.
    !(value.len() == 20
        && !value.contains('_')
        && (value.starts_with("AKIA") || value.starts_with("ASIA")))
}

/// True when `value` uses one of the two reference forms resolved by
/// `resolveConfigValue` in `models.yml`: a `!command` helper or a bare
/// environment variable name (`ANTHROPIC_API_KEY`). OMP does not expand
/// `$VAR` or `${VAR}` in `models.yml`.
fn is_models_value_reference(value: &str) -> bool {
    is_command_config_value(value) || is_bare_env_var_name(value)
}

/// True when `value` uses the reference form supported by `setting_id` in
/// `config.yml`. OMP parses `config.yml` with plain `YAML.parse` (no `$VAR` or
/// `${VAR}` interpolation): `live.apiKey` resolves via `resolveConfigValue`
/// (`!command` or bare env var name), `mnemopi.embeddingApiKey` and
/// `mnemopi.llmApiKey` resolve bare env var names via `$envExact`, and other
/// credential settings read strings verbatim (relying on dedicated env vars
/// when omitted from `config.yml`).
fn is_settings_credential_reference(setting_id: &str, value: &str) -> bool {
    match setting_id {
        "live.apiKey" => is_models_value_reference(value),
        "mnemopi.embeddingApiKey" | "mnemopi.llmApiKey" => is_bare_env_var_name(value),
        _ => false,
    }
}

fn setting_value_is_literal_credential(setting_id: &str, value: &str) -> bool {
    (value.starts_with('$') || value.len() >= 8)
        && !is_settings_credential_reference(setting_id, value)
}

/// True when `value` contains at least one `${VAR}` or `${VAR:-default}`
/// placeholder expanded by OMP's MCP discovery (`expandEnvVars`).
fn has_braced_env_expansion(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'$' && bytes[i + 1] == b'{' {
            let rest = &value[i + 2..];
            if let Some(close) = rest.find('}') {
                let inner = &rest[..close];
                let name = inner.split_once(":-").map_or(inner, |(var, _)| var);
                let mut chars = name.bytes();
                if let Some(first) = chars.next()
                    && (first.is_ascii_alphabetic() || first == b'_')
                    && chars.all(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// In `mcp.json` `env` and `headers`, OMP supports both discovery-time
/// `${VAR}` / `${VAR:-default}` expansion and pre-connect `!command` / bare
/// environment-variable resolution. Unbraced `$VAR` and `env:` are not expanded.
fn is_mcp_env_or_header_reference(value: &str) -> bool {
    has_braced_env_expansion(value) || is_models_value_reference(value)
}

/// True when any string leaf under `node` is a literal credential for
/// `setting_id` in `config.yml`.
fn contains_literal_secret(setting_id: &str, node: &Value) -> bool {
    match node {
        Value::String(text) => setting_value_is_literal_credential(setting_id, text),
        Value::Object(object) => object
            .values()
            .any(|v| contains_literal_secret(setting_id, v)),
        Value::Array(items) => items.iter().any(|v| contains_literal_secret(setting_id, v)),
        _ => false,
    }
}

/// Split a key or header name into word tokens on separators and
/// camelCase boundaries, uppercased. `API_KEY` and `apiKey` both yield
/// `["API", "KEY"]`, while `MONKEY` stays a single token.
fn word_tokens(name: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for ch in name.chars() {
        if ch == '_' || ch == '-' || ch == ' ' || ch == '.' {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current).to_ascii_uppercase());
            }
            previous_lower = false;
            continue;
        }
        if ch.is_uppercase() && previous_lower && !current.is_empty() {
            tokens.push(std::mem::take(&mut current).to_ascii_uppercase());
        }
        previous_lower = ch.is_lowercase() || ch.is_ascii_digit();
        current.push(ch);
    }
    if !current.is_empty() {
        tokens.push(current.to_ascii_uppercase());
    }
    tokens
}

/// A header or env name is secret-shaped when one of its word tokens is a
/// credential word. Substring matches do not count: `MONKEY` and
/// `OAUTH_URL` are not secrets.
fn secret_shaped_name(name: &str, needles: &[&str]) -> bool {
    word_tokens(name)
        .iter()
        .any(|token| needles.iter().any(|needle| token == needle))
}

fn secret_header_shape(header: &str, value: &str) -> bool {
    value.starts_with("Bearer ")
        || value.starts_with("Basic ")
        || secret_shaped_name(
            header,
            &[
                "AUTHORIZATION",
                "COOKIE",
                "TOKEN",
                "SECRET",
                "KEY",
                "CREDENTIAL",
                "PASSWORD",
                "AUTH",
            ],
        )
}

/// True when a header value in `mcp.json` is secret-shaped and literal.
fn header_is_secret(header: &str, value: &str) -> bool {
    (value.starts_with('$') || value.len() >= 8)
        && !is_mcp_env_or_header_reference(value)
        && secret_header_shape(header, value)
}

/// True when a header value in `models.yml` is secret-shaped and not a
/// `!command` or bare environment-variable reference.
fn header_is_secret_in_models(header: &str, value: &str) -> bool {
    value.len() >= 8 && !is_models_value_reference(value) && secret_header_shape(header, value)
}

/// Walk a settings object, returning whether any leaf under `path` matched
/// a known setting (so an unknown container key is only flagged once).
fn check_settings_node(cx: &mut YamlCx<'_>, node: &Value, path: &[String]) -> bool {
    let Value::Object(object) = node else {
        return false;
    };
    let mut any_known = false;
    for (key, value) in object {
        let mut child_segments: Vec<String> = path.to_vec();
        child_segments.push(key.clone());
        let child = child_segments.join(".");
        let seg_path: Vec<Seg> = child_segments
            .iter()
            .map(|segment| Seg::Key(segment.clone()))
            .collect();
        if RUNTIME_KEYS.contains(&child) {
            any_known = true;
            continue;
        }
        if let Some(entry) = SETTINGS.get(&child) {
            any_known = true;
            if entry.kind == "record" || entry.kind == "array" {
                if !type_matches(&entry.kind, value) {
                    if cx.enabled("OMP-CFG-003") {
                        cx.push_at_key_path(
                            DiagnosticLevel::Warning,
                            "OMP-CFG-003",
                            &seg_path,
                            0,
                            t!(
                                "rules.omp_cfg_003.type_message",
                                key = child.as_str(),
                                expected = entry.kind.as_str()
                            )
                            .as_ref(),
                            t!("rules.omp_cfg_003.type_suggestion").as_ref(),
                        );
                    }
                }
                if entry.credential && contains_literal_secret(&child, value) {
                    if cx.enabled("OMP-CFG-004") {
                        cx.push_at_key_path(
                            DiagnosticLevel::Warning,
                            "OMP-CFG-004",
                            &seg_path,
                            0,
                            t!("rules.omp_cfg_004.credential_message", key = child.as_str())
                                .as_ref(),
                            t!("rules.omp_cfg_004.credential_suggestion").as_ref(),
                        );
                    }
                }
                continue;
            }
            // A scalar setting given an object value is a type error, not a
            // container: only recurse for non-scalar (record/array) kinds.
            if value.is_object()
                && !matches!(
                    entry.kind.as_str(),
                    "string" | "number" | "boolean" | "enum"
                )
            {
                // Container whose leaves are settings of their own.
                let found = check_settings_node(cx, value, &child_segments);
                any_known |= found;
                if !found && cx.enabled("OMP-CFG-002") {
                    cx.push_at_key_path(
                        DiagnosticLevel::Warning,
                        "OMP-CFG-002",
                        &seg_path,
                        0,
                        t!("rules.omp_cfg_002.unknown_message", key = child.as_str()).as_ref(),
                        t!("rules.omp_cfg_002.unknown_suggestion").as_ref(),
                    );
                }
                continue;
            }
            if !type_matches(&entry.kind, value) {
                if cx.enabled("OMP-CFG-003") {
                    cx.push_at_key_path(
                        DiagnosticLevel::Warning,
                        "OMP-CFG-003",
                        &seg_path,
                        0,
                        t!(
                            "rules.omp_cfg_003.type_message",
                            key = child.as_str(),
                            expected = entry.kind.as_str()
                        )
                        .as_ref(),
                        t!("rules.omp_cfg_003.type_suggestion").as_ref(),
                    );
                }
                continue;
            }
            if let (Some(allowed), Some(given)) = (&entry.enum_values, value.as_str()) {
                if !allowed.iter().any(|candidate| candidate == given) {
                    if cx.enabled("OMP-CFG-003") {
                        cx.push_at_key_path(
                            DiagnosticLevel::Warning,
                            "OMP-CFG-003",
                            &seg_path,
                            0,
                            t!(
                                "rules.omp_cfg_003.enum_message",
                                key = child.as_str(),
                                values = allowed.join(", ").as_str()
                            )
                            .as_ref(),
                            t!("rules.omp_cfg_003.enum_suggestion").as_ref(),
                        );
                    }
                    continue;
                }
            }
            if entry.credential {
                if let Some(given) = value.as_str() {
                    if setting_value_is_literal_credential(&child, given) {
                        if cx.enabled("OMP-CFG-004") {
                            cx.push_at_key_path(
                                DiagnosticLevel::Warning,
                                "OMP-CFG-004",
                                &seg_path,
                                0,
                                t!("rules.omp_cfg_004.credential_message", key = child.as_str())
                                    .as_ref(),
                                t!("rules.omp_cfg_004.credential_suggestion").as_ref(),
                            );
                        }
                    }
                }
            }
        } else if value.is_object()
            && SETTINGS
                .keys()
                .any(|known| known.starts_with(&format!("{child}.")))
        {
            // Container on the path to known settings (e.g. `auth`):
            // recurse without flagging the prefix itself.
            any_known |= check_settings_node(cx, value, &child_segments);
        } else if cx.enabled("OMP-CFG-002") {
            // Unknown key: flag once, whether scalar or container.
            // Descendants of an unknown key can never match a known
            // setting (settings are keyed by full dotted path), so
            // recursing only produces duplicate flags for one typo.
            cx.push_at_key_path(
                DiagnosticLevel::Warning,
                "OMP-CFG-002",
                &seg_path,
                0,
                t!("rules.omp_cfg_002.unknown_message", key = child.as_str()).as_ref(),
                t!("rules.omp_cfg_002.unknown_suggestion").as_ref(),
            );
        }
    }
    any_known
}

fn check_settings(cx: &mut YamlCx<'_>, value: &Value) {
    check_settings_node(cx, value, &[]);
}

fn check_models(cx: &mut YamlCx<'_>, value: &Value) {
    if cx.enabled("OMP-MDL-001") {
        for issue in Schema::OmpModels.issues(value) {
            let field = if issue.pointer.is_empty() {
                "/"
            } else {
                &issue.pointer
            };
            let path = pointer_segs(&issue.pointer);
            let path = if path.is_empty() {
                seg_keys(&["providers"])
            } else {
                path
            };
            cx.push_at_key_path(
                DiagnosticLevel::Error,
                "OMP-MDL-001",
                &path,
                0,
                t!(
                    "rules.omp_mdl_001.schema_message",
                    field = field,
                    keyword = issue.keyword.as_str()
                )
                .as_ref(),
                t!("rules.omp_mdl_001.schema_suggestion").as_ref(),
            );
        }
    }
    let Some(providers) = value.get("providers").and_then(Value::as_object) else {
        return;
    };
    for (provider_id, provider) in providers {
        if let Some(api_key) = provider.get("apiKey").and_then(Value::as_str) {
            if (api_key.starts_with('$')
                || (api_key.len() >= 8 && !is_models_value_reference(api_key)))
                && cx.enabled("OMP-MDL-002")
            {
                cx.push_at_key_path(
                    DiagnosticLevel::Warning,
                    "OMP-MDL-002",
                    &seg_keys(&["providers", provider_id, "apiKey"]),
                    0,
                    t!(
                        "rules.omp_mdl_002.literal_message",
                        provider = provider_id.as_str()
                    )
                    .as_ref(),
                    t!("rules.omp_mdl_002.literal_suggestion").as_ref(),
                );
            }
        }
        if cx.enabled("OMP-MDL-002") {
            flag_secret_headers(
                cx,
                provider_id,
                &seg_keys(&["providers", provider_id, "headers"]),
                provider.get("headers"),
            );
        }
        let Some(models) = provider.get("models").and_then(Value::as_array) else {
            continue;
        };
        let mut seen = HashSet::new();
        for (model_index, model) in models.iter().enumerate() {
            if cx.enabled("OMP-MDL-002") && model.get("headers").is_some() {
                let mut base = seg_keys(&["providers", provider_id, "models"]);
                base.push(Seg::Index(model_index));
                base.push(Seg::Key("headers".to_string()));
                flag_secret_headers(cx, provider_id, &base, model.get("headers"));
            }
            if let Some(id) = model.get("id").and_then(Value::as_str) {
                if !seen.insert(id.to_string()) && cx.enabled("OMP-MDL-003") {
                    let mut path = seg_keys(&["providers", provider_id, "models"]);
                    path.push(Seg::Index(model_index));
                    path.push(Seg::Key("id".to_string()));
                    cx.push_at_key_path(
                        DiagnosticLevel::Error,
                        "OMP-MDL-003",
                        &path,
                        0,
                        t!(
                            "rules.omp_mdl_003.duplicate_message",
                            provider = provider_id.as_str(),
                            id = id
                        )
                        .as_ref(),
                        t!("rules.omp_mdl_003.duplicate_suggestion").as_ref(),
                    );
                }
            }
        }
    }
}

/// Flag secret-shaped header values in a `headers` object, anchored
/// at `base` (the path to that `headers` object) plus the header name.
/// Non-secret headers (e.g. `Accept`) are not flagged.
fn flag_secret_headers(cx: &mut YamlCx<'_>, provider: &str, base: &[Seg], headers: Option<&Value>) {
    let Some(Value::Object(entries)) = headers else {
        return;
    };
    for (header, value) in entries {
        if let Some(text) = value.as_str() {
            if header_is_secret_in_models(header, text)
                || (text.starts_with('$') && secret_header_shape(header, text))
            {
                let mut path: Vec<Seg> = base.to_vec();
                path.push(Seg::Key(header.clone()));
                cx.push_at_key_path(
                    DiagnosticLevel::Warning,
                    "OMP-MDL-002",
                    &path,
                    0,
                    t!(
                        "rules.omp_mdl_002.header_message",
                        provider = provider,
                        header = header.as_str()
                    )
                    .as_ref(),
                    t!("rules.omp_mdl_002.header_suggestion").as_ref(),
                );
            }
        }
    }
}

/// Segments of a JSON Pointer: numeric segments become array
/// indices, others become keys with `~1`/`~0` unescaped.
fn pointer_segs(pointer: &str) -> Vec<Seg> {
    pointer
        .split('/')
        .skip(1)
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            if segment.chars().all(|c| c.is_ascii_digit()) {
                Seg::Index(segment.parse().unwrap_or(0))
            } else {
                Seg::Key(segment.replace("~1", "/").replace("~0", "~"))
            }
        })
        .collect()
}

const CHORD_MODIFIERS: &[&str] = &["ctrl", "alt", "shift", "super"];

const NAMED_KEYS: &[&str] = &[
    "enter",
    "escape",
    "esc",
    "return",
    "tab",
    "space",
    "backspace",
    "delete",
    "insert",
    "clear",
    "home",
    "end",
    "pageup",
    "pagedown",
    "up",
    "down",
    "left",
    "right",
];

fn valid_chord(chord: &str) -> bool {
    if chord.is_empty() {
        return false;
    }
    let mut modifiers = HashSet::new();
    let mut rest = chord;
    loop {
        let mut matched = None;
        for &modifier in CHORD_MODIFIERS {
            // Require a `+` and a remaining key after it so `ctrl+` fails while `ctrl++` peels `ctrl+` and leaves `+`.
            if rest.len() > modifier.len() + 1
                && rest.as_bytes()[modifier.len()] == b'+'
                && rest[..modifier.len()].eq_ignore_ascii_case(modifier)
            {
                matched = Some(modifier);
                break;
            }
        }
        let Some(modifier) = matched else {
            break;
        };
        if !modifiers.insert(modifier) {
            return false;
        }
        rest = &rest[modifier.len() + 1..];
    }
    let key = rest.to_ascii_lowercase();
    NAMED_KEYS.contains(&key.as_str())
        || (rest.len() == 1 && rest.chars().next().is_some_and(|c| c.is_ascii_graphic()))
        || (key.starts_with('f') && key[1..].parse::<u32>().is_ok_and(|n| (1..=12).contains(&n)))
}

fn check_keybindings(cx: &mut YamlCx<'_>, value: &Value) {
    let Value::Object(bindings) = value else {
        return;
    };
    for (action, binding) in bindings {
        if !KEYBINDING_ACTIONS.contains(action) && cx.enabled("OMP-KB-001") {
            cx.push_at_key(
                DiagnosticLevel::Warning,
                "OMP-KB-001",
                action,
                t!("rules.omp_kb_001.unknown_message", action = action.as_str()).as_ref(),
                t!("rules.omp_kb_001.unknown_suggestion").as_ref(),
            );
        }
        let chords: Vec<&str> = match binding {
            Value::String(chord) => vec![chord.as_str()],
            Value::Array(items) => {
                let mut chords = Vec::new();
                for item in items {
                    match item.as_str() {
                        Some(chord) => chords.push(chord),
                        None => {
                            if cx.enabled("OMP-KB-002") {
                                cx.push_at_key(
                                    DiagnosticLevel::Error,
                                    "OMP-KB-002",
                                    action,
                                    t!("rules.omp_kb_002.shape_message", action = action.as_str())
                                        .as_ref(),
                                    t!("rules.omp_kb_002.shape_suggestion").as_ref(),
                                );
                            }
                            chords.clear();
                            break;
                        }
                    }
                }
                chords
            }
            _ => {
                if cx.enabled("OMP-KB-002") {
                    cx.push_at_key(
                        DiagnosticLevel::Error,
                        "OMP-KB-002",
                        action,
                        t!("rules.omp_kb_002.shape_message", action = action.as_str()).as_ref(),
                        t!("rules.omp_kb_002.shape_suggestion").as_ref(),
                    );
                }
                Vec::new()
            }
        };
        for chord in chords {
            if !valid_chord(chord) && cx.enabled("OMP-KB-003") {
                cx.push_at_key(
                    DiagnosticLevel::Warning,
                    "OMP-KB-003",
                    action,
                    t!(
                        "rules.omp_kb_003.chord_message",
                        action = action.as_str(),
                        chord = chord
                    )
                    .as_ref(),
                    t!("rules.omp_kb_003.chord_suggestion").as_ref(),
                );
            }
        }
    }
}

const SECRET_KEYS: &[&str] = &[
    "apiKey",
    "api_key",
    "clientSecret",
    "client_secret",
    "token",
    "password",
    "secret",
];

fn check_mcp(cx: &mut YamlCx<'_>, value: &Value) {
    if cx.enabled("OMP-MCP-001") {
        for issue in Schema::OmpMcp.issues(value) {
            let field = if issue.pointer.is_empty() {
                "/"
            } else {
                &issue.pointer
            };
            let path = pointer_segs(&issue.pointer);
            let path = if path.is_empty() {
                seg_keys(&["mcpServers"])
            } else {
                path
            };
            cx.push_at_key_path(
                DiagnosticLevel::Error,
                "OMP-MCP-001",
                &path,
                0,
                t!(
                    "rules.omp_mcp_001.schema_message",
                    field = field,
                    keyword = issue.keyword.as_str()
                )
                .as_ref(),
                t!("rules.omp_mcp_001.schema_suggestion").as_ref(),
            );
        }
    }
    if !cx.enabled("OMP-MCP-002") {
        return;
    }
    // Scans carry the key path so repeated leaf names (e.g. `token` in
    // two servers) anchor at the entry actually diagnosed.
    fn scan(cx: &mut YamlCx<'_>, node: &Value, path: &[Seg]) {
        match node {
            Value::Object(object) => {
                for (key, value) in object {
                    // Named MCP credential fields (`auth.clientSecret`,
                    // `oauth.clientSecret`, etc.) only expand `${VAR}` /
                    // `${VAR:-default}` at discovery time, not `!command`
                    // or bare env var names.
                    if SECRET_KEYS
                        .iter()
                        .any(|secret_key| secret_key.eq_ignore_ascii_case(key))
                        && let Some(secret) = value.as_str()
                        && (secret.starts_with('$') || secret.len() >= 8)
                        && !has_braced_env_expansion(secret)
                    {
                        let mut entry_path: Vec<Seg> = path.to_vec();
                        entry_path.push(Seg::Key(key.clone()));
                        cx.push_at_key_path(
                            DiagnosticLevel::Warning,
                            "OMP-MCP-002",
                            &entry_path,
                            0,
                            t!("rules.omp_mcp_002.secret_message", key = key.as_str()).as_ref(),
                            t!("rules.omp_mcp_002.secret_suggestion").as_ref(),
                        );
                    }
                    // `env` and `headers` maps are handled by their own
                    // scans; descending here too would flag their entries
                    // twice.
                    if !key.eq_ignore_ascii_case("env") && !key.eq_ignore_ascii_case("headers") {
                        let mut child_path: Vec<Seg> = path.to_vec();
                        child_path.push(Seg::Key(key.clone()));
                        scan(cx, value, &child_path);
                    }
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    let mut child_path: Vec<Seg> = path.to_vec();
                    child_path.push(Seg::Index(index));
                    scan(cx, item, &child_path);
                }
            }
            _ => {}
        }
    }
    // `env` maps use arbitrary key names; secret-shaped keys there are
    // treated like named credential fields. Word-token matching avoids
    // flagging names such as `MONKEY` or `OAUTH_URL`.
    fn secret_env_key(key: &str) -> bool {
        secret_shaped_name(
            key,
            &["KEY", "TOKEN", "SECRET", "PASSWORD", "CREDENTIAL", "AUTH"],
        )
    }
    fn scan_env(cx: &mut YamlCx<'_>, node: &Value, path: &[Seg]) {
        match node {
            Value::Object(object) => {
                for (key, value) in object {
                    if key.eq_ignore_ascii_case("env")
                        && let Value::Object(entries) = value
                    {
                        for (name, entry) in entries {
                            if let Some(secret) = entry.as_str() {
                                if secret_env_key(name)
                                    && (secret.starts_with('$') || secret.len() >= 8)
                                    && !is_mcp_env_or_header_reference(secret)
                                {
                                    let mut entry_path: Vec<Seg> = path.to_vec();
                                    entry_path.push(Seg::Key(key.clone()));
                                    entry_path.push(Seg::Key(name.clone()));
                                    cx.push_at_key_path(
                                        DiagnosticLevel::Warning,
                                        "OMP-MCP-002",
                                        &entry_path,
                                        0,
                                        t!("rules.omp_mcp_002.secret_message", key = name.as_str())
                                            .as_ref(),
                                        t!("rules.omp_mcp_002.secret_suggestion").as_ref(),
                                    );
                                }
                            }
                        }
                    }
                    let mut child_path: Vec<Seg> = path.to_vec();
                    child_path.push(Seg::Key(key.clone()));
                    scan_env(cx, value, &child_path);
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    let mut child_path: Vec<Seg> = path.to_vec();
                    child_path.push(Seg::Index(index));
                    scan_env(cx, item, &child_path);
                }
            }
            _ => {}
        }
    }

    // Only secret-shaped headers are flagged: non-secret headers such as
    // `Accept: application/json` are schema-valid and common.
    fn scan_headers(cx: &mut YamlCx<'_>, node: &Value, path: &[Seg]) {
        match node {
            Value::Object(object) => {
                for (key, value) in object {
                    if key.eq_ignore_ascii_case("headers")
                        && let Value::Object(headers) = value
                    {
                        for (header, header_value) in headers {
                            if let Some(secret) = header_value.as_str() {
                                if header_is_secret(header, secret) {
                                    let mut entry_path: Vec<Seg> = path.to_vec();
                                    entry_path.push(Seg::Key(key.clone()));
                                    entry_path.push(Seg::Key(header.clone()));
                                    cx.push_at_key_path(
                                        DiagnosticLevel::Warning,
                                        "OMP-MCP-002",
                                        &entry_path,
                                        0,
                                        t!(
                                            "rules.omp_mcp_002.header_message",
                                            header = header.as_str()
                                        )
                                        .as_ref(),
                                        t!("rules.omp_mcp_002.header_suggestion").as_ref(),
                                    );
                                }
                            }
                        }
                    }
                    let mut child_path: Vec<Seg> = path.to_vec();
                    child_path.push(Seg::Key(key.clone()));
                    scan_headers(cx, value, &child_path);
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    let mut child_path: Vec<Seg> = path.to_vec();
                    child_path.push(Seg::Index(index));
                    scan_headers(cx, item, &child_path);
                }
            }
            _ => {}
        }
    }
    scan_env(cx, value, &[]);
    scan(cx, value, &[]);
    scan_headers(cx, value, &[]);
}

fn check_plugin_manifest(cx: &mut YamlCx<'_>, value: &Value) {
    if cx.enabled("OMP-PL-001")
        && value
            .get("name")
            .and_then(Value::as_str)
            .is_none_or(|name| name.is_empty())
    {
        // A missing root key has no line of its own; anchor at the
        // file start instead of at a same-named key elsewhere.
        cx.push_at(
            DiagnosticLevel::Error,
            "OMP-PL-001",
            1,
            1,
            t!("rules.omp_pl_001.missing_name").as_ref(),
            t!("rules.omp_pl_001.missing_name_suggestion").as_ref(),
        );
    }
}

fn non_empty_str(object: &Map<String, Value>, key: &str) -> bool {
    object
        .get(key)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty())
}

fn optional_str(object: &Map<String, Value>, key: &str) -> bool {
    object.get(key).is_none_or(Value::is_string)
}

fn valid_marketplace_source(source: &Value) -> bool {
    match source {
        Value::String(text) => !text.is_empty(),
        Value::Object(object) => match object.get("source").and_then(Value::as_str) {
            Some("github") => {
                non_empty_str(object, "repo")
                    && optional_str(object, "ref")
                    && optional_str(object, "sha")
            }
            Some("url") => {
                non_empty_str(object, "url")
                    && optional_str(object, "ref")
                    && optional_str(object, "sha")
            }
            Some("git-subdir") => {
                non_empty_str(object, "url")
                    && non_empty_str(object, "path")
                    && optional_str(object, "ref")
                    && optional_str(object, "sha")
            }
            Some("npm") => {
                non_empty_str(object, "package")
                    && optional_str(object, "version")
                    && optional_str(object, "registry")
            }
            _ => false,
        },
        _ => false,
    }
}

fn check_marketplace(cx: &mut YamlCx<'_>, value: &Value) {
    if !cx.enabled("OMP-PL-002") {
        return;
    }
    let missing_at_root = |cx: &mut YamlCx<'_>, message_key: &str| {
        cx.push_at(
            DiagnosticLevel::Error,
            "OMP-PL-002",
            1,
            1,
            t!(message_key).as_ref(),
            t!("rules.omp_pl_002.missing_suggestion").as_ref(),
        );
    };
    if value
        .get("name")
        .and_then(Value::as_str)
        .is_none_or(|name| name.is_empty())
    {
        missing_at_root(cx, "rules.omp_pl_002.missing_name");
    }
    match value.get("owner") {
        Some(owner) => {
            if owner
                .get("name")
                .and_then(Value::as_str)
                .is_none_or(|name| name.is_empty())
            {
                cx.push_at_key_path(
                    DiagnosticLevel::Error,
                    "OMP-PL-002",
                    &seg_keys(&["owner"]),
                    0,
                    t!("rules.omp_pl_002.missing_owner").as_ref(),
                    t!("rules.omp_pl_002.missing_suggestion").as_ref(),
                );
            }
        }
        None => missing_at_root(cx, "rules.omp_pl_002.missing_owner"),
    }
    match value.get("plugins") {
        Some(Value::Array(entries)) => {
            for (index, entry) in entries.iter().enumerate() {
                if entry
                    .get("name")
                    .and_then(Value::as_str)
                    .is_none_or(|name| name.is_empty())
                {
                    cx.push_at_entry(
                        DiagnosticLevel::Error,
                        "OMP-PL-002",
                        &seg_keys(&["plugins"]),
                        index,
                        t!("rules.omp_pl_002.missing_entry_name").as_ref(),
                        t!("rules.omp_pl_002.missing_suggestion").as_ref(),
                    );
                }
                match entry.get("source") {
                    Some(source) if valid_marketplace_source(source) => {}
                    Some(_) => {
                        let path = vec![
                            Seg::Key("plugins".to_string()),
                            Seg::Index(index),
                            Seg::Key("source".to_string()),
                        ];
                        cx.push_at_key_path(
                            DiagnosticLevel::Error,
                            "OMP-PL-002",
                            &path,
                            0,
                            t!("rules.omp_pl_002.missing_entry_source").as_ref(),
                            t!("rules.omp_pl_002.missing_suggestion").as_ref(),
                        );
                    }
                    None => {
                        cx.push_at_entry(
                            DiagnosticLevel::Error,
                            "OMP-PL-002",
                            &seg_keys(&["plugins"]),
                            index,
                            t!("rules.omp_pl_002.missing_entry_source").as_ref(),
                            t!("rules.omp_pl_002.missing_suggestion").as_ref(),
                        );
                    }
                }
            }
        }
        _ => cx.push_at_key_path(
            DiagnosticLevel::Error,
            "OMP-PL-002",
            &seg_keys(&["plugins"]),
            0,
            t!("rules.omp_pl_002.missing_plugins").as_ref(),
            t!("rules.omp_pl_002.missing_suggestion").as_ref(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chord_validation_accepts_documented_forms() {
        for chord in [
            "Ctrl+P",
            "Alt+Shift+P",
            "Shift+Ctrl+P",
            "Esc",
            "Return",
            "Clear",
            "Ctrl+Clear",
            "?",
            "+",
            "Ctrl++",
            "Shift+Alt++",
            "F5",
            "ctrl+shift+z",
            "super+a",
            "Enter",
        ] {
            assert!(valid_chord(chord), "{chord}");
        }
        for chord in [
            "",
            " ",
            "Ctrl+",
            "Ctrl++a",
            "Meta+X+Y",
            "Cmd+P",
            "Option+P",
            "Control+P",
            "F13",
            "Ctrl+Ctrl+P",
            "Hyper+P",
        ] {
            assert!(!valid_chord(chord), "{chord}");
        }
    }

    #[test]
    fn yaml_to_json_converts_scalars_and_nested_maps() {
        let value: serde_yaml::Value =
            serde_yaml::from_str("a: 1\nb: true\nc:\n  d: hello\ne: [1, 2.5]\n").unwrap();
        let converted = yaml_to_json(value);
        assert_eq!(converted["a"], Value::from(1));
        assert_eq!(converted["b"], Value::Bool(true));
        assert_eq!(converted["c"]["d"], Value::from("hello"));
        assert_eq!(converted["e"][1], Value::from(2.5));
    }

    #[test]
    fn yaml_to_json_converts_null_large_numbers_and_tags() {
        let value: serde_yaml::Value =
            serde_yaml::from_str("a: ~\nb: 18446744073709551615\nc: .inf\nd: !!str 42\n").unwrap();
        let converted = yaml_to_json(value);
        assert_eq!(converted["a"], Value::Null);
        assert_eq!(converted["b"], Value::from(u64::MAX));
        // Non-finite floats have no JSON representation.
        assert_eq!(converted["c"], Value::Null);
        assert_eq!(converted["d"], Value::from("42"));
    }

    #[test]
    fn yaml_to_json_unwraps_custom_tags() {
        let value: serde_yaml::Value = serde_yaml::from_str("a: !mytag hello\n").unwrap();
        assert_eq!(yaml_to_json(value)["a"], Value::from("hello"));
    }

    #[test]
    fn metadata_reports_omp_name_and_rules() {
        let metadata = OmpValidator.metadata();
        assert_eq!(metadata.name, "OmpValidator");
        assert!(metadata.rule_ids.contains(&"OMP-CFG-001"));
        assert_eq!(metadata.rule_ids.len(), 14);
    }

    #[test]
    fn type_matches_covers_all_kinds() {
        assert!(type_matches("number", &Value::from(3)));
        assert!(!type_matches("number", &Value::from("3")));
        assert!(type_matches("array", &Value::Array(vec![])));
        assert!(!type_matches("array", &Value::from("one")));
        assert!(type_matches("boolean", &Value::Bool(true)));
        assert!(type_matches("record", &Value::Object(Map::new())));
        // Unknown kinds are accepted rather than rejected.
        assert!(type_matches("mystery", &Value::Null));
    }

    #[test]
    fn word_tokens_split_camel_case_boundaries() {
        assert_eq!(word_tokens("apiKey"), vec!["API", "KEY"]);
        assert_eq!(word_tokens("MONKEY"), vec!["MONKEY"]);
        assert_eq!(word_tokens("client_secret"), vec!["CLIENT", "SECRET"]);
    }

    #[test]
    fn contains_literal_secret_recurses_into_arrays() {
        let value = serde_json::json!([["nested-secret-value"]]);
        assert!(contains_literal_secret("images.urls.credentials", &value));
        assert!(!contains_literal_secret(
            "images.urls.credentials",
            &Value::from(42)
        ));
        assert!(!contains_literal_secret(
            "images.urls.credentials",
            &Value::from("short")
        ));
    }

    #[test]
    fn check_settings_node_rejects_non_object() {
        let config = crate::config::LintConfig::default();
        let per_file = config.for_path(Path::new(".omp/config.yml"));
        let mut cx = YamlCx::new(Path::new(".omp/config.yml"), "", &per_file);
        assert!(!check_settings_node(&mut cx, &Value::from(42), &[]));
        assert!(cx.diagnostics.is_empty());
    }

    #[test]
    fn push_at_records_info_level() {
        let config = crate::config::LintConfig::default();
        let per_file = config.for_path(Path::new(".omp/config.yml"));
        let mut cx = YamlCx::new(Path::new(".omp/config.yml"), "", &per_file);
        cx.push_at(
            DiagnosticLevel::Info,
            "OMP-CFG-001",
            1,
            1,
            "message",
            "suggestion",
        );
        assert_eq!(cx.diagnostics.len(), 1);
        assert_eq!(cx.diagnostics[0].level, DiagnosticLevel::Info);
    }
}
