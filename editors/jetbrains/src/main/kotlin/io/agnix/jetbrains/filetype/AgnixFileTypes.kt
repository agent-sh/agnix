package io.agnix.jetbrains.filetype

import com.intellij.ide.FileIconProvider
import com.intellij.openapi.project.Project
import com.intellij.openapi.vfs.VirtualFile
import io.agnix.jetbrains.AgnixIcons
import javax.swing.Icon

/**
 * Decorates skills without replacing the native Markdown file type.
 * Markdown preview and editor providers use that native type, not just its language.
 */
class AgnixSkillIconProvider : FileIconProvider {
    override fun getIcon(file: VirtualFile, flags: Int, project: Project?): Icon? {
        return if (!file.isDirectory && file.name == "SKILL.md") AgnixIcons.AGNIX else null
    }
}

/**
 * Decides which files are sent to agnix-lsp.
 */
object AgnixFileTypes {

    /**
     * Tool directories whose Markdown, JSON and TOML files are all sent: Pi,
     * Grok Build and Antigravity CLI keep skills, agents, rules, prompts and
     * plugin files below them at any depth. Compared in lower case, as the
     * server lowers every path component for these three tools.
     */
    private val NATIVE_DIRECTORIES = listOf(
        "/.pi/",
        "/.grok/",
        "/.agents/",
        "/.agent/",
        "/_agents/",
        "/_agent/",
        "/.gemini/config/",
        "/.gemini/antigravity-cli/",
        "/etc/grok/",
        "/.grok-plugin/",
        "/.antigravity-plugin/",
        "/.omp/",
        "/.omp-plugin/"
    )

    private val NATIVE_SUFFIXES = listOf(".md", ".json", ".toml")

    /** Directories below which OpenCode loads agents, commands, tools and plugins. */
    private const val OPENCODE_ROOTS =
        "{.opencode,.config/opencode,etc/opencode,Application Support/opencode,ProgramData/opencode}"

    /** Module extensions OpenCode loads as custom tools and plugins. */
    private const val JS_MODULE_EXTENSIONS = "{ts,js,mts,mjs,cts,cjs}"

    /**
     * File names plugin.xml maps to the server: suffixes and exact names.
     *
     * LSP4IJ treats every file whose name has a mapping as supported by a
     * language server before it asks the document matcher. It then hides its
     * own "install a language server" banner on the file and, for plain text
     * and TextMate files, replaces the PSI view provider. A mapping for
     * `*.yaml`, `*.js`, `*.ts` or `*.txt` would do that to every such file in
     * every project, so a name is mapped only when the name itself says agent
     * file, next to the Markdown, JSON and TOML mappings the plugin always
     * had. Agent files with other names (Grok Build workflows, OpenCode tools
     * and plugins, Codex `.rules`, most YAML and JSONC files) are not sent;
     * the README lists them. `openai.yaml`, `permissions.yaml` and
     * `config.yaml` are left out for the same reason: they are ordinary file
     * names too, and the mapping would change LSP4IJ's treatment of every
     * file with such a name. A unit test keeps these two lists and plugin.xml
     * identical.
     */
    internal val MAPPED_SUFFIXES = listOf(".md", ".mdc", ".json", ".toml", ".kiro.hook")

    internal val MAPPED_NAMES = setOf(
        ".cursorrules",
        ".clinerules",
        ".windsurfrules",
        "opencode.jsonc",
        "REVIEW_RULES.yaml",
        "copilot-setup-steps.yml",
        "copilot-setup-steps.yaml",
        ".claudeignore",
        ".cursorignore",
        ".clineignore",
        ".geminiignore",
        ".kiroignore",
        "kiroignore"
    )

