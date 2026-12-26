//! Codex CLI validation rules (CDX-*, CDX-CFG-*, CDX-AG-*, CDX-APP-*)
//!
//! Validates:
//! - CDX-000: TOML Parse Error (HIGH) - invalid TOML syntax in config.toml
//! - CDX-004: Unknown config key (MEDIUM) - unrecognized key in .codex/config.toml
//! - CDX-005: project_doc_max_bytes type/range (HIGH) - must be a nonnegative integer (schema has no maximum)
//! - CDX-006: Invalid project_doc_fallback_filenames (HIGH) - must be unique non-empty filenames
//! - CDX-CFG-*: Codex config schema/value checks (approval, sandbox, permission
//!   profiles, enums, unknown keys, keys ignored in project config, MCP header
//!   helper environment grants, etc.)
//! - CDX-AG-*: AGENTS.md checks for the files Codex reads (AGENTS.md and
//!   AGENTS.override.md)
//! - CDX-APP-*: App, tool approval, skills and profile configuration
//! - CDX-HK-*: inline `[hooks]` tables (shared with `codex_hooks`)
//!
//! CDX-001 and CDX-002 (`approvalMode`, `fullAutoErrorMode`) were retired: the
//! keys belong to the retired TypeScript CLI and the Rust CLI ignores them, so
//! CDX-004 reports them as unknown keys instead. CDX-003 was retired in favor
//! of CDX-AG-008, CDX-AG-007 had no source and never ran, and CDX-CFG-013
//! checked a `sandbox_workspace_write.mode` field no Codex schema defines.

use crate::rules::codex_hooks::{HookCheck, HookLayer, HookSpans, check_hook_events};
use crate::rules::config_span::{Seg, TomlSpans, YamlSpans, json_offset, line_col};
use crate::span_utils::json_error_column;
use crate::{
    config::PerFileLintConfig,
    diagnostics::{Diagnostic, Fix},
    parsers::markdown::FenceTracker,
    rules::{Validator, ValidatorMetadata},
    schemas::codex::{VALID_MCP_OAUTH_STORES, VALID_MODEL_REASONING_SUMMARIES, parse_codex_toml},
};
use rust_i18n::t;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::Path;

const CODEX_MARKDOWN_RULE_IDS: &[&str] = &[
    "CDX-AG-001",
    "CDX-AG-002",
    "CDX-AG-003",
    "CDX-AG-005",
    "CDX-AG-006",
    "CDX-AG-008",
    "CDX-AG-009",
];

const CODEX_CONFIG_RULE_IDS: &[&str] = &[
    "CDX-000",
    "CDX-004",
    "CDX-005",
    "CDX-006",
    "CDX-CFG-001",
    "CDX-CFG-002",
    "CDX-CFG-003",
    "CDX-CFG-004",
    "CDX-CFG-005",
    "CDX-CFG-006",
    "CDX-CFG-007",
    "CDX-CFG-008",
    "CDX-CFG-009",
    "CDX-CFG-010",
    "CDX-CFG-011",
    "CDX-CFG-012",
    "CDX-CFG-014",
    "CDX-CFG-015",
    "CDX-CFG-016",
    "CDX-CFG-017",
    "CDX-CFG-018",
    "CDX-CFG-019",
    "CDX-CFG-020",
    "CDX-CFG-021",
    "CDX-CFG-022",
    "CDX-CFG-023",
    "CDX-CFG-024",
    "CDX-CFG-025",
    "CDX-CFG-026",
    "CDX-CFG-027",
    "CDX-CFG-028",
    "CDX-CFG-029",
    "CDX-CFG-030",
    "CDX-CFG-031",
    "CDX-CFG-032",
    "CDX-CFG-033",
    "CDX-CFG-034",
    "CDX-CFG-035",
    "CDX-CFG-036",
    "CDX-APP-001",
    "CDX-APP-002",
    "CDX-APP-003",
];

pub struct CodexValidator;
pub struct CodexConfigValidator;

/// AskForApproval strings in both rust-v0.163.0 and main config.schema.json.
/// The object variant wraps GranularApprovalConfig under `granular`.
const VALID_APPROVAL_POLICIES: &[&str] = &["on-request", "never"];
const VALID_SANDBOX_MODES: &[&str] = &["read-only", "workspace-write", "danger-full-access"];
const VALID_MODEL_VERBOSITY: &[&str] = &["low", "medium", "high"];
const VALID_PERSONALITIES: &[&str] = &["none", "friendly", "pragmatic"];
const VALID_SHELL_ENVIRONMENT_INHERIT: &[&str] = &["core", "all", "none"];
const VALID_CLI_AUTH_STORES: &[&str] = &["file", "keyring", "auto", "ephemeral"];
/// "Supported values are `auto`, `prompt`, `writes`, and `approve`."
/// (learn.chatgpt.com/docs/extend/mcp; schema `AppToolApproval`)
const VALID_DEFAULT_TOOLS_APPROVAL_MODES: &[&str] = &["auto", "prompt", "writes", "approve"];
const VALID_WEB_SEARCH_MODES: &[&str] = &["disabled", "cached", "indexed", "live"];

const KNOWN_APPROVAL_POLICY_SUB_FIELDS: &[&str] = &[
    "mcp_elicitations",
    "request_permissions",
    "rules",
    "sandbox_approval",
    "skill_approval",
];

const VALID_APPROVALS_REVIEWER: &[&str] = &["user", "auto_review", "guardian_subagent"];

const VALID_SERVICE_TIERS: &[&str] = &["fast", "flex"];

/// Keys of a permission profile's `[permissions.<name>.network]` table
/// (`NetworkToml`, `additionalProperties: false`; learn.chatgpt.com/docs/permissions).
const KNOWN_PERMISSIONS_NETWORK_KEYS: &[&str] = &[
    "allow_local_binding",
    "allow_upstream_proxy",
    "dangerously_allow_all_unix_sockets",
    "dangerously_allow_non_loopback_proxy",
    "domains",
    "enable_socks5",
    "enable_socks5_udp",
    "enabled",
    "mitm",
    "mode",
    "proxy_url",
    "socks_url",
    // In `NetworkToml` from the tagged rust-v0.171.0 schema.
    "transparent_tcp",
    "unix_sockets",
];

/// Keys of `[sandbox_workspace_write]` (`SandboxWorkspaceWrite`,
/// `additionalProperties: false`).
const KNOWN_SANDBOX_WORKSPACE_WRITE_KEYS: &[&str] = &[
    "exclude_slash_tmp",
    "exclude_tmpdir_env_var",
    "network_access",
    "writable_roots",
];

/// "Codex ignores the following keys in project-local `.codex/config.toml`
/// and prints a startup warning when it sees them" (config-advanced,
/// "Project config files").
const IGNORED_IN_PROJECT_CONFIG: &[&str] = &[
    "openai_base_url",
    "chatgpt_base_url",
    "apps_mcp_product_sku",
    "model_provider",
    "model_providers",
    "notify",
    "profile",
    "profiles",
    "experimental_realtime_ws_base_url",
    "otel",
];

/// Built-in permission profiles a profile may extend (`:danger-full-access`
/// may be selected but not extended).
const EXTENDABLE_BUILTIN_PROFILES: &[&str] = &[":read-only", ":workspace"];
const BUILTIN_PERMISSION_PROFILES: &[&str] = &[":read-only", ":workspace", ":danger-full-access"];

/// "Explicit values are capped at `10000` tokens." (skills.max_context_tokens)
const SKILLS_MAX_CONTEXT_TOKENS_CAP: u64 = 10_000;

/// `WindowsSandboxModeToml` (codex-rs/config/src/types.rs); the configuration
/// reference gives the type as `mxc | elevated | unelevated`.
const VALID_WINDOWS_SANDBOX_VALUES: &[&str] = &["elevated", "unelevated", "mxc"];

/// Whether every Codex release the `[tool_versions] codex` pin can name is
/// older than `gate` (major, minor, patch). `0.173.0` and the release line
/// `0.173` are before 0.174.0; `0.174`, `0` and `latest` are not, and neither
/// is a missing pin (see `version_pin::pin_before`). The pin may carry the
/// release tag prefix (`rust-v0.174.0`).
pub(super) fn codex_pinned_before(config: &PerFileLintConfig<'_>, gate: (u64, u64, u64)) -> bool {
    config.tool_versions().codex.as_deref().is_some_and(|pin| {
        let pin = pin.trim();
        let pin = pin
            .strip_prefix("rust-v")
            .unwrap_or(pin)
            .trim_start_matches('v');
        crate::rules::version_pin::pin_before(pin, gate)
    })
}

/// Whether what Codex rust-v0.174.0 added applies: no pin, or a pin that can
/// name 0.174.0 or a later release. Shared by the config, requirements and
/// hook validators.
pub(super) fn codex_0174_or_unpinned(config: &PerFileLintConfig<'_>) -> bool {
    !codex_pinned_before(config, (0, 174, 0))
}

/// Whether what Codex rust-v0.175.0 added applies: no pin, or a pin that can
/// name 0.175.0 or a later release.
pub(super) fn codex_0175_or_unpinned(config: &PerFileLintConfig<'_>) -> bool {
    !codex_pinned_before(config, (0, 175, 0))
}

fn known_feature(key: &str, config: &PerFileLintConfig<'_>) -> bool {
    match key {
        "daemon_updates" => !codex_pinned_before(config, (0, 173, 0)),
        // In the schema from 0.168.0 through 0.172.0 only: known when the pin
        // names nothing but releases of that range.
        "hosted_search_policy" => {
            codex_pinned_before(config, (0, 173, 0)) && !codex_pinned_before(config, (0, 168, 0))
        }
        // Added by the tagged rust-v0.174.0 configuration schema (root and
        // profile `[features]`); none are named in the release notes.
        "code_mode_all_tools_schema"
        | "code_mode_mcp_result_dedup"
        | "compact_filesystem_context"
        | "defer_image_generation"
        | "guardian_native_action_framing"
        | "statsig_gates"
        | "web_search_indexed_default" => codex_0174_or_unpinned(config),
        // Added by the tagged rust-v0.175.0 configuration schema.
        "mcp_refresh_reason_telemetry" | "pets" | "pets_creation" => codex_0175_or_unpinned(config),
        "code_mode_schema_composition"
        | "compress_skill_paths"
        | "config_tools"
        | "defer_async_user_messaging"
        | "defer_environment_context"
        | "defer_goal_tools"
        | "guardian_audio_transcription"
        | "hide_model_catalog_in_context"
        | "model_catalog_lookup"
        | "omit_tool_namespace_descriptions"
        | "tui_dots" => !codex_pinned_before(config, (0, 176, 0)),
        "defer_current_time_tool" => !codex_pinned_before(config, (0, 177, 0)),
        "chatgpt_account_switching"
        | "host_skills_read"
        | "pathless_host_skills"
        | "prefer_search_mcp"
        | "reuse_executor_config_for_mcp" => !codex_pinned_before(config, (0, 178, 0)),
        "mcp_direct_call_mixed_output" | "rollout_image_blobs" => {
            !codex_pinned_before(config, (0, 180, 0))
        }
        // The tagged rust-v0.180.0 schema no longer has this flag.
        "incremental_tools_legacy_gcp" => codex_pinned_before(config, (0, 180, 0)),
        _ => KNOWN_FEATURE_KEYS.contains(&key),
    }
}

/// `[tui]` keys: `KNOWN_TUI_KEYS` plus the keys a pinned release gates.
fn known_tui_key(key: &str, config: &PerFileLintConfig<'_>) -> bool {
    match key {
        // rust-v0.174.0: saved Cloud environment IDs per project (`Tui` in
        // codex-rs/config/src/types.rs).
        "default_cloud_environments" => codex_0174_or_unpinned(config),
        // rust-v0.175.0: limit conversation and prompt width (`Tui` in
        // codex-rs/config/src/types.rs, #65216).
        "max_conversation_width" => codex_0175_or_unpinned(config),
        "close_command_center_on_chat_switch" | "recap_2026_seen" => {
            !codex_pinned_before(config, (0, 179, 0))
        }
        _ => KNOWN_TUI_KEYS.contains(&key),
    }
}

/// `[mcp_servers.<name>]` keys: `KNOWN_MCP_SERVER_KEYS` plus the keys a
/// pinned release gates.
fn known_mcp_server_key(key: &str, config: &PerFileLintConfig<'_>) -> bool {
    match key {
        // rust-v0.174.0: host environment variables passed to the local
        // `http_headers_helper` (`RawMcpServerConfig` in
        // codex-rs/config/src/mcp_types.rs).
        "http_headers_helper_env_vars" => codex_0174_or_unpinned(config),
        _ => KNOWN_MCP_SERVER_KEYS.contains(&key),
    }
}

const KNOWN_FEATURE_KEYS: &[&str] = &[
    "app_server_websocket_compression",
    "apply_patch_freeform",
    "apply_patch_streaming_events",
    "apps",
    "apps_early_resource_discovery",
    "apps_mcp_path_override",
    "auth_elicitation",
    "auto_compaction",
    "browser_use",
    "browser_use_external",
    "browser_use_full_cdp_access",
    // rust-v0.170.0/rust-v0.171.0 schema refresh: multi_environment_mcp
    // (0.170.0, listed at its sorted position) plus
    // catalog_apps_instructions and the seven other 0.171.0 flags below
    // (see the 0.171 note in knowledge-base/VALIDATION-RULES.md,
    // CDX-CFG-011).
    "catalog_apps_instructions",
    "child_agents_md",
    "chronicle",
    "cli_daybreak",
    "code_mode",
    "code_mode_buffered_exec",
    "code_mode_host",
    "code_mode_host_output_truncation",
    "code_mode_only",
    "codex_git_commit",
    "codex_hooks",
    "collab",
    "collaboration_modes",
    "compaction_image_budget",
    "computer_use",
    "concurrent_reasoning_summaries",
    // rust-v0.172.0 schema refresh: connector_tool_result_passthrough and
    // realtime_frames_local (sorted positions), neither named in release
    // notes (see the 0.172 note in knowledge-base/VALIDATION-RULES.md,
    // CDX-CFG-011).
    "connector_tool_result_passthrough",
    "connectors",
    "context_management",
    "critical_path_timing",
    "current_time_reminder",
    "default_mode_request_user_input",
    "deferred_executor",
    "deferred_tool_world_state",
    "elevated_windows_sandbox",
    "enable_experimental_windows_sandbox",
    "enable_fanout",
    "enable_mcp_apps",
    "enable_request_compression",
    "exec_permission_approvals",
    "executor_capability_discovery",
    "executor_capability_discovery_v2",
    "experimental_use_unified_exec_tool",
    "experimental_windows_sandbox",
    "external_agent_memory_import",
    "external_migration",
    "fast_mode",
    "file_backed_tool_audio",
    "gcp_setup_wizard",
    "goals",
    "guardian_approval",
    "guardian_native_multi_agent_history",
    "guardian_nested_approval_context",
    "guardian_recorded_items",
    "guardianv2",
    "guardianv3",
    "hooks",
    "image_detail_original",
    "image_generation",
    "imagegenext",
    "in_app_browser",
    "in_app_updates",
    "incremental_exec_tools",
    "incremental_tools_legacy",
    "interrupt_on_cancel",
    "item_ids",
    "js_repl",
    "js_repl_tools_only",
    "local_thread_store_compression",
    "mcp_2026_07_28",
    "mcp_connection_sharing",
    "mcp_shared_repl_cwd",
    "mcp_tool_list_changed",
    "memories",
    "memory_tool",
    "mentions_v2",
    "multi_agent",
    "multi_agent_mode",
    "multi_agent_v2",
    "multi_env_copy_file",
    "multi_environment_mcp",
    "network_proxy",
    "non_prefixed_mcp_tool_names",
    "omit_skill_descriptions",
    "per_environment_context",
    "personality",
    "plugin_discovery_prefetch",
    "plugin_hooks",
    "plugin_sharing",
    "plugins",
    "prediction_preserve_parent_tools",
    "prevent_idle_sleep",
    "realtime_conversation",
    "realtime_frames_local",
    "reasoning_effort_override",
    "remote_compaction_v2",
    "remote_control",
    "remote_models",
    "remote_plugin",
    "request_permissions",
    "request_permissions_tool",
    "request_rule",
    "resize_all_images",
    "respect_system_proxy",
    "responses_websockets",
    "responses_websockets_v2",
    "restored_history_prewarm",
    "rollout_budget",
    "runtime_agent_instances",
    "runtime_metrics",
    "safe_image_decoder",
    "search_tool",
    "secret_auth_storage",
    "shell_snapshot",
    "shell_tool",
    "shell_zsh_fork",
    "simplified_selection_hints",
    "skill_catalog_deltas",
    "skill_env_var_dependency_prompt",
    "skill_mcp_dependency_install",
    "skill_search",
    "sqlite",
    "standalone_web_search",
    "steer",
    "subagent_thread_environments",
    "suppress_model_change_announcements",
    "telepathy",
    "terminal_resize_reflow",
    "terminal_visualization_instructions",
    "token_budget",
    "tool_call_mcp_elicitation",
    "tool_search",
    "tool_search_always_defer_mcp_tools",
    "tool_suggest",
    "tui_app_server",
    "tui_extensions_statusline",
    "tui_multi_backend",
    "unavailable_dummy_tools",
    "undo",
    "unified_exec",
    "unified_exec_tty",
    "unified_exec_zsh_fork",
    "untrusted_as_tool_output",
    "use_agent_identity",
    "use_legacy_landlock",
    "use_linux_sandbox_bwrap",
    "utc_environment_date",
    "wake_on_agent_messages",
    "web_search",
    "web_search_cached",
    "web_search_request",
    "windows_sandbox_service",
    "workspace_dependencies",
    "workspace_owner_usage_nudge",
    "worktrees",
    // Added by the tagged rust-v0.163.0 configuration schema (experimental
    // feature flags exported to config.schema.json).
    "agent_message_board",
    "analytics_plan_history",
    "api_key_cyber_access_programs",
    "api_key_model_discovery",
    "apply_patch_preserve_line_endings",
    "async_compaction",
    "background_paginated_rollout_migration",
    "bedrock_setup_wizard",
    "browser_annotation_api",
    "code_mode_host_grpc",
    "code_mode_interrupt",
    "code_mode_only_strict_3p_tools",
    "code_mode_prewarm",
    "code_mode_tool_description_first",
    "code_mode_tool_search",
    "codex_apps_mcp_2026_07_28",
    "content_item_kinds",
    "credential_masking",
    "cwd_relative_turn_diffs",
    "daemon_auto_start",
    "defer_mailbox_preemption",
    "executed_tool_call_metadata",
    "guardian_conversation_history_tools",
    "guardian_enhanced_node_repl_transcripts",
    "guardian_ext",
    "guardian_node_repl_transcript_images",
    "guardian_reuse_parent_compaction",
    "guardian_root_handoff_context",
    "guardian_trust_orchestrator_connectors",
    "guardianv2_decisions_comparison",
    "image_resize_notice",
    "in_app_chat",
    "in_app_dictation",
    "in_app_local_automation",
    "in_app_voice",
    "incremental_tools",
    "instant_interrupt",
    "local_thread_store_shared_compression",
    "login_shell_package_path",
    "mcp_oauth_refresh_coordination",
    "model_catalog_in_context",
    "multi_agent_v2_dynamic_tools",
    "nonfatal_clock_read_errors",
    "omit_app_server_notification_media",
    "output_token_replay",
    "powershell_shell_version",
    "prefer_mxc",
    "psp",
    "recommended_plugins",
    "retain_client_developer_messages",
    "retain_client_tool_outputs",
    "send_async_message",
    "send_message_to_user_async",
    "shell_snapshot_v2",
    "skip_host_skill_discovery",
    "sleep_tool",
    "stable_environment_tools",
    "step_model_switching",
    "subagent_default_context_limits",
    "system_proxy_fallback",
    "tool_registry",
    "transcript_v2",
    "ultrafast_mode",
    "unbounded_connection_retries",
    "unified_image_budget",
    "use_xaa",
    "view_image",
    "write_stdin_approval",
    // Older-version tolerance: these shipped in earlier Codex releases but are
    // absent from the current rust-v0.138.0 schema.
    "apps_mcp_gateway",
    "experimental_use_freeform_apply_patch",
    "powershell_utf8",
    "responses_websocket_response_processed",
    "smart_approvals",
    "voice_transcription",
    // Added by the tagged rust-v0.168.0 and rust-v0.169.0 configuration
    // schemas; none are named in the release notes. rust-v0.168.0 also
    // removes both `incremental_tools_legacy` names and rust-v0.169.0
    // restores them, so they stay in the main block above.
    "agent_message_board_mcp",
    "async_compaction_root_only",
    "cli_resume_account_check",
    "command_sessions_world_state",
    "daybreak_program_propagation",
    "gateway_setup_wizard",
    "guardian_denial_reconsideration",
    "guardian_include_additional_context",
    "image_generation_animation",
    "mcp_lazy_stdio_startup",
    "tui_workspace",
];

const KNOWN_TUI_KEYS: &[&str] = &[
    "agents_overview_grouping",
    "alternate_screen",
    "animations",
    "auto_recap",
    "collapse_turn_details",
    "copy_on_select",
    "copy_on_select_clear_selection",
    "default_hosts",
    "disable_paste_burst",
    "effects",
    "fullscreen_transcript",
    "keymap",
    "model_availability_nux",
    "mouse_scroll_speed",
    "notification_condition",
    "notification_method",
    "notifications",
    "pet",
    "pet_anchor",
    "presets",
    "question_esc_back",
    "raw_output_mode",
    "rendering",
    "resume_cwd",
    "right_click_paste",
    "screen_reader_detection_done",
    "session_picker_view",
    "show_server_version_notice",
    "show_tooltips",
    "sidebar_width_percent",
    "status_line",
    "status_line_provider",
    "status_line_use_colors",
    "terminal_resize_reflow_max_rows",
    "terminal_title",
    "theme",
    "vim_mode_default",
    "whimsy",
];

const KNOWN_SHELL_ENVIRONMENT_POLICY_KEYS: &[&str] = &[
    "exclude",
    "experimental_use_profile",
    "filters",
    "ignore_default_excludes",
    "include_only",
    "inherit",
    "set",
];

const KNOWN_MCP_SERVER_KEYS: &[&str] = &[
    "args",
    "auth",
    "bearer_token_env_var",
    "command",
    "cwd",
    "default_tools_approval_mode",
    "disabled_tools",
    "enabled",
    "enabled_tools",
    "env",
    "env_http_headers",
    "env_vars",
    "environment_id",
    "http_headers",
    "http_headers_helper",
    "name",
    "oauth",
    "oauth_resource",
    "omit_tools_from",
    "required",
    "scopes",
    "startup_readiness",
    "startup_timeout_ms",
    "startup_timeout_sec",
    "supports_parallel_tool_calls",
    "tool_input_schema_max_bytes",
    "tool_timeout_sec",
    "tools",
    "url",
];

const KNOWN_APPS_DEFAULT_KEYS: &[&str] = &[
    "approvals_reviewer",
    "default_tools_approval_mode",
    "enabled",
    "destructive_enabled",
    "open_world_enabled",
];
const KNOWN_APP_CONFIG_KEYS: &[&str] = &[
    "approvals_reviewer",
    "enabled",
    "destructive_enabled",
    "open_world_enabled",
    "default_tools_approval_mode",
    "default_tools_enabled",
    "links",
    "omit_tools_from",
    "tools",
];
// rust-v0.172.0: `approvals_reviewer` on a single connected app tool
// (`[apps.<app>.tools.<tool>]`), beside the app-level key.
const KNOWN_APP_TOOL_CONFIG_KEYS: &[&str] = &["approval_mode", "approvals_reviewer", "enabled"];

