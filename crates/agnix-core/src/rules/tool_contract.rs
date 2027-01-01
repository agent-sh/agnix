//! Offline checks against pinned vendor configuration contracts.
//!
//! Only bundled schemas are compiled. Network and file reference resolution
//! are disabled in the jsonschema dependency. User `$schema` values are editor
//! hints. Recognized IDs can identify a bundled format, but user schemas are
//! never compiled or fetched and never initiate I/O.

use crate::{
    diagnostics::DiagnosticLevel,
    rules::config_json::JsonCx,
    schemas::kiro_json::{JsonNode, JsonValue, parse_json_document},
};
use rust_i18n::t;
use serde_json::Value;
use std::sync::LazyLock;

#[derive(Clone, Copy)]
pub(crate) enum Schema {
    PiSettings,
    PiModels,
    PiKeybindings,
    PiTheme,
    AntigravitySettings,
    AntigravityPlugin,
    GrokConfig,
    GrokAgent,
    GrokPlugin,
    GrokPersona,
    GrokRole,
    GrokSandbox,
    GrokMarketplace,
    GrokLsp,
    /// OMP `models.yml`, derived from the ArkType bundle in
    /// `models-config-schema-bundle.ts` (v19.9.1).
    OmpModels,
    /// OMP `mcp.json`, vendored verbatim from `mcp-schema.json` (v19.9.1).
    OmpMcp,
}

impl Schema {
    pub fn source(self) -> &'static str {
        match self {
            Self::PiSettings => include_str!("../schemas/vendor/pi-settings.json"),
            Self::PiModels => include_str!("../schemas/vendor/pi-models.json"),
            Self::PiKeybindings => include_str!("../schemas/vendor/pi-keybindings.json"),
            Self::PiTheme => include_str!("../schemas/vendor/pi-theme.json"),
            Self::AntigravitySettings => {
                include_str!("../schemas/vendor/antigravity-settings.json")
            }
            Self::AntigravityPlugin => include_str!("../schemas/vendor/antigravity-plugin.json"),
            Self::GrokConfig
            | Self::GrokAgent
            | Self::GrokPlugin
            | Self::GrokPersona
            | Self::GrokRole
            | Self::GrokSandbox
            | Self::GrokMarketplace
            | Self::GrokLsp => include_str!("../schemas/grok_contract.json"),
            Self::OmpModels => include_str!("../schemas/omp-models.json"),
            Self::OmpMcp => include_str!("../schemas/vendor/omp-mcp-schema.json"),
        }
    }

    fn validator(self) -> &'static jsonschema::Validator {
        static SCHEMAS: LazyLock<[jsonschema::Validator; 16]> = LazyLock::new(|| {
            [
                Schema::PiSettings,
                Schema::PiModels,
                Schema::PiKeybindings,
                Schema::PiTheme,
                Schema::AntigravitySettings,
                Schema::AntigravityPlugin,
                Schema::GrokConfig,
                Schema::GrokAgent,
                Schema::GrokPlugin,
                Schema::GrokPersona,
                Schema::GrokRole,
                Schema::GrokSandbox,
                Schema::GrokMarketplace,
                Schema::GrokLsp,
                Schema::OmpModels,
                Schema::OmpMcp,
            ]
            .map(|schema| {
                let mut value: Value = serde_json::from_str(schema.source())
                    .expect("bundled tool schema must be valid JSON");
                let fragment = match schema {
                    Schema::GrokConfig => Some("config"),
                    Schema::GrokAgent => Some("agent"),
                    Schema::GrokPlugin => Some("plugin"),
                    Schema::GrokPersona => Some("persona"),
                    Schema::GrokRole => Some("role"),
                    Schema::GrokSandbox => Some("sandbox"),
                    Schema::GrokMarketplace => Some("marketplace"),
                    Schema::GrokLsp => Some("lsp"),
                    _ => None,
                };
                if let Some(fragment) = fragment {
                    value["$ref"] = Value::String(format!("#/$defs/{fragment}"));
                }
                jsonschema::validator_for(&value)
                    .expect("bundled tool schema must compile without external references")
            })
        });
        &SCHEMAS[self as usize]
    }

    pub fn issues(self, value: &Value) -> Vec<SchemaIssue> {
        // These clients ignore editor metadata. In particular, a custom
        // `$schema` URL is not a runtime configuration error.
        let mut instance = value.clone();
        if !matches!(self, Self::GrokLsp) {
            if let Some(object) = instance.as_object_mut() {
                object.remove("$schema");
            }
        }
        let issue = |error: &jsonschema::ValidationError<'_>| SchemaIssue {
            pointer: error.instance_path().to_string(),
            keyword: error.kind().keyword().to_string(),
        };
        let mut issues = Vec::new();
        for error in self.validator().iter_errors(&instance) {
            match self.selected_form(&error) {
                Some(form) => issues.extend(form.iter().map(issue)),
                None => issues.push(issue(&error)),
            }
        }
        issues
    }

    /// The errors of the one form a Pi `models` entry selects with its `type`
    /// (omitted: chat), in the order of the published `anyOf`. Pi reports the
    /// same form instead of all three.
    fn selected_form<'e>(
        self,
        error: &'e jsonschema::ValidationError<'_>,
    ) -> Option<&'e [jsonschema::ValidationError<'static>]> {
        let jsonschema::error::ValidationErrorKind::AnyOf { context } = error.kind() else {
            return None;
        };
        let pointer = error.instance_path().to_string();
        let parts: Vec<&str> = pointer.split('/').collect();
        if !matches!(self, Self::PiModels)
            || !matches!(parts.as_slice(), ["", "providers", _, "models", _])
        {
            return None;
        }
        let form = match error.instance().get("type").and_then(Value::as_str) {
            Some("image") => 1,
            Some("classifier") => 2,
            _ => 0,
        };
        context.get(form).map(Vec::as_slice)
    }
}

