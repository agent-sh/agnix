//! Maps agnix-core diagnostics to LSP diagnostics.

use agnix_core::{Diagnostic, DiagnosticLevel, Fix, RuleMetadata};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::hash::{DefaultHasher, Hash, Hasher};
use tower_lsp::lsp_types::{
    CodeDescription, Diagnostic as LspDiagnostic, DiagnosticSeverity, NumberOrString, Position,
    Range, Url,
};

/// Structured payload for `diagnostic.data`, carrying fixes and metadata.
///
/// Serialized as `{ "fixes": [...], "metadata": {...} }`. The server adds
/// `"text_id"` for an open document, see [`set_text_id`].
/// When deserializing, the old format (a plain array of `Fix`) is also
/// accepted for backward compatibility.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagnosticData {
    /// Fixes available for this diagnostic.
    pub fixes: Vec<Fix>,
    /// Structured rule metadata (category, severity, tool).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<RuleMetadata>,
}

/// Serialize fixes and metadata to JSON for storage in `diagnostic.data`.
///
/// Returns `None` if there are no fixes and no metadata, to avoid cluttering
/// diagnostics.
fn serialize_diagnostic_data(diag: &Diagnostic) -> Option<JsonValue> {
    let has_fixes = !diag.fixes.is_empty();
    let has_metadata = diag.metadata.is_some();
    if !has_fixes && !has_metadata {
        return None;
    }
    let data = DiagnosticData {
        fixes: diag.fixes.clone(),
        metadata: diag.metadata.clone(),
    };
    serde_json::to_value(data).ok()
}

/// Deserialize fixes from `diagnostic.data`.
///
/// Handles both the new object format (`{ "fixes": [...] }`) and the legacy
/// plain-array format for backward compatibility.
///
/// Returns an empty vector if data is `None` or invalid.
pub fn deserialize_fixes(data: Option<&JsonValue>) -> Vec<Fix> {
    let Some(v) = data else {
        return Vec::new();
    };
    // New format: { "fixes": [...], "metadata": {...} }
    if let Ok(diag_data) = serde_json::from_value::<DiagnosticData>(v.clone()) {
        return diag_data.fixes;
    }
    // Legacy format: plain array of Fix
    serde_json::from_value::<Vec<Fix>>(v.clone()).unwrap_or_default()
}

