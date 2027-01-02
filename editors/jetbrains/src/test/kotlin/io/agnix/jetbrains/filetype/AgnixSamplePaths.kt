package io.agnix.jetbrains.filetype

/**
 * Example paths for every non-generic FileType of
 * crates/agnix-core/src/file_types/detection.rs, as in the VS Code extension's
 * filePatterns.test.ts, split by whether the plugin sends the file.
 */
internal object AgnixSamplePaths {

    /** Agent files the plugin sends to agnix-lsp. */
    val DETECTED: Map<String, List<String>> = mapOf(
        "Skill" to listOf(
            "SKILL.md",
            ".claude/skills/review/SKILL.md",
            ".devin/skills/deploy/SKILL.md",
            ".omp/skills/review/SKILL.md"
        ),
        "ClaudeMd" to listOf("CLAUDE.md", "CLAUDE.local.md", "AGENTS.md", "AGENTS.local.md", "pkg/AGENTS.override.md"),
        "Agent" to listOf(".claude/agents/reviewer.md", "agents/team/reviewer.md"),
        "AmpCheck" to listOf(
            ".agents/checks/security.md",
            "/home/me/.config/amp/checks/perf.md",
            "/home/me/.config/agents/checks/a/b.md"
        ),
        "Hooks" to listOf(
            ".claude/settings.json",
            ".claude/settings.local.json",
            ".claude/managed-settings.json",
            "/Library/Application Support/ClaudeCode/managed-settings.json",
            "/etc/claude-code/managed-settings.d/10-base.json",
            "C:\\Program Files\\ClaudeCode\\managed-settings.json",
            "my-plugin/hooks/hooks.json"
        ),
        "Plugin" to listOf(".claude-plugin/plugin.json"),
        "ClaudeMarketplace" to listOf(".claude-plugin/marketplace.json"),
        "Mcp" to listOf(".mcp.json", "tools.mcp.json", "mcp.json", ".cursor/mcp.json", "mcp-servers.json"),
        "Copilot" to listOf(".github/copilot-instructions.md"),
        "CopilotScoped" to listOf(
            ".github/instructions/coding.instructions.md",
            ".github/instructions/web/react.instructions.md"
        ),
        "CopilotAgent" to listOf(
            ".github/agents/reviewer.md",
            ".github/agents/team/lead.agent.md",
            "/home/me/.copilot/agents/a.md",
            "reviewer.agent.md",
            "legacy.chatmode.md"
        ),
        "CopilotPrompt" to listOf(".github/prompts/release.prompt.md"),
        "CopilotHooks" to listOf(
            ".github/hooks/lint.json",
            "/home/me/.copilot/hooks/audit.json",
            ".github/copilot/settings.json",
            ".github/copilot/settings.local.json",
            "/home/me/.copilot/settings.json",
            ".github/workflows/copilot-setup-steps.yml",
            ".github/workflows/copilot-setup-steps.yaml"
        ),
        "CopilotPlugin" to listOf(".github/plugin/plugin.json", ".plugin/plugin.json"),
        "ClaudeRule" to listOf(".claude/rules/style.md", ".claude/rules/frontend/react.md"),
        "ClaudeOutputStyle" to listOf(".claude/output-styles/terse.md"),
        "ClaudeMemoryIndex" to listOf(
            ".claude/agent-memory/reviewer/MEMORY.md",
            ".claude/agent-memory-local/reviewer/MEMORY.md",
            "/home/me/.claude/projects/app/memory/MEMORY.md"
        ),
        "ClaudeIgnore" to listOf(".claudeignore"),
        "ReviewMd" to listOf("REVIEW.md", "services/billing/REVIEW.md"),
        "ClaudeCommand" to listOf(".claude/commands/deploy.md", ".claude/commands/frontend/component.md"),
        "CursorRule" to listOf(".cursor/rules/typescript.mdc", ".cursor/rules/web/react.md"),
        "CursorHooks" to listOf(".cursor/hooks.json"),
        "CursorAgent" to listOf(".cursor/agents/reviewer.md", ".cursor/agents/team/AGENTS.md"),
        "CursorEnvironment" to listOf(".cursor/environment.json"),
        "CursorRulesLegacy" to listOf(".cursorrules", ".cursorrules.md"),
        "CursorCliConfig" to listOf(".cursor/cli.json", "/home/me/.cursor/cli-config.json"),
        "CursorPermissions" to listOf(".cursor/permissions.json", "/home/me/.cursor/permissions.json"),
        "CursorPlugin" to listOf(".cursor-plugin/plugin.json", ".cursor-plugin/marketplace.json"),
        "CursorIgnore" to listOf(".cursorignore"),
        "ClineRules" to listOf(".clinerules"),
        "ClineRulesFolder" to listOf(
            ".clinerules/style.md",
            ".clinerules/workflows/release.md",
            ".cline/rules/style.md",
            ".cline/workflows/release.md"
        ),
        "ClineIgnore" to listOf(".clineignore"),
        "ClineMcpSettings" to listOf("/home/me/.cline/data/settings/cline_mcp_settings.json"),
        "OpenCodeConfig" to listOf("opencode.json", "opencode.jsonc"),
        "OpenCodeAgent" to listOf(
            ".opencode/agents/review.md",
            ".opencode/agent/review.md",
            ".opencode/modes/plan.md",
            ".opencode/mode/plan.md",
            "/home/me/.config/opencode/agents/team/lead.md",
            "/etc/opencode/agents/ops.md"
        ),
        "OpenCodeCommand" to listOf(
            ".opencode/commands/test.md",
            ".opencode/command/nested/test.md",
            "/home/me/.config/opencode/commands/x.md"
        ),
        "GeminiMd" to listOf("GEMINI.md", "GEMINI.local.md"),
        "GeminiSettings" to listOf(
            ".gemini/settings.json",
            "/home/me/.gemini/settings.json",
            ".gemini/settings.local.json"
        ),
        "AmpSettings" to listOf(".amp/settings.json", "/etc/ampcode/managed-settings.json"),
        "AmpSkillMcp" to listOf(".agents/skills/browser/mcp.json", "/home/me/.config/amp/skills/db/mcp.json"),
        "GeminiExtension" to listOf("gemini-extension.json", ".gemini/extensions/tools/gemini-extension.json"),
        "GeminiIgnore" to listOf(".geminiignore"),
        "GeminiHooks" to listOf(".gemini/extensions/tools/hooks/hooks.json"),
        "GeminiCommand" to listOf(
            ".gemini/commands/review.toml",
            ".gemini/commands/git/commit.toml",
            "/home/me/.gemini/commands/x.toml",
            ".gemini/extensions/tools/commands/deploy.toml",
            ".gemini/extensions/tools/commands/a/b.toml"
        ),
        "GeminiPolicy" to listOf(
            ".gemini/policies/base.toml",
            "/home/me/.gemini/policies/user.toml",
            ".gemini/extensions/tools/policies/ext.toml",
            "/etc/gemini-cli/policies/admin.toml",
            "/Library/Application Support/GeminiCli/policies/admin.toml",
            "C:\\ProgramData\\gemini-cli\\policies\\admin.toml"
        ),
        "GeminiAgent" to listOf(".gemini/agents/researcher.md", ".gemini/extensions/tools/agents/helper.md"),
        "CodexConfig" to listOf(".codex/config.toml", ".codex/config.json"),
        "CodexPlugin" to listOf(".codex-plugin/plugin.json"),
        "CodexRequirements" to listOf(
            "/etc/codex/requirements.toml",
            "C:\\ProgramData\\OpenAI\\Codex\\requirements.toml"
        ),
        "CodexHooks" to listOf(".codex/hooks.json", "/home/me/.codex/hooks.json"),
        "CodexAgent" to listOf(".codex/agents/reviewer.toml"),
        "CodexPrompt" to listOf("/home/me/.codex/prompts/review.md"),
        "WindsurfRule" to listOf(".devin/rules/style.md", ".windsurf/rules/web/react.md"),
        "WindsurfWorkflow" to listOf(
            ".devin/workflows/release.md",
            ".windsurf/workflows/deploy.md",
            "/home/me/.codeium/windsurf/global_workflows/triage.md"
        ),
        "WindsurfRulesLegacy" to listOf(".windsurfrules"),
        "WindsurfGlobalRules" to listOf("/home/me/.codeium/windsurf/memories/global_rules.md"),
        "WindsurfHooks" to listOf(
            ".devin/hooks.json",
            ".windsurf/hooks.json",
            "/home/me/.codeium/windsurf/hooks.json",
            "/home/me/.codeium/hooks.json",
            "/Library/Application Support/Devin/hooks.json",
            "/etc/windsurf/hooks.json",
            "C:\\ProgramData\\Devin\\hooks.json"
        ),
        "KiroSteering" to listOf(".kiro/steering/product.md", ".kiro/steering/web/react.md"),
        "KiroPower" to listOf("POWER.md", ".kiro/powers/installed/stripe/POWER.md"),
        "KiroPowerPlugin" to listOf(".kiro/powers/stripe/plugin.json", "powers/stripe/plugin.json"),
        "KiroPowerSteering" to listOf(
            ".kiro/powers/stripe/steering/setup.md",
            ".kiro/powers/installed/stripe/steering/setup.md",
            "power/steering/setup.md",
            "stripe/dev.kiro/steering/setup.md",
            "stripe/dev.kiro/INSTRUCTIONS.md"
        ),
        "KiroAgent" to listOf(
            ".kiro/agents/reviewer.json",
            ".kiro/agents/team/reviewer.md",
            ".amazonq/cli-agents/dev.json"
        ),
        "KiroHook" to listOf(".kiro/hooks/lint.kiro.hook"),
        "KiroHookV3" to listOf(".kiro/hooks/lint.json"),
        "KiroMcp" to listOf(".kiro/settings/mcp.json", ".kiro/powers/stripe/mcp.json"),
        "KiroSettings" to listOf(".kiro/settings/cli.json", "/home/me/.kiro/settings/cli.json"),
        "KiroPermissions" to listOf(
            "/home/me/.kiro/settings/permissions.json",
            "/etc/kiro/managed-settings.json",
            "/Library/Application Support/Kiro/managed-settings.json"
        ),
        "KiroWorkflow" to listOf(".kiro/workflows/plan.workflow.json"),
        "KiroIgnore" to listOf(".kiroignore", "packages/api/.kiroignore", "/home/me/.kiro/settings/kiroignore"),
        "KiroReviewRules" to listOf("REVIEW_RULES.yaml", "/home/me/project/REVIEW_RULES.yaml"),
        "PiConfig" to listOf(
            ".pi/settings.json",
            "/home/me/.pi/agent/models.json",
            ".pi/agent/keybindings.json",
            ".pi/agent/themes/dark.json"
        ),
        "PiPrompt" to listOf(".pi/prompts/review.md", ".pi/agent/SYSTEM.md", ".pi/APPEND_SYSTEM.md"),
        "AntigravityConfig" to listOf(
            ".agents/mcp_config.json",
            ".agent/rules.json",
            "_agents/hooks.json",
            "_agent/mcp_config.json",
            "/home/me/.gemini/antigravity-cli/settings.json",
            "/home/me/.gemini/config/hooks.json"
        ),
        "AntigravityRule" to listOf(
            ".agents/rules/review.md",
            "_agents/rules/review.md",
            "_agent/rules/review.md",
            "/home/me/.gemini/config/rules/review.md"
        ),
        "AntigravityAgent" to listOf(".agents/agents/review.md"),
        "GrokConfig" to listOf(
            ".grok/config.toml",
            "/etc/grok/requirements.toml",
            ".grok/sandbox.toml",
            ".grok/roles/review.toml",
            "/etc/grok/personas/ops.toml",
            ".grok/hooks/start.json",
            ".grok/lsp.json",
            ".grok-plugin/marketplace.json"
        ),
        "GrokRule" to listOf(".grok/rules/review.md"),
        "GrokAgent" to listOf(".grok/agents/review.md"),
        "OmpConfig" to listOf(
            ".omp/mcp.json",
            "/home/me/.omp/agent/mcp.json",
            ".omp/plugins/demo/plugin.json",
            ".omp-plugin/plugin.json",
            ".omp-plugin/marketplace.json"
        ),
        "KiroNotLoaded" to listOf(
            ".kiro/hooks/nested/lint.json",
            ".kiro/workflows/plan.json",
            ".kiro/workflows/nested/plan.workflow.json",
            ".kiro/settings.json",
            ".kiro/mcp.json"
        )
    )