    /**
     * Glob patterns for the files agnix recognises from their path alone.
     *
     * The list is `AGNIX_FILE_PATTERNS` of `editors/vscode/src/filePatterns.ts`,
     * which follows the path detection in
     * `crates/agnix-core/src/file_types/detection.rs`: keep the two in step.
     * A common name is matched only in the directory that makes it an agent
     * file (`.claude/settings.json`, not every `settings.json`). One entry is
     * added to that list: every `.mdc` file is sent, as before. A pattern
     * matters here only for file names that [hasMappedFileName] accepts. A
     * unit test of the VS Code extension compares the three editors' lists.
     *
     * Case: a pattern that names a directory is matched without regard to
     * ASCII case, because the server compares most directory names, and the
     * file names and extensions it looks up in them, that way
     * (`.KIRO/HOOKS/audit.JSON`, `.GITHUB/copilot-instructions.md`). A bare
     * file name that is an agent file anywhere (`SKILL.md`, `REVIEW.md`)
     * keeps its exact case, as on the server; the few bare names the server
     * does compare without case are in [FOLDED_NAME_PATTERNS]. Where the
     * server is stricter than this, the file is sent and the server skips it.
     *
     * Syntax: a path segment of two stars matches any number of segments, one
     * star stays within a segment, and `{a,b}` groups are not nested.
     */
    private val FILE_PATTERNS = listOf(
        // Agent Skills (any tool) and Claude Code / AGENTS.md memory files
        "**/SKILL.md",
        "**/CLAUDE.md",
        "**/CLAUDE.local.md",
        "**/AGENTS.md",
        "**/AGENTS.local.md",
        "**/AGENTS.override.md",

        // Claude Code
        "**/.claude/settings.json",
        "**/.claude/settings.local.json",
        "**/.claude/managed-settings.json",
        "**/{Library/Application Support/ClaudeCode,etc/claude-code,Program Files/ClaudeCode}/managed-settings.json",
        "**/{Library/Application Support/ClaudeCode,etc/claude-code,Program Files/ClaudeCode}/managed-settings.d/*.json",
        // Plugin hooks; also Gemini CLI extension hooks
        "**/hooks/hooks.json",
        // Claude Code, Codex, Copilot, Cursor and Kiro power plugin manifests
        "**/plugin.json",
        "**/.claude-plugin/marketplace.json",
        // Claude Code subagents; also Gemini CLI agents (.gemini/agents/,
        // .gemini/extensions/<name>/agents/)
        "**/agents/*.md",
        "**/agents/*/*.md",
        "**/.claude/rules/**/*.md",
        "**/.claude/commands/**/*.md",
        "**/.claude/output-styles/*.md",
        "**/.claude/{agent-memory,agent-memory-local}/*/MEMORY.md",
        "**/.claude/projects/*/memory/MEMORY.md",
        "**/.claudeignore",
        // Review instructions (Claude Code's Code Review service, Kiro reviewer).
        // agnix gives the file its own type only where the repository shows one of
        // those tools; elsewhere it is generic Markdown, which the LSP skips.
        "**/REVIEW.md",

        // MCP: any mcp.json (.cursor/mcp.json, .kiro/settings/mcp.json, Amp skill
        // mcp.json), *.mcp.json (.mcp.json) and mcp-*.json
        "**/mcp.json",
        "**/*.mcp.json",
        "**/mcp-*.json",

        // GitHub Copilot
        "**/.github/copilot-instructions.md",
        "**/.github/instructions/**/*.instructions.md",
        "**/{.github,.copilot}/agents/**/*.md",
        "**/*.agent.md",
        "**/*.chatmode.md",
        "**/.github/prompts/*.prompt.md",
        "**/{.github,.copilot}/hooks/*.json",
        "**/{.github/copilot,.copilot}/{settings.json,settings.local.json}",
        "**/.github/workflows/copilot-setup-steps.{yml,yaml}",

        // Cursor
        "**/.cursor/rules/**/*.{md,mdc}",
        "**/.cursor/agents/**/*.md",
        "**/.cursor/{hooks.json,environment.json,cli.json,cli-config.json,permissions.json}",
        "**/.cursor-plugin/marketplace.json",
        "**/.cursorignore",
        "**/{.cursorrules,.cursorrules.md}",

        // Cline
        "**/.clinerules",
        "**/.clinerules/**/*.{md,txt}",
        "**/.cline/{rules,workflows}/**/*.md",
        "**/{.clinerules,.cline}/hooks/**",
        "**/.clineignore",
        "**/cline_mcp_settings.json",

        // OpenCode
        "**/opencode.{json,jsonc}",
        "**/$OPENCODE_ROOTS/{agents,agent,modes,mode}/**/*.md",
        "**/$OPENCODE_ROOTS/{commands,command}/**/*.md",
        "**/$OPENCODE_ROOTS/{tools,tool,plugins,plugin}/**/*.$JS_MODULE_EXTENSIONS",

        // Gemini CLI
        "**/{GEMINI.md,GEMINI.local.md}",
        "**/.gemini/{settings.json,settings.local.json}",
        "**/gemini-extension.json",
        "**/.geminiignore",
        "**/.gemini/commands/**/*.toml",
        "**/.gemini/extensions/*/commands/**/*.toml",
        "**/.gemini/policies/*.toml",
        "**/.gemini/extensions/*/policies/*.toml",
        "**/{etc/gemini-cli,Library/Application Support/GeminiCli,ProgramData/gemini-cli}/policies/*.toml",

        // Amp (skill mcp.json is covered by **/mcp.json)
        "**/.agents/checks/**/*.md",
        "**/.config/{agents,amp}/checks/**/*.md",
        "**/{.amp,.config/amp}/settings.{json,jsonc}",
        "**/ampcode/managed-settings.json",

        // Codex CLI (.codex-plugin/plugin.json is covered by **/plugin.json)
        "**/.codex/config.{toml,json,yaml,yml}",
        "**/.codex/hooks.json",
        "**/.codex/agents/*.toml",
        "**/{.codex,codex,Codex}/rules/*.rules",
        "**/{codex,Codex}/requirements.toml",
        "**/.codex/prompts/**/*.md",
        "**/skills/**/*/agents/openai.yaml",

        // Windsurf (Devin Desktop)
        "**/{.devin,.windsurf}/rules/**/*.md",
        "**/{.devin,.windsurf}/workflows/**/*.md",
        "**/.codeium/windsurf/global_workflows/*.md",
        "**/.codeium/windsurf/memories/global_rules.md",
        "**/.windsurfrules",
        "**/{.devin,.windsurf}/hooks.json",
        "**/.codeium/{hooks.json,windsurf/hooks.json}",
        "**/{Library/Application Support/Devin,Library/Application Support/Windsurf,etc/devin,etc/windsurf,ProgramData/Devin,ProgramData/Windsurf}/hooks.json",

        // Kiro, including the near misses Kiro never loads (KIRO-026); the
        // plugin sends those in .json and .md, whatever their case
        "**/.kiro/steering/**/*.md",
        "**/.kiro/agents/**/*.{json,md,jsonc,json5}",
        "**/.amazonq/cli-agents/*.json",
        "**/.kiro/hooks/**/*.{json,kiro.hook,jsonc,json5,yaml,yml}",
        "**/.kiro/settings/{mcp.json,cli.json,permissions.yaml,permissions.json,kiroignore,permissions.yml,mcp.jsonc,cli.jsonc}",
        "**/.kiro/workspace-roots/*/{permissions.yaml,permissions.json,permissions.yml}",
        "**/.kiro/{settings.json,cli.json,permissions.yaml,permissions.yml,permissions.json}",
        "**/{Library/Application Support/Kiro,etc/kiro,ProgramData/Kiro}/managed-settings.json",
        "**/.kiro/workflows/**/*.{json,yaml,yml}",
        "**/.kiroignore",
        "**/REVIEW_RULES.yaml",
        "**/POWER.md",
        "**/{power,powers/*,powers/installed/*}/steering/*.md",
        "**/dev.kiro/steering/*.md",
        "**/dev.kiro/INSTRUCTIONS.md",

        // Pi user/project configuration, resource packages and prompt/theme files.
        "**/.pi/{settings.json,models.json,keybindings.json}",
        "**/.pi/agent/{settings.json,models.json,keybindings.json}",
        "**/.pi/prompts/**/*.md",
        "**/.pi/agent/prompts/**/*.md",
        "**/.pi/themes/**/*.json",
        "**/.pi/agent/themes/**/*.json",
        "**/.pi/{SYSTEM.md,APPEND_SYSTEM.md}",
        "**/.pi/agent/{SYSTEM.md,APPEND_SYSTEM.md}",

        // Antigravity CLI uses a separate layout from legacy Gemini CLI. Its project
        // folder is .agents/, or one of the other names it recognises.
        "**/{.agents,.agent,_agents,_agent}/{mcp_config.json,hooks.json,rules.json}",
        "**/{.agents,.agent,_agents,_agent}/rules/**/*.md",
        "**/.gemini/config/{config.json,mcp_config.json,hooks.json,rules.json}",
        "**/.gemini/antigravity-cli/{settings.json,keybindings.json,mcp_config.json,hooks.json,rules.json}",
        "**/.gemini/{config,antigravity-cli}/rules/**/*.md",
        "**/.gemini/{config,antigravity-cli}/plugins/**/*.json",

        // Grok Build CLI.
        "**/{.grok,etc/grok}/{config.toml,managed_config.toml,requirements.toml,sandbox.toml,lsp.json}",
        "**/.grok-plugin/marketplace.json",
        "**/{.grok,etc/grok}/{personas,roles}/**/*.toml",
        "**/.grok/hooks/**/*.json",
        "**/.grok/rules/**/*.md",
        "**/.grok/plugins/**/*.json",
        "**/{.grok,etc/grok}/workflows/*.js",

        // Oh My Pi (YAML-first, Pi lineage).
        "**/.omp/{config,models,keybindings}.{yml,yaml}",
        "**/.omp/agent/{config,models,keybindings}.{yml,yaml}",
        "**/.omp/profiles/*/agent/{config,models,keybindings}.{yml,yaml}",
        "**/.omp/mcp.json",
        "**/.omp/agent/mcp.json",
        "**/.omp/skills/**/*.md",
        "**/.omp/agent/skills/**/*.md",
        "**/.omp/profiles/*/agent/skills/**/*.md",
        "**/.omp/plugins/**/*.json",
        "**/.omp-plugin/{plugin,marketplace}.json",

        // Cursor rules outside .cursor/rules/ are sent too; the server skips them.
        "**/*.mdc"
    )