/// Identifies the text that byte offsets belong to.
///
/// A string, because clients parse JSON numbers into doubles.
pub fn text_id(content: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Note in `data` of each diagnostic with fixes which text its offsets belong
/// to.
pub fn set_text_id(diagnostics: &mut [LspDiagnostic], content: &str) {
    let id = text_id(content);
    for diagnostic in diagnostics {
        if let Some(JsonValue::Object(data)) = &mut diagnostic.data {
            data.insert("text_id".to_string(), id.clone().into());
        }
    }
}

/// Whether the offsets in `data` belong to the text with this id. Data without
/// an id, from an older format, is taken as it is.
pub fn fits_text(data: Option<&JsonValue>, id: &str) -> bool {
    data.and_then(|data| data.get("text_id"))
        .is_none_or(|text| text == id)
}

/// Convert an agnix-core diagnostic to an LSP diagnostic.
///
/// The column is still counted in characters, as in core. That is right for
/// the project-level rules, which report whole lines. Use
/// [`to_lsp_diagnostics`] for the findings of a document.
///
/// Handles the mapping of:
/// - Severity levels (Error, Warning, Info)
/// - Line/column positions (1-indexed to 0-indexed)
/// - Rule codes
/// - Suggestions (appended to message)
/// - Fixes (serialized to diagnostic.data for code actions)
pub fn to_lsp_diagnostic(diag: &Diagnostic) -> LspDiagnostic {
    let severity = match diag.level {
        DiagnosticLevel::Error => DiagnosticSeverity::ERROR,
        DiagnosticLevel::Warning => DiagnosticSeverity::WARNING,
        DiagnosticLevel::Info => DiagnosticSeverity::INFORMATION,
    };

    let line = diag.line.saturating_sub(1) as u32;
    let column = diag.column.saturating_sub(1) as u32;
    let end_line = diag.effective_end_line().saturating_sub(1) as u32;
    let end_column = diag.effective_end_column().saturating_sub(1) as u32;

    let message = if let Some(ref suggestion) = diag.suggestion {
        format!(
            "{}\n\n{} {}",
            diag.message,
            t!("lsp.suggestion_label"),
            suggestion
        )
    } else {
        diag.message.clone()
    };

    let data = serialize_diagnostic_data(diag);

    let code_description = Url::parse(&format!(
        "https://agent-sh.github.io/agnix/docs/rules/generated/{}",
        diag.rule.to_lowercase()
    ))
    .ok()
    .map(|href| CodeDescription { href });

    LspDiagnostic {
        range: Range {
            start: Position {
                line,
                character: column,
            },
            end: Position {
                line: end_line,
                character: end_column,
            },
        },
        severity: Some(severity),
        code: Some(NumberOrString::String(diag.rule.clone())),
        code_description,
        source: Some("agnix".to_string()),
        message,
        related_information: None,
        tags: None,
        data,
    }
}

/// Convert the agnix-core diagnostics of a document to LSP diagnostics.
///
/// `text` is the text that was validated. Core counts columns in characters
/// and LSP in UTF-16 code units, so an emoji takes one column in core and two
/// here. Core does not count a byte order mark. A client that left it in the
/// text it sent does.
pub fn to_lsp_diagnostics(diagnostics: Vec<Diagnostic>, text: &str) -> Vec<LspDiagnostic> {
    let text = agnix_core::normalize_line_endings(text);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut converted: Vec<LspDiagnostic> = diagnostics.iter().map(to_lsp_diagnostic).collect();
    for diagnostic in &mut converted {
        for position in [&mut diagnostic.range.start, &mut diagnostic.range.end] {
            if let Some(line) = lines.get(position.line as usize) {
                let text = line.strip_prefix('\u{FEFF}').unwrap_or(line);
                let mark = u32::from(text.len() < line.len());
                position.character = mark + utf16_units(text, position.character);
            }
        }
    }
    converted
}

/// The UTF-16 code units in the first `characters` characters of `line`. A
/// column past the end of the line keeps its distance from the end.
fn utf16_units(line: &str, characters: u32) -> u32 {
    let mut chars = line.chars();
    (0..characters)
        .map(|_| chars.next().map_or(1, |c| c.len_utf16() as u32))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_diagnostic(
        level: DiagnosticLevel,
        message: &str,
        line: usize,
        column: usize,
        rule: &str,
        suggestion: Option<&str>,
    ) -> Diagnostic {
        Diagnostic {
            level,
            message: message.to_string(),
            file: PathBuf::from("test.md"),
            line,
            column,
            end_line: None,
            end_column: None,
            rule: rule.to_string(),
            suggestion: suggestion.map(String::from),
            fixes: vec![],
            assumption: None,
            metadata: None,
        }
    }

    fn make_diagnostic_with_fixes(
        level: DiagnosticLevel,
        message: &str,
        line: usize,
        column: usize,
        rule: &str,
        fixes: Vec<Fix>,
    ) -> Diagnostic {
        Diagnostic {
            level,
            message: message.to_string(),
            file: PathBuf::from("test.md"),
            line,
            column,
            end_line: None,
            end_column: None,
            rule: rule.to_string(),
            suggestion: None,
            fixes,
            assumption: None,
            metadata: None,
        }
    }

    fn make_fix(start: usize, end: usize, replacement: &str, description: &str, safe: bool) -> Fix {
        Fix {
            start_byte: start,
            end_byte: end,
            replacement: replacement.to_string(),
            description: description.to_string(),
            safe,
            confidence: None,
            group: None,
            depends_on: None,
        }
    }

    #[test]
    fn test_error_severity_mapping() {
        let diag = make_diagnostic(
            DiagnosticLevel::Error,
            "Error message",
            1,
            1,
            "AS-001",
            None,
        );
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.severity, Some(DiagnosticSeverity::ERROR));
    }

    #[test]
    fn test_warning_severity_mapping() {
        let diag = make_diagnostic(
            DiagnosticLevel::Warning,
            "Warning message",
            1,
            1,
            "AS-002",
            None,
        );
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.severity, Some(DiagnosticSeverity::WARNING));
    }

    #[test]
    fn test_info_severity_mapping() {
        let diag = make_diagnostic(DiagnosticLevel::Info, "Info message", 1, 1, "AS-003", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.severity, Some(DiagnosticSeverity::INFORMATION));
    }

    #[test]
    fn test_line_column_conversion() {
        // 1-indexed to 0-indexed
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 10, 5, "AS-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.range.start.line, 9);
        assert_eq!(lsp_diag.range.start.character, 4);
    }

    #[test]
    fn test_line_zero_saturates() {
        // Line 0 should saturate to 0, not underflow
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 0, 0, "AS-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.range.start.line, 0);
        assert_eq!(lsp_diag.range.start.character, 0);
    }

    #[test]
    fn test_rule_code() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 1, 1, "CC-SK-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(
            lsp_diag.code,
            Some(NumberOrString::String("CC-SK-001".to_string()))
        );
    }

    #[test]
    fn test_code_description_links_to_website() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 1, 1, "AS-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        let desc = lsp_diag
            .code_description
            .expect("code_description should be set");
        assert_eq!(
            desc.href.as_str(),
            "https://agent-sh.github.io/agnix/docs/rules/generated/as-001"
        );
    }

    #[test]
    fn test_code_description_lowercases_rule_id() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 1, 1, "CC-SK-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        let desc = lsp_diag
            .code_description
            .expect("code_description should be set");
        assert_eq!(
            desc.href.as_str(),
            "https://agent-sh.github.io/agnix/docs/rules/generated/cc-sk-001"
        );
    }

    #[test]
    fn test_source_is_agnix() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Test", 1, 1, "AS-001", None);
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.source, Some("agnix".to_string()));
    }

    #[test]
    fn test_message_without_suggestion() {
        let diag = make_diagnostic(
            DiagnosticLevel::Error,
            "Error message",
            1,
            1,
            "AS-001",
            None,
        );
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert_eq!(lsp_diag.message, "Error message");
    }

    #[test]
    fn test_message_with_suggestion() {
        let diag = make_diagnostic(
            DiagnosticLevel::Error,
            "Error message",
            1,
            1,
            "AS-001",
            Some("Try doing this instead"),
        );
        let lsp_diag = to_lsp_diagnostic(&diag);
        assert!(lsp_diag.message.contains("Error message"));
        assert!(
            lsp_diag
                .message
                .contains("Suggestion: Try doing this instead")
        );
    }

    #[test]
    fn test_to_lsp_diagnostics_empty() {
        let diagnostics: Vec<Diagnostic> = vec![];
        let lsp_diagnostics = to_lsp_diagnostics(diagnostics, "");
        assert!(lsp_diagnostics.is_empty());
    }

    #[test]
    fn test_to_lsp_diagnostics_counts_utf16_units() {
        // Characters 3 to 6 of the second line; the end is past the text.
        let diagnostic =
            make_diagnostic(DiagnosticLevel::Error, "Error", 2, 3, "AS-001", None).with_span(2, 6);
        for text in ["one\n\u{1F600} ab", "one\r\u{1F600} ab"] {
            let range = to_lsp_diagnostics(vec![diagnostic.clone()], text)[0].range;
            assert_eq!(range.start, Position::new(1, 3));
            assert_eq!(range.end, Position::new(1, 6));
        }
    }

    #[test]
    fn test_to_lsp_diagnostics_counts_a_byte_order_mark_the_client_sent() {
        let diagnostic = make_diagnostic(DiagnosticLevel::Error, "Error", 1, 3, "AS-001", None);
        for (text, character) in [("\u{1F600} ab", 3), ("\u{FEFF}\u{1F600} ab", 4)] {
            let range = to_lsp_diagnostics(vec![diagnostic.clone()], text)[0].range;
            assert_eq!(range.start, Position::new(0, character));
        }
    }

    #[test]
    fn test_to_lsp_diagnostics_multiple() {
        let diagnostics = vec![
            make_diagnostic(DiagnosticLevel::Error, "Error 1", 1, 1, "AS-001", None),
            make_diagnostic(DiagnosticLevel::Warning, "Warning 1", 2, 1, "AS-002", None),
            make_diagnostic(DiagnosticLevel::Info, "Info 1", 3, 1, "AS-003", None),
        ];
        let lsp_diagnostics = to_lsp_diagnostics(diagnostics, "");
        assert_eq!(lsp_diagnostics.len(), 3);
        assert_eq!(lsp_diagnostics[0].severity, Some(DiagnosticSeverity::ERROR));
        assert_eq!(
            lsp_diagnostics[1].severity,
            Some(DiagnosticSeverity::WARNING)
        );
        assert_eq!(
            lsp_diagnostics[2].severity,
            Some(DiagnosticSeverity::INFORMATION)
        );
    }

    #[test]
    fn test_diagnostic_with_fixes_has_data() {
        let fixes = vec![make_fix(0, 5, "hello", "Replace text", true)];
        let diag =
            make_diagnostic_with_fixes(DiagnosticLevel::Error, "Error", 1, 1, "AS-001", fixes);

        let lsp_diag = to_lsp_diagnostic(&diag);

        assert!(lsp_diag.data.is_some());
    }

    #[test]
    fn test_diagnostic_without_fixes_no_data() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Error", 1, 1, "AS-001", None);

        let lsp_diag = to_lsp_diagnostic(&diag);

        assert!(lsp_diag.data.is_none());
    }

    #[test]
    fn test_serialize_deserialize_fixes_roundtrip() {
        let fixes = vec![
            make_fix(0, 5, "hello", "Replace text", true),
            make_fix(10, 15, "world", "Another fix", false),
        ];

        let diag =
            make_diagnostic_with_fixes(DiagnosticLevel::Error, "Error", 1, 1, "AS-001", fixes);

        let serialized = serialize_diagnostic_data(&diag);
        assert!(serialized.is_some());

        let deserialized = deserialize_fixes(serialized.as_ref());
        assert_eq!(deserialized.len(), 2);
        assert_eq!(deserialized[0].start_byte, 0);
        assert_eq!(deserialized[0].end_byte, 5);
        assert_eq!(deserialized[0].replacement, "hello");
        assert_eq!(deserialized[0].description, "Replace text");
        assert!(deserialized[0].safe);
        assert_eq!(deserialized[1].start_byte, 10);
        assert!(!deserialized[1].safe);
    }

    #[test]
    fn test_deserialize_fixes_none() {
        let fixes = deserialize_fixes(None);
        assert!(fixes.is_empty());
    }

    #[test]
    fn test_deserialize_fixes_invalid_json() {
        let invalid = JsonValue::String("not an array".to_string());
        let fixes = deserialize_fixes(Some(&invalid));
        assert!(fixes.is_empty());
    }

    #[test]
    fn test_serialize_empty_diag_no_data() {
        let diag = make_diagnostic(DiagnosticLevel::Error, "Error", 1, 1, "AS-001", None);
        let serialized = serialize_diagnostic_data(&diag);
        assert!(serialized.is_none());
    }

    #[test]
    fn test_deserialize_fixes_legacy_array_format() {
        // Legacy format: plain array of Fix objects
        let fixes = vec![make_fix(0, 5, "hello", "Replace text", true)];
        let legacy_data = serde_json::to_value(&fixes).unwrap();
        let deserialized = deserialize_fixes(Some(&legacy_data));
        assert_eq!(deserialized.len(), 1);
        assert_eq!(deserialized[0].replacement, "hello");
    }

    #[test]
    fn test_deserialize_fixes_new_object_format() {
        // New format: { "fixes": [...], "metadata": {...} }
        let data = DiagnosticData {
            fixes: vec![make_fix(0, 5, "hello", "Replace text", true)],
            metadata: Some(RuleMetadata {
                category: "agent-skills".to_string(),
                severity: "HIGH".to_string(),
                applies_to_tool: None,
            }),
        };
        let serialized = serde_json::to_value(&data).unwrap();
        let deserialized = deserialize_fixes(Some(&serialized));
        assert_eq!(deserialized.len(), 1);
        assert_eq!(deserialized[0].replacement, "hello");
    }

    #[test]
    fn test_diagnostic_with_metadata_has_data() {
        use agnix_core::RuleMetadata;

        let mut diag = make_diagnostic(DiagnosticLevel::Error, "Error", 1, 1, "AS-001", None);
        diag.metadata = Some(RuleMetadata {
            category: "agent-skills".to_string(),
            severity: "HIGH".to_string(),
            applies_to_tool: None,
        });

        let lsp_diag = to_lsp_diagnostic(&diag);
        // Even with no fixes, metadata means data should be present
        assert!(lsp_diag.data.is_some());
    }

    #[test]
    fn test_diagnostic_with_fixes_and_metadata_preserves_both() {
        use agnix_core::RuleMetadata;

        let fixes = vec![make_fix(0, 5, "hello", "Replace text", true)];
        let metadata = RuleMetadata {
            category: "agent-skills".to_string(),
            severity: "HIGH".to_string(),
            applies_to_tool: Some("claude-code".to_string()),
        };

        let mut diag = make_diagnostic_with_fixes(
            DiagnosticLevel::Error,
            "Error",
            1,
            1,
            "AS-001",
            fixes.clone(),
        );
        diag.metadata = Some(metadata.clone());

        let lsp_diag = to_lsp_diagnostic(&diag);

        // Verify data is present
        assert!(lsp_diag.data.is_some());

        // Deserialize and verify both fixes and metadata are preserved
        let data: DiagnosticData = serde_json::from_value(lsp_diag.data.unwrap()).unwrap();
        assert_eq!(data.fixes.len(), 1);
        assert_eq!(data.fixes[0], fixes[0]);
        assert_eq!(data.metadata, Some(metadata));
    }
}