    /**
     * Agent files agnix detects that the plugin does not send, because
     * plugin.xml has no mapping for their file names (see
     * AgnixFileTypes.MAPPED_SUFFIXES).
     */
    val NOT_SENT: Map<String, List<String>> = mapOf(
        "ClineRulesFolder" to listOf(
            ".clinerules/notes.txt",
            ".clinerules/hooks/TaskStart",
            ".cline/hooks/PreToolUse.sh"
        ),
        "OpenCodeTool" to listOf(
            ".opencode/tools/search.ts",
            ".opencode/tool/search.js",
            "/home/me/.config/opencode/tools/db.mts",
            "C:\\ProgramData\\opencode\\tools\\x.cjs"
        ),
        "OpenCodePlugin" to listOf(
            ".opencode/plugins/notify.ts",
            ".opencode/plugin/notify.mjs",
            "/Library/Application Support/opencode/plugins/p.js"
        ),
        "AmpSettings" to listOf(".amp/settings.jsonc", "/home/me/.config/amp/settings.jsonc"),
        "CodexConfig" to listOf(".codex/config.yaml", ".codex/config.yml"),
        "CodexRules" to listOf(
            ".codex/rules/default.rules",
            "/home/me/.codex/rules/git.rules",
            "/etc/codex/rules/admin.rules"
        ),
        "CodexSkillMetadata" to listOf(
            ".agents/skills/review/agents/openai.yaml",
            "plugin/skills/deploy/agents/openai.yaml"
        ),
        "KiroPermissions" to listOf(
            "/home/me/.kiro/settings/permissions.yaml",
            "/home/me/.kiro/workspace-roots/abc123/permissions.yaml"
        ),
        "KiroWorkflow" to listOf(".kiro/workflows/plan.workflow.yaml", "/home/me/.kiro/workflows/ship.workflow.yml"),
        "GrokWorkflow" to listOf(
            ".grok/workflows/survey.js",
            "/home/me/.grok/workflows/review-pr.js",
            "/etc/grok/workflows/audit.js"
        ),
        "OmpConfig" to listOf(
            ".omp/config.yml",
            ".omp/config.yaml",
            "/home/me/.omp/agent/models.yml",
            ".omp/keybindings.yml",
            "/home/me/.omp/profiles/work/agent/config.yml"
        ),
        "KiroNotLoaded" to listOf(
            ".kiro/agents/reviewer.jsonc",
            ".kiro/hooks/lint.yaml",
            ".kiro/settings/permissions.yml",
            ".kiro/settings/mcp.jsonc"
        )
    )