    /**
     * Names the server compares without regard to case that [FILE_PATTERNS]
     * reaches only through a bare, exact-case name: the Copilot agent suffixes
     * in any directory (`Reviewer.AGENT.md`), and the manifest names Kiro
     * looks up in a power directory under `.kiro/powers` (`power.md`,
     * `Plugin.json`). Matched without regard to case. This list is not part
     * of the VS Code extension's list.
     */
    private val FOLDED_NAME_PATTERNS = listOf(
        "**/*.agent.md",
        "**/*.chatmode.md",
        "**/.kiro/powers/*/{POWER.md,plugin.json,mcp.json}",
        "**/.kiro/powers/installed/*/{POWER.md,plugin.json,mcp.json}"
    )

    private val FILE_PATTERN_REGEXES: List<Regex> by lazy {
        FILE_PATTERNS.map { pattern ->
            // "**/NAME" is a file name that counts anywhere: exact case.
            val bareName = splitOutsideGroups(pattern, '/').size <= 2
            if (bareName) Regex(globSource(pattern)) else Regex(globSource(pattern), RegexOption.IGNORE_CASE)
        } + FOLDED_NAME_PATTERNS.map { Regex(globSource(it), RegexOption.IGNORE_CASE) }
    }

    /**
     * Check if a file path matches agnix patterns and has a file name that
     * plugin.xml maps to the server.
     *
     * Takes into account parent directory requirements.
     */
    fun isAgnixFilePath(path: String): Boolean {
        val normalizedPath = path.replace('\\', '/')
        val fileName = normalizedPath.substringAfterLast('/')
        if (!hasMappedFileName(fileName)) {
            return false
        }
        val rooted = "/$normalizedPath".lowercase()
        if (NATIVE_DIRECTORIES.any { rooted.contains(it) } &&
            NATIVE_SUFFIXES.any { fileName.endsWith(it, ignoreCase = true) }
        ) {
            return true
        }

        return FILE_PATTERN_REGEXES.any { it.matches(normalizedPath) }
    }