pub(crate) struct SchemaIssue {
    pub pointer: String,
    pub keyword: String,
}

/// Read strict JSON with an optional UTF-8 BOM. Blanking its three bytes
/// preserves every source offset while the diagnostic counts the BOM as one
/// Unicode character. JSONC is enabled only for client formats that accept it.
pub(crate) fn json_document(
    cx: &mut JsonCx<'_>,
    content: &str,
    rule: &str,
    allow_jsonc: bool,
) -> Option<(JsonNode, Value)> {
    let normalized;
    let input = if let Some(rest) = content.strip_prefix('\u{feff}') {
        normalized = format!("   {rest}");
        normalized.as_str()
    } else {
        content
    };
    let document = match parse_json_document(input, allow_jsonc) {
        Ok(document) => document,
        Err(error) => {
            if cx.enabled(rule) {
                let key = rule.to_ascii_lowercase().replace('-', "_");
                let message_key = format!("rules.{key}.parse_error");
                let suggestion_key = format!("rules.{key}.parse_suggestion");
                cx.push_at(
                    DiagnosticLevel::Error,
                    rule,
                    (error.line, error.column),
                    t!(&message_key).as_ref(),
                    t!(&suggestion_key).as_ref(),
                );
            }
            return None;
        }
    };
    let value = node_value(&document.root);
    if !value.is_object() {
        if cx.enabled(rule) {
            let key = rule.to_ascii_lowercase().replace('-', "_");
            let message_key = format!("rules.{key}.root_object");
            let suggestion_key = format!("rules.{key}.root_object_suggestion");
            cx.push(
                DiagnosticLevel::Error,
                rule,
                (document.root.start, document.root.end),
                t!(&message_key).as_ref(),
                t!(&suggestion_key).as_ref(),
            );
        }
        return None;
    }
    Some((document.root, value))
}

fn node_value(node: &JsonNode) -> Value {
    match &node.value {
        JsonValue::Null => Value::Null,
        JsonValue::Bool(value) => Value::Bool(*value),
        JsonValue::Number(value) => Value::Number(value.clone()),
        JsonValue::String(value) => Value::String(value.clone()),
        JsonValue::Array(items) => Value::Array(items.iter().map(node_value).collect()),
        JsonValue::Object(members) => Value::Object(
            members
                .iter()
                .map(|member| (member.key.clone(), node_value(&member.value)))
                .collect(),
        ),
    }
}

/// Resolve a schema error's JSON Pointer into an original source span.
/// A missing child is reported on its nearest existing parent.
pub(crate) fn pointer_span(root: &JsonNode, pointer: &str) -> (usize, usize) {
    let mut node = root;
    for part in pointer
        .strip_prefix('/')
        .into_iter()
        .flat_map(|s| s.split('/'))
    {
        let decoded = part.replace("~1", "/").replace("~0", "~");
        let next = match &node.value {
            JsonValue::Object(_) => node.value.get(&decoded).map(|member| &member.value),
            JsonValue::Array(items) => decoded.parse::<usize>().ok().and_then(|i| items.get(i)),
            _ => None,
        };
        match next {
            Some(next) => node = next,
            None => break,
        }
    }
    (node.start, node.end)
}