    /**
     * Paths the detection tests of agnix-core type as agent files although
     * their directories, file names or extensions differ in case from the
     * usual spelling. The server compares these without regard to case.
     */
    val CASE_VARIANTS: List<String> = listOf(
        ".GITHUB/copilot-instructions.md",
        ".GITHUB/PROMPTS/refactor.prompt.md",
        ".GITHUB/HOOKS/hooks.json",
        ".GITHUB/WORKFLOWS/copilot-setup-steps.yml",
        ".cursor/rules/custom.MD",
        ".cursor/rules/custom.MDC",
        "project/.CURSOR/HOOKS.JSON",
        "project/.CURSOR/ENVIRONMENT.JSON",
        "project/.cursor/agents/reviewer.MD",
        ".GEMINI/settings.json",
        ".GeMiNi/settings.local.json",
        ".AGENTS/CHECKS/security.md",
        "home/.kiro/agents/reviewer.JSON",
        "home/.KIRO/AGENTS/reviewer.json",
        "home/.KIRO/AGENTS/team/reviewer.md",
        "home/.KIRO/AGENTS/team/reviewer.MD",
        ".KIRO/HOOKS/on-save.kiro.hook",
        ".KIRO/HOOKS/global-audit.json",
        ".KIRO/HOOKS/global-audit.JSON",
        ".KIRO/SETTINGS/MCP.JSON",
        // Names the server compares without case in any directory or in a
        // power or plugin directory (FOLDED_NAME_PATTERNS, NATIVE_DIRECTORIES).
        "src/Reviewer.AGENT.md",
        "prompts/Legacy.ChatMode.MD",
        ".kiro/powers/stripe/power.md",
        ".kiro/powers/installed/stripe/Plugin.JSON",
        ".KIRO/powers/stripe/MCP.json",
        ".grok-plugin/Plugin.JSON",
        "my-plugin/.Antigravity-Plugin/plugin.JSON"
    )