    /**
     * Whether plugin.xml maps this file name to the server. IntelliJ compares
     * an extension pattern without regard to case; its wildcard pattern for
     * `.kiro.hook` follows the file system, so on a case-sensitive one this
     * accepts `X.KIRO.HOOK` and plugin.xml does not.
     */
    internal fun hasMappedFileName(fileName: String): Boolean =
        fileName in MAPPED_NAMES || MAPPED_SUFFIXES.any { fileName.endsWith(it, ignoreCase = true) }

    /** Split [value] on [separator] outside `{...}` groups. */
    private fun splitOutsideGroups(value: String, separator: Char): List<String> {
        val parts = mutableListOf<String>()
        val current = StringBuilder()
        var depth = 0
        for (ch in value) {
            if (ch == '{') depth++
            if (ch == '}') depth--
            if (ch == separator && depth == 0) {
                parts.add(current.toString())
                current.setLength(0)
            } else {
                current.append(ch)
            }
        }
        parts.add(current.toString())
        return parts
    }

    private fun segmentSource(segment: String): String {
        val out = StringBuilder()
        var index = 0
        while (index < segment.length) {
            val ch = segment[index]
            when {
                ch == '*' -> out.append("[^/]*")
                ch == '{' -> {
                    val close = segment.indexOf('}', index)
                    val choices = splitOutsideGroups(segment.substring(index + 1, close), ',')
                    out.append(choices.joinToString("|", "(?:", ")") { globSource(it) })
                    index = close
                }
                else -> out.append(Regex.escape(ch.toString()))
            }
            index++
        }
        return out.toString()
    }

    /** Regex source for a glob; a group choice may hold `/`. */
    private fun globSource(glob: String): String {
        val segments = splitOutsideGroups(glob, '/')
        return segments.mapIndexed { index, segment ->
            val last = index == segments.lastIndex
            if (segment == "**") {
                if (last) ".*" else "(?:[^/]*/)*"
            } else {
                segmentSource(segment) + if (last) "" else "/"
            }
        }.joinToString("")
    }
}