impl Validator for CodexValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: CODEX_MARKDOWN_RULE_IDS,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();

        // Determine whether this is a .md file (ClaudeMd) or a .toml file (CodexConfig)
        // using a direct filename check instead of the full detect_file_type() call.
        // This runs on every ClaudeMd file but the cost is negligible: a single
        // OsStr comparison before early return.
        let is_markdown = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.ends_with(".md"));

        if is_markdown {
            diagnostics.extend(validate_codex_markdown_rules(path, content, config));
            return diagnostics;
        }

        let ext = path.extension().and_then(OsStr::to_str).unwrap_or_default();
        let is_toml = ext.eq_ignore_ascii_case("toml");
        let is_config_file = is_toml
            || ext.eq_ignore_ascii_case("json")
            || ext.eq_ignore_ascii_case("yaml")
            || ext.eq_ignore_ascii_case("yml");

        if is_config_file {
            // Build key-to-line mappings once for all config-based rules (CDX-000..006 + CDX-CFG-*)
            let key_lines = build_key_line_map(content);

            // For Codex TOML config files, run the CDX-000/004/005/006 checks.
            // Skip TOML parsing entirely when all TOML-dependent rules are disabled.
            if is_toml {
                let cdx_004_enabled = config.is_rule_enabled("CDX-004");
                let cdx_005_enabled = config.is_rule_enabled("CDX-005");
                let cdx_006_enabled = config.is_rule_enabled("CDX-006");
                let legacy_enabled = config.is_rule_enabled("CDX-000")
                    || cdx_004_enabled
                    || cdx_005_enabled
                    || cdx_006_enabled;
                if legacy_enabled {
                    let parsed = parse_codex_toml(content);

                    // If TOML is broken, emit a diagnostic so users can fix invalid syntax
                    if config.is_rule_enabled("CDX-000")
                        && let Some(parse_error) = &parsed.parse_error
                    {
                        diagnostics.push(
                            Diagnostic::error(
                                path.to_path_buf(),
                                parse_error.line,
                                parse_error.column,
                                "CDX-000",
                                t!("rules.cdx_000.message", error = parse_error.message),
                            )
                            .with_suggestion(t!("rules.cdx_000.suggestion")),
                        );
                        return diagnostics;
                    }

                    // CDX-004: Unknown config keys (WARNING)
                    // Runs on unknown_keys which are populated whenever TOML parses successfully,
                    // even when schema extraction fails.
                    if cdx_004_enabled {
                        for unknown in &parsed.unknown_keys {
                            let message = match unknown.key.as_str() {
                                // Settings of the retired TypeScript CLI.
                                "approvalMode" | "fullAutoErrorMode" => {
                                    t!("rules.cdx_004.legacy_ts_cli", key = unknown.key.as_str())
                                }
                                "allow_managed_hooks_only" => {
                                    t!(
                                        "rules.cdx_004.requirements_only",
                                        key = unknown.key.as_str()
                                    )
                                }
                                key => t!("rules.cdx_004.message", key = key),
                            };
                            let mut diagnostic = Diagnostic::warning(
                                path.to_path_buf(),
                                unknown.line,
                                unknown.column,
                                "CDX-004",
                                message,
                            )
                            .with_suggestion(t!("rules.cdx_004.suggestion"));

                            if let Some((start, end)) = unknown
                                .line_removes_key
                                .then(|| crate::rules::line_byte_range(content, unknown.line))
                                .flatten()
                            {
                                diagnostic = diagnostic.with_fix(Fix::delete(
                                    start,
                                    end,
                                    format!("Remove unknown config key '{}'", unknown.key),
                                    false,
                                ));
                            }

                            diagnostics.push(diagnostic);
                        }
                    }

                    let schema = match parsed.schema {
                        Some(s) => s,
                        None => return diagnostics,
                    };

                    // CDX-005: the tagged schema specifies minimum 0 and no maximum.
                    if cdx_005_enabled {
                        if parsed.project_doc_max_bytes_wrong_type {
                            let line = key_lines.get("project_doc_max_bytes").copied().unwrap_or(1);
                            diagnostics.push(
                                Diagnostic::error(
                                    path.to_path_buf(),
                                    line,
                                    0,
                                    "CDX-005",
                                    t!("rules.cdx_005.type_error"),
                                )
                                .with_suggestion(t!("rules.cdx_005.suggestion")),
                            );
                        } else if let Some(value) = schema.project_doc_max_bytes {
                            let line = key_lines.get("project_doc_max_bytes").copied().unwrap_or(1);
                            if value < 0 {
                                diagnostics.push(
                                    Diagnostic::error(
                                        path.to_path_buf(),
                                        line,
                                        0,
                                        "CDX-005",
                                        t!("rules.cdx_005.type_error"),
                                    )
                                    .with_suggestion(t!("rules.cdx_005.suggestion")),
                                );
                            }
                        }
                    }

                    // CDX-006: project_doc_fallback_filenames validation
                    if cdx_006_enabled {
                        let line = key_lines
                            .get("project_doc_fallback_filenames")
                            .copied()
                            .unwrap_or(1);

                        if parsed.project_doc_fallback_filenames_wrong_type {
                            diagnostics.push(
                                Diagnostic::error(
                                    path.to_path_buf(),
                                    line,
                                    0,
                                    "CDX-006",
                                    t!("rules.cdx_006.type_error"),
                                )
                                .with_suggestion(t!("rules.cdx_006.suggestion")),
                            );
                        } else {
                            for idx in &parsed.project_doc_fallback_filename_non_string_indices {
                                diagnostics.push(
                                    Diagnostic::error(
                                        path.to_path_buf(),
                                        line,
                                        0,
                                        "CDX-006",
                                        t!(
                                            "rules.cdx_006.non_string",
                                            index = &(idx + 1).to_string()
                                        ),
                                    )
                                    .with_suggestion(t!("rules.cdx_006.suggestion")),
                                );
                            }

                            for idx in &parsed.project_doc_fallback_filename_empty_indices {
                                diagnostics.push(
                                    Diagnostic::error(
                                        path.to_path_buf(),
                                        line,
                                        0,
                                        "CDX-006",
                                        t!("rules.cdx_006.empty", index = &(idx + 1).to_string()),
                                    )
                                    .with_suggestion(t!("rules.cdx_006.suggestion")),
                                );
                            }

                            if let Some(filenames) = &schema.project_doc_fallback_filenames {
                                // Single pass: detect duplicates and suspicious filenames together
                                let mut seen: HashSet<String> = HashSet::new();
                                let mut duplicates: HashSet<String> = HashSet::new();
                                let mut suspicious: HashSet<String> = HashSet::new();
                                for filename in filenames {
                                    let normalized = filename.trim();
                                    if normalized.is_empty() {
                                        continue;
                                    }
                                    if !seen.insert(normalized.to_string()) {
                                        duplicates.insert(normalized.to_string());
                                    }
                                    if is_suspicious_fallback_filename(normalized) {
                                        suspicious.insert(normalized.to_string());
                                    }
                                }

                                let mut dup_sorted: Vec<_> = duplicates.into_iter().collect();
                                dup_sorted.sort();
                                for filename in dup_sorted {
                                    diagnostics.push(
                                        Diagnostic::warning(
                                            path.to_path_buf(),
                                            line,
                                            0,
                                            "CDX-006",
                                            t!(
                                                "rules.cdx_006.duplicate",
                                                value = filename.as_str()
                                            ),
                                        )
                                        .with_suggestion(t!("rules.cdx_006.suggestion")),
                                    );
                                }

                                let mut sus_sorted: Vec<_> = suspicious.into_iter().collect();
                                sus_sorted.sort();
                                for filename in sus_sorted {
                                    diagnostics.push(
                                        Diagnostic::warning(
                                            path.to_path_buf(),
                                            line,
                                            0,
                                            "CDX-006",
                                            t!(
                                                "rules.cdx_006.suspicious",
                                                value = filename.as_str()
                                            ),
                                        )
                                        .with_suggestion(t!("rules.cdx_006.suggestion")),
                                    );
                                }
                            }
                        }
                    }
                }
            } // is_toml (legacy CDX-000..006)

            diagnostics.extend(validate_codex_config_rules(
                path, content, config, &key_lines,
            ));
        }

        diagnostics
    }
}

impl Validator for CodexConfigValidator {
    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: self.name(),
            rule_ids: CODEX_CONFIG_RULE_IDS,
        }
    }

    fn validate_per_file(
        &self,
        path: &Path,
        content: &str,
        config: &PerFileLintConfig<'_>,
    ) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(path, content, config)
    }
}

fn validate_codex_markdown_rules(
    path: &Path,
    content: &str,
    config: &PerFileLintConfig<'_>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();

    // Codex reads AGENTS.override.md, else AGENTS.md, else a configured
    // fallback name, in each directory ("Codex includes at most one file per
    // directory"). AGENTS.local.md is not a Codex discovery name.
    if !matches!(filename, "AGENTS.md" | "AGENTS.override.md") {
        return diagnostics;
    }

    // CDX-AG-008: an AGENTS.override.md in the same directory replaces this
    // AGENTS.md for Codex; other tools still read AGENTS.md.
    let shadowed = filename == "AGENTS.md"
        && path
            .parent()
            .is_some_and(|dir| config.fs().is_file(&dir.join("AGENTS.override.md")));
    if shadowed && config.is_rule_enabled("CDX-AG-008") {
        diagnostics.push(
            Diagnostic::info(
                path.to_path_buf(),
                1,
                1,
                "CDX-AG-008",
                t!("rules.cdx_ag_008.message"),
            )
            .with_suggestion(t!("rules.cdx_ag_008.suggestion")),
        );
    }

    if config.is_rule_enabled("CDX-AG-001") && content.trim().is_empty() {
        diagnostics.push(
            Diagnostic::error(
                path.to_path_buf(),
                1,
                0,
                "CDX-AG-001",
                t!("rules.cdx_ag_001.message"),
            )
            .with_suggestion(t!("rules.cdx_ag_001.suggestion")),
        );
    }

    if config.is_rule_enabled("CDX-AG-002")
        && let Some(line_no) = agents_md_secret_line(content)
    {
        diagnostics.push(
            Diagnostic::warning(
                path.to_path_buf(),
                line_no,
                0,
                "CDX-AG-002",
                t!("rules.cdx_ag_002.message"),
            )
            .with_suggestion(t!("rules.cdx_ag_002.suggestion")),
        );
    }

    if config.is_rule_enabled("CDX-AG-003") {
        let generic_count = count_vague_rules(content);
        let trimmed = content.trim();
        let too_short = trimmed.len() < 120;
        let low_specificity =
            !trimmed.contains('`') && !trimmed.contains('/') && !trimmed.contains("--");
        if generic_count > 0 && too_short && low_specificity {
            diagnostics.push(
                Diagnostic::info(
                    path.to_path_buf(),
                    1,
                    0,
                    "CDX-AG-003",
                    t!("rules.cdx_ag_003.message"),
                )
                .with_suggestion(t!("rules.cdx_ag_003.suggestion")),
            );
        }
    }

    // CDX-AG-009: one instruction file over project_doc_max_bytes. "Codex
    // skips empty files and stops adding files once the combined size reaches
    // the limit defined by `project_doc_max_bytes` (32 KiB by default)." An
    // AGENTS.md shadowed by AGENTS.override.md is never read, so it is not
    // counted. The chain-wide total is CDX-AG-010 (rules/codex_chain.rs).
    if config.is_rule_enabled("CDX-AG-009")
        && !shadowed
        && content.len() > crate::schemas::cross_platform::CODEX_BYTE_LIMIT
    {
        diagnostics.push(
            Diagnostic::warning(
                path.to_path_buf(),
                1,
                1,
                "CDX-AG-009",
                t!(
                    "rules.cdx_ag_009.message",
                    file = filename,
                    bytes = content.len(),
                    limit = crate::schemas::cross_platform::CODEX_BYTE_LIMIT
                ),
            )
            .with_suggestion(t!("rules.cdx_ag_009.suggestion")),
        );
    }

    // CDX-AG-005: AGENTS.md references a missing file. Only inline-code spans
    // shaped like a relative file path are checked: method names
    // (`store.claimKey`), globs (`*.c`), placeholders (`prompts/<agent>.md`),
    // versions and bare file names (often relative to some other source root)
    // are skipped, as are fenced code blocks.
    if config.is_rule_enabled("CDX-AG-005") {
        let fs = config.fs();
        let agents_dir = path.parent().unwrap_or_else(|| Path::new("."));
        let mut fences = FenceTracker::default();
        'lines: for (line_no, line) in content.lines().enumerate() {
            if fences.is_code(line) {
                continue;
            }
            for cap in find_backtick_file_refs(line) {
                let reference = cap.trim();
                if !is_checkable_file_reference(reference) {
                    continue;
                }
                let found = fs.exists(&agents_dir.join(reference))
                    || config
                        .root_dir()
                        .is_some_and(|root| fs.exists(&root.join(reference)));
                if !found {
                    diagnostics.push(
                        Diagnostic::warning(
                            path.to_path_buf(),
                            line_no + 1,
                            0,
                            "CDX-AG-005",
                            t!("rules.cdx_ag_005.message", reference = reference),
                        )
                        .with_suggestion(t!("rules.cdx_ag_005.suggestion")),
                    );
                    break 'lines; // One diagnostic per file is enough
                }
            }
        }
    }

    // CDX-AG-006: AGENTS.md missing project context
    if config.is_rule_enabled("CDX-AG-006") {
        let trimmed = content.trim();
        let has_heading = trimmed.contains("# ");
        let has_command = trimmed.contains('`');
        let has_path = trimmed.contains('/') || trimmed.contains('\\');
        let long_enough = trimmed.len() >= 200;
        if !trimmed.is_empty() && !has_heading && !has_command && !has_path && !long_enough {
            diagnostics.push(
                Diagnostic::info(
                    path.to_path_buf(),
                    1,
                    0,
                    "CDX-AG-006",
                    t!("rules.cdx_ag_006.message"),
                )
                .with_suggestion(t!("rules.cdx_ag_006.suggestion")),
            );
        }
    }

    diagnostics
}

/// Returns true if an inline-code `reference` looks like a relative path to a
/// file in this project: it has a directory part, a plain file extension, no
/// glob, placeholder or call syntax, and does not leave the project.
fn is_checkable_file_reference(reference: &str) -> bool {
    if !reference.contains('/')
        || reference.starts_with(['/', '~'])
        || reference.starts_with("../")
        || reference.contains("://")
        || reference.chars().any(|c| {
            c.is_whitespace()
                || matches!(
                    c,
                    '*' | '?'
                        | '['
                        | ']'
                        | '{'
                        | '}'
                        | '<'
                        | '>'
                        | '('
                        | ')'
                        | '='
                        | ':'
                        | '@'
                        | '~'
                        | '$'
                        | '%'
                        | '\\'
                        | ','
                        | ';'
                        | '|'
                        | '"'
                        | '\''
                )
        })
    {
        return false;
    }
    let file_name = reference.rsplit('/').next().unwrap_or("");
    let Some((stem, ext)) = file_name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && (1..=10).contains(&ext.len())
        && ext.chars().all(|c| c.is_ascii_alphanumeric())
        && !ext.chars().all(|c| c.is_ascii_digit())
}