    /** Case variants of names the server matches exactly; they are not agent files. */
    val EXACT_CASE_ONLY: List<String> = listOf(
        "skill.md",
        "Skill.md",
        "claude.md",
        "agents.md",
        "review.md",
        "gemini.md",
        "Plugin.json",
        "MCP.json",
        "review_rules.yaml",
        "OpenCode.json",
        "power.md",
        "powers/stripe/Plugin.JSON"
    )

    /** Paths agnix does not lint as agent files, or lints only after a sibling-file lookup. */
    val NOT_DETECTED: List<String> = listOf(
        "README.md",
        "docs/guide.md",
        "tsconfig.json",
        "config.json",
        ".vscode/settings.json",
        "Cargo.toml",
        "pyproject.toml",
        ".gitignore",
        "src/index.ts",
        "skill.md",
        ".opencode/node_modules/lib/index.js",
        ".kiro/specs/feature/requirements.md",
        ".devin/config.json",
        ".devin/hooks.v1.json",
        ".amp/settings.local.json",
        ".github/workflows/ci.yml",
        "skills/agents/openai.yaml",
        "commands/deploy.toml",
        "my-ext/policies/ext.toml",
        "package.json",
        "data/notes.txt",
        "config/app.yaml",
        "workflows/survey.js",
        "REVIEW_RULES.yml",
        "review.md"
    )

    /** Sample paths as the IDE reports them: absolute. */
    fun absolute(path: String): String =
        if (path.startsWith("/") || path.matches(Regex("^[A-Za-z]:.*"))) path else "/project/$path"
}