pub(crate) fn check_schema(
    cx: &mut JsonCx<'_>,
    root: &JsonNode,
    value: &Value,
    schema: Schema,
    rule: &str,
) {
    if !cx.enabled(rule) {
        return;
    }
    let key = rule.to_ascii_lowercase().replace('-', "_");
    let message_key = format!("rules.{key}.schema_message");
    let suggestion_key = format!("rules.{key}.schema_suggestion");
    for issue in schema.issues(value) {
        let field = if issue.pointer.is_empty() {
            "/"
        } else {
            &issue.pointer
        };
        cx.push(
            DiagnosticLevel::Error,
            rule,
            pointer_span(root, &issue.pointer),
            t!(
                &message_key,
                field = field,
                keyword = issue.keyword.as_str()
            ),
            t!(&suggestion_key).as_ref(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_schemas_compile_offline_and_apply_nested_constraints() {
        for schema in [
            Schema::PiSettings,
            Schema::PiModels,
            Schema::PiKeybindings,
            Schema::PiTheme,
            Schema::AntigravitySettings,
            Schema::AntigravityPlugin,
        ] {
            let _ = schema.validator();
        }
        assert!(
            Schema::PiSettings
                .issues(&serde_json::json!({"compaction":{"reserveTokens":-1}}))
                .len()
                > 0
        );
        assert!(
            Schema::PiSettings
                .issues(&serde_json::json!({"defaultThinkingLevel":"max","futureSetting":true}))
                .is_empty()
        );
        assert!(
            Schema::AntigravitySettings
                .issues(
                    &serde_json::json!({"agentMode":"auto","historySize":-1,"futureSetting":true})
                )
                .is_empty()
        );
    }

    #[test]
    fn bundled_constraints_keep_names_that_look_like_annotations() {
        // The published Antigravity settings schema has a `title` setting and
        // a `$defs/title` entry. `title` is also an annotation keyword, and
        // the 2026-11-22 refresh dropped the setting with the annotations. A
        // key of `properties` or `$defs` is a name, so it stays, and no
        // bundle may point at an entry that is gone.
        fn refs<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
            match value {
                Value::Object(map) => {
                    for (key, entry) in map {
                        match entry.as_str() {
                            Some(target) if key == "$ref" => found.push(target),
                            _ => refs(entry, found),
                        }
                    }
                }
                Value::Array(items) => items.iter().for_each(|item| refs(item, found)),
                _ => {}
            }
        }
        for schema in [
            Schema::PiSettings,
            Schema::PiModels,
            Schema::PiKeybindings,
            Schema::PiTheme,
            Schema::AntigravitySettings,
            Schema::AntigravityPlugin,
        ] {
            let bundle: Value = serde_json::from_str(schema.source()).unwrap();
            let mut targets = Vec::new();
            refs(&bundle, &mut targets);
            for target in targets {
                let pointer = target.strip_prefix('#');
                assert!(
                    pointer.is_some_and(|pointer| bundle.pointer(pointer).is_some()),
                    "{target} does not resolve inside its bundle"
                );
            }
        }
        let settings: Value = serde_json::from_str(Schema::AntigravitySettings.source()).unwrap();
        for pointer in ["/properties/title/anyOf", "/$defs/title/properties/command"] {
            assert!(settings.pointer(pointer).is_some(), "{pointer}");
        }
        assert!(
            Schema::AntigravitySettings
                .issues(&serde_json::json!({"title":{"type":"command","command":"./title.sh"}}))
                .is_empty()
        );
        assert!(
            Schema::AntigravitySettings
                .issues(&serde_json::json!({"title":{"type":"script"}}))
                .iter()
                .any(|issue| issue.pointer == "/title")
        );
    }

    #[test]
    fn error_details_never_include_secret_instance_values() {
        let secret = "sk-example-credential-that-must-not-appear";
        let issues = Schema::PiSettings.issues(&serde_json::json!({"defaultThinkingLevel":secret}));
        assert!(!issues.is_empty());
        assert!(
            issues
                .iter()
                .all(|issue| !issue.pointer.contains(secret) && !issue.keyword.contains(secret))
        );
    }
}
