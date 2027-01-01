//! WebAssembly bindings for agnix validation engine.
//!
//! Provides browser-compatible validation of agent configuration files
//! without filesystem dependencies. Used by the web playground.

use agnix_core::{
    Diagnostic, DiagnosticLevel, FileType, LintConfig, ValidatorRegistry, detect_file_type,
    validate_content,
};
use serde::Serialize;
use std::path::Path;
use std::sync::LazyLock;
use wasm_bindgen::prelude::*;

/// Cached validator registry (created once, reused across all validate() calls).
static REGISTRY: LazyLock<ValidatorRegistry> = LazyLock::new(ValidatorRegistry::with_defaults);

/// Initialize panic hook for better error messages in the browser console.
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

#[derive(Serialize)]
struct WasmFix {
    start_byte: usize,
    end_byte: usize,
    replacement: String,
    description: String,
    safe: bool,
}

#[derive(Serialize)]
struct WasmDiagnostic {
    level: &'static str,
    rule: String,
    message: String,
    line: usize,
    column: usize,
    end_line: Option<usize>,
    end_column: Option<usize>,
    suggestion: Option<String>,
    assumption: Option<String>,
    fixes: Vec<WasmFix>,
}

impl WasmDiagnostic {
    fn from_diagnostic(d: Diagnostic) -> Self {
        Self {
            level: match d.level {
                DiagnosticLevel::Error => "error",
                DiagnosticLevel::Warning => "warning",
                DiagnosticLevel::Info => "info",
            },
            rule: d.rule,
            message: d.message,
            line: d.line,
            column: d.column,
            end_line: d.end_line,
            end_column: d.end_column,
            suggestion: d.suggestion,
            assumption: d.assumption,
            fixes: d
                .fixes
                .into_iter()
                .map(|f| WasmFix {
                    start_byte: f.start_byte,
                    end_byte: f.end_byte,
                    replacement: f.replacement,
                    description: f.description,
                    safe: f.safe,
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct ValidationResponse {
    diagnostics: Vec<WasmDiagnostic>,
    file_type: String,
}

/// Validate agent configuration content.
///
/// # Arguments
/// * `filename` - Filename for file type detection (e.g. "CLAUDE.md")
/// * `content` - File content to validate
/// * `tool` - Optional tool name filter (e.g. "claude-code", "cursor")
///
/// # Returns
/// JSON object with `diagnostics` array and `file_type` string.
/// Returns early with empty diagnostics if content exceeds 1 MiB.
#[wasm_bindgen]
pub fn validate(filename: &str, content: &str, tool: Option<String>) -> JsValue {
    let path = Path::new(filename);
    let detected_type = detect_file_type(path);

    // Reject oversized content to prevent memory exhaustion (1 MiB limit,
    // matching agnix-core's safe_read_file limit).
    if content.len() > 1_048_576 {
        let response = ValidationResponse {
            diagnostics: vec![],
            file_type: detected_type.to_string(),
        };
        return serde_wasm_bindgen::to_value(&response).unwrap_or(JsValue::NULL);
    }

    let mut builder = LintConfig::builder();
    if let Some(ref tool_name) = tool {
        builder.tools(vec![tool_name.clone()]);
    }
    // Use `build_lenient()` to skip semantic validation (unknown tool names)
    // while still enforcing security-critical checks (glob syntax, path
    // traversal). This lets the WASM playground accept newer/unknown tools
    // without a core library update.
    //
    // Safety: build_lenient() can only fail if glob patterns are invalid or
    // contain path traversal. The only field set above is `tools` (a plain
    // string list), which validate_patterns() does not inspect. Therefore
    // build_lenient() will always succeed at this call site.
    let mut config = builder
        .build_lenient()
        .expect("build_lenient() cannot fail when only tools() is set");
    // The browser has one document, not a host filesystem. Its metadata must
    // use the same content-aware discovery as validation ($schema/packages).
    let fs = std::sync::Arc::new(agnix_core::fs::MockFileSystem::new());
    fs.add_file(path, content);
    config.set_fs(fs);
    let detected_type = agnix_core::resolve_file_type(path, &config);

    let diagnostics = validate_content(path, content, &config, &REGISTRY);

    let response = ValidationResponse {
        diagnostics: diagnostics
            .into_iter()
            .map(WasmDiagnostic::from_diagnostic)
            .collect(),
        file_type: detected_type.to_string(),
    };

    serde_wasm_bindgen::to_value(&response).unwrap_or(JsValue::NULL)
}

/// Get the list of supported file type examples.
///
/// Returns an array of `[filename, file_type]` pairs.
#[wasm_bindgen]
pub fn get_supported_file_types() -> JsValue {
    let types: Vec<(&str, &str)> = vec![
        ("CLAUDE.md", "ClaudeMd"),
        ("AGENTS.md", "ClaudeMd"),
        ("SKILL.md", "Skill"),
        (".cursorrules", "CursorRulesLegacy"),
        (".cursor/rules/example.mdc", "CursorRule"),
        (".cursor/hooks.json", "CursorHooks"),
        (".cursor/agents/reviewer.md", "CursorAgent"),
        (".cursor/environment.json", "CursorEnvironment"),
        (".github/copilot-instructions.md", "Copilot"),
        ("GEMINI.md", "GeminiMd"),
        (".clinerules", "ClineRules"),
        (".clinerules/example.md", "ClineRulesFolder"),
        (".clinerules/example.txt", "ClineRulesFolder"),
        ("CODEX.md", "Codex"),
        (".opencode/instructions.md", "OpenCode"),
        ("mcp.json", "Mcp"),
        (".claude/settings.json", "Hooks"),
        (".pi/settings.json", "PiConfig"),
        (".pi/prompts/review.md", "PiPrompt"),
        (".agents/rules/review.md", "AntigravityRule"),
        (".gemini/antigravity-cli/settings.json", "AntigravityConfig"),
        (".grok/config.toml", "GrokConfig"),
        (".grok/agents/review.md", "GrokAgent"),
        (".grok/workflows/survey.js", "GrokWorkflow"),
        (".omp/config.yml", "OmpConfig"),
        (".omp/models.yml", "OmpConfig"),
    ];

    serde_wasm_bindgen::to_value(&types).unwrap_or(JsValue::NULL)
}

/// Get the list of supported tool names for filtering.
#[wasm_bindgen]
pub fn get_supported_tools() -> JsValue {
    let tools: Vec<(&str, &str)> = vec![
        ("claude-code", "Claude Code"),
        ("cursor", "Cursor"),
        ("github-copilot", "GitHub Copilot"),
        ("codex", "Codex CLI"),
        ("cline", "Cline"),
        ("opencode", "OpenCode"),
        ("gemini-cli", "Gemini CLI"),
        ("kiro", "Kiro CLI"),
        ("pi", "Pi"),
        ("antigravity", "Antigravity CLI"),
        ("grok-code", "Grok Code"),
        ("omp", "Oh My Pi"),
        ("amp", "amp"),
    ];

    serde_wasm_bindgen::to_value(&tools).unwrap_or(JsValue::NULL)
}

/// Detect the file type for a given filename.
#[wasm_bindgen]
pub fn detect_type(filename: &str) -> String {
    let file_type = detect_file_type(Path::new(filename));
    if file_type == FileType::Unknown {
        String::new()
    } else {
        file_type.to_string()
    }
}