/// Extract file-like references inside backticks from a line.
fn find_backtick_file_refs(line: &str) -> Vec<&str> {
    let mut refs = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('`') {
            let inner = &after[..end];
            if !inner.is_empty() && !inner.contains(' ') {
                refs.push(inner);
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    refs
}

/// Check if `haystack` contains `word` at a word boundary followed (with optional whitespace)
/// by `=` or `:`. Used by CDX-AG-002 to distinguish secret assignments like `token=abc`
/// from prose like "Token efficiency".
/// CDX-AG-002: the first line (1-based) of an AGENTS.md that looks like it
/// holds a secret: a credential prefix, or a sensitive key in an assignment
/// (`token=abc`, `secret: xyz`), without an interpolation. OC-AGM-002 skips
/// this line so a secret is not reported twice on the same file.
pub(crate) fn agents_md_secret_line(content: &str) -> Option<usize> {
    for (line_no, line) in content.lines().enumerate() {
        // Quick pre-check: only lowercase if the line might contain a marker.
        let might_have_marker = line.bytes().any(|b| {
            matches!(
                b.to_ascii_lowercase(),
                b'a' | b's' | b't' | b'p' | b'b' | b'g' | b'x'
            )
        });
        if !might_have_marker {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        // Sensitive keywords only count when they appear in an assignment
        // context (e.g., "token=abc", "secret: xyz"), not as prose words
        // like "Token efficiency" or "save tokens". The keyword must be
        // directly followed by optional whitespace then = or :.
        let has_sensitive_key = ["api_key", "apikey", "secret", "token", "password", "bearer"]
            .iter()
            .any(|needle| has_keyword_assignment(&lower, needle));
        let contains_key_prefix = has_sk_token_prefix(line)
            || has_token_prefix(line, "ghp_")
            || has_token_prefix(line, "gho_")
            || has_token_prefix(line, "AKIA")
            || has_token_prefix(line, "xoxb-")
            || has_token_prefix(line, "xoxp-")
            || has_token_prefix(line, "glpat-")
            || has_token_prefix(line, "sk-ant-")
            || has_token_prefix(line, "sk-proj-");
        let has_interpolation = line.contains("${") || line.contains("$(");
        if (has_sensitive_key || contains_key_prefix) && !has_interpolation {
            return Some(line_no + 1);
        }
    }
    None
}

fn has_keyword_assignment(haystack: &str, word: &str) -> bool {
    let bytes = haystack.as_bytes();
    let word_bytes = word.as_bytes();
    if word_bytes.len() > bytes.len() {
        return false;
    }
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(word) {
        let abs = start + pos;
        let before_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after_idx = abs + word_bytes.len();
        let after_ok = after_idx >= bytes.len() || !bytes[after_idx].is_ascii_alphanumeric();
        if before_ok && after_ok {
            // Check if keyword is followed by optional whitespace then = or :
            let rest = &haystack[after_idx..];
            let trimmed = rest.trim_start();
            if trimmed.starts_with('=') || trimmed.starts_with(':') {
                return true;
            }
        }
        start = abs + 1;
    }
    false
}

/// Check if a line contains a known secret token prefix at a word boundary.
fn has_token_prefix(line: &str, prefix: &str) -> bool {
    line.match_indices(prefix).any(|(idx, _)| {
        let prev_is_alnum = idx > 0
            && line[..idx]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_ascii_alphanumeric());
        let next_is_alnum = line[idx + prefix.len()..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric());
        !prev_is_alnum && next_is_alnum
    })
}

fn has_sk_token_prefix(line: &str) -> bool {
    line.match_indices("sk-").any(|(idx, _)| {
        let prev_is_alnum = idx > 0
            && line[..idx]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_ascii_alphanumeric());
        let next_is_alnum = line[idx + 3..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric());
        !prev_is_alnum && next_is_alnum
    })
}

fn validate_codex_config_rules(
    path: &Path,
    content: &str,
    config: &PerFileLintConfig<'_>,
    key_lines: &HashMap<String, usize>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let root = match parse_codex_config_value(path, content) {
        Ok(root) => root,
        Err(parse_error) => {
            if config.is_rule_enabled("CDX-000") {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        parse_error.line,
                        parse_error.column,
                        "CDX-000",
                        t!("rules.cdx_000.message", error = parse_error.message),
                    )
                    .with_suggestion(t!("rules.cdx_000.suggestion")),
                );
            }
            return diagnostics;
        }
    };

    let line_for = |key: &str| key_lines.get(key).copied().unwrap_or(1);
    let ext = path.extension().and_then(OsStr::to_str).unwrap_or_default();
    let is_toml = ext.eq_ignore_ascii_case("toml");
    let toml_spans = is_toml.then(|| TomlSpans::parse(content)).flatten();
    let yaml_spans = std::cell::LazyCell::new(|| YamlSpans::parse(content));
    let json_spans = std::cell::LazyCell::new(|| {
        crate::schemas::kiro_json::parse_json_document(content, false).ok()
    });
    let pos = |segs: &[Seg<'_>]| -> (usize, usize) {
        if ext.eq_ignore_ascii_case("json") {
            return json_spans
                .as_ref()
                .and_then(|doc| json_offset(&doc.root, segs))
                .map_or((1, 0), |offset| line_col(content, offset));
        }
        if ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml") {
            return yaml_spans.as_ref().map_or((1, 0), |spans| spans.pos(segs));
        }
        if let Some(offset) = toml_spans.as_ref().and_then(|spans| spans.offset(segs)) {
            return line_col(content, offset);
        }
        let last = segs.iter().rev().find_map(|seg| match seg {
            Seg::Key(key) => Some(*key),
            Seg::Index(_) => None,
        });
        (last.map_or(1, line_for), 0)
    };

    // TOML is checked by the legacy parser above. JSON/YAML can also represent
    // unsigned integers above i64::MAX; do not narrow them through as_i64().
    if path.extension().and_then(|ext| ext.to_str()) != Some("toml")
        && config.is_rule_enabled("CDX-005")
        && let Some(value) = root.get("project_doc_max_bytes")
        && value.as_u64().is_none()
    {
        diagnostics.push(
            Diagnostic::error(
                path.to_path_buf(),
                line_for("project_doc_max_bytes"),
                0,
                "CDX-005",
                t!("rules.cdx_005.type_error"),
            )
            .with_suggestion(t!("rules.cdx_005.suggestion")),
        );
    }

    if config.is_rule_enabled("CDX-CFG-001")
        && let Some(value) = value_at_path(&root, &["approval_policy"])
    {
        if let Some(policy) = value.as_str() {
            if !VALID_APPROVAL_POLICIES.contains(&policy) {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("approval_policy"),
                        0,
                        "CDX-CFG-001",
                        t!("rules.cdx_cfg_001.message", value = policy),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_001.suggestion")),
                );
            }
        } else if let Some(obj) = value.as_object() {
            // AskForApproval is externally tagged, not a flat map of categories.
            // Required booleans have no defaults; optional booleans do.
            let valid = obj.len() == 1
                && obj
                    .get("granular")
                    .and_then(Value::as_object)
                    .is_some_and(|granular| {
                        ["mcp_elicitations", "rules", "sandbox_approval"]
                            .iter()
                            .all(|key| granular.get(*key).is_some_and(Value::is_boolean))
                            && KNOWN_APPROVAL_POLICY_SUB_FIELDS
                                .iter()
                                .all(|key| granular.get(*key).is_none_or(Value::is_boolean))
                    });
            if !valid {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("approval_policy"),
                        0,
                        "CDX-CFG-001",
                        t!("rules.cdx_cfg_001.granular_shape"),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_001.granular_suggestion")),
                );
            }
        } else {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("approval_policy"),
                    0,
                    "CDX-CFG-001",
                    t!("rules.cdx_cfg_001.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_001.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-002")
        && let Some(value) = value_at_path(&root, &["sandbox_mode"])
    {
        if let Some(mode) = value.as_str() {
            if !VALID_SANDBOX_MODES.contains(&mode) {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("sandbox_mode"),
                        0,
                        "CDX-CFG-002",
                        t!("rules.cdx_cfg_002.message", value = mode),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_002.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("sandbox_mode"),
                    0,
                    "CDX-CFG-002",
                    t!("rules.cdx_cfg_002.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_002.suggestion")),
            );
        }
    }

    // CDX-CFG-003: Codex rust-v0.138.0 replaced the fixed reasoning-effort
    // enum (none|minimal|low|medium|high|xhigh) with model-defined efforts -
    // the upstream schema now accepts any non-empty string the model
    // advertises (openai/codex#26444). agnix therefore only flags the shapes
    // that are still always wrong: non-string types and empty strings
    // (whitespace-only counts as empty - it is functionally no effort at
    // all). Unknown-but-non-empty values are NOT flagged - agnix cannot
    // know which efforts a given model advertises.
    if config.is_rule_enabled("CDX-CFG-003")
        && let Some(value) = value_at_path(&root, &["model_reasoning_effort"])
    {
        if let Some(effort) = value.as_str() {
            if effort.trim().is_empty() {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("model_reasoning_effort"),
                        0,
                        "CDX-CFG-003",
                        t!("rules.cdx_cfg_003.empty"),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_003.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("model_reasoning_effort"),
                    0,
                    "CDX-CFG-003",
                    t!("rules.cdx_cfg_003.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_003.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-004")
        && let Some(value) = value_at_path(&root, &["model_verbosity"])
    {
        if let Some(verbosity) = value.as_str() {
            if !VALID_MODEL_VERBOSITY.contains(&verbosity) {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("model_verbosity"),
                        0,
                        "CDX-CFG-004",
                        t!("rules.cdx_cfg_004.message", value = verbosity),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_004.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("model_verbosity"),
                    0,
                    "CDX-CFG-004",
                    t!("rules.cdx_cfg_004.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_004.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-005")
        && let Some(value) = value_at_path(&root, &["personality"])
    {
        if let Some(personality) = value.as_str() {
            if !VALID_PERSONALITIES.contains(&personality) {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("personality"),
                        0,
                        "CDX-CFG-005",
                        t!("rules.cdx_cfg_005.message", value = personality),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_005.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("personality"),
                    0,
                    "CDX-CFG-005",
                    t!("rules.cdx_cfg_005.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_005.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-006") {
        let is_toml = path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"));
        let skip_top_level = is_toml && config.is_rule_enabled("CDX-004");
        let cdx_cfg_028_active = config.is_rule_enabled("CDX-CFG-028");
        for path_key in collect_unknown_codex_keys(&root, cdx_cfg_028_active, config) {
            if skip_top_level && !path_key.contains('.') {
                continue;
            }
            let line = line_for(path_key.rsplit('.').next().unwrap_or(path_key.as_str()));
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line,
                    0,
                    "CDX-CFG-006",
                    t!("rules.cdx_cfg_006.message", key = path_key.as_str()),
                )
                .with_suggestion(t!("rules.cdx_cfg_006.suggestion")),
            );
        }
    }

    // CDX-CFG-007: full access removes the sandbox. "Use `danger-full-access`
    // only in a controlled environment"; with `approval_policy = "never"` it
    // also removes approvals ("not recommended"). `notice.hide_full_access_warning`
    // only records that the TUI warning was dismissed and is not an
    // acknowledgment mechanism, so it does not suppress the rule.
    if config.is_rule_enabled("CDX-CFG-007") {
        let posture = if value_at_path(&root, &["sandbox_mode"]).and_then(Value::as_str)
            == Some("danger-full-access")
        {
            Some(("sandbox_mode", "danger-full-access"))
        } else if value_at_path(&root, &["default_permissions"]).and_then(Value::as_str)
            == Some(":danger-full-access")
        {
            Some(("default_permissions", ":danger-full-access"))
        } else {
            None
        };
        if let Some((key, value)) = posture {
            let no_approvals =
                value_at_path(&root, &["approval_policy"]).and_then(Value::as_str) == Some("never");
            let (line, column) = pos(&[Seg::Key(key)]);
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line,
                    column,
                    "CDX-CFG-007",
                    if no_approvals {
                        t!("rules.cdx_cfg_007.no_approvals", key = key, value = value)
                    } else {
                        t!("rules.cdx_cfg_007.message", key = key, value = value)
                    },
                )
                .with_suggestion(t!("rules.cdx_cfg_007.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-008") {
        let shell_inherit = value_at_path(&root, &["shell_environment_policy", "inherit"])
            .or_else(|| value_at_path(&root, &["shell_environment", "inherit"]));
        if let Some(value) = shell_inherit {
            if let Some(inherit) = value.as_str() {
                if !VALID_SHELL_ENVIRONMENT_INHERIT.contains(&inherit) {
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            line_for("inherit"),
                            0,
                            "CDX-CFG-008",
                            t!("rules.cdx_cfg_008.message", value = inherit),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_008.suggestion")),
                    );
                }
            } else if !value.is_null() {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("inherit"),
                        0,
                        "CDX-CFG-008",
                        t!("rules.cdx_cfg_008.type_error"),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_008.suggestion")),
                );
            }
        }

        if let Some(shell) =
            value_at_path(&root, &["shell_environment_policy"]).and_then(Value::as_object)
            && let Some(filters) = shell.get("filters")
        {
            let valid_filters = filters.as_object().is_some_and(|filters| {
                filters
                    .values()
                    .all(|value| matches!(value.as_str(), Some("include") | Some("exclude")))
            });
            if !valid_filters {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("filters"),
                        0,
                        "CDX-CFG-008",
                        t!("rules.cdx_cfg_008.filters_type_error"),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_008.filters_suggestion")),
                );
            }
            if shell.contains_key("exclude") || shell.contains_key("include_only") {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("filters"),
                        0,
                        "CDX-CFG-008",
                        t!("rules.cdx_cfg_008.filters_conflict"),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_008.filters_suggestion")),
                );
            }
        }
    }

    if config.is_rule_enabled("CDX-CFG-009")
        && let Some(mcp_servers) = value_at_path(&root, &["mcp_servers"])
    {
        if let Some(servers) = mcp_servers.as_object() {
            for (server_name, server) in servers {
                let Some(server_obj) = server.as_object() else {
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            line_for("mcp_servers"),
                            0,
                            "CDX-CFG-009",
                            t!(
                                "rules.cdx_cfg_009.invalid_server",
                                server = server_name.as_str()
                            ),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_009.suggestion")),
                    );
                    continue;
                };

                let has_command = server_obj
                    .get("command")
                    .and_then(Value::as_str)
                    .is_some_and(|v| !v.trim().is_empty());
                let has_url = server_obj
                    .get("url")
                    .and_then(Value::as_str)
                    .is_some_and(|v| !v.trim().is_empty());
                if !has_command && !has_url {
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            line_for("mcp_servers"),
                            0,
                            "CDX-CFG-009",
                            t!(
                                "rules.cdx_cfg_009.missing_transport",
                                server = server_name.as_str()
                            ),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_009.suggestion")),
                    );
                }
            }
        } else if !mcp_servers.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("mcp_servers"),
                    0,
                    "CDX-CFG-009",
                    t!("rules.cdx_cfg_009.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_009.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-010") {
        let mut secrets = Vec::new();
        collect_hardcoded_secrets(&root, "", "", &mut secrets);
        secrets.sort_by(|(a, _), (b, _)| a.cmp(b));
        secrets.dedup_by(|(a, _), (b, _)| a == b);
        // MCP-018 and MCP-028 run on the MCP servers of a TOML config and
        // own literal secrets there; CDX-CFG-010 keeps the rest of the file.
        let is_toml = path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"));
        if is_toml {
            secrets
                .retain(|(secret_path, _)| !mcp_server_secret_reported(&root, secret_path, config));
        }
        for (secret_path, value) in secrets {
            // A key such as `args` is in many tables, and `line_for` knows
            // only its first line. Prefer the line that holds the value.
            let key_line = line_for(secret_path.rsplit('.').next().unwrap_or("config"));
            let on_key_line = content
                .lines()
                .nth(key_line - 1)
                .is_some_and(|line| line.contains(value));
            let line = if on_key_line {
                key_line
            } else {
                content
                    .lines()
                    .position(|line| line.contains(value))
                    .map_or(key_line, |index| index + 1)
            };
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line,
                    0,
                    "CDX-CFG-010",
                    t!("rules.cdx_cfg_010.message", key = secret_path.as_str()),
                )
                .with_suggestion(t!("rules.cdx_cfg_010.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-011")
        && let Some(features) = value_at_path(&root, &["features"])
    {
        if let Some(features_obj) = features.as_object() {
            for feature_name in features_obj.keys() {
                if !known_feature(feature_name, config) {
                    diagnostics.push(
                        Diagnostic::warning(
                            path.to_path_buf(),
                            line_for(feature_name.as_str()),
                            0,
                            "CDX-CFG-011",
                            t!("rules.cdx_cfg_011.message", key = feature_name.as_str()),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_011.suggestion")),
                    );
                }
            }
            if let Some(value) = features_obj.get("non_prefixed_mcp_tool_names") {
                let valid = value.is_boolean()
                    || value.as_object().is_some_and(|object| {
                        object
                            .keys()
                            .all(|key| matches!(key.as_str(), "enabled" | "server_names"))
                            && object.get("enabled").is_none_or(Value::is_boolean)
                            && object.get("server_names").is_none_or(|server_names| {
                                server_names
                                    .as_array()
                                    .is_some_and(|items| items.iter().all(Value::is_string))
                            })
                    });
                if !valid {
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            line_for("non_prefixed_mcp_tool_names"),
                            0,
                            "CDX-CFG-011",
                            t!("rules.cdx_cfg_011.non_prefixed_type_error"),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_011.non_prefixed_suggestion")),
                    );
                }
            }
        } else if !features.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("features"),
                    0,
                    "CDX-CFG-011",
                    t!("rules.cdx_cfg_011.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_011.suggestion")),
            );
        }
    }

    if config.is_rule_enabled("CDX-CFG-012")
        && let Some(value) = value_at_path(&root, &["cli_auth_credentials_store"])
    {
        if let Some(store) = value.as_str() {
            if !VALID_CLI_AUTH_STORES.contains(&store) {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("cli_auth_credentials_store"),
                        0,
                        "CDX-CFG-012",
                        t!("rules.cdx_cfg_012.message", value = store),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_012.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("cli_auth_credentials_store"),
                    0,
                    "CDX-CFG-012",
                    t!("rules.cdx_cfg_012.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_012.suggestion")),
            );
        }
    }

    // CDX-CFG-013 (sandbox_workspace_write.mode) is retired: no Codex schema
    // has that field. Unknown [sandbox_workspace_write] keys are CDX-CFG-006.

    // CDX-CFG-014: Invalid model value (must be a string)
    if config.is_rule_enabled("CDX-CFG-014")
        && let Some(value) = value_at_path(&root, &["model"])
    {
        if !value.is_string() && !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("model"),
                    0,
                    "CDX-CFG-014",
                    t!("rules.cdx_cfg_014.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_014.suggestion")),
            );
        }
    }

    // CDX-CFG-015: Invalid model_provider value (must be a string)
    if config.is_rule_enabled("CDX-CFG-015")
        && let Some(value) = value_at_path(&root, &["model_provider"])
    {
        if !value.is_string() && !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("model_provider"),
                    0,
                    "CDX-CFG-015",
                    t!("rules.cdx_cfg_015.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_015.suggestion")),
            );
        }
    }

    // CDX-CFG-016: Invalid model_reasoning_summary value
    if config.is_rule_enabled("CDX-CFG-016")
        && let Some(value) = value_at_path(&root, &["model_reasoning_summary"])
    {
        if let Some(summary) = value.as_str() {
            if !VALID_MODEL_REASONING_SUMMARIES.contains(&summary) {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line_for("model_reasoning_summary"),
                        0,
                        "CDX-CFG-016",
                        t!("rules.cdx_cfg_016.message", value = summary),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_016.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("model_reasoning_summary"),
                    0,
                    "CDX-CFG-016",
                    t!("rules.cdx_cfg_016.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_016.suggestion")),
            );
        }
    }

    // CDX-CFG-017: Invalid history configuration (must be an object)
    if config.is_rule_enabled("CDX-CFG-017")
        && let Some(value) = value_at_path(&root, &["history"])
    {
        if !value.is_object() && !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("history"),
                    0,
                    "CDX-CFG-017",
                    t!("rules.cdx_cfg_017.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_017.suggestion")),
            );
        }
    }

    // CDX-CFG-018: Invalid tui configuration (must be an object)
    if config.is_rule_enabled("CDX-CFG-018")
        && let Some(value) = value_at_path(&root, &["tui"])
    {
        if !value.is_object() && !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("tui"),
                    0,
                    "CDX-CFG-018",
                    t!("rules.cdx_cfg_018.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_018.suggestion")),
            );
        }
    }

    // CDX-CFG-019: Invalid file_opener value (must be a string)
    if config.is_rule_enabled("CDX-CFG-019")
        && let Some(value) = value_at_path(&root, &["file_opener"])
    {
        if !value.is_string() && !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("file_opener"),
                    0,
                    "CDX-CFG-019",
                    t!("rules.cdx_cfg_019.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_019.suggestion")),
            );
        }
    }

    // CDX-CFG-020: Invalid MCP OAuth config (mcp_oauth_credentials_store must be valid)
    if config.is_rule_enabled("CDX-CFG-020")
        && let Some(value) = value_at_path(&root, &["mcp_oauth_credentials_store"])
    {
        if let Some(store) = value.as_str() {
            if !VALID_MCP_OAUTH_STORES.contains(&store)
                || (store == "disabled" && codex_pinned_before(config, (0, 176, 0)))
            {
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line_for("mcp_oauth_credentials_store"),
                        0,
                        "CDX-CFG-020",
                        t!("rules.cdx_cfg_020.message", value = store),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_020.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line_for("mcp_oauth_credentials_store"),
                    0,
                    "CDX-CFG-020",
                    t!("rules.cdx_cfg_020.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_020.suggestion")),
            );
        }
    }

    // CDX-CFG-021: Invalid model_context_window (must be a positive integer)
    if config.is_rule_enabled("CDX-CFG-021")
        && let Some(value) = value_at_path(&root, &["model_context_window"])
    {
        if let Some(num) = value.as_i64() {
            if num <= 0 {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line_for("model_context_window"),
                        0,
                        "CDX-CFG-021",
                        t!("rules.cdx_cfg_021.message", value = &num.to_string()),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_021.suggestion")),
                );
            }
        } else if !value.is_null() && !value.is_u64() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("model_context_window"),
                    0,
                    "CDX-CFG-021",
                    t!("rules.cdx_cfg_021.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_021.suggestion")),
            );
        }
    }

    // CDX-CFG-022: Invalid model_auto_compact_token_limit (must be a positive integer)
    if config.is_rule_enabled("CDX-CFG-022")
        && let Some(value) = value_at_path(&root, &["model_auto_compact_token_limit"])
    {
        if let Some(num) = value.as_i64() {
            if num <= 0 {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line_for("model_auto_compact_token_limit"),
                        0,
                        "CDX-CFG-022",
                        t!("rules.cdx_cfg_022.message", value = &num.to_string()),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_022.suggestion")),
                );
            }
        } else if !value.is_null() && !value.is_u64() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("model_auto_compact_token_limit"),
                    0,
                    "CDX-CFG-022",
                    t!("rules.cdx_cfg_022.type_error"),
                )
                .with_suggestion(t!("rules.cdx_cfg_022.suggestion")),
            );
        }
    }

    // CDX-CFG-023: Invalid granular approval_policy sub-field name
    if config.is_rule_enabled("CDX-CFG-023")
        && let Some(value) = value_at_path(&root, &["approval_policy", "granular"])
    {
        if let Some(obj) = value.as_object() {
            for key in obj.keys() {
                if !KNOWN_APPROVAL_POLICY_SUB_FIELDS.contains(&key.as_str()) {
                    diagnostics.push(
                        Diagnostic::warning(
                            path.to_path_buf(),
                            line_for("approval_policy"),
                            0,
                            "CDX-CFG-023",
                            format!(
                                "Unknown approval_policy sub-field '{}'. Valid sub-fields: {}",
                                key,
                                KNOWN_APPROVAL_POLICY_SUB_FIELDS.join(", ")
                            ),
                        )
                        .with_suggestion(
                            "Remove or rename the unknown sub-field in approval_policy."
                                .to_string(),
                        ),
                    );
                }
            }
        }
    }

    // CDX-CFG-024: the same reviewer enum appears at the root, on apps
    // (including _default), and since rust-v0.172.0 on individual tools.
    if config.is_rule_enabled("CDX-CFG-024") {
        let mut check = |parent: &Value, keys: &[&str]| {
            let Some(reviewer) = parent.get("approvals_reviewer") else {
                return;
            };
            if reviewer.is_null()
                || reviewer
                    .as_str()
                    .is_some_and(|s| VALID_APPROVALS_REVIEWER.contains(&s))
            {
                return;
            }
            let field = keys.join(".");
            let allowed = VALID_APPROVALS_REVIEWER.join(", ");
            let message = match reviewer.as_str() {
                Some(s) => format!("Invalid {field} value '{s}'. Must be one of: {allowed}"),
                None => format!(
                    "{field} must be a string, not {}",
                    value_type_name(reviewer)
                ),
            };
            let (line, column) = pos(&keys.iter().copied().map(Seg::Key).collect::<Vec<_>>());
            diagnostics.push(
                Diagnostic::warning(path.to_path_buf(), line, column, "CDX-CFG-024", message)
                    .with_suggestion(format!("Set {field} to one of: {allowed}.")),
            );
        };
        check(&root, &["approvals_reviewer"]);
        if let Some(apps) = root.get("apps").and_then(Value::as_object) {
            for (app_name, app) in apps {
                check(app, &["apps", app_name, "approvals_reviewer"]);
                if app_name != "_default"
                    && let Some(tools) = app.get("tools").and_then(Value::as_object)
                {
                    for (tool_name, tool) in tools {
                        check(
                            tool,
                            &["apps", app_name, "tools", tool_name, "approvals_reviewer"],
                        );
                    }
                }
            }
        }
    }

    // CDX-CFG-025: Invalid service_tier enum value
    if config.is_rule_enabled("CDX-CFG-025")
        && let Some(value) = value_at_path(&root, &["service_tier"])
    {
        if let Some(tier) = value.as_str() {
            if !VALID_SERVICE_TIERS.contains(&tier) {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line_for("service_tier"),
                        0,
                        "CDX-CFG-025",
                        format!(
                            "Invalid service_tier value '{}'. Must be one of: {}",
                            tier,
                            VALID_SERVICE_TIERS.join(", ")
                        ),
                    )
                    .with_suggestion("Set service_tier to 'flex' or 'fast'."),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("service_tier"),
                    0,
                    "CDX-CFG-025",
                    format!(
                        "service_tier must be a string, not {}",
                        value_type_name(value)
                    ),
                )
                .with_suggestion("Set service_tier to 'flex' or 'fast'."),
            );
        }
    }

    // CDX-CFG-030: Invalid web_search mode. Codex rust-v0.142.0 added the
    // `indexed` mode alongside the existing disabled/cached/live values.
    if config.is_rule_enabled("CDX-CFG-030")
        && let Some(value) = value_at_path(&root, &["web_search"])
    {
        if let Some(mode) = value.as_str() {
            if !VALID_WEB_SEARCH_MODES.contains(&mode) {
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line_for("web_search"),
                        0,
                        "CDX-CFG-030",
                        format!(
                            "Invalid web_search value '{}'. Must be one of: {}",
                            mode,
                            VALID_WEB_SEARCH_MODES.join(", ")
                        ),
                    )
                    .with_suggestion(format!(
                        "Set web_search to one of: {}.",
                        VALID_WEB_SEARCH_MODES.join(", ")
                    )),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("web_search"),
                    0,
                    "CDX-CFG-030",
                    format!(
                        "web_search must be a string, not {}",
                        value_type_name(value)
                    ),
                )
                .with_suggestion(format!(
                    "Set web_search to one of: {}.",
                    VALID_WEB_SEARCH_MODES.join(", ")
                )),
            );
        }
    }

    // CDX-CFG-026: unknown key in a permission profile's network table. A
    // profile is `[permissions.<name>]`; its network settings live in
    // `[permissions.<name>.network]` (learn.chatgpt.com/docs/permissions).
    if config.is_rule_enabled("CDX-CFG-026")
        && let Some(profiles) = value_at_path(&root, &["permissions"]).and_then(Value::as_object)
    {
        for (profile, settings) in profiles {
            let Some(network) = settings.get("network").and_then(Value::as_object) else {
                continue;
            };
            for key in network.keys() {
                if KNOWN_PERMISSIONS_NETWORK_KEYS.contains(&key.as_str()) {
                    continue;
                }
                let (line, column) = pos(&[
                    Seg::Key("permissions"),
                    Seg::Key(profile),
                    Seg::Key("network"),
                    Seg::Key(key),
                ]);
                diagnostics.push(
                    Diagnostic::info(
                        path.to_path_buf(),
                        line,
                        column,
                        "CDX-CFG-026",
                        t!(
                            "rules.cdx_cfg_026.message",
                            profile = profile.as_str(),
                            key = key.as_str(),
                            known = KNOWN_PERMISSIONS_NETWORK_KEYS.join(", ")
                        ),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_026.suggestion")),
                );
            }
        }
    }

    // CDX-CFG-027: Invalid windows.sandbox enum value
    if config.is_rule_enabled("CDX-CFG-027")
        && let Some(value) = value_at_path(&root, &["windows", "sandbox"])
    {
        if let Some(sandbox) = value.as_str() {
            if !VALID_WINDOWS_SANDBOX_VALUES.contains(&sandbox) {
                diagnostics.push(
                    Diagnostic::info(
                        path.to_path_buf(),
                        line_for("sandbox"),
                        0,
                        "CDX-CFG-027",
                        t!(
                            "rules.cdx_cfg_027.message",
                            value = sandbox,
                            valid = VALID_WINDOWS_SANDBOX_VALUES.join(", ")
                        ),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_027.suggestion")),
                );
            }
        } else if !value.is_null() {
            diagnostics.push(
                Diagnostic::info(
                    path.to_path_buf(),
                    line_for("sandbox"),
                    0,
                    "CDX-CFG-027",
                    t!(
                        "rules.cdx_cfg_027.type_error",
                        actual = value_type_name(value)
                    ),
                )
                .with_suggestion(t!("rules.cdx_cfg_027.suggestion")),
            );
        }
    }

    // CDX-CFG-028: Reject unsupported `bearer_token` inline field in mcp_servers.
    // Upstream: openai/codex#19294 - Codex runtime rejects inline bearer_token and
    // requires users to configure `bearer_token_env_var` instead. The field was
    // removed from the generated config schema in rust-v0.125.0.
    if config.is_rule_enabled("CDX-CFG-028")
        && let Some(mcp_servers) = value_at_path(&root, &["mcp_servers"])
        && let Some(servers) = mcp_servers.as_object()
    {
        for (server_name, server_cfg) in servers {
            if let Some(server_obj) = server_cfg.as_object()
                && server_obj.contains_key("bearer_token")
            {
                let line = find_bearer_token_line(content, server_name).unwrap_or(1);
                diagnostics.push(
                    Diagnostic::error(
                        path.to_path_buf(),
                        line,
                        0,
                        "CDX-CFG-028",
                        t!("rules.cdx_cfg_028.message", server = server_name.as_str()),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_028.suggestion")),
                );
            }
        }
    }

    // CDX-CFG-029: Codex 0.145 unified the V1 and V2 concurrency limit under
    // `[agents].max_concurrent_threads_per_session` and retained
    // `agents.max_threads` as a compatibility alias. Both forms must be
    // positive integers; zero, negative, fractional, and non-numeric values
    // fail config deserialization, and setting both names is a duplicate field.
    // The former max_threads + multi_agent_v2 incompatibility no longer applies.
    if config.is_rule_enabled("CDX-CFG-029") {
        let fields = ["max_concurrent_threads_per_session", "max_threads"];
        if fields
            .iter()
            .all(|field| value_at_path(&root, &["agents", field]).is_some())
        {
            let line = key_lines.get("max_threads").copied().unwrap_or(1);
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line,
                    0,
                    "CDX-CFG-029",
                    t!("rules.cdx_cfg_029_duplicate.message"),
                )
                .with_suggestion(t!("rules.cdx_cfg_029_duplicate.suggestion")),
            );
        }

        for field in fields {
            let Some(field_value) = value_at_path(&root, &["agents", field]) else {
                continue;
            };
            if field_value.as_u64().is_some_and(|value| value >= 1) {
                continue;
            }

            let line = key_lines.get(field).copied().unwrap_or(1);
            diagnostics.push(
                Diagnostic::error(
                    path.to_path_buf(),
                    line,
                    0,
                    "CDX-CFG-029",
                    t!("rules.cdx_cfg_029.message", field = field),
                )
                .with_suggestion(t!("rules.cdx_cfg_029.suggestion", field = field)),
            );
        }
    }

    // CDX-APP-001: tool approval modes for apps, MCP servers and plugin MCP
    // servers ("Supported values are `auto`, `prompt`, `writes`, and
    // `approve`").
    if config.is_rule_enabled("CDX-APP-001") {
        let mut modes: Vec<(Vec<Seg<'_>>, &Value)> = Vec::new();
        collect_approval_modes(&root, &mut modes);
        for (segs, mode) in modes {
            let field = segs
                .iter()
                .map(|seg| match seg {
                    Seg::Key(key) => (*key).to_string(),
                    Seg::Index(index) => index.to_string(),
                })
                .collect::<Vec<_>>()
                .join(".");
            let (line, column) = pos(&segs);
            let message = match mode.as_str() {
                Some(value) if VALID_DEFAULT_TOOLS_APPROVAL_MODES.contains(&value) => continue,
                Some(value) => t!(
                    "rules.cdx_app_001.message",
                    field = field.as_str(),
                    value = value
                ),
                None if mode.is_null() => continue,
                None => t!("rules.cdx_app_001.type_error", field = field.as_str()),
            };
            diagnostics.push(
                Diagnostic::error(path.to_path_buf(), line, column, "CDX-APP-001", message)
                    .with_suggestion(t!("rules.cdx_app_001.suggestion")),
            );
        }
    }

    // CDX-APP-002: Invalid skills configuration (must be an object)
    if config.is_rule_enabled("CDX-APP-002")
        && let Some(value) = value_at_path(&root, &["skills"])
    {
        if !value.is_object() && !value.is_null() {
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line_for("skills"),
                    0,
                    "CDX-APP-002",
                    t!("rules.cdx_app_002.type_error"),
                )
                .with_suggestion(t!("rules.cdx_app_002.suggestion")),
            );
        }
    }

    // CDX-APP-003: "In Codex 0.134.0 and later, `--profile` no longer reads
    // `[profiles.profile-name]` from `config.toml`, and the top-level
    // `profile = "profile-name"` selector is no longer supported."
    if config.is_rule_enabled("CDX-APP-003") {
        for key in ["profile", "profiles"] {
            if root.get(key).is_some() {
                let (line, column) = pos(&[Seg::Key(key)]);
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line,
                        column,
                        "CDX-APP-003",
                        if key == "profile" {
                            t!("rules.cdx_app_003.selector")
                        } else {
                            t!("rules.cdx_app_003.table")
                        },
                    )
                    .with_suggestion(t!("rules.cdx_app_003.suggestion")),
                );
            }
        }
    }

    // CDX-CFG-031: skills.max_context_tokens ("integer (positive)"; "Explicit
    // values are capped at `10000` tokens").
    if config.is_rule_enabled("CDX-CFG-031")
        && let Some(value) = value_at_path(&root, &["skills", "max_context_tokens"])
    {
        let (line, column) = pos(&[Seg::Key("skills"), Seg::Key("max_context_tokens")]);
        match value.as_u64() {
            Some(tokens) if tokens > SKILLS_MAX_CONTEXT_TOKENS_CAP => diagnostics.push(
                Diagnostic::info(
                    path.to_path_buf(),
                    line,
                    column,
                    "CDX-CFG-031",
                    t!(
                        "rules.cdx_cfg_031.capped",
                        value = tokens,
                        cap = SKILLS_MAX_CONTEXT_TOKENS_CAP
                    ),
                )
                .with_suggestion(t!("rules.cdx_cfg_031.suggestion")),
            ),
            Some(tokens) if tokens >= 1 => {}
            _ => diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line,
                    column,
                    "CDX-CFG-031",
                    t!("rules.cdx_cfg_031.invalid"),
                )
                .with_suggestion(t!("rules.cdx_cfg_031.suggestion")),
            ),
        }
    }

    // CDX-CFG-032: keys Codex ignores in a project-local .codex/config.toml.
    if config.is_rule_enabled("CDX-CFG-032")
        && let Some(dot_codex) = path.parent()
        && crate::rules::codex_files::codex_home().is_some()
        && !crate::rules::codex_files::is_codex_home(dot_codex, config.fs().as_ref())
        && let Some(root_obj) = root.as_object()
    {
        let app_003 = config.is_rule_enabled("CDX-APP-003");
        for key in IGNORED_IN_PROJECT_CONFIG {
            if !root_obj.contains_key(*key) || (app_003 && matches!(*key, "profile" | "profiles")) {
                continue;
            }
            let (line, column) = pos(&[Seg::Key(key)]);
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line,
                    column,
                    "CDX-CFG-032",
                    t!("rules.cdx_cfg_032.message", key = *key),
                )
                .with_suggestion(t!("rules.cdx_cfg_032.suggestion", key = *key)),
            );
        }
    }

    // CDX-CFG-033: permission profiles and the older sandbox settings do not
    // compose: "If `sandbox_mode` appears in any loaded config file ... Codex
    // uses those older sandbox settings instead of `default_permissions`."
    if config.is_rule_enabled("CDX-CFG-033") {
        let profiles_key = ["default_permissions", "permissions"]
            .into_iter()
            .find(|key| root.get(*key).is_some());
        let legacy_key = ["sandbox_mode", "sandbox_workspace_write"]
            .into_iter()
            .find(|key| root.get(*key).is_some());
        if let (Some(profiles_key), Some(legacy_key)) = (profiles_key, legacy_key) {
            let (line, column) = pos(&[Seg::Key(profiles_key)]);
            diagnostics.push(
                Diagnostic::warning(
                    path.to_path_buf(),
                    line,
                    column,
                    "CDX-CFG-033",
                    if root.get("sandbox_mode").is_some() {
                        t!("rules.cdx_cfg_033.shadowed", key = profiles_key)
                    } else {
                        t!(
                            "rules.cdx_cfg_033.mixed",
                            key = profiles_key,
                            legacy = legacy_key
                        )
                    },
                )
                .with_suggestion(t!("rules.cdx_cfg_033.suggestion")),
            );
        }
    }

    let profiles = value_at_path(&root, &["permissions"]).and_then(Value::as_object);

    // CDX-CFG-034: "Without an active proxy, profile domain rules do not
    // restrict direct network access."
    if config.is_rule_enabled("CDX-CFG-034")
        && let Some(profiles) = profiles
        && !network_proxy_enabled(&root)
    {
        for (profile, settings) in profiles {
            let network = settings.get("network");
            let enabled = network
                .and_then(|n| n.get("enabled"))
                .and_then(Value::as_bool)
                == Some(true);
            let has_domains = network
                .and_then(|n| n.get("domains"))
                .and_then(Value::as_object)
                .is_some_and(|domains| !domains.is_empty());
            if enabled && has_domains {
                let (line, column) = pos(&[
                    Seg::Key("permissions"),
                    Seg::Key(profile),
                    Seg::Key("network"),
                    Seg::Key("domains"),
                ]);
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line,
                        column,
                        "CDX-CFG-034",
                        t!("rules.cdx_cfg_034.message", profile = profile.as_str()),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_034.suggestion")),
                );
            }
        }
    }

    // CDX-CFG-035: "A profile can extend `:read-only`, `:workspace`, or another
    // named profile. It cannot extend `:danger-full-access`; Codex also rejects
    // unknown parents and inheritance cycles."
    if config.is_rule_enabled("CDX-CFG-035") {
        if let Some(profiles) = profiles {
            for (profile, settings) in profiles {
                let Some(parent) = settings.get("extends").and_then(Value::as_str) else {
                    continue;
                };
                let reason = if parent == ":danger-full-access" {
                    Some(t!("rules.cdx_cfg_035.danger").to_string())
                } else if parent.starts_with(':') && !EXTENDABLE_BUILTIN_PROFILES.contains(&parent)
                {
                    Some(t!("rules.cdx_cfg_035.unknown_builtin", parent = parent).to_string())
                } else if !parent.starts_with(':') && extends_cycle(profiles, profile) {
                    Some(t!("rules.cdx_cfg_035.cycle").to_string())
                } else {
                    None
                };
                if let Some(reason) = reason {
                    let (line, column) = pos(&[
                        Seg::Key("permissions"),
                        Seg::Key(profile),
                        Seg::Key("extends"),
                    ]);
                    diagnostics.push(
                        Diagnostic::error(
                            path.to_path_buf(),
                            line,
                            column,
                            "CDX-CFG-035",
                            t!(
                                "rules.cdx_cfg_035.message",
                                profile = profile.as_str(),
                                parent = parent,
                                reason = reason
                            ),
                        )
                        .with_suggestion(t!("rules.cdx_cfg_035.suggestion")),
                    );
                }
            }
        }
        if let Some(selected) =
            value_at_path(&root, &["default_permissions"]).and_then(Value::as_str)
            && selected.starts_with(':')
            && !BUILTIN_PERMISSION_PROFILES.contains(&selected)
        {
            let (line, column) = pos(&[Seg::Key("default_permissions")]);
            let mut diagnostic = Diagnostic::error(
                path.to_path_buf(),
                line,
                column,
                "CDX-CFG-035",
                t!("rules.cdx_cfg_035.default", value = selected),
            )
            .with_suggestion(t!("rules.cdx_cfg_035.suggestion"));
            // Unsafe: the profile Codex applies changes from none (rejected)
            // to the closest built-in.
            if is_toml
                && let Some(closest) =
                    crate::rules::find_closest_value(selected, BUILTIN_PERMISSION_PROFILES)
                // The value of the top-level key as the parser located it (a
                // table can hold a key of the same name), edited when it is
                // one quoted string that reads the same between its quotes.
                && let Some(span) = toml_spans
                    .as_ref()
                    .and_then(|spans| spans.value_span(&[Seg::Key("default_permissions")]))
                && let Some(written) = content.get(span.clone())
                && written.len() >= 2
                && (written.starts_with('"') && written.ends_with('"')
                    || written.starts_with('\'') && written.ends_with('\''))
                && written.get(1..written.len() - 1) == Some(selected)
            {
                diagnostic = diagnostic.with_fix(Fix::replace(
                    span.start + 1,
                    span.end - 1,
                    closest,
                    t!("rules.cdx_cfg_035.fix", value = closest),
                    false,
                ));
            }
            diagnostics.push(diagnostic);
        }
    }

    // CDX-CFG-036: Codex checks a non-empty `http_headers_helper_env_vars`
    // list in every enabled config layer before the layers merge
    // (`validate_http_headers_helper_grants` in codex-rs/config/src/
    // mcp_header_helper.rs @ rust-v0.174.0), and each failure is a
    // configuration load error: "A nonempty list requires the URL and absolute
    // helper path in the same user or administrator entry." An empty list
    // needs none of this ("Set an empty list to clear an inherited grant").
    // The entry checks are errors. The project-layer check is a warning,
    // because agnix can only guess the layer from where the file sits.
    if config.is_rule_enabled("CDX-CFG-036")
        && codex_0174_or_unpinned(config)
        && let Some(servers) = value_at_path(&root, &["mcp_servers"]).and_then(Value::as_object)
    {
        // The same test CDX-CFG-032 uses: a Codex config outside the Codex
        // home is taken for a project layer.
        let project_config = path.parent().is_some_and(|dot_codex| {
            crate::rules::codex_files::codex_home().is_some()
                && !crate::rules::codex_files::is_codex_home(dot_codex, config.fs().as_ref())
        });
        const GRANT: &str = "http_headers_helper_env_vars";
        for (server, entry) in servers {
            let Some(names) = entry
                .get(GRANT)
                .filter(|value| !value.is_null() && !value.as_array().is_some_and(Vec::is_empty))
            else {
                continue;
            };
            let at = |field: &'static str| {
                vec![
                    Seg::Key("mcp_servers"),
                    Seg::Key(server.as_str()),
                    Seg::Key(field),
                ]
            };
            let server = server.as_str();
            if project_config {
                // The location test is a heuristic: a user config kept in a
                // dotfiles repository and linked into the Codex home looks
                // like a project layer. So this is a warning that says when
                // it applies; the entry checks below hold for either layer.
                let (line, column) = pos(&at(GRANT));
                diagnostics.push(
                    Diagnostic::warning(
                        path.to_path_buf(),
                        line,
                        column,
                        "CDX-CFG-036",
                        t!("rules.cdx_cfg_036.project", server = server),
                    )
                    .with_suggestion(t!("rules.cdx_cfg_036.suggestion_project")),
                );
            }
            let mut problems: Vec<(Vec<Seg<'_>>, String)> = Vec::new();
            if entry.get("url").and_then(Value::as_str).is_none() {
                problems.push((
                    at(GRANT),
                    t!("rules.cdx_cfg_036.no_url", server = server).to_string(),
                ));
            }
            match entry.get("http_headers_helper").and_then(Value::as_str) {
                Some(helper) if is_absolute_helper_path(helper) => {}
                Some(helper) => problems.push((
                    at("http_headers_helper"),
                    t!(
                        "rules.cdx_cfg_036.relative_helper",
                        server = server,
                        path = helper
                    )
                    .to_string(),
                )),
                None => problems.push((
                    at(GRANT),
                    t!("rules.cdx_cfg_036.no_helper", server = server).to_string(),
                )),
            }
            match names.as_array() {
                Some(items) => {
                    for (index, item) in items.iter().enumerate() {
                        let valid = item
                            .as_str()
                            .is_some_and(|name| !name.is_empty() && !name.contains(['=', '\0']));
                        if valid {
                            continue;
                        }
                        let shown = item.as_str().map_or_else(
                            || item.to_string(),
                            |name| format!("\"{}\"", name.escape_debug()),
                        );
                        let mut segs = at(GRANT);
                        segs.push(Seg::Index(index));
                        problems.push((
                            segs,
                            t!(
                                "rules.cdx_cfg_036.invalid_name",
                                server = server,
                                name = shown
                            )
                            .to_string(),
                        ));
                    }
                }
                None => problems.push((
                    at(GRANT),
                    t!(
                        "rules.cdx_cfg_036.not_list",
                        server = server,
                        actual = value_type_name(names)
                    )
                    .to_string(),
                )),
            }
            for (segs, message) in problems {
                let (line, column) = pos(&segs);
                diagnostics.push(
                    Diagnostic::error(path.to_path_buf(), line, column, "CDX-CFG-036", message)
                        .with_suggestion(t!("rules.cdx_cfg_036.suggestion")),
                );
            }
        }
    }

    // CDX-HK-*: inline [hooks] tables use the same event structure as
    // hooks.json. Only the TOML config is a real Codex layer.
    if let (Some(hooks), Some(spans)) = (root.get("hooks"), toml_spans.as_ref()) {
        let check = HookCheck {
            path,
            content,
            spans: HookSpans::Toml(spans),
            layer: HookLayer::ConfigToml,
        };
        check_hook_events(
            hooks,
            &[Seg::Key("hooks")],
            &check,
            config,
            &mut diagnostics,
        );
    }

    diagnostics
}

/// Every tool approval mode setting in a Codex config, with its key path:
/// `apps.<id>.default_tools_approval_mode`, `apps.<id>.tools.<tool>.approval_mode`,
/// the same under `mcp_servers.<id>` and `plugins.<plugin>.mcp_servers.<id>`,
/// and `apps._default.default_tools_approval_mode`.
fn collect_approval_modes<'a>(root: &'a Value, out: &mut Vec<(Vec<Seg<'a>>, &'a Value)>) {
    fn entries<'a>(
        base: Vec<Seg<'a>>,
        table: Option<&'a serde_json::Map<String, Value>>,
        out: &mut Vec<(Vec<Seg<'a>>, &'a Value)>,
    ) {
        let Some(table) = table else {
            return;
        };
        for (name, entry) in table {
            let Some(entry) = entry.as_object() else {
                continue;
            };
            let mut entry_path = base.clone();
            entry_path.push(Seg::Key(name.as_str()));
            if let Some(mode) = entry.get("default_tools_approval_mode") {
                let mut segs = entry_path.clone();
                segs.push(Seg::Key("default_tools_approval_mode"));
                out.push((segs, mode));
            }
            if let Some(tools) = entry.get("tools").and_then(Value::as_object) {
                for (tool, settings) in tools {
                    if let Some(mode) = settings.get("approval_mode") {
                        let mut segs = entry_path.clone();
                        segs.push(Seg::Key("tools"));
                        segs.push(Seg::Key(tool.as_str()));
                        segs.push(Seg::Key("approval_mode"));
                        out.push((segs, mode));
                    }
                }
            }
        }
    }
    entries(
        vec![Seg::Key("apps")],
        root.get("apps").and_then(Value::as_object),
        out,
    );
    entries(
        vec![Seg::Key("mcp_servers")],
        root.get("mcp_servers").and_then(Value::as_object),
        out,
    );
    if let Some(plugins) = root.get("plugins").and_then(Value::as_object) {
        for (plugin, settings) in plugins {
            entries(
                vec![
                    Seg::Key("plugins"),
                    Seg::Key(plugin.as_str()),
                    Seg::Key("mcp_servers"),
                ],
                settings.get("mcp_servers").and_then(Value::as_object),
                out,
            );
        }
    }
}

/// `features.network_proxy` enabled (a boolean, or a table not set to
/// `enabled = false`).
fn network_proxy_enabled(root: &Value) -> bool {
    match value_at_path(root, &["features", "network_proxy"]) {
        Some(Value::Bool(enabled)) => *enabled,
        Some(Value::Object(table)) => table.get("enabled").and_then(Value::as_bool) != Some(false),
        _ => false,
    }
}

/// Whether following `extends` from `start` returns to a profile already
/// visited, using only the profiles in this file.
fn extends_cycle(profiles: &serde_json::Map<String, Value>, start: &str) -> bool {
    let mut seen = HashSet::new();
    let mut current = start;
    while seen.insert(current.to_string()) {
        let Some(parent) = profiles
            .get(current)
            .and_then(|settings| settings.get("extends"))
            .and_then(Value::as_str)
        else {
            return false;
        };
        if parent.starts_with(':') {
            return false;
        }
        if parent == start {
            return true;
        }
        current = parent;
    }
    false
}

fn value_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

struct CodexConfigParseError {
    line: usize,
    column: usize,
    message: String,
}

fn parse_codex_config_value(path: &Path, content: &str) -> Result<Value, CodexConfigParseError> {
    let extension = path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "toml" => {
            let parsed = parse_codex_toml(content);
            if let Some(parse_error) = parsed.parse_error {
                return Err(CodexConfigParseError {
                    line: parse_error.line.max(1),
                    column: parse_error.column,
                    message: parse_error.message,
                });
            }

            let table: toml::Table =
                toml::from_str(content).map_err(|error| CodexConfigParseError {
                    line: 1,
                    column: 0,
                    message: error.to_string(),
                })?;
            serde_json::to_value(table).map_err(|error| CodexConfigParseError {
                line: 1,
                column: 0,
                message: error.to_string(),
            })
        }
        "json" => serde_json::from_str::<Value>(content).map_err(|error| CodexConfigParseError {
            line: error.line().max(1),
            column: json_error_column(content, &error),
            message: error.to_string(),
        }),
        "yaml" | "yml" => {
            let yaml: serde_yaml::Value =
                serde_yaml::from_str(content).map_err(|error| CodexConfigParseError {
                    line: error.location().map_or(1, |loc| loc.line().max(1)),
                    column: error.location().map_or(0, |loc| loc.column()),
                    message: error.to_string(),
                })?;
            serde_json::to_value(yaml).map_err(|error| CodexConfigParseError {
                line: 1,
                column: 0,
                message: error.to_string(),
            })
        }
        _ => Err(CodexConfigParseError {
            line: 1,
            column: 0,
            message: "unsupported Codex config file extension".to_string(),
        }),
    }
}

fn value_at_path<'a>(root: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = root;
    for segment in path {
        current = current.get(*segment)?;
    }
    Some(current)
}

/// When `cdx_cfg_028_active` is true, `bearer_token` inside `mcp_servers.*`
/// is suppressed here because CDX-CFG-028 emits a more specific diagnostic.
/// When the user has disabled CDX-CFG-028, fall back to reporting it via the
/// generic unknown-key path so the field doesn't silently pass.
fn collect_unknown_codex_keys(
    root: &Value,
    cdx_cfg_028_active: bool,
    config: &PerFileLintConfig<'_>,
) -> Vec<String> {
    let mut unknown = Vec::new();
    let Some(root_obj) = root.as_object() else {
        return unknown;
    };

    for key in root_obj.keys() {
        // Single source of truth lives in schemas/codex.rs so the TOML and
        // JSON/YAML backends can never drift on the top-level allow-list.
        if !crate::schemas::codex::is_known_top_level_key(key.as_str()) {
            unknown.push(key.clone());
        }
    }

    if let Some(features) = root_obj.get("features").and_then(Value::as_object) {
        for key in features.keys() {
            if !known_feature(key, config) {
                unknown.push(format!("features.{key}"));
            }
        }
    }

    if let Some(tui) = root_obj.get("tui").and_then(Value::as_object) {
        for key in tui.keys() {
            if !known_tui_key(key, config) {
                unknown.push(format!("tui.{key}"));
            }
        }
    }

    if let Some(shell) = root_obj
        .get("shell_environment_policy")
        .and_then(Value::as_object)
    {
        for key in shell.keys() {
            if !KNOWN_SHELL_ENVIRONMENT_POLICY_KEYS.contains(&key.as_str()) {
                unknown.push(format!("shell_environment_policy.{key}"));
            }
        }
    }

    if let Some(sandbox) = root_obj
        .get("sandbox_workspace_write")
        .and_then(Value::as_object)
    {
        for key in sandbox.keys() {
            if !KNOWN_SANDBOX_WORKSPACE_WRITE_KEYS.contains(&key.as_str()) {
                unknown.push(format!("sandbox_workspace_write.{key}"));
            }
        }
    }

    if let Some(mcp_servers) = root_obj.get("mcp_servers").and_then(Value::as_object) {
        for (server_name, server_cfg) in mcp_servers {
            if let Some(server_obj) = server_cfg.as_object() {
                for key in server_obj.keys() {
                    // `bearer_token` is handled by CDX-CFG-028 with a more
                    // specific "use bearer_token_env_var" message - skip it
                    // here to avoid double-reporting the same line. If the
                    // user has disabled CDX-CFG-028 we fall through so the
                    // generic unknown-key path still flags it.
                    if key == "bearer_token" && cdx_cfg_028_active {
                        continue;
                    }
                    if !known_mcp_server_key(key, config) {
                        unknown.push(format!("mcp_servers.{server_name}.{key}"));
                    }
                }
            }
        }
    }

    if let Some(apps) = root_obj.get("apps").and_then(Value::as_object) {
        for (app_name, app_cfg) in apps {
            if app_name == "_default" {
                if let Some(default_obj) = app_cfg.as_object() {
                    for key in default_obj.keys() {
                        if !KNOWN_APPS_DEFAULT_KEYS.contains(&key.as_str()) {
                            unknown.push(format!("apps._default.{key}"));
                        }
                    }
                }
                continue;
            }

            if let Some(app_obj) = app_cfg.as_object() {
                for key in app_obj.keys() {
                    if !KNOWN_APP_CONFIG_KEYS.contains(&key.as_str()) {
                        unknown.push(format!("apps.{app_name}.{key}"));
                    }
                }

                if let Some(tools_obj) = app_obj.get("tools").and_then(Value::as_object) {
                    for (tool_name, tool_cfg) in tools_obj {
                        if let Some(tool_obj) = tool_cfg.as_object() {
                            for key in tool_obj.keys() {
                                if !KNOWN_APP_TOOL_CONFIG_KEYS.contains(&key.as_str()) {
                                    unknown
                                        .push(format!("apps.{app_name}.tools.{tool_name}.{key}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    unknown.sort();
    unknown.dedup();
    unknown
}

/// Whether a CDX-CFG-010 path (`mcp_servers.<name>.env.<KEY>`, ...) is a
/// secret that MCP-018 or MCP-028 already reports on that server.
fn mcp_server_secret_reported(
    root: &Value,
    secret_path: &str,
    config: &PerFileLintConfig<'_>,
) -> bool {
    let Some(rest) = secret_path.strip_prefix("mcp_servers.") else {
        return false;
    };
    let Some(servers) = root.get("mcp_servers").and_then(Value::as_object) else {
        return false;
    };
    servers.iter().any(|(name, server)| {
        rest.strip_prefix(name.as_str())
            .and_then(|field| field.strip_prefix('.'))
            .is_some_and(|field| {
                let field: Vec<&str> = field.split('.').collect();
                crate::rules::mcp_servers::mcp_reports_server_secret(name, server, &field, config)
            })
    })
}

/// Collect the path and the value of each string in the config that looks like
/// a secret. A string in an array belongs to the key that holds the array. The
/// value is for finding its line; it must not reach a message.
fn collect_hardcoded_secrets<'a>(
    value: &'a Value,
    key: &str,
    path: &str,
    out: &mut Vec<(String, &'a str)>,
) {
    match value {
        Value::String(text) if seems_hardcoded_secret(key, text) => {
            out.push((path.to_string(), text));
        }
        Value::Object(map) => {
            for (key, nested_value) in map {
                let next = if path.is_empty() {
                    key.to_string()
                } else {
                    format!("{path}.{key}")
                };
                collect_hardcoded_secrets(nested_value, key, &next, out);
            }
        }
        Value::Array(values) => {
            for nested_value in values {
                collect_hardcoded_secrets(nested_value, key, path, out);
            }
        }
        _ => {}
    }
}

fn seems_hardcoded_secret(key: &str, value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with('$')
        || trimmed.starts_with("${")
        || trimmed.starts_with("env:")
        || trimmed.contains("${")
    {
        return false;
    }

    // A key is a word of its own: `sk-` also ends "task-", "disk-" and "risk-".
    let has_sk_key = trimmed
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .any(|word| word.starts_with("sk-") && word.len() >= 20);
    if has_sk_key {
        return true;
    }

    let sensitive_key = [
        "api_key",
        "apikey",
        "secret",
        "token",
        "password",
        "bearer",
        "credential",
    ]
    .iter()
    .any(|needle| key.to_ascii_lowercase().contains(needle));
    if !sensitive_key {
        return false;
    }

    let has_letter = trimmed.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    trimmed.len() >= 12 && has_letter && has_digit
}

fn is_suspicious_fallback_filename(filename: &str) -> bool {
    filename.contains('/') || filename.contains('\\') || is_windows_absolute_path(filename)
}

/// Whether an `http_headers_helper` value is an absolute path on Unix
/// (`/usr/bin/helper`) or on Windows (`C:\tools\helper.exe`, a UNC path).
/// Codex asks `Path::is_absolute` on the machine that loads the config; a
/// config written for the other platform is not reported.
fn is_absolute_helper_path(value: &str) -> bool {
    value.starts_with('/') || value.starts_with("\\\\") || is_windows_absolute_path(value)
}

fn is_windows_absolute_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Find the 1-indexed line of `bearer_token =` under `[mcp_servers.<name>]`.
///
/// CDX-CFG-028 needs a line number that points at the offending line rather than
/// line 1. The flat `build_key_line_map` cannot distinguish between multiple
/// servers (multiple `bearer_token` keys collide), so this scanner walks the
/// content, finds the `[mcp_servers.<server_name>]` table header, and returns
/// the line of the first `bearer_token =` before the next `[` section header or
/// EOF. Returns `None` if the table header or the key can't be located.
fn find_bearer_token_line(content: &str, server_name: &str) -> Option<usize> {
    // Accept either `[mcp_servers.foo]` or `[mcp_servers."foo"]`.
    // Be strict about the boundary so `mcp_servers.foo_bar` doesn't match when
    // looking for `foo`.
    let header_plain = format!("[mcp_servers.{server_name}]");
    let header_quoted = format!("[mcp_servers.\"{server_name}\"]");
    let mut in_section = false;
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            let trimmed_no_ws = trimmed.trim();
            in_section =
                trimmed_no_ws == header_plain.as_str() || trimmed_no_ws == header_quoted.as_str();
            continue;
        }
        if in_section {
            // Match bare `bearer_token = ...` or quoted `"bearer_token" = ...`.
            // Reject `bearer_token_env_var` and any other extension.
            let stripped = trimmed.trim_end();
            let rest = stripped
                .strip_prefix("bearer_token")
                .or_else(|| stripped.strip_prefix("\"bearer_token\""));
            if let Some(rest) = rest
                && rest.trim_start().starts_with('=')
            {
                return Some(idx + 1);
            }
        }
    }
    None
}

/// Build a map of TOML key names to their 1-indexed line numbers in a single pass.
///
/// Scans each line for a key followed by `=` (the TOML key-value separator).
/// Extracts keys by finding '=' positions; indexing is safe because find() returns
/// char-boundary positions in valid UTF-8. Handles both bare keys and simple quoted keys
/// (e.g., `"approvalMode"`), stripping quotes to normalize lookups. Prevents partial
/// matches by extracting only up to `=` (e.g., `approvalMode` will not match
/// `approvalModeExtra`).
///
/// Returns only the first occurrence of each key, which matches TOML semantics.
fn build_key_line_map(content: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for (i, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        // Extract the key portion: everything up to `=` or whitespace before `=`
        if let Some(eq_pos) = trimmed.find('=') {
            let key_part = trimmed[..eq_pos].trim_end();

            // Handle both bare keys and simple quoted keys.
            let key = if key_part.starts_with('"') && key_part.ends_with('"') && key_part.len() >= 2
            {
                key_part[1..key_part.len() - 1].to_string()
            } else {
                key_part.to_string()
            };

            // Only record the first occurrence (TOML spec: duplicate keys are errors)
            if !key.is_empty() && !map.contains_key(&key) {
                map.insert(key, i + 1);
            }
        }
    }
    map
}

/// Find the 1-indexed line number of a TOML key in the content.
///
/// Uses `strip_prefix` for UTF-8 safety and verifies the next non-whitespace
/// character is `=` to prevent partial key matches (e.g., `approvalMode`
/// does not match `approvalModeExtra`).
///
/// Production code uses `build_key_line_map` for single-pass efficiency;
/// this function is retained for targeted lookups in tests.
#[cfg(test)]
fn find_key_line(content: &str, key: &str) -> Option<usize> {
    for (i, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(after) = trimmed.strip_prefix(key) {
            if after.trim_start().starts_with('=') {
                return Some(i + 1);
            }
        }
    }
    None
}

/// CDX-AG-003: the vague, project-independent rules Codex's guidance warns
/// about ("A short, accurate AGENTS.md is more useful than a long file full of
/// vague rules"). The phrase list is an agnix heuristic; it no longer reuses the
/// Claude memory list of model-behavior phrases ("be helpful", "think step by
/// step"), which Codex does not address.
fn count_vague_rules(content: &str) -> usize {
    static VAGUE: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    let patterns = VAGUE.get_or_init(|| {
        [
            r"(?i)\bfollow\s+(?:the\s+)?(?:best\s+practices|coding\s+standards|clean\s+code)\b",
            r"(?i)\bwrite\s+(?:clean|good|high[- ]quality|maintainable|readable)\b[\w\s,]*\bcode\b",
            r"(?i)\bkeep\s+(?:the\s+)?code\s+(?:clean|simple|readable|tidy)\b",
            r"(?i)\bbe\s+careful\b",
            r"(?i)\buse\s+common\s+sense\b",
        ]
        .iter()
        .map(|pattern| regex::Regex::new(pattern).expect("valid CDX-AG-003 pattern"))
        .collect()
    });
    content
        .lines()
        .map(|line| {
            patterns
                .iter()
                .filter(|pattern| pattern.is_match(line))
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LintConfig;
    use crate::diagnostics::DiagnosticLevel;

    fn validate_config(content: &str) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(
            Path::new(".codex/config.toml"),
            content,
            &LintConfig::default(),
        )
    }

    fn validate_config_json(content: &str) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(
            Path::new(".codex/config.json"),
            content,
            &LintConfig::default(),
        )
    }

    fn validate_config_with_config(content: &str, config: &LintConfig) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(Path::new(".codex/config.toml"), content, config)
    }

    fn validate_config_at_path(path: &str, content: &str) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(Path::new(path), content, &LintConfig::default())
    }

    fn validate_claude_md(path: &str, content: &str) -> Vec<Diagnostic> {
        let validator = CodexValidator;
        validator.validate(Path::new(path), content, &LintConfig::default())
    }

    fn rules_of(diagnostics: &[Diagnostic], prefix: &str) -> Vec<(String, usize, usize)> {
        diagnostics
            .iter()
            .filter(|d| d.rule.starts_with(prefix))
            .map(|d| (d.rule.clone(), d.line, d.column))
            .collect()
    }

    // ===== Vendor-survey Codex config rules =====

    #[test]
    fn test_cdx_app_001_accepts_writes_and_checks_mcp_and_plugins() {
        let content = r#"
[apps.github]
default_tools_approval_mode = "writes"

[apps._default]
default_tools_approval_mode = "prompt"

[mcp_servers.docs]
url = "https://example.com/mcp"
default_tools_approval_mode = "manual"

[mcp_servers.docs.tools.search]
approval_mode = "approve"

[plugins."my-plugin".mcp_servers.docs]
default_tools_approval_mode = 3
"#;
        let diagnostics = validate_config(content);
        let app_001 = rules_of(&diagnostics, "CDX-APP-001");
        assert_eq!(app_001.len(), 2, "{diagnostics:?}");
        assert_eq!(app_001[0].1, 10);
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-CFG-006"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn test_cdx_cfg_031_skills_max_context_tokens() {
        assert!(
            rules_of(
                &validate_config("[skills]\nmax_context_tokens = 4000\n"),
                "CDX-CFG-031"
            )
            .is_empty()
        );
        let capped = validate_config("[skills]\nmax_context_tokens = 20000\n");
        let capped: Vec<_> = capped.iter().filter(|d| d.rule == "CDX-CFG-031").collect();
        assert_eq!(capped.len(), 1);
        assert_eq!(capped[0].level, DiagnosticLevel::Info);
        assert_eq!(capped[0].line, 2);
        let invalid = validate_config("[skills]\nmax_context_tokens = 0\n");
        assert!(
            invalid
                .iter()
                .any(|d| d.rule == "CDX-CFG-031" && d.level == DiagnosticLevel::Warning)
        );
    }

    #[test]
    fn test_cdx_cfg_032_project_config_ignored_keys() {
        // `.codex/config.toml` relative to the project is a project layer.
        let content = "model = \"gpt-5\"\nmodel_provider = \"azure\"\nnotify = [\"notify-send\"]\n\n[otel]\nenvironment = \"dev\"\n";
        let cfg_032 = rules_of(&validate_config(content), "CDX-CFG-032");
        let lines: Vec<_> = cfg_032.iter().map(|(_, line, _)| *line).collect();
        assert_eq!(lines, [2, 3, 5], "{cfg_032:?}");
        // The user config in the Codex home is not a project layer.
        if let Some(home) = crate::rules::codex_files::codex_home() {
            let user = home.join("config.toml");
            let diagnostics = CodexValidator.validate(&user, content, &LintConfig::default());
            assert!(rules_of(&diagnostics, "CDX-CFG-032").is_empty());
        }
    }

    #[test]
    fn test_cdx_cfg_033_permission_profiles_and_legacy_sandbox() {
        let shadowed = "default_permissions = \":workspace\"\nsandbox_mode = \"read-only\"\n";
        let diagnostics = validate_config(shadowed);
        let cfg_033: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-033")
            .collect();
        assert_eq!(cfg_033.len(), 1);
        assert_eq!(cfg_033[0].line, 1);
        assert!(cfg_033[0].message.contains("sandbox_mode is set"));
        let mixed = "default_permissions = \":workspace\"\n\n[sandbox_workspace_write]\nnetwork_access = true\n";
        assert_eq!(rules_of(&validate_config(mixed), "CDX-CFG-033").len(), 1);
        assert!(
            rules_of(
                &validate_config("default_permissions = \":workspace\"\n"),
                "CDX-CFG-033"
            )
            .is_empty()
        );
    }

    #[test]
    fn test_cdx_cfg_034_domains_without_network_proxy() {
        let content = r#"default_permissions = "project-edit"

[permissions.project-edit.network]
enabled = true

[permissions.project-edit.network.domains]
"api.openai.com" = "allow"
"#;
        let cfg_034 = rules_of(&validate_config(content), "CDX-CFG-034");
        assert_eq!(cfg_034.len(), 1);
        assert_eq!(cfg_034[0].1, 6);
        let with_proxy = format!("{content}\n[features]\nnetwork_proxy = true\n");
        assert!(rules_of(&validate_config(&with_proxy), "CDX-CFG-034").is_empty());
    }

    #[test]
    fn test_cdx_cfg_035_extends_and_default_permissions() {
        let content = r#"default_permissions = ":workspaces"

[permissions.a]
extends = ":danger-full-access"

[permissions.b]
extends = "c"

[permissions.c]
extends = "b"

[permissions.d]
extends = ":workspace"

[permissions.e]
extends = "defined-in-another-layer"
"#;
        let diagnostics = validate_config(content);
        let cfg_035 = rules_of(&diagnostics, "CDX-CFG-035");
        let lines: Vec<_> = cfg_035.iter().map(|(_, line, _)| *line).collect();
        assert_eq!(lines, [4, 7, 10, 1], "{diagnostics:?}");
        // The default_permissions typo has an unsafe fix that still parses.
        let fix = diagnostics
            .iter()
            .find(|d| d.rule == "CDX-CFG-035" && d.line == 1)
            .and_then(|d| d.fixes.first())
            .expect("fix");
        assert!(!fix.safe);
        let mut fixed = content.to_string();
        fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
        assert!(fixed.starts_with("default_permissions = \":workspace\"\n"));
        assert!(toml::from_str::<toml::Table>(&fixed).is_ok());
    }

    #[test]
    fn test_cdx_cfg_036_header_helper_environment_grants() {
        // `validate_http_headers_helper_grants` (codex-rs/config/src/
        // mcp_header_helper.rs @ rust-v0.174.0). The user config lives in the
        // Codex home; without a known home no file is a project layer, so the
        // same-entry checks apply to any path.
        let user = crate::rules::codex_files::codex_home().map_or_else(
            || std::path::PathBuf::from(".codex/config.toml"),
            |home| home.join("config.toml"),
        );
        let user_rules = |content: &str, version: Option<&str>| {
            let mut config = LintConfig::default();
            config.tool_versions_mut().codex = version.map(str::to_owned);
            let diagnostics = CodexValidator.validate(&user, content, &config);
            diagnostics
                .into_iter()
                .filter(|d| d.rule == "CDX-CFG-036")
                .collect::<Vec<_>>()
        };
        let entry = |rest: &str| format!("[mcp_servers.gateway]\n{rest}");

        // Nearest valid inputs: the three settings together, with a Unix, a
        // Windows drive or a UNC helper path; an empty list, which needs no
        // URL and no absolute path; and a shell-command helper with no list.
        for valid in [
            "url = \"https://example.com/mcp\"\nhttp_headers_helper = \"/usr/local/bin/mcp-headers\"\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\", \"lower_case-1\"]\n",
            "url = \"https://example.com/mcp\"\nhttp_headers_helper = 'C:\\tools\\mcp-headers.exe'\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n",
            "url = \"https://example.com/mcp\"\nhttp_headers_helper = 'C:/tools/mcp-headers.exe'\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n",
            "url = \"https://example.com/mcp\"\nhttp_headers_helper = '\\\\host\\share\\mcp-headers.exe'\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n",
            "http_headers_helper = \"./mcp-headers\"\nhttp_headers_helper_env_vars = []\n",
            "http_headers_helper_env_vars = []\n",
            "url = \"https://example.com/mcp\"\nhttp_headers_helper = \"mcp-headers --json\"\n",
        ] {
            let found = user_rules(&entry(valid), None);
            assert!(found.is_empty(), "{valid}: {found:?}");
        }

        // No URL in the entry: reported at the list.
        let found = user_rules(
            &entry(
                "http_headers_helper = \"/usr/local/bin/mcp-headers\"\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n",
            ),
            None,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].line, 3);
        assert_eq!(found[0].level, DiagnosticLevel::Error);
        assert!(found[0].message.contains("url"), "{}", found[0].message);

        // A helper that is not an absolute path: reported at the helper.
        for helper in [
            "./mcp-headers",
            "~/bin/mcp-headers",
            "mcp-headers",
            "bin\\\\mcp-headers.exe",
        ] {
            let found = user_rules(
                &entry(&format!(
                    "url = \"https://example.com/mcp\"\nhttp_headers_helper = \"{helper}\"\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n"
                )),
                None,
            );
            assert_eq!(found.len(), 1, "{helper}: {found:?}");
            assert_eq!(found[0].line, 3, "{helper}");
            assert!(
                found[0].message.contains("is not an absolute path"),
                "{}",
                found[0].message
            );
        }

        // No helper at all, and a helper of the wrong type.
        for helper in ["", "http_headers_helper = 5\n"] {
            let found = user_rules(
                &entry(&format!(
                    "url = \"https://example.com/mcp\"\n{helper}http_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n"
                )),
                None,
            );
            assert_eq!(found.len(), 1, "{helper}: {found:?}");
            assert!(
                found[0].message.contains("needs http_headers_helper"),
                "{}",
                found[0].message
            );
        }

        // Names: empty, with '=', with NUL, or not a string. One report each.
        let found = user_rules(
            &entry(
                "url = \"https://example.com/mcp\"\nhttp_headers_helper = \"/usr/local/bin/mcp-headers\"\nhttp_headers_helper_env_vars = [\"OK\", \"\", \"A=B\", \"A\\u0000B\", 5]\n",
            ),
            None,
        );
        assert_eq!(found.len(), 4, "{found:?}");
        assert!(found.iter().all(|d| d.line == 4), "{found:?}");
        for needle in ["\"\"", "\"A=B\"", "\"A\\0B\"", " 5 "] {
            assert!(
                found.iter().any(|d| d.message.contains(needle)),
                "{needle}: {found:?}"
            );
        }
        assert!(found.iter().all(|d| !d.message.contains("\"OK\"")));

        // Not a list.
        let found = user_rules(
            &entry(
                "url = \"https://example.com/mcp\"\nhttp_headers_helper = \"/usr/local/bin/mcp-headers\"\nhttp_headers_helper_env_vars = \"CORP_TOKEN_HOME\"\n",
            ),
            None,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].message.contains("list"), "{}", found[0].message);

        // Every failed condition of one entry is reported.
        let broken = entry("http_headers_helper_env_vars = [\"A=B\"]\n");
        assert_eq!(user_rules(&broken, None).len(), 3);

        // Codex before 0.174.0 does not read the key (CDX-CFG-006 reports it).
        assert!(user_rules(&broken, Some("0.173.0")).is_empty());
        assert_eq!(user_rules(&broken, Some("0.174.0")).len(), 3);
        assert_eq!(user_rules(&broken, Some("rust-v0.174.0")).len(), 3);
        // A release line: 0.173 names no release that reads the key, 0.174
        // does. A bare major or an unreadable pin can name 0.174.0 or later.
        assert!(user_rules(&broken, Some("0.173")).is_empty());
        for version in ["0.174", "0", "latest"] {
            assert_eq!(user_rules(&broken, Some(version)).len(), 3, "{version}");
        }
        // Every entry report is an error.
        assert!(
            user_rules(&broken, None)
                .iter()
                .all(|d| d.level == DiagnosticLevel::Error)
        );
    }

    #[test]
    fn test_cdx_cfg_036_project_config_grant() {
        // "requires user or administrator config": in a project layer a
        // non-empty list is rejected however complete the entry is. agnix
        // guesses the layer from where the file sits, and a user config kept
        // in a dotfiles repository sits outside the Codex home too, so this
        // is a warning that names the condition. An empty list is accepted.
        if crate::rules::codex_files::codex_home().is_none() {
            return;
        }
        let complete = "[mcp_servers.gateway]\nurl = \"https://example.com/mcp\"\nhttp_headers_helper = \"/usr/local/bin/mcp-headers\"\nhttp_headers_helper_env_vars = [\"CORP_TOKEN_HOME\"]\n";
        let incomplete = "[mcp_servers.gateway]\nhttp_headers_helper_env_vars = [\"A=B\"]\n";
        // A complete entry gets the warning alone. An incomplete one also
        // gets the entry errors, which hold for a user layer as well.
        for (content, line, errors) in [(complete, 4, 0), (incomplete, 2, 3)] {
            let diagnostics = validate_config(content);
            let found: Vec<_> = diagnostics
                .iter()
                .filter(|d| d.rule == "CDX-CFG-036")
                .collect();
            let warnings: Vec<_> = found
                .iter()
                .filter(|d| d.level == DiagnosticLevel::Warning)
                .collect();
            assert_eq!(warnings.len(), 1, "{found:?}");
            assert_eq!(warnings[0].line, line);
            assert!(
                warnings[0]
                    .message
                    .contains("if Codex loads this file as a project layer"),
                "{}",
                warnings[0].message
            );
            assert!(
                warnings[0]
                    .suggestion
                    .as_deref()
                    .is_some_and(|s| s.contains("If this is a project config")),
                "{:?}",
                warnings[0].suggestion
            );
            assert_eq!(
                found
                    .iter()
                    .filter(|d| d.level == DiagnosticLevel::Error)
                    .count(),
                errors,
                "{found:?}"
            );
            assert_eq!(found.len(), 1 + errors, "{found:?}");
        }
        let json = r#"{"mcp_servers": {"gateway": {"url": "https://example.com/mcp", "http_headers_helper": "/usr/local/bin/mcp-headers", "http_headers_helper_env_vars": ["CORP_TOKEN_HOME"]}}}"#;
        assert_eq!(
            rules_of(&validate_config_json(json), "CDX-CFG-036").len(),
            1
        );
        for clean in [
            "[mcp_servers.gateway]\nhttp_headers_helper_env_vars = []\n",
            "[mcp_servers.gateway]\nurl = \"https://example.com/mcp\"\nhttp_headers_helper = \"./mcp-headers\"\n",
        ] {
            assert!(
                rules_of(&validate_config(clean), "CDX-CFG-036").is_empty(),
                "{clean}"
            );
        }
        // A pin that names only releases before 0.174.0 does not read the
        // key. A release line or major that can name 0.174.0, and a pin that
        // cannot be read, keep the rule.
        for (version, reports) in [
            ("0.173.0", 0),
            ("0.173", 0),
            ("0.174", 1),
            ("0", 1),
            ("latest", 1),
        ] {
            let mut config = LintConfig::default();
            config.tool_versions_mut().codex = Some(version.to_owned());
            let diagnostics =
                CodexValidator.validate(Path::new(".codex/config.toml"), complete, &config);
            assert_eq!(
                rules_of(&diagnostics, "CDX-CFG-036").len(),
                reports,
                "{version}"
            );
        }
    }

    #[test]
    fn test_cdx_cfg_026_checks_profile_network_tables() {
        let content = "[permissions.dev.network]\nenabled = true\nallowed_domains = [\"x\"]\n";
        let cfg_026 = rules_of(&validate_config(content), "CDX-CFG-026");
        assert_eq!(cfg_026.len(), 1);
        assert_eq!((cfg_026[0].1, cfg_026[0].2), (3, 1));
        // A profile named `network` is a profile, not a network table.
        let profile = "[permissions.network]\nextends = \":workspace\"\n";
        assert!(rules_of(&validate_config(profile), "CDX-CFG-026").is_empty());
    }

    #[test]
    fn test_inline_hooks_in_config_toml() {
        let content = "[[hooks.SessionEnd]]\n[[hooks.SessionEnd.hooks]]\ntype = \"command\"\ncommand = \"x\"\ntimeout = 60\n\n[[hooks.Notification]]\n";
        let diagnostics = validate_config(content);
        let hk = rules_of(&diagnostics, "CDX-HK-");
        let mut hk = hk;
        hk.sort();
        assert_eq!(
            hk,
            vec![
                ("CDX-HK-001".to_string(), 5, 1),
                ("CDX-HK-005".to_string(), 7, 9)
            ],
            "{diagnostics:?}"
        );
    }

    #[test]
    fn test_cdx_ag_008_override_shadows_agents_md() {
        use crate::fs::MockFileSystem;
        use std::sync::Arc;
        let fs = Arc::new(MockFileSystem::new());
        fs.add_file("/repo/svc/AGENTS.override.md", "# Team rules");
        let mut config = LintConfig::default();
        config.set_fs(fs);
        let diagnostics = CodexValidator.validate(
            Path::new("/repo/svc/AGENTS.md"),
            "# Rules\n\nRun `make test`.",
            &config,
        );
        let ag_008: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-AG-008")
            .collect();
        assert_eq!(ag_008.len(), 1);
        assert_eq!(ag_008[0].level, DiagnosticLevel::Info);
        let alone = CodexValidator.validate(
            Path::new("/repo/AGENTS.md"),
            "# Rules\n\nRun `make test`.",
            &config,
        );
        assert!(!alone.iter().any(|d| d.rule == "CDX-AG-008"));
    }

    #[test]
    fn test_cdx_ag_009_size_limit_skips_shadowed_files() {
        use crate::fs::MockFileSystem;
        use std::sync::Arc;
        let big = format!(
            "# Rules\n\n{}",
            "Run `make test` before committing.\n".repeat(1000)
        );
        assert!(big.len() > 32768);
        let diagnostics = validate_claude_md("AGENTS.md", &big);
        let ag_009: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-AG-009")
            .collect();
        assert_eq!(ag_009.len(), 1);
        assert!(
            !ag_009[0]
                .suggestion
                .as_deref()
                .unwrap_or("")
                .contains("@import")
        );
        assert!(
            validate_claude_md("AGENTS.md", "# Rules\n\nRun `make test`.")
                .iter()
                .all(|d| d.rule != "CDX-AG-009")
        );
        // Shadowed by AGENTS.override.md: Codex never reads it.
        let fs = Arc::new(MockFileSystem::new());
        fs.add_file("/repo/AGENTS.override.md", "# Override");
        let mut config = LintConfig::default();
        config.set_fs(fs);
        let shadowed = CodexValidator.validate(Path::new("/repo/AGENTS.md"), &big, &config);
        assert!(!shadowed.iter().any(|d| d.rule == "CDX-AG-009"));
    }

    #[test]
    fn test_count_vague_rules() {
        // Moved from schemas/claude_md.rs with the CDX-AG-003 phrase list.
        for content in [
            "Follow best practices when writing code.",
            "Write clean and maintainable code.",
            "Be careful.",
        ] {
            assert_eq!(count_vague_rules(content), 1, "{content}");
        }
        for content in [
            "Use the coding style defined in .editorconfig\nFollow team conventions",
            "Follow the airbnb style guide for JavaScript.",
            "Be helpful and accurate.",
        ] {
            assert_eq!(count_vague_rules(content), 0, "{content}");
        }
    }

    #[test]
    fn test_agents_local_md_is_not_a_codex_file() {
        let diagnostics = validate_claude_md("AGENTS.local.md", "");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let diagnostics = validate_claude_md("AGENTS.md", "");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-AG-001"));
    }

    #[test]
    fn test_cdx_ag_002_is_a_warning() {
        let diagnostics = validate_claude_md("AGENTS.md", "token: ghp_abcdefghijklmnopqrstu");
        let ag_002: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-AG-002")
            .collect();
        assert_eq!(ag_002.len(), 1);
        assert_eq!(ag_002[0].level, DiagnosticLevel::Warning);
    }

    // ===== Retired CDX-001/CDX-002/CDX-003 =====

    #[test]
    fn test_retired_typescript_cli_keys_are_unknown_keys() {
        // CDX-001/CDX-002 were retired: approvalMode and fullAutoErrorMode
        // belong to the retired TypeScript CLI and the Rust CLI ignores them.
        let diagnostics =
            validate_config("approvalMode = \"yolo\"\nfullAutoErrorMode = \"crash\"\n");
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 2, "{diagnostics:?}");
        assert!(cdx_004[0].message.contains("TypeScript"));
        assert!(
            !diagnostics
                .iter()
                .any(|d| d.rule == "CDX-001" || d.rule == "CDX-002")
        );
    }

    #[test]
    fn test_cdx_004_managed_hooks_only_points_to_requirements() {
        let diagnostics = validate_config("allow_managed_hooks_only = true\n");
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert!(cdx_004[0].message.contains("requirements.toml"));
    }

    #[test]
    fn test_agents_override_md_is_not_reported_by_itself() {
        // CDX-003 was retired: the Codex docs present committed nested
        // AGENTS.override.md files as the team pattern.
        let diagnostics =
            validate_claude_md("AGENTS.override.md", "# Override\n\nUse `make test`.");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    // ===== Config Integration =====

    #[test]
    fn test_config_disabled_codex_category() {
        let mut config = LintConfig::default();
        config.rules_mut().codex = false;

        let diagnostics = validate_config_with_config("totally_unknown_key = true", &config);
        let cdx_rules: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule.starts_with("CDX-"))
            .collect();
        assert!(cdx_rules.is_empty());
    }

    #[test]
    fn test_config_disabled_specific_rule() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CDX-004".to_string()];

        let diagnostics = validate_config_with_config("totally_unknown_key = true", &config);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(cdx_004.is_empty());
    }

    #[test]
    fn test_all_cdx_rules_can_be_disabled() {
        let rules = ["CDX-004", "CDX-005", "CDX-006"];

        for rule in rules {
            let mut config = LintConfig::default();
            config.rules_mut().disabled_rules = vec![rule.to_string()];

            let (content, path): (&str, &str) = match rule {
                "CDX-004" => ("totally_unknown_key = true", ".codex/config.toml"),
                "CDX-005" => ("project_doc_max_bytes = -1", ".codex/config.toml"),
                "CDX-006" => (
                    "project_doc_fallback_filenames = [\"AGENTS.md\", \"AGENTS.md\"]",
                    ".codex/config.toml",
                ),
                _ => unreachable!(),
            };

            let validator = CodexValidator;
            let diagnostics = validator.validate(Path::new(path), content, &config);

            assert!(
                !diagnostics.iter().any(|d| d.rule == rule),
                "Rule {} should be disabled",
                rule
            );
        }
    }

    // ===== Valid Config =====

    #[test]
    fn test_valid_config_no_issues() {
        let content = r#"
model = "o4-mini"
approval_policy = "on-request"
sandbox_mode = "workspace-write"
"#;
        let diagnostics = validate_config(content);
        assert!(
            diagnostics.is_empty(),
            "Expected no diagnostics, got: {:?}",
            diagnostics
        );
    }

    #[test]
    fn test_empty_config_no_issues() {
        let diagnostics = validate_config("");
        assert!(diagnostics.is_empty());
    }

    // ===== CDX-004: Unknown config keys =====

    #[test]
    fn test_cdx_004_unknown_key() {
        let diagnostics = validate_config("totally_unknown_key = true");
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert_eq!(cdx_004[0].level, DiagnosticLevel::Warning);
        assert!(cdx_004[0].message.contains("totally_unknown_key"));
    }

    #[test]
    fn test_cdx_004_known_keys_no_warning() {
        let content = r#"
model = "o4-mini"
notify = ["notify-send"]
project_doc_max_bytes = 32768
project_doc_fallback_filenames = ["AGENTS.md", "README.md"]
"#;
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(cdx_004.is_empty(), "Known keys should not trigger CDX-004");
    }

    #[test]
    fn test_cdx_004_multiple_unknown_keys() {
        let content = "unknown_a = true\nunknown_b = false\nmodel = \"o4-mini\"";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 2);
    }

    #[test]
    fn test_cdx_004_line_number() {
        let content = "model = \"o4-mini\"\nmy_custom_key = true";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert_eq!(cdx_004[0].line, 2);
    }

    #[test]
    fn test_cdx_004_unknown_table_points_at_its_header_without_a_fix() {
        let content = "model = \"o4-mini\"\n\n[mcp_server.docs]\ncommand = \"docs-mcp\"\n";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1, "{diagnostics:?}");
        assert!(cdx_004[0].message.contains("mcp_server"));
        assert_eq!(cdx_004[0].line, 3);
        // Deleting the header line alone would move `command` into the
        // previous table, so no line-delete fix is offered.
        assert!(cdx_004[0].fixes.is_empty(), "{:?}", cdx_004[0].fixes);
    }

    #[test]
    fn test_cdx_004_dotted_unknown_key_has_no_fix() {
        let content = "model = \"o4-mini\"\nmy_custom.enabled = true\nmy_custom.level = 2\n";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1, "{diagnostics:?}");
        assert_eq!(cdx_004[0].line, 2);
        assert!(cdx_004[0].fixes.is_empty(), "{:?}", cdx_004[0].fixes);
    }

    #[test]
    fn test_cdx_004_table_keys_not_flagged() {
        let content = r#"
model = "o4-mini"

[mcp_servers]
name = "test"
"#;
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(
            cdx_004.is_empty(),
            "Known table keys should not trigger CDX-004"
        );
    }

    #[test]
    fn test_codex_0_133_0_new_keys_not_flagged() {
        // Config keys introduced in Codex rust-v0.133.0 (diffed from
        // codex-rs/core/config.schema.json between rust-v0.129.0 and
        // rust-v0.133.0). Regression guard against CDX-004 (unknown key) and
        // CDX-CFG-026 (unknown network key of a permission profile) false-positives
        // on valid 0.133 configs. Covers every new allow-list entry:
        // top-level (apps_mcp_product_sku, desktop, include_collaboration_
        // mode_instructions, model_auto_compact_token_limit_scope), features
        // (mentions_v2, network_proxy, plugin_sharing), mcp_servers (oauth),
        // and permissions.network (mitm). The new [tui] keys (pet/pet_anchor)
        // are intentionally NOT added - TUI display tweaks are on the codex
        // changes_of_interest.irrelevant list (matching the v0.129 catch-up).
        let content = r#"
apps_mcp_product_sku = "codex-pro"
include_collaboration_mode_instructions = true
model_auto_compact_token_limit_scope = "body_after_prefix"

[desktop]
opaque = "value"

[features]
mentions_v2 = true
network_proxy = true
plugin_sharing = true

[mcp_servers.example]
command = "example-server"
oauth = true

[permissions.dev.network]
mitm = true
"#;
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-004")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            cdx_004.is_empty(),
            "0.133 keys should not trigger CDX-004, got: {cdx_004:?}"
        );
        let cdx_cfg_026: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-026")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            cdx_cfg_026.is_empty(),
            "0.133 permissions.network `mitm` should not trigger CDX-CFG-026, got: {cdx_cfg_026:?}"
        );
    }

    #[test]
    fn test_cdx_004_has_suggestion() {
        let diagnostics = validate_config("bogus_setting = 42");
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert!(
            cdx_004[0].suggestion.is_some(),
            "CDX-004 should have a suggestion"
        );
    }

    // ===== CDX-005: project_doc_max_bytes type and negative =====

    #[test]
    fn test_cdx_005_large_value_allowed() {
        // config.schema.json types project_doc_max_bytes as uint with no maximum.
        let diagnostics = validate_config("project_doc_max_bytes = 100000");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(
            cdx_005.is_empty(),
            "values above 65536 must not fire CDX-005"
        );
    }

    #[test]
    fn test_cdx_005_at_former_ceiling_allowed() {
        let diagnostics = validate_config("project_doc_max_bytes = 65536");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(cdx_005.is_empty(), "65536 is a valid uint");
    }

    #[test]
    fn test_cdx_005_default_allowed() {
        let diagnostics = validate_config("project_doc_max_bytes = 32768");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(cdx_005.is_empty(), "32768 is the schema default");
    }

    #[test]
    fn test_cdx_005_just_over_former_ceiling_allowed() {
        let diagnostics = validate_config("project_doc_max_bytes = 65537");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(cdx_005.is_empty(), "65537 has no schema maximum");
    }

    #[test]
    fn test_cdx_005_very_large_value_allowed() {
        let diagnostics = validate_config("project_doc_max_bytes = 999999");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(cdx_005.is_empty(), "999999 has no schema maximum");
    }

    #[test]
    fn test_cdx_005_wrong_type() {
        let diagnostics = validate_config("project_doc_max_bytes = \"not a number\"");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert_eq!(cdx_005.len(), 1);
        assert!(cdx_005[0].message.contains("integer"));
    }

    #[test]
    fn test_cdx_005_absent() {
        let diagnostics = validate_config("model = \"o4-mini\"");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert!(
            cdx_005.is_empty(),
            "Absent field should not trigger CDX-005"
        );
    }

    #[test]
    fn test_cdx_005_line_number() {
        let content = "model = \"o4-mini\"\nproject_doc_max_bytes = -1";
        let diagnostics = validate_config(content);
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert_eq!(cdx_005.len(), 1);
        assert_eq!(cdx_005[0].line, 2);
    }

    #[test]
    fn test_cdx_005_has_suggestion() {
        let diagnostics = validate_config("project_doc_max_bytes = -1");
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert_eq!(cdx_005.len(), 1);
        assert!(
            cdx_005[0].suggestion.is_some(),
            "CDX-005 should have a suggestion"
        );
    }

    #[test]
    fn test_cdx_005_negative_value() {
        let diagnostics = validate_config("project_doc_max_bytes = -1");
        let hits: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].level, DiagnosticLevel::Error);
    }

    #[test]
    fn test_cdx_005_json_yaml_nonnegative_integer_without_ceiling() {
        for value in ["0", "65537", "9223372036854775807", "18446744073709551615"] {
            for (path, content) in [
                (
                    ".codex/config.json",
                    format!(r#"{{"project_doc_max_bytes":{value}}}"#),
                ),
                (
                    ".codex/config.yaml",
                    format!("project_doc_max_bytes: {value}"),
                ),
            ] {
                assert!(
                    !validate_config_at_path(path, &content)
                        .iter()
                        .any(|d| d.rule == "CDX-005" || d.rule == "CDX-000"),
                    "{path}: {value}"
                );
            }
        }
        for value in ["-1", "1.5", "true", "null", "[]", "{}", "\"10\""] {
            for (path, content) in [
                (
                    ".codex/config.json",
                    format!(r#"{{"project_doc_max_bytes":{value}}}"#),
                ),
                (
                    ".codex/config.yaml",
                    format!("project_doc_max_bytes: {value}"),
                ),
            ] {
                assert!(
                    validate_config_at_path(path, &content)
                        .iter()
                        .any(|d| d.rule == "CDX-005"),
                    "{path}: {value}"
                );
            }
        }
    }

    #[test]
    fn test_cdx_005_zero_and_max_representable_integer() {
        for value in [0, i64::MAX] {
            let diagnostics = validate_config(&format!("project_doc_max_bytes = {value}"));
            assert!(
                !diagnostics
                    .iter()
                    .any(|d| d.rule == "CDX-005" || d.rule == "CDX-000")
            );
        }
    }

    #[test]
    fn test_cdx_004_and_cdx_005_combined() {
        // Unknown key plus a negative project_doc_max_bytes in the same file.
        let content = "unknown_key = true\nproject_doc_max_bytes = -1";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        let cdx_005: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-005").collect();
        assert_eq!(cdx_004.len(), 1, "CDX-004 should fire for unknown_key");
        assert_eq!(cdx_005.len(), 1, "CDX-005 should fire for a negative value");
    }

    // ===== CDX-006: project_doc_fallback_filenames validation =====

    #[test]
    fn test_cdx_006_valid_fallback_filenames() {
        let diagnostics =
            validate_config("project_doc_fallback_filenames = [\"AGENTS.md\", \"README.md\"]");
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert!(
            cdx_006.is_empty(),
            "Valid fallback filenames should not trigger CDX-006"
        );
    }

    #[test]
    fn test_cdx_006_wrong_type() {
        let diagnostics = validate_config("project_doc_fallback_filenames = \"AGENTS.md\"");
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert_eq!(cdx_006[0].level, DiagnosticLevel::Error);
        assert!(cdx_006[0].message.contains("must be an array"));
    }

    #[test]
    fn test_cdx_006_non_string_entries() {
        let diagnostics = validate_config("project_doc_fallback_filenames = [\"AGENTS.md\", 42]");
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert_eq!(cdx_006[0].level, DiagnosticLevel::Error);
        assert!(cdx_006[0].message.contains("index 2"));
    }

    #[test]
    fn test_cdx_006_empty_entry() {
        let diagnostics = validate_config("project_doc_fallback_filenames = [\"\", \"AGENTS.md\"]");
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert_eq!(cdx_006[0].level, DiagnosticLevel::Error);
        assert!(cdx_006[0].message.contains("index 1"));
    }

    #[test]
    fn test_cdx_006_duplicate_entry_warns() {
        let diagnostics = validate_config(
            "project_doc_fallback_filenames = [\"AGENTS.md\", \"README.md\", \"AGENTS.md\"]",
        );
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert_eq!(cdx_006[0].level, DiagnosticLevel::Warning);
        assert!(cdx_006[0].message.contains("duplicate"));
    }

    #[test]
    fn test_cdx_006_suspicious_path_warns() {
        let diagnostics = validate_config(
            "project_doc_fallback_filenames = [\"AGENTS.md\", \"docs/AGENTS.md\", \"C:/tmp/a.md\"]",
        );
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 2);
        assert!(cdx_006.iter().all(|d| d.level == DiagnosticLevel::Warning));
        assert!(cdx_006.iter().any(|d| d.message.contains("docs/AGENTS.md")));
        assert!(cdx_006.iter().any(|d| d.message.contains("C:/tmp/a.md")));
    }

    #[test]
    fn test_cdx_006_line_number() {
        let content = "model = \"o4-mini\"\nproject_doc_fallback_filenames = [\"\"]";
        let diagnostics = validate_config(content);
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert_eq!(cdx_006[0].line, 2);
    }

    #[test]
    fn test_cdx_006_has_suggestion() {
        let diagnostics = validate_config("project_doc_fallback_filenames = [\"\"]");
        let cdx_006: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-006").collect();
        assert_eq!(cdx_006.len(), 1);
        assert!(
            cdx_006[0].suggestion.is_some(),
            "CDX-006 should have a suggestion"
        );
    }

    // ===== Fixture Integration =====

    #[test]
    fn test_valid_codex_fixture_no_diagnostics() {
        let fixture = include_str!("../../../../tests/fixtures/codex/.codex/config.toml");
        let diagnostics = validate_config(fixture);
        assert!(
            diagnostics.is_empty(),
            "Valid codex fixture should produce 0 diagnostics, got: {:?}",
            diagnostics
        );
    }

    // ===== find_key_line =====

    #[test]
    fn test_find_key_line() {
        let content =
            "model = \"o4-mini\"\napprovalMode = \"suggest\"\nfullAutoErrorMode = \"ask-user\"";
        assert_eq!(find_key_line(content, "model"), Some(1));
        assert_eq!(find_key_line(content, "approvalMode"), Some(2));
        assert_eq!(find_key_line(content, "fullAutoErrorMode"), Some(3));
        assert_eq!(find_key_line(content, "nonexistent"), None);
    }

    #[test]
    fn test_find_key_line_ignores_value_match() {
        // "approvalMode" appears as part of a string value, not as a key
        let content = "comment = \"the approvalMode field\"\napprovalMode = \"suggest\"";
        assert_eq!(find_key_line(content, "approvalMode"), Some(2));
    }

    #[test]
    fn test_find_key_line_at_start_of_content() {
        // Key on the very first line with no preceding content
        let content = "approvalMode = \"suggest\"";
        assert_eq!(find_key_line(content, "approvalMode"), Some(1));
    }

    #[test]
    fn test_find_key_line_with_leading_whitespace() {
        // Key with leading whitespace (indented)
        let content = "  approvalMode = \"suggest\"";
        assert_eq!(find_key_line(content, "approvalMode"), Some(1));
    }

    #[test]
    fn test_find_key_line_no_partial_match() {
        // "approvalMode" must not match "approvalModeExtra"
        let content = "approvalModeExtra = \"value\"\napprovalMode = \"suggest\"";
        assert_eq!(find_key_line(content, "approvalMode"), Some(2));
    }

    // ===== build_key_line_map =====

    #[test]
    fn test_build_key_line_map() {
        let content =
            "model = \"o4-mini\"\napprovalMode = \"suggest\"\nfullAutoErrorMode = \"ask-user\"";
        let map = build_key_line_map(content);
        assert_eq!(map.get("model"), Some(&1));
        assert_eq!(map.get("approvalMode"), Some(&2));
        assert_eq!(map.get("fullAutoErrorMode"), Some(&3));
        assert_eq!(map.get("nonexistent"), None);
    }

    #[test]
    fn test_build_key_line_map_no_partial_match() {
        let content = "approvalModeExtra = \"value\"\napprovalMode = \"suggest\"";
        let map = build_key_line_map(content);
        assert_eq!(map.get("approvalModeExtra"), Some(&1));
        assert_eq!(map.get("approvalMode"), Some(&2));
    }

    // ===== CDX-000 suggestion test =====

    #[test]
    fn test_cdx_000_has_suggestion() {
        let content = "this is not valid toml {{{}}}";
        let diagnostics = validate_config(content);

        let cdx_000: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-000").collect();
        assert_eq!(cdx_000.len(), 1);
        assert!(
            cdx_000[0].suggestion.is_some(),
            "CDX-000 should have a suggestion"
        );
        assert!(
            cdx_000[0]
                .suggestion
                .as_ref()
                .unwrap()
                .contains("TOML syntax"),
            "CDX-000 suggestion should mention TOML syntax"
        );
    }

    #[test]
    fn test_cdx_000_uses_localized_message() {
        let content = "this is not valid toml {{{}}}";
        let diagnostics = validate_config(content);

        let cdx_000: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-000").collect();
        assert_eq!(cdx_000.len(), 1);
        assert!(
            cdx_000[0]
                .message
                .contains("Failed to parse .codex/config.toml as TOML"),
            "CDX-000 message should use localized text, got: {}",
            cdx_000[0].message
        );
    }

    // ===== Autofix Tests =====

    #[test]
    fn test_cdx_004_has_fix() {
        let diagnostics = validate_config("totally_unknown_key = true");
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert!(cdx_004[0].has_fixes(), "CDX-004 should have fix");
        assert!(!cdx_004[0].fixes[0].safe, "CDX-004 fix should be unsafe");
        assert!(cdx_004[0].fixes[0].is_deletion());
    }

    #[test]
    fn test_cdx_004_fix_application() {
        let content = "model = \"o4-mini\"\ntotally_unknown_key = true\nnotify = true";
        let diagnostics = validate_config(content);
        let cdx_004: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert_eq!(cdx_004.len(), 1);
        assert!(cdx_004[0].has_fixes());
        let fix = &cdx_004[0].fixes[0];
        let mut fixed = content.to_string();
        fixed.replace_range(fix.start_byte..fix.end_byte, &fix.replacement);
        assert!(!fixed.contains("totally_unknown_key"));
        assert!(fixed.contains("model"));
        assert!(fixed.contains("notify"));
    }

    // ===== CDX-CFG / CDX-AG / CDX-APP =====

    #[test]
    fn test_cdx_cfg_001_invalid_approval_policy() {
        let diagnostics = validate_config("approval_policy = \"always\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-001"));
    }

    #[test]
    fn test_cdx_cfg_001_retired_untrusted_and_on_failure() {
        for value in ["untrusted", "on-failure"] {
            let diagnostics = validate_config(&format!("approval_policy = \"{value}\""));
            let hits: Vec<_> = diagnostics
                .iter()
                .filter(|d| d.rule == "CDX-CFG-001")
                .collect();
            assert_eq!(hits.len(), 1, "{value} is not an AskForApproval string");
            assert!(
                hits[0].message.contains(value),
                "message should name the rejected value, got: {}",
                hits[0].message
            );
        }
    }

    #[test]
    fn test_cdx_cfg_001_current_string_values_accepted() {
        for value in ["on-request", "never"] {
            let diagnostics = validate_config(&format!("approval_policy = \"{value}\""));
            assert!(
                diagnostics.iter().all(|d| d.rule != "CDX-CFG-001"),
                "{value} is a current AskForApproval string, got: {:?}",
                diagnostics
                    .iter()
                    .filter(|d| d.rule == "CDX-CFG-001")
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn test_cdx_cfg_001_non_string_non_object_type_error() {
        let diagnostics = validate_config("approval_policy = 1");
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-001")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].message.contains("string or a granular object"));
    }

    #[test]
    fn test_cdx_cfg_002_invalid_sandbox_mode() {
        let diagnostics = validate_config("sandbox_mode = \"open\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-002"));
    }

    #[test]
    fn test_cdx_cfg_003_empty_reasoning_effort() {
        // The 0.138+ schema requires minLength 1 - an empty string is the
        // one string shape that is still always wrong.
        let diagnostics = validate_config("model_reasoning_effort = \"\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-003"));
    }

    #[test]
    fn test_cdx_cfg_003_whitespace_only_reasoning_effort() {
        // Whitespace-only is functionally empty - it must not bypass the
        // minLength-1 check the way a bare "" would.
        let diagnostics = validate_config("model_reasoning_effort = \"   \"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-003"));
    }

    #[test]
    fn test_cdx_cfg_003_non_string_reasoning_effort() {
        let diagnostics = validate_config("model_reasoning_effort = 3");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-003"));
    }

    #[test]
    fn test_cdx_cfg_003_standard_reasoning_effort_not_flagged() {
        let diagnostics = validate_config("model_reasoning_effort = \"high\"");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-003"));
    }

    #[test]
    fn test_cdx_cfg_004_invalid_model_verbosity() {
        let diagnostics = validate_config("model_verbosity = \"verbose\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-004"));
    }

    #[test]
    fn test_cdx_cfg_005_invalid_personality() {
        let diagnostics = validate_config("personality = \"assistant\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-005"));
    }

    #[test]
    fn test_cdx_cfg_006_unknown_nested_key() {
        let diagnostics = validate_config("[features]\nunknown_flag = true");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-006"));
    }

    #[test]
    fn test_codex_v0_122_top_level_keys_accepted() {
        // 8 top-level keys present in upstream config-schema.json (verified
        // 2026-04-22) but missing from agnix's TOML allow-list before this
        // change. CDX-004 is the rule that fires for unknown TOML top-level
        // keys (CDX-CFG-006 explicitly skips top-level keys when CDX-004 is
        // enabled, so asserting against CDX-CFG-006 here would be vacuous).
        // Two of the keys (marketplaces, realtime) can also appear as TOML
        // tables; covered by the second config below.
        let toml_inline = r#"
experimental_realtime_start_instructions = "hi"
experimental_realtime_ws_startup_context = "ctx"
include_apps_instructions = true
include_environment_context = true
include_permissions_instructions = false
marketplaces = []
realtime = {}
tool_suggest = "off"
"#;
        let diagnostics = validate_config(toml_inline);
        let unknown: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(
            unknown.is_empty(),
            "v0.122 top-level keys should not trigger CDX-004, got: {:?}",
            unknown
        );

        // Section variants: [realtime] and [[marketplaces]] tables
        let toml_tables = r#"
[realtime]
ws_url = "wss://example"

[[marketplaces]]
name = "official"
url = "https://example.com/marketplace"
"#;
        let diagnostics = validate_config(toml_tables);
        let unknown: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(
            unknown.is_empty(),
            "v0.122 [realtime] and [[marketplaces]] tables should not trigger CDX-004, got: {:?}",
            unknown
        );
    }

    #[test]
    fn test_codex_v0_123_top_level_keys_accepted_toml() {
        // Codex CLI rust-v0.123.0 added 1 new top-level config key
        // (verified against config-schema.json on 2026-04-23):
        //   - experimental_thread_store_endpoint
        //
        // TOML path: CDX-004 fires for unknown top-level keys.
        let toml = r#"
experimental_thread_store_endpoint = "https://thread-store.example"
"#;
        let diagnostics = validate_config(toml);
        let unknown: Vec<_> = diagnostics.iter().filter(|d| d.rule == "CDX-004").collect();
        assert!(
            unknown.is_empty(),
            "experimental_thread_store_endpoint should not trigger CDX-004 (Codex v0.123+), got: {:?}",
            unknown
        );
    }

    #[test]
    fn test_codex_v0_123_top_level_keys_accepted_json() {
        // JSON/YAML path: CDX-CFG-006 fires for unknown top-level keys when
        // the file is JSON/YAML (NOT TOML, where CDX-004 takes over via
        // skip_top_level). The shared allow-list in
        // schemas/codex.rs::is_known_top_level_key must include
        // `experimental_thread_store_endpoint` for CDX-CFG-006 to accept it.
        // Both backends consult the same predicate, so TOML and JSON/YAML
        // can no longer disagree about it.
        let json = r#"{
  "experimental_thread_store_endpoint": "https://thread-store.example"
}"#;
        let diagnostics = validate_config_json(json);
        let unknown: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006")
            .collect();
        assert!(
            unknown.is_empty(),
            "experimental_thread_store_endpoint should not trigger CDX-CFG-006 (Codex v0.123+), got: {:?}",
            unknown
        );
    }

    #[test]
    fn test_cdx_cfg_007_danger_full_access_without_ack() {
        // Advice, not a rejection: a warning (formerly an error).
        let diagnostics = validate_config("sandbox_mode = \"danger-full-access\"");
        let cdx_007: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-007")
            .collect();
        assert_eq!(cdx_007.len(), 1);
        assert_eq!(cdx_007[0].level, DiagnosticLevel::Warning);
        assert_eq!((cdx_007[0].line, cdx_007[0].column), (1, 1));
    }

    #[test]
    fn test_cdx_cfg_007_permission_profile_and_no_approvals() {
        let diagnostics = validate_config(
            "approval_policy = \"never\"\ndefault_permissions = \":danger-full-access\"\n",
        );
        let cdx_007: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-007")
            .collect();
        assert_eq!(cdx_007.len(), 1);
        assert_eq!(cdx_007[0].line, 2);
        assert!(cdx_007[0].message.contains("no approvals"));
    }

    #[test]
    fn test_cdx_cfg_008_invalid_shell_environment_inherit() {
        let diagnostics = validate_config("[shell_environment_policy]\ninherit = \"system\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-008"));
    }

    #[test]
    fn test_codex_0_146_0_shell_environment_filters() {
        let diagnostics = validate_config(
            "[shell_environment_policy.filters]\n\"AWS_*\" = \"exclude\"\n\"PATH\" = \"include\"",
        );
        assert!(
            diagnostics
                .iter()
                .all(|d| d.rule != "CDX-CFG-008" && d.rule != "CDX-CFG-006")
        );
    }

    #[test]
    fn test_codex_0_146_0_shell_environment_filters_reject_invalid_action() {
        let diagnostics =
            validate_config("[shell_environment_policy.filters]\n\"AWS_*\" = \"deny\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-008"));
    }

    #[test]
    fn test_codex_0_146_0_shell_environment_filters_conflict_with_legacy_lists() {
        let diagnostics = validate_config(
            "[shell_environment_policy]\nexclude = [\"AWS_*\"]\n[shell_environment_policy.filters]\n\"PATH\" = \"include\"",
        );
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-008"));
    }

    #[test]
    fn test_cdx_cfg_009_invalid_mcp_server_shape() {
        let diagnostics = validate_config("[mcp_servers.local]\nenabled = true");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-009"));
    }

    #[test]
    fn test_cdx_cfg_010_detects_hardcoded_secret() {
        let diagnostics = validate_config("api_key = \"sk-test-secret-value-123456\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-010"));
    }

    #[test]
    fn test_cdx_cfg_011_invalid_feature_flag_name() {
        let diagnostics = validate_config("[features]\nthis_flag_does_not_exist = true");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-011"));
    }

    #[test]
    fn test_codex_0_137_0_new_feature_flags_not_flagged() {
        // Feature flags present in upstream rust-v0.137.0
        // codex-rs/core/config.schema.json. Regression guard against
        // CDX-CFG-011 false positives on valid current configs.
        let diagnostics = validate_config(
            r#"[features]
imagegenext = true
local_thread_store_compression = true
non_prefixed_mcp_tool_names = true
standalone_web_search = true
unified_exec_zsh_fork = true
"#,
        );
        let cdx_cfg_011: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-011")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            cdx_cfg_011.is_empty(),
            "0.137 feature flags should not trigger CDX-CFG-011, got: {cdx_cfg_011:?}"
        );
    }

    #[test]
    fn test_codex_0_146_0_feature_flags_and_structured_non_prefixed_names() {
        let diagnostics = validate_config(
            r#"[features]
deferred_tool_world_state = true
guardianv2 = true
in_app_updates = true
mcp_2026_07_28 = true

[features.non_prefixed_mcp_tool_names]
enabled = true
server_names = ["docs", "github"]
"#,
        );
        assert!(
            diagnostics
                .iter()
                .all(|d| d.rule != "CDX-CFG-011" && d.rule != "CDX-CFG-006")
        );
    }

    #[test]
    fn test_codex_0_146_0_non_prefixed_names_rejects_invalid_shape() {
        let diagnostics = validate_config(
            "[features.non_prefixed_mcp_tool_names]\nserver_names = [\"docs\", 42]",
        );
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-011"));
    }

    #[test]
    fn test_codex_0_138_0_new_feature_flag_not_flagged() {
        // `terminal_visualization_instructions` was added to [features] in
        // upstream rust-v0.138.0 codex-rs/core/config.schema.json
        // (openai/codex#26013). Regression guard against CDX-CFG-011 /
        // CDX-CFG-006 false positives on valid current configs.
        let diagnostics = validate_config("[features]\nterminal_visualization_instructions = true");
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-011" || d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.138 feature flag should not be flagged, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_codex_0_149_1_compaction_image_budget_not_flagged() {
        let diagnostics = validate_config("[features]\ncompaction_image_budget = true");
        assert!(
            diagnostics
                .iter()
                .all(|d| d.rule != "CDX-CFG-011" && d.rule != "CDX-CFG-006"),
            "rust-v0.149.1 feature flag should be accepted: {diagnostics:?}"
        );
    }

    #[test]
    fn test_codex_0_138_0_removed_websocket_flag_still_tolerated() {
        // `responses_websocket_response_processed` was removed from the
        // rust-v0.138.0 schema (openai/codex#26447) but shipped in earlier
        // releases - kept on the older-version tolerance list so configs
        // written for those versions don't start flagging.
        let diagnostics =
            validate_config("[features]\nresponses_websocket_response_processed = true");
        assert!(
            diagnostics
                .iter()
                .all(|d| d.rule != "CDX-CFG-011" && d.rule != "CDX-CFG-006"),
            "older-version feature flag must stay tolerated"
        );
    }

    #[test]
    fn test_codex_0_138_0_code_mode_table_not_flagged() {
        // rust-v0.138.0 changed `features.code_mode` from a plain bool to
        // bool-or-table ({ enabled, excluded_tool_namespaces },
        // openai/codex#26320). The key-name checks must accept the table
        // form without descending into its value.
        let diagnostics = validate_config(
            r#"[features.code_mode]
enabled = true
excluded_tool_namespaces = ["browser"]
"#,
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-011" || d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "code_mode table form should not be flagged, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_codex_0_142_0_config_surfaces_not_flagged() {
        // Codex CLI rust-v0.142.0 added `orchestrator`, structured
        // token/rollout/current-time feature configs, and the indexed
        // web-search mode. These are schema-facing surfaces from the release
        // notes/source diff, not app-server-only runtime state.
        let diagnostics = validate_config(
            r#"
web_search = "indexed"

[orchestrator.skills]
enabled = true

[orchestrator.mcp]
enabled = false

[features]
auto_compaction = true
deferred_executor = true
item_ids = true
multi_agent_mode = false
respect_system_proxy = true
use_agent_identity = true

[features.token_budget]
enabled = true
reminder_threshold_tokens = 2048
reminder_message_template = "Wrap up soon; {n_remaining} tokens remain."

[features.rollout_budget]
enabled = true
limit_tokens = 100000
reminder_at_remaining_tokens = [25000, 10000]
sampling_token_weight = 1.0
prefill_token_weight = 0.5

[features.current_time_reminder]
enabled = true
reminder_interval_model_requests = 4
clock_source = "external"
"#,
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| {
                matches!(
                    d.rule.as_str(),
                    "CDX-004" | "CDX-CFG-006" | "CDX-CFG-011" | "CDX-CFG-030"
                )
            })
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.142 config surfaces should not be flagged, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_codex_0_145_0_feature_tui_and_mcp_keys_not_flagged() {
        // Diffed against codex-rs/core/config.schema.json at rust-v0.145.0.
        // These keys are accepted by the shipped schema and must not trigger
        // the generic nested-key diagnostic on either TOML or JSON configs.
        let toml = r#"
[features]
browser_use_full_cdp_access = true
code_mode_buffered_exec = true
code_mode_host = true
concurrent_reasoning_summaries = true
executor_capability_discovery = true
external_agent_memory_import = true
resize_all_images = true
secret_auth_storage = true
skill_search = true

[tui]
resume_cwd = "session"

[mcp_servers.chatgpt]
url = "https://chatgpt.com/mcp"
auth = "chatgpt"
default_tools_approval_mode = "prompt"
environment_id = "production"
name = "ChatGPT"
supports_parallel_tool_calls = true

[mcp_servers.chatgpt.tools.search]
approval_mode = "auto"
"#;
        let diagnostics = validate_config(toml);
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| matches!(d.rule.as_str(), "CDX-CFG-006" | "CDX-CFG-011"))
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.145.0 feature, TUI, and MCP keys should be accepted, got: {unexpected:?}"
        );

        let json = r#"{
  "features": {
    "code_mode_buffered_exec": true,
    "code_mode_host": true,
    "concurrent_reasoning_summaries": true,
    "executor_capability_discovery": true,
    "external_agent_memory_import": true,
    "skill_search": true
  },
  "tui": {"resume_cwd": "current"},
  "mcp_servers": {
    "chatgpt": {
      "url": "https://chatgpt.com/mcp",
      "auth": "chatgpt",
      "supports_parallel_tool_calls": true
    }
  }
}"#;
        let diagnostics = validate_config_json(json);
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| matches!(d.rule.as_str(), "CDX-CFG-006" | "CDX-CFG-011"))
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.145.0 JSON keys should be accepted, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_cdx_cfg_030_invalid_web_search_mode() {
        let diagnostics = validate_config("web_search = \"server_approved\"");
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-030")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].message.contains("indexed"));
    }

    #[test]
    fn test_codex_0_154_schema_additions_are_accepted_in_toml_and_json() {
        // All eight keys added between the tagged 0.153.4 and 0.154.0
        // codex-rs/core/config.schema.json files. Keep unknown-key detection
        // active for neighboring misspellings, not just a clean fixture.
        let toml = r#"
allow_symlinked_codex_home = false
thread_unload_delay_secs = 60
[features]
reasoning_effort_override = true
unified_exec_tty = true
windows_sandbox_service = true
worktrees = true
[tui]
question_esc_back = true
whimsy = true
"#;
        let json = serde_json::to_string(&toml::from_str::<toml::Value>(toml).unwrap()).unwrap();
        for diagnostics in [validate_config(toml), validate_config_json(&json)] {
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !matches!(d.rule.as_str(), "CDX-004" | "CDX-CFG-006" | "CDX-CFG-011")),
                "{diagnostics:?}"
            );
        }
        let misspelled = toml.replace("worktrees =", "worktreess =");
        assert!(
            validate_config(&misspelled)
                .iter()
                .any(|d| d.message.contains("worktreess"))
        );
    }

    #[test]
    fn test_codex_0_164_0_schema_additions_are_accepted_in_toml_and_json() {
        // Keys added between the tagged rust-v0.163.0 and rust-v0.164.0
        // codex-rs/core/config.schema.json files: [tui].presets (the /presets
        // input slots), enterprise MCP OAuth fields inside `oauth`, plugin
        // provisioning metadata, and permissions.network mitm v2 keys
        // (version/ports/schemes, injected-header placeholder). agnix only
        // key-checks the surfaces these live on one level deep, so the new
        // nested fields must pass without touching their parent allowlists
        // except for tui.presets.
        let toml = r#"
[tui.presets.ship]
label = "Ship it"
input = "cargo test"

[mcp_servers.enterprise]
url = "https://mcp.example.com/mcp"

[mcp_servers.enterprise.oauth]
client_id = "id"
client_secret = "secret"
token_endpoint_auth_method = "client_secret_post"

[plugins.remote]
enabled = true
auto_provision = true
release_id = "rel_1"
remote_plugin_id = "org/plugin"

[permissions.network.mitm]
version = 2

[permissions.network.mitm.hooks.substitute]
host = "api.example.com"
ports = [443]
schemes = ["https"]
"#;
        let json = serde_json::to_string(&toml::from_str::<toml::Value>(toml).unwrap()).unwrap();
        for diagnostics in [validate_config(toml), validate_config_json(&json)] {
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !matches!(d.rule.as_str(), "CDX-004" | "CDX-CFG-006" | "CDX-CFG-011")),
                "{diagnostics:?}"
            );
        }
        let misspelled = toml.replace("[tui.presets.ship]", "[tui.presetz.ship]");
        assert!(
            validate_config(&misspelled)
                .iter()
                .any(|d| d.message.contains("tui.presetz"))
        );
    }

    #[test]
    fn test_cdx_cfg_030_web_search_must_be_string() {
        let diagnostics = validate_config("web_search = true");
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-030")
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].message.to_lowercase().contains("string"));
    }

    #[test]
    fn test_cdx_cfg_030_can_be_disabled() {
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CDX-CFG-030".to_string()];
        let diagnostics = validate_config_with_config("web_search = \"server_approved\"", &config);
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-030"));
    }

    #[test]
    fn test_codex_0_138_0_model_defined_reasoning_effort_not_flagged() {
        // rust-v0.138.0 replaced the fixed reasoning-effort enum with
        // model-defined efforts - any non-empty string the model advertises
        // is valid (openai/codex#26444), so values outside the old
        // none|minimal|low|medium|high|xhigh set must no longer flag.
        let diagnostics = validate_config("model_reasoning_effort = \"turbo\"");
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-CFG-003"),
            "model-defined reasoning efforts must not trigger CDX-CFG-003"
        );
    }

    #[test]
    fn test_codex_0_140_0_new_top_level_key_not_flagged_toml() {
        // rust-v0.140.0 added `experimental_realtime_webrtc_call_base_url`
        // to the upstream config schema. The TOML path uses CDX-004 for
        // unknown top-level keys.
        let diagnostics = validate_config(
            "experimental_realtime_webrtc_call_base_url = \"https://realtime.example.com/call\"",
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-004" || d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.140 realtime WebRTC key should not be flagged on TOML path, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_codex_0_140_0_new_top_level_key_not_flagged_json() {
        // JSON/YAML path uses CDX-CFG-006 for unknown top-level keys.
        let diagnostics = validate_config_json(
            r#"{
  "experimental_realtime_webrtc_call_base_url": "https://realtime.example.com/call"
}"#,
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "0.140 realtime WebRTC key should not be flagged on JSON path, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_cdx_cfg_012_invalid_cli_auth_store() {
        let diagnostics = validate_config("cli_auth_credentials_store = \"vault\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-012"));
    }

    #[test]
    fn test_cdx_ag_rules_on_agents_md() {
        let empty = validate_claude_md("AGENTS.md", "");
        assert!(empty.iter().any(|d| d.rule == "CDX-AG-001"));

        let secret = validate_claude_md("AGENTS.md", "api_key = sk-secret-value-123456");
        assert!(secret.iter().any(|d| d.rule == "CDX-AG-002"));

        let no_false_positive = validate_claude_md(
            "AGENTS.md",
            "Use task-runner and ask-for-help in local workflows.",
        );
        assert!(!no_false_positive.iter().any(|d| d.rule == "CDX-AG-002"));

        // Issue #659: prose containing "token" or "secret" should not trigger
        let prose_token = validate_claude_md(
            "AGENTS.md",
            "8. **Token efficiency** - Save tokens over decorations.",
        );
        assert!(
            !prose_token.iter().any(|d| d.rule == "CDX-AG-002"),
            "Prose word 'Token' should not trigger secret detection"
        );

        // But keyword + assignment should still trigger
        let real_secret = validate_claude_md("AGENTS.md", "token = sk-real-secret-123");
        assert!(
            real_secret.iter().any(|d| d.rule == "CDX-AG-002"),
            "Keyword in assignment context should still trigger"
        );

        // CDX-AG-003 now uses a Codex-owned list of vague rules instead of the
        // Claude memory list of model-behavior phrases.
        let generic =
            validate_claude_md("AGENTS.md", "Follow best practices and write clean code.");
        assert!(generic.iter().any(|d| d.rule == "CDX-AG-003"));
        let claude_phrase = validate_claude_md("AGENTS.md", "Be helpful and accurate.");
        assert!(!claude_phrase.iter().any(|d| d.rule == "CDX-AG-003"));
    }

    #[test]
    fn test_cdx_app_001_invalid_default_tools_approval_mode() {
        let diagnostics = validate_config(
            "[apps.my_app]\nenabled = true\ndefault_tools_approval_mode = \"manual\"",
        );
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-APP-001"));
    }

    #[test]
    fn test_codex_0_137_0_app_approvals_reviewer_not_flagged() {
        let diagnostics = validate_config(
            r#"[apps.browser]
enabled = true
approvals_reviewer = "guardian_subagent"
"#,
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006" || d.rule == "CDX-CFG-024")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "apps.*.approvals_reviewer should not trigger unknown-key or value diagnostics, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_sandbox_workspace_write_mode_is_an_unknown_key() {
        // CDX-CFG-013 was retired: no Codex schema has
        // sandbox_workspace_write.mode, so CDX-CFG-006 reports it as unknown.
        let diagnostics = validate_config("[sandbox_workspace_write]\nmode = \"everything\"");
        assert!(!diagnostics.iter().any(|d| d.rule == "CDX-CFG-013"));
        assert!(
            diagnostics
                .iter()
                .any(|d| d.rule == "CDX-CFG-006"
                    && d.message.contains("sandbox_workspace_write.mode"))
        );
    }

    #[test]
    fn test_cdx_cfg_014_invalid_model_type() {
        let diagnostics = validate_config("model = 123");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-014"));
    }

    #[test]
    fn test_cdx_cfg_014_valid_model_string_no_diagnostic() {
        let diagnostics = validate_config("model = \"o4-mini\"");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-014"));
    }

    #[test]
    fn test_cdx_cfg_015_invalid_model_provider_type() {
        let diagnostics = validate_config("model_provider = 42");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-015"));
    }

    #[test]
    fn test_cdx_cfg_016_invalid_model_reasoning_summary() {
        let diagnostics = validate_config("model_reasoning_summary = \"verbose\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-016"));
    }

    #[test]
    fn test_cdx_cfg_017_invalid_history_type() {
        let diagnostics = validate_config("history = \"not an object\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-017"));
    }

    #[test]
    fn test_cdx_cfg_018_invalid_tui_type() {
        let diagnostics = validate_config("tui = \"not an object\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-018"));
    }

    #[test]
    fn test_cdx_cfg_019_invalid_file_opener_type() {
        let diagnostics = validate_config("file_opener = 123");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-019"));
    }

    #[test]
    fn test_cdx_cfg_020_invalid_mcp_oauth_store() {
        let diagnostics = validate_config("mcp_oauth_credentials_store = \"vault\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-020"));
    }

    #[test]
    fn test_cdx_cfg_021_invalid_model_context_window() {
        let diagnostics = validate_config("model_context_window = -1");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-021"));
    }

    #[test]
    fn test_cdx_cfg_021_valid_model_context_window_no_diagnostic() {
        let diagnostics = validate_config("model_context_window = 128000");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-021"));
    }

    #[test]
    fn test_cdx_cfg_022_invalid_model_auto_compact_token_limit() {
        let diagnostics = validate_config("model_auto_compact_token_limit = -100");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-022"));
    }

    #[test]
    fn test_cdx_cfg_022_valid_limit_no_diagnostic() {
        let diagnostics = validate_config("model_auto_compact_token_limit = 4096");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-022"));
    }

    #[test]
    fn test_cdx_ag_004_is_retired() {
        let content = "# Project\n".to_string() + &"x".repeat(200_000);
        let diagnostics = validate_claude_md("AGENTS.md", &content);
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-AG-004"));
        assert!(!CODEX_MARKDOWN_RULE_IDS.contains(&"CDX-AG-004"));
    }

    #[test]
    fn test_cdx_ag_005_missing_file_reference() {
        let diagnostics =
            validate_claude_md("AGENTS.md", "Check `docs/nonexistent-file.ts` for details.");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-AG-005"));
    }

    #[test]
    fn test_cdx_ag_005_ignores_non_path_code_spans() {
        let content = "Call `store.claimHandledKey` and `client.close()`. Match `*.c` and \
            `agents/*.md`. Edit `prompts/<agent>.md` and `worker.ts`. Needs `8.0.6` at \
            `127.0.0.1`, maybe `../AgenticCore/AGENTS.md` or `~/.axiom/x.md`.";
        let diagnostics = validate_claude_md("AGENTS.md", content);
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-AG-005"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn test_cdx_ag_005_reports_once_per_file() {
        let content = "See `docs/a.md`.\nSee `docs/b.md`.\nSee `docs/c.md`.\n";
        let diagnostics = validate_claude_md("AGENTS.md", content);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-AG-005")
            .collect();
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].line, 1);
    }

    #[test]
    fn test_cdx_ag_005_skips_fenced_code() {
        let content = "```bash\ncat `docs/missing.md`\n```\n";
        let diagnostics = validate_claude_md("AGENTS.md", content);
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-AG-005"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn test_cdx_ag_005_resolves_from_project_root() {
        let temp = tempfile::TempDir::new().unwrap();
        std::fs::create_dir_all(temp.path().join("pkg/docs")).unwrap();
        std::fs::create_dir_all(temp.path().join("tools")).unwrap();
        std::fs::write(temp.path().join("tools/run.sh"), "").unwrap();
        std::fs::write(temp.path().join("pkg/docs/guide.md"), "").unwrap();
        let agents = temp.path().join("pkg/AGENTS.md");
        let content = "Use `tools/run.sh` and read `docs/guide.md`; `docs/gone.md` is stale.\n";
        std::fs::write(&agents, content).unwrap();
        let config = LintConfig::builder()
            .root_dir(temp.path().to_path_buf())
            .build()
            .unwrap();
        let diagnostics = CodexValidator.validate(&agents, content, &config);
        let hits: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-AG-005")
            .map(|d| d.message.as_str())
            .collect();
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].contains("docs/gone.md"));
    }

    #[test]
    fn test_cdx_ag_006_missing_project_context() {
        let diagnostics = validate_claude_md("AGENTS.md", "Be helpful and write good code.");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-AG-006"));
    }

    #[test]
    fn test_cdx_ag_006_has_context_no_diagnostic() {
        let diagnostics = validate_claude_md(
            "AGENTS.md",
            "# Project\nRun `npm test` to verify. Check src/ for source code.",
        );
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-AG-006"));
    }

    #[test]
    fn test_cdx_ag_007_placeholder_no_diagnostics() {
        // CDX-AG-007 is a placeholder for cross-file analysis; it should not produce diagnostics
        let diagnostics = validate_claude_md(
            "AGENTS.md",
            "# Project\nRun `npm test` to verify. Check src/ for source code.",
        );
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-AG-007"));
    }

    #[test]
    fn test_cdx_app_002_invalid_skills_type() {
        let diagnostics = validate_config("skills = \"not an object\"");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-APP-002"));
    }

    #[test]
    fn test_cdx_app_002_valid_skills_no_diagnostic() {
        let diagnostics = validate_config("[skills]");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-APP-002"));
    }

    #[test]
    fn test_cdx_app_003_invalid_profile_type() {
        let diagnostics = validate_config("profile = 123");
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-APP-003"));
    }

    #[test]
    fn test_cdx_app_003_removed_profile_selector_and_table() {
        // The selector and [profiles.*] tables are no longer read (formerly a
        // string selector passed).
        let diagnostics =
            validate_config("profile = \"default\"\n\n[profiles.default]\nmodel = \"x\"\n");
        let cdx_003: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-APP-003")
            .collect();
        assert_eq!(cdx_003.len(), 2);
        assert_eq!(cdx_003[0].line, 1);
        assert_eq!(cdx_003[1].line, 3);
        // CDX-CFG-032 leaves profile keys to CDX-APP-003.
        assert!(!diagnostics.iter().any(|d| d.rule == "CDX-CFG-032"));
    }

    // M10: Comprehensive negative test - valid config values don't trigger CDX-CFG rules
    #[test]
    fn test_cdx_cfg_negative_all_valid_values() {
        let content = r#"
model = "o4-mini"
approval_policy = "on-request"
sandbox_mode = "workspace-write"
model_reasoning_effort = "medium"
model_verbosity = "medium"
personality = "pragmatic"
model_reasoning_summary = "auto"
cli_auth_credentials_store = "auto"
mcp_oauth_credentials_store = "auto"
model_context_window = 128000
model_auto_compact_token_limit = 50000
file_opener = "code"
approvals_reviewer = "user"
service_tier = "flex"

[sandbox_workspace_write]
network_access = false

[shell_environment_policy]
inherit = "core"

[history]
max_entries = 100

[tui]
theme = "dark"

[features]
web_search = true

[skills]
enabled = true

[mcp_servers.local]
command = "node"
args = ["server.js"]
url = "https://example.com"

[windows]
sandbox = "elevated"
"#;
        let diagnostics = validate_config(content);
        let cdx_cfg: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule.starts_with("CDX-CFG-"))
            .collect();
        assert!(
            cdx_cfg.is_empty(),
            "No CDX-CFG rules should fire for valid config, got: {:?}",
            cdx_cfg.iter().map(|d| &d.rule).collect::<Vec<_>>()
        );
    }

    // M11: CDX-AG-002 interpolation exclusion
    #[test]
    fn test_cdx_ag_002_interpolation_not_flagged() {
        let diagnostics = validate_claude_md("AGENTS.md", "api_key=${MY_SECRET}");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-AG-002"));
    }

    // M12: CDX-CFG-007 suppression with hide_full_access_warning
    #[test]
    fn test_cdx_cfg_007_suppressed_with_hide_warning() {
        // The notice key only records that the TUI warning was dismissed; it
        // no longer suppresses CDX-CFG-007 (formerly it did).
        let content = r#"
sandbox_mode = "danger-full-access"

[notice]
hide_full_access_warning = true
"#;
        let diagnostics = validate_config(content);
        assert!(diagnostics.iter().any(|d| d.rule == "CDX-CFG-007"));
    }

    /// CDX-CFG-010 and MCP-018/MCP-028 reported the same MCP server secrets
    /// in config.toml. The MCP rules own them; CDX-CFG-010 keeps secrets
    /// elsewhere in the file, and the MCP ones when the MCP rules are off.
    #[test]
    fn test_cdx_cfg_010_leaves_mcp_server_secrets_to_mcp_rules() {
        let content = r#"api_key = "sk-test-secret-value-123456"

[mcp_servers.db]
command = "db-server"
env = { DB_PASSWORD = "sk-live-4f9a8b7c6d5e4f3a2b1c" }

[mcp_servers.remote]
url = "https://mcp.example.com/mcp"
bearer_token = "sk-live-4f9a8b7c6d5e4f3a2b1c"
http_headers = { Authorization = "Bearer sk-live-4f9a8b7c6d5e4f3a2b1c" }
"#;
        let cdx_010 = |diagnostics: &[Diagnostic]| -> Vec<String> {
            diagnostics
                .iter()
                .filter(|d| d.rule == "CDX-CFG-010")
                .map(|d| d.message.clone())
                .collect()
        };
        let diagnostics = validate_config(content);
        let found = cdx_010(&diagnostics);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("'api_key'"), "{found:?}");
        let mcp = crate::rules::mcp::McpValidator.validate(
            Path::new(".codex/config.toml"),
            content,
            &LintConfig::default(),
        );
        let mut mcp_rules: Vec<_> = mcp.iter().map(|d| d.rule.as_str()).collect();
        mcp_rules.sort();
        assert_eq!(mcp_rules, ["MCP-018", "MCP-028", "MCP-028"], "{mcp:?}");

        let mut no_mcp = LintConfig::default();
        no_mcp.rules_mut().disabled_rules = vec!["MCP-018".to_string(), "MCP-028".to_string()];
        let diagnostics =
            CodexValidator.validate(Path::new(".codex/config.toml"), content, &no_mcp);
        assert_eq!(cdx_010(&diagnostics).len(), 4, "{diagnostics:?}");
    }

    /// `sk-` is also the end of "task", "disk", "risk" and "desk". Only a
    /// token that starts with `sk-` is a key, wherever the string sits.
    #[test]
    fn test_cdx_cfg_010_sk_prefix_needs_a_word_boundary() {
        let reported = |content: &str| {
            validate_config(content)
                .iter()
                .any(|d| d.rule == "CDX-CFG-010")
        };
        assert!(reported("notes = \"sk-abc123def456ghi789jkl012\""));
        assert!(reported(
            "developer_instructions = \"Use sk-abc123def456ghi789jkl012 for the API.\""
        ));

        let wrong: Vec<_> = [
            "model_instructions_file = \"prompts/task-instructions.md\"",
            "developer_instructions = \"Keep the task-list current while you work.\"",
            "[mcp_servers.board]\ncommand = \"/usr/local/bin/task-board-server\"",
            "[mcp_servers.disk]\ncommand = \"node\"\ncwd = \"/srv/tools/disk-usage-dashboard\"",
            "[mcp_servers.desk]\nurl = \"https://desk-search.example.com/mcp\"",
        ]
        .into_iter()
        .filter(|content| reported(content))
        .collect();
        assert!(wrong.is_empty(), "no secret in: {wrong:#?}");
    }

    /// "Scan config string values": a key in an array is a string value too.
    #[test]
    fn test_cdx_cfg_010_reports_a_key_in_an_array() {
        let reported = |args: &str| {
            validate_config(&format!(
                "[mcp_servers.search]\ncommand = \"search-server\"\nargs = [{args}]\n"
            ))
            .iter()
            .any(|d| d.rule == "CDX-CFG-010")
        };
        assert!(!reported("\"--api-key-env\", \"SEARCH_API_KEY\""));
        assert!(reported("\"--api-key\", \"sk-abc123def456ghi789jkl012\""));
        assert!(reported("\"--api-key=sk-abc123def456ghi789jkl012\""));
    }

    /// One finding for the array, on the line of the key and not of the first
    /// `args`, and without the key itself.
    #[test]
    fn test_cdx_cfg_010_key_in_an_array_line_and_message() {
        let diagnostics = validate_config(
            r#"[mcp_servers.first]
command = "first-server"
args = ["--verbose"]

[mcp_servers.search]
command = "search-server"
args = [
  "--api-key",
  "sk-abc123def456ghi789jkl012",
]
"#,
        );
        let found: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-010")
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].line, 9);
        assert!(found[0].message.contains("mcp_servers.search.args"));
        assert!(!format!("{found:?}").contains("abc123def456"), "{found:?}");
    }

    /// MCP-018 reports a password with a dollar sign, so CDX-CFG-010 does not
    /// report it again.
    #[test]
    fn test_cdx_cfg_010_password_with_a_dollar_sign_is_reported_once() {
        let content = "[mcp_servers.db]\ncommand = \"db-server\"\nenv = { DB_PASSWORD = \"pa$sword9912Zx\" }\n";
        let mcp = crate::rules::mcp::McpValidator.validate(
            Path::new(".codex/config.toml"),
            content,
            &LintConfig::default(),
        );
        let diagnostics = validate_config(content);
        let rules: Vec<_> = mcp
            .iter()
            .chain(&diagnostics)
            .map(|d| d.rule.as_str())
            .filter(|rule| ["MCP-018", "MCP-028", "CDX-CFG-010"].contains(rule))
            .collect();
        assert_eq!(rules, ["MCP-018"]);
    }

    // M13: CDX-CFG-010 env-var exclusion
    #[test]
    fn test_cdx_cfg_010_env_var_not_flagged() {
        let content = r#"api_key = "${MY_SECRET}""#;
        let diagnostics = validate_config(content);
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-010"));
    }

    #[test]
    fn test_cdx_cfg_rules_parse_json_and_yaml_configs() {
        let json = r#"{"approval_policy":"always"}"#;
        let json_diags = validate_config_at_path(".codex/config.json", json);
        assert!(json_diags.iter().any(|d| d.rule == "CDX-CFG-001"));

        let yaml = "approval_policy: always\n";
        let yaml_diags = validate_config_at_path(".codex/config.yaml", yaml);
        assert!(yaml_diags.iter().any(|d| d.rule == "CDX-CFG-001"));
    }

    #[test]
    fn test_codex_0_128_0_new_json_yaml_keys_not_flagged() {
        // Regression guard for the JSON/YAML unknown-top-level-key path,
        // which now consults schemas/codex.rs::is_known_top_level_key (the
        // shared predicate over KNOWN_TOP_LEVEL_KEYS ∪ KNOWN_TABLE_KEYS).
        // Mirror of the TOML-side tests in schemas/codex.rs; the JSON/YAML
        // path treats top-level scalars and `[table]` keys uniformly.
        let json = r#"{
            "auto_review": {},
            "experimental_thread_store": {},
            "experimental_thread_config_endpoint": "https://example.com/threads",
            "hooks": {}
        }"#;
        let json_diags = validate_config_at_path(".codex/config.json", json);
        assert!(
            json_diags.iter().all(|d| d.rule != "CDX-004"),
            "0.128 JSON keys should not trigger CDX-004, got: {:?}",
            json_diags
                .iter()
                .filter(|d| d.rule == "CDX-004")
                .collect::<Vec<_>>()
        );

        let yaml = "auto_review: {}\nhooks: {}\nexperimental_thread_store: {}\n";
        let yaml_diags = validate_config_at_path(".codex/config.yaml", yaml);
        assert!(
            yaml_diags.iter().all(|d| d.rule != "CDX-004"),
            "0.128 YAML keys should not trigger CDX-004, got: {:?}",
            yaml_diags
                .iter()
                .filter(|d| d.rule == "CDX-004")
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_codex_unified_allowlist_fixes_json_toml_drift() {
        // Drift fix (issue #966): before unifying the top-level allow-list, the
        // JSON/YAML path flagged `debug` (a valid TOML `[debug]` table from the
        // v0.129 catch-up) because it lived only in the TOML schema list.
        // Both backends now share schemas/codex.rs::is_known_top_level_key, so
        // `debug` is accepted as JSON/YAML too.
        // (`include_apply_patch_tool` was dropped from the allow-list in #969 -
        // never in any audited schema as a top-level key or `[features]` sub-key.)
        let json = r#"{ "debug": {} }"#;
        let diags = validate_config_at_path(".codex/config.json", json);
        assert!(
            diags
                .iter()
                .all(|d| d.rule != "CDX-004" && d.rule != "CDX-CFG-006"),
            "unified keys should not be flagged on the JSON path, got: {:?}",
            diags
                .iter()
                .filter(|d| d.rule == "CDX-004" || d.rule == "CDX-CFG-006")
                .collect::<Vec<_>>()
        );

        // #969: the dropped `include_apply_patch_tool` must now be flagged as
        // unknown on the JSON backend too, mirroring the TOML-side check in
        // schemas/codex.rs::test_codex_stale_js_repl_keys_flagged - the two
        // backends stay in sync (#966), now agreeing on "unknown".
        let stale = validate_config_at_path(
            ".codex/config.json",
            r#"{ "include_apply_patch_tool": true }"#,
        );
        assert!(
            stale.iter().any(|d| d.rule == "CDX-CFG-006"),
            "dropped include_apply_patch_tool should be flagged (CDX-CFG-006) on the JSON path, got: {:?}",
            stale.iter().map(|d| d.rule.as_str()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_cdx_000_reports_json_yaml_parse_errors() {
        let invalid_json = r#"{"approval_policy":"always""#;
        let json_diags = validate_config_at_path(".codex/config.json", invalid_json);
        assert!(json_diags.iter().any(|d| d.rule == "CDX-000"));

        let invalid_yaml = "approval_policy: [always\n";
        let yaml_diags = validate_config_at_path(".codex/config.yaml", invalid_yaml);
        assert!(yaml_diags.iter().any(|d| d.rule == "CDX-000"));
    }

    // ===== CDX-CFG-023: Invalid granular approval_policy sub-field name =====

    #[test]
    fn test_cdx_cfg_023_unknown_approval_policy_sub_field() {
        let content = "[approval_policy.granular]\nunknown_field = true\nrules = true";
        let diagnostics = validate_config(content);
        let cdx_023: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-023")
            .collect();
        assert_eq!(cdx_023.len(), 1);
        assert_eq!(cdx_023[0].level, DiagnosticLevel::Warning);
        assert!(cdx_023[0].message.contains("unknown_field"));
    }

    #[test]
    fn test_cdx_cfg_023_valid_approval_policy_sub_fields_no_diagnostic() {
        let content = "[approval_policy.granular]\nsandbox_approval = true\nrules = false\nmcp_elicitations = true";
        let diagnostics = validate_config(content);
        let cdx_023: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-023")
            .collect();
        assert!(
            cdx_023.is_empty(),
            "Valid approval_policy sub-fields should not trigger CDX-CFG-023"
        );
    }

    #[test]
    fn test_cdx_cfg_023_string_approval_policy_no_diagnostic() {
        let diagnostics = validate_config("approval_policy = \"on-request\"");
        let cdx_023: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-023")
            .collect();
        assert!(cdx_023.is_empty());
    }

    #[test]
    fn test_cdx_cfg_023_object_approval_policy_no_type_error_from_001() {
        let content = "[approval_policy.granular]\nsandbox_approval = true\nrules = false\nmcp_elicitations = true";
        let diagnostics = validate_config(content);
        let cdx_001: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-001")
            .collect();
        assert!(
            cdx_001.is_empty(),
            "CDX-CFG-001 should not fire a type error for object approval_policy"
        );
    }

    #[test]
    fn test_cdx_cfg_023_granular_all_valid_no_diagnostic() {
        let content = r#"
[approval_policy.granular]
sandbox_approval = true
rules = false
mcp_elicitations = true
request_permissions = true
skill_approval = false
"#;
        let diagnostics = validate_config(content);
        let cdx_cfg: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-023" || d.rule == "CDX-CFG-001")
            .collect();
        assert!(
            cdx_cfg.is_empty(),
            "Granular approval_policy with valid sub-fields should not trigger CDX-CFG-023 or CDX-CFG-001"
        );
    }

    #[test]
    fn test_cdx_cfg_001_rejects_malformed_granular_shapes() {
        for value in [
            "{}",
            "{ rules = true }",
            "{ granular = false }",
            "{ granular = {} }",
            "{ granular = { rules = true, mcp_elicitations = true } }",
            "{ granular = { rules = true, mcp_elicitations = true, sandbox_approval = true, skill_approval = 1 } }",
            "{ granular = { rules = true, mcp_elicitations = true, sandbox_approval = true }, extra = true }",
        ] {
            let mut config = LintConfig::default();
            config.rules_mut().disabled_rules = vec!["CDX-CFG-023".into()];
            let diagnostics =
                validate_config_with_config(&format!("approval_policy = {value}"), &config);
            assert!(
                diagnostics.iter().any(|d| d.rule == "CDX-CFG-001"),
                "{value}"
            );
        }
    }

    #[test]
    fn test_cdx_cfg_001_granular_shape_json_yaml() {
        for (path, content) in [
            (
                ".codex/config.json",
                r#"{"approval_policy":{"granular":{"rules":true,"mcp_elicitations":false,"sandbox_approval":true}}}"#,
            ),
            (
                ".codex/config.yaml",
                "approval_policy:\n  granular:\n    rules: true\n    mcp_elicitations: false\n    sandbox_approval: true",
            ),
        ] {
            assert!(
                !validate_config_at_path(path, content)
                    .iter()
                    .any(|d| d.rule == "CDX-CFG-001" || d.rule == "CDX-CFG-023")
            );
        }
    }

    // ===== CDX-CFG-024: Invalid approvals_reviewer enum value =====

    #[test]
    fn test_cdx_cfg_024_invalid_approvals_reviewer() {
        let diagnostics = validate_config("approvals_reviewer = \"auto\"");
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert_eq!(cdx_024[0].level, DiagnosticLevel::Warning);
        assert!(cdx_024[0].message.contains("auto"));
    }

    #[test]
    fn test_cdx_cfg_024_valid_approvals_reviewer_user() {
        let diagnostics = validate_config("approvals_reviewer = \"user\"");
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert!(cdx_024.is_empty());
    }

    #[test]
    fn test_cdx_cfg_024_valid_approvals_reviewer_guardian() {
        let diagnostics = validate_config("approvals_reviewer = \"guardian_subagent\"");
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert!(cdx_024.is_empty());
    }

    #[test]
    fn test_cdx_cfg_024_valid_approvals_reviewer_auto_review() {
        let diagnostics = validate_config("approvals_reviewer = \"auto_review\"");
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert!(cdx_024.is_empty());
    }

    #[test]
    fn test_cdx_cfg_024_type_error() {
        let diagnostics = validate_config("approvals_reviewer = 42");
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert!(cdx_024[0].message.contains("string"));
    }

    #[test]
    fn test_cdx_cfg_024_valid_app_approvals_reviewer_auto_review() {
        let diagnostics = validate_config(
            r#"[apps.browser]
approvals_reviewer = "auto_review"
"#,
        );
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert!(cdx_024.is_empty());
    }

    #[test]
    fn test_cdx_cfg_024_valid_app_default_approvals_reviewer_auto_review() {
        let diagnostics = validate_config(
            r#"[apps._default]
approvals_reviewer = "auto_review"
"#,
        );
        let unexpected: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006" || d.rule == "CDX-CFG-024")
            .map(|d| d.message.as_str())
            .collect();
        assert!(
            unexpected.is_empty(),
            "apps._default.approvals_reviewer should not be flagged when valid, got: {unexpected:?}"
        );
    }

    #[test]
    fn test_cdx_cfg_024_invalid_app_approvals_reviewer() {
        let diagnostics = validate_config(
            r#"[apps.browser]
approvals_reviewer = "approve"
"#,
        );
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert!(
            cdx_024[0]
                .message
                .contains("apps.browser.approvals_reviewer")
        );
        assert!(cdx_024[0].message.contains("approve"));
    }

    #[test]
    fn test_cdx_cfg_024_app_approvals_reviewer_type_error() {
        let diagnostics = validate_config(
            r#"[apps.browser]
approvals_reviewer = 42
"#,
        );
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert!(cdx_024[0].message.contains("string"));
    }

    #[test]
    fn test_cdx_cfg_024_invalid_app_default_approvals_reviewer() {
        let diagnostics = validate_config(
            r#"[apps._default]
approvals_reviewer = "approve"
"#,
        );
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert!(
            cdx_024[0]
                .message
                .contains("apps._default.approvals_reviewer")
        );
        assert!(cdx_024[0].message.contains("approve"));
    }

    #[test]
    fn test_cdx_cfg_024_app_default_approvals_reviewer_type_error() {
        let diagnostics = validate_config(
            r#"[apps._default]
approvals_reviewer = 42
"#,
        );
        let cdx_024: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-024")
            .collect();
        assert_eq!(cdx_024.len(), 1);
        assert!(cdx_024[0].message.contains("string"));
    }

    // ===== CDX-CFG-025: Invalid service_tier enum value =====

    #[test]
    fn test_cdx_cfg_025_invalid_service_tier() {
        let diagnostics = validate_config("service_tier = \"turbo\"");
        let cdx_025: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-025")
            .collect();
        assert_eq!(cdx_025.len(), 1);
        assert_eq!(cdx_025[0].level, DiagnosticLevel::Warning);
        assert!(cdx_025[0].message.contains("turbo"));
    }

    #[test]
    fn test_cdx_cfg_025_valid_service_tier_flex() {
        let diagnostics = validate_config("service_tier = \"flex\"");
        let cdx_025: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-025")
            .collect();
        assert!(cdx_025.is_empty());
    }

    #[test]
    fn test_cdx_cfg_025_valid_service_tier_fast() {
        let diagnostics = validate_config("service_tier = \"fast\"");
        let cdx_025: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-025")
            .collect();
        assert!(cdx_025.is_empty());
    }

    #[test]
    fn test_cdx_cfg_025_type_error() {
        let diagnostics = validate_config("service_tier = true");
        let cdx_025: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-025")
            .collect();
        assert_eq!(cdx_025.len(), 1);
        assert!(cdx_025[0].message.contains("string"));
    }

    // ===== CDX-CFG-026: Invalid permissions.network sub-field =====

    #[test]
    fn test_cdx_cfg_026_unknown_network_sub_field() {
        // Network settings belong to a named profile (formerly a bare
        // [permissions.network] table was checked).
        let content = "[permissions.dev.network]\nunknown_option = true\nenabled = true";
        let diagnostics = validate_config(content);
        let cdx_026: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-026")
            .collect();
        assert_eq!(cdx_026.len(), 1);
        assert_eq!(cdx_026[0].level, DiagnosticLevel::Info);
        assert!(cdx_026[0].message.contains("unknown_option"));
    }

    #[test]
    fn test_cdx_cfg_026_valid_network_sub_fields_no_diagnostic() {
        let content = "[permissions.dev.network]\nenabled = true\nmode = \"limited\"\n\n[permissions.dev.network.domains]\n\"example.com\" = \"allow\"";
        let diagnostics = validate_config(content);
        let cdx_026: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-026")
            .collect();
        assert!(
            cdx_026.is_empty(),
            "Valid permissions.network sub-fields should not trigger CDX-CFG-026"
        );
    }

    #[test]
    fn test_cdx_cfg_026_accepts_transparent_tcp() {
        // `NetworkToml.transparent_tcp` is in the tagged schema from
        // rust-v0.171.0; a misspelling is still reported.
        let valid = "[permissions.dev.network]\ntransparent_tcp = true\n";
        assert!(
            validate_config(valid)
                .iter()
                .all(|d| d.rule != "CDX-CFG-026")
        );
        let typo = "[permissions.dev.network]\ntransparent_tpc = true\n";
        let diagnostics = validate_config(typo);
        let cdx_026: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-026")
            .collect();
        assert_eq!(cdx_026.len(), 1);
        assert!(cdx_026[0].message.contains("transparent_tpc"));
        assert!(cdx_026[0].message.contains("transparent_tcp"));
    }

    #[test]
    fn test_cdx_cfg_026_no_permissions_network_no_diagnostic() {
        let diagnostics = validate_config("model = \"o4-mini\"");
        let cdx_026: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-026")
            .collect();
        assert!(cdx_026.is_empty());
    }

    // ===== CDX-CFG-027: Invalid windows.sandbox enum value =====

    #[test]
    fn test_cdx_cfg_027_invalid_windows_sandbox() {
        let content = "[windows]\nsandbox = \"permissive\"";
        let diagnostics = validate_config(content);
        let cdx_027: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-027")
            .collect();
        assert_eq!(cdx_027.len(), 1);
        assert_eq!(cdx_027[0].level, DiagnosticLevel::Info);
        assert!(cdx_027[0].message.contains("permissive"));
    }

    #[test]
    fn test_cdx_cfg_027_valid_windows_sandbox_elevated() {
        let content = "[windows]\nsandbox = \"elevated\"";
        let diagnostics = validate_config(content);
        let cdx_027: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-027")
            .collect();
        assert!(cdx_027.is_empty());
    }

    #[test]
    fn test_cdx_cfg_027_valid_windows_sandbox_unelevated() {
        let content = "[windows]\nsandbox = \"unelevated\"";
        let diagnostics = validate_config(content);
        let cdx_027: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-027")
            .collect();
        assert!(cdx_027.is_empty());
    }

    #[test]
    fn test_cdx_cfg_027_valid_windows_sandbox_mxc() {
        // `mxc` is the third value of the `WindowsSandboxModeToml` enum in
        // the tagged schema; the message for another value lists all three.
        let diagnostics = validate_config("[windows]\nsandbox = \"mxc\"");
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-027"));
        let diagnostics = validate_config("[windows]\nsandbox = \"mcx\"");
        let cdx_027: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-027")
            .collect();
        assert_eq!(cdx_027.len(), 1);
        assert!(cdx_027[0].message.contains("'mcx'"));
        assert!(cdx_027[0].message.contains("elevated, unelevated, mxc"));
        assert!(
            cdx_027[0]
                .suggestion
                .as_deref()
                .is_some_and(|s| s.contains("mxc"))
        );
    }

    #[test]
    fn test_cdx_cfg_027_type_error() {
        let content = "[windows]\nsandbox = 123";
        let diagnostics = validate_config(content);
        let cdx_027: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-027")
            .collect();
        assert_eq!(cdx_027.len(), 1);
        assert!(cdx_027[0].message.contains("string"));
    }

    // ===== CDX-CFG-028: Unsupported inline MCP bearer_token field =====

    #[test]
    fn test_cdx_cfg_028_flags_inline_bearer_token() {
        let content = "[mcp_servers.myserver]\nurl = \"https://api.example.com\"\nbearer_token = \"sk-live-...\"";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert_eq!(cdx_028.len(), 1);
        assert_eq!(cdx_028[0].level, DiagnosticLevel::Error);
        assert!(cdx_028[0].message.contains("myserver"));
        assert!(cdx_028[0].message.contains("bearer_token_env_var"));
    }

    #[test]
    fn test_cdx_cfg_028_bearer_token_env_var_is_fine() {
        let content = "[mcp_servers.myserver]\nurl = \"https://api.example.com\"\nbearer_token_env_var = \"MY_API_TOKEN\"";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert!(
            cdx_028.is_empty(),
            "bearer_token_env_var is the documented replacement and must not flag"
        );
    }

    #[test]
    fn test_cdx_cfg_028_flags_each_server_independently() {
        let content = "\
[mcp_servers.s1]
url = \"https://a.example.com\"
bearer_token = \"t1\"

[mcp_servers.s2]
url = \"https://b.example.com\"
bearer_token = \"t2\"

[mcp_servers.s3]
url = \"https://c.example.com\"
bearer_token_env_var = \"S3_TOKEN\"
";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert_eq!(cdx_028.len(), 2, "only s1 and s2 should flag, not s3");
        let names: Vec<String> = cdx_028.iter().map(|d| d.message.clone()).collect();
        assert!(names.iter().any(|m| m.contains("s1")));
        assert!(names.iter().any(|m| m.contains("s2")));
        assert!(!names.iter().any(|m| m.contains("'s3'")));
    }

    #[test]
    fn test_cdx_cfg_028_does_not_double_report_with_cdx_cfg_006() {
        // Guardrail: bearer_token is suppressed from the CDX-CFG-006 unknown-key
        // path (which DOES walk nested keys like mcp_servers.*.x) when
        // CDX-CFG-028 is active. Otherwise users would get two diagnostics for
        // the same line - generic "unknown key" warning + specific
        // "use bearer_token_env_var" error.
        let content =
            "[mcp_servers.myserver]\nurl = \"https://api.example.com\"\nbearer_token = \"secret\"";
        let diagnostics = validate_config(content);
        let cfg_006_for_bearer: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006" && d.message.contains("bearer_token"))
            .collect();
        assert!(
            cfg_006_for_bearer.is_empty(),
            "bearer_token must not trigger CDX-CFG-006 when CDX-CFG-028 is handling it, got {:?}",
            cfg_006_for_bearer
        );
    }

    #[test]
    fn test_cdx_cfg_028_disabled_falls_through_to_cdx_cfg_006() {
        // Contract: if the user disables CDX-CFG-028, bearer_token must NOT be
        // silently accepted - it still falls through to the generic unknown-key
        // path (CDX-CFG-006) so the diagnosis surfaces one way or another.
        use crate::config::LintConfig;
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CDX-CFG-028".to_string()];
        let content =
            "[mcp_servers.myserver]\nurl = \"https://api.example.com\"\nbearer_token = \"secret\"";
        let validator = CodexConfigValidator;
        let diagnostics = validator.validate(std::path::Path::new("config.toml"), content, &config);
        let cfg_006_for_bearer: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-006" && d.message.contains("bearer_token"))
            .collect();
        assert_eq!(
            cfg_006_for_bearer.len(),
            1,
            "with CDX-CFG-028 disabled, bearer_token must fall through to the generic unknown-key path"
        );
    }

    #[test]
    fn test_cdx_cfg_028_line_points_at_bearer_token_not_line_1() {
        // Contract: the diagnostic line number points at the actual
        // `bearer_token =` line, not line 1 (which was the bug in the first
        // draft - line_for with a dotted path misses the flat key_lines map).
        let content = "\
# leading comment line 1
# another comment line 2

[mcp_servers.myserver]
url = \"https://api.example.com\"
bearer_token = \"secret\"
";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert_eq!(cdx_028.len(), 1);
        assert_eq!(
            cdx_028[0].line, 6,
            "diagnostic must point at the bearer_token line, not line 1"
        );
    }

    #[test]
    fn test_cdx_cfg_028_matches_quoted_bearer_token_key() {
        // TOML allows quoted keys, and the config parser will normalize both
        // `bearer_token = ...` and `"bearer_token" = ...` to the same map key.
        // The line scanner must handle both forms so users don't get line 1
        // fallback on the quoted form.
        let content = "\
[mcp_servers.myserver]
url = \"https://api.example.com\"
\"bearer_token\" = \"secret\"
";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert_eq!(cdx_028.len(), 1);
        assert_eq!(
            cdx_028[0].line, 3,
            "quoted bearer_token key must report its actual line, not line 1"
        );
    }

    #[test]
    fn test_cdx_cfg_028_distinct_lines_for_distinct_servers() {
        // Contract: with two servers both setting bearer_token, each diagnostic
        // must get its own line - not both reporting the same first-match line.
        let content = "\
[mcp_servers.s1]
url = \"https://a.example.com\"
bearer_token = \"t1\"

[mcp_servers.s2]
url = \"https://b.example.com\"
bearer_token = \"t2\"
";
        let diagnostics = validate_config(content);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert_eq!(cdx_028.len(), 2);
        let s1 = cdx_028
            .iter()
            .find(|d| d.message.contains("s1"))
            .expect("s1 diag");
        let s2 = cdx_028
            .iter()
            .find(|d| d.message.contains("s2"))
            .expect("s2 diag");
        assert_eq!(s1.line, 3, "s1 bearer_token should be line 3");
        assert_eq!(s2.line, 7, "s2 bearer_token should be line 7");
    }

    // ===== CDX-CFG-029: invalid agents concurrency limit =====

    #[test]
    fn test_cdx_cfg_029_current_field_accepts_positive_integer_with_multi_agent_v2() {
        let content = "\
[agents]
max_concurrent_threads_per_session = 4

[features]
multi_agent_v2 = true
";
        let diagnostics = validate_config(content);
        assert!(diagnostics.iter().all(|d| d.rule != "CDX-CFG-029"));
    }

    #[test]
    fn test_cdx_cfg_029_legacy_alias_accepts_positive_integer_with_multi_agent_v2() {
        let content = "\
[agents]
max_threads = 2

[features.multi_agent_v2]
enabled = true
";
        let diagnostics = validate_config(content);
        assert!(
            diagnostics.iter().all(|d| d.rule != "CDX-CFG-029"),
            "Codex 0.145 keeps agents.max_threads as a supported alias"
        );
    }

    #[test]
    fn test_cdx_cfg_029_zero_current_field_flags() {
        let diagnostics = validate_config("[agents]\nmax_concurrent_threads_per_session = 0\n");
        let hit = diagnostics
            .iter()
            .find(|d| d.rule == "CDX-CFG-029")
            .expect("zero concurrency limit should be rejected");
        assert_eq!(hit.level, DiagnosticLevel::Error);
        assert_eq!(hit.line, 2);
        assert!(hit.message.contains("max_concurrent_threads_per_session"));
    }

    #[test]
    fn test_cdx_cfg_029_negative_legacy_alias_flags() {
        let diagnostics = validate_config("[agents]\nmax_threads = -1\n");
        let hit = diagnostics
            .iter()
            .find(|d| d.rule == "CDX-CFG-029")
            .expect("negative legacy concurrency limit should be rejected");
        assert_eq!(hit.level, DiagnosticLevel::Error);
        assert!(hit.message.contains("max_threads"));
    }

    #[test]
    fn test_cdx_cfg_029_non_integer_value_flags() {
        for content in [
            "[agents]\nmax_concurrent_threads_per_session = \"4\"\n",
            "[agents]\nmax_threads = 1.5\n",
        ] {
            let diagnostics = validate_config(content);
            assert_eq!(
                diagnostics
                    .iter()
                    .filter(|d| d.rule == "CDX-CFG-029")
                    .count(),
                1
            );
        }
    }

    #[test]
    fn test_cdx_cfg_029_rejects_current_field_and_alias_together() {
        let content = "[agents]\nmax_concurrent_threads_per_session = 4\nmax_threads = 3\n";
        let diagnostics = validate_config(content);
        let hit = diagnostics
            .iter()
            .find(|d| d.rule == "CDX-CFG-029")
            .expect("duplicate concurrency field should be rejected");
        assert_eq!(hit.line, 3);
        assert!(hit.message.contains("cannot both be set"));
    }

    #[test]
    fn test_cdx_cfg_029_can_be_disabled() {
        use crate::config::LintConfig;
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CDX-CFG-029".to_string()];
        let content = "[agents]\nmax_concurrent_threads_per_session = 0\n";
        let validator = CodexConfigValidator;
        let diagnostics = validator.validate(std::path::Path::new("config.toml"), content, &config);
        let cdx_029: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-029")
            .collect();
        assert!(cdx_029.is_empty());
    }

    #[test]
    fn test_cdx_cfg_028_can_be_disabled() {
        use crate::config::LintConfig;
        let mut config = LintConfig::default();
        config.rules_mut().disabled_rules = vec!["CDX-CFG-028".to_string()];
        let content = "[mcp_servers.myserver]\nurl = \"https://api.example.com\"\nbearer_token = \"sk-live-...\"";
        let validator = CodexConfigValidator;
        let diagnostics = validator.validate(std::path::Path::new("config.toml"), content, &config);
        let cdx_028: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.rule == "CDX-CFG-028")
            .collect();
        assert!(cdx_028.is_empty());
    }
}
