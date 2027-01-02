package io.agnix.jetbrains.filetype

import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test

/**
 * Tests for path-aware agnix file detection.
 */
class AgnixFileTypesTest {

    @Test
    fun `matches native Pi Antigravity and Grok paths`() {
        listOf("/project/.pi/settings.json", "/home/me/.pi/agent/models.json", "/project/.pi/prompts/review.md", "/home/me/.gemini/antigravity-cli/settings.json", "/project/.agents/mcp_config.json", "/project/.grok/config.toml", "/project/.grok/agents/review.md").forEach {
            assertTrue(AgnixFileTypes.isAgnixFilePath(it), it)
        }
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/.vscode/settings.json"))
    }

    @Test
    fun `matches Antigravity project folders under their other names`() {
        listOf("/project/_agents/rules/review.md", "/project/_agent/mcp_config.json", "/project/_agents/skills/deploy/SKILL.md").forEach {
            assertTrue(AgnixFileTypes.isAgnixFilePath(it), it)
        }
    }

    @Test
    fun `matches review instructions and Kiro reviewer rules`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/REVIEW.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/services/billing/REVIEW.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/REVIEW_RULES.yaml"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("C:\\project\\REVIEW_RULES.yaml"))

        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/review.md"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/REVIEW_RULES.yml"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/config/app.yaml"))
    }

    @Test
    fun `does not match agent files whose names plugin xml cannot map narrowly`() {
        for ((fileType, paths) in AgnixSamplePaths.NOT_SENT) {
            for (path in paths) {
                assertFalse(AgnixFileTypes.isAgnixFilePath(path), "$path ($fileType)")
                val absolute = AgnixSamplePaths.absolute(path)
                assertFalse(AgnixFileTypes.isAgnixFilePath(absolute), "$absolute ($fileType)")
            }
        }
    }

    @Test
    fun `follows the server where it ignores case`() {
        for (path in AgnixSamplePaths.CASE_VARIANTS) {
            assertTrue(AgnixFileTypes.isAgnixFilePath(path), path)
            assertTrue(AgnixFileTypes.isAgnixFilePath("/$path"), "/$path")
        }
        listOf("/project/.Grok/Config.TOML", "/home/me/.PI/agent/Models.JSON", "C:\\Project\\.Claude\\Rules\\Style.MD").forEach {
            assertTrue(AgnixFileTypes.isAgnixFilePath(it), it)
        }
    }

    @Test
    fun `keeps the exact case of names that are agent files anywhere`() {
        for (path in AgnixSamplePaths.EXACT_CASE_ONLY) {
            assertFalse(AgnixFileTypes.isAgnixFilePath(path), path)
            assertFalse(AgnixFileTypes.isAgnixFilePath("/project/$path"), "/project/$path")
        }
    }

    @Test
    fun `maps a file name only when the name itself says agent file`() {
        listOf("SKILL.md", "settings.json", "config.toml", "lint.kiro.hook", "REVIEW_RULES.yaml", ".cursorignore", "README.MD").forEach {
            assertTrue(AgnixFileTypes.hasMappedFileName(it), it)
        }
        listOf(
            "app.yaml", "ci.yml", "index.js", "index.ts", "notes.txt", "default.rules", "settings.jsonc", "TaskStart",
            "openai.yaml", "permissions.yaml", "config.yaml", "config.yml", "models.yml", "keybindings.yml"
        ).forEach {
            assertFalse(AgnixFileTypes.hasMappedFileName(it), it)
        }
    }

    @Test
    fun `matches every detected file type`() {
        for ((fileType, paths) in AgnixSamplePaths.DETECTED) {
            for (path in paths) {
                assertTrue(AgnixFileTypes.isAgnixFilePath(path), "$path ($fileType)")
                val absolute = AgnixSamplePaths.absolute(path)
                assertTrue(AgnixFileTypes.isAgnixFilePath(absolute), "$absolute ($fileType)")
            }
        }
    }

    @Test
    fun `does not match files agnix does not lint`() {
        for (path in AgnixSamplePaths.NOT_DETECTED) {
            assertFalse(AgnixFileTypes.isAgnixFilePath(path), path)
            assertFalse(AgnixFileTypes.isAgnixFilePath("/project/$path"), "/project/$path")
        }
    }

    @Test
    fun `keeps common names narrow`() {
        listOf(
            "/project/hooks.json",
            "/project/config/hooks.json",
            "/project/marketplace.json",
            "/project/.codex/settings.toml",
            "/project/rules/default.rules",
            "/project/requirements.toml",
            "/project/.github/workflows/release.yaml",
            "/project/.kiro/specs/feature/tasks.md",
            "/project/src/tools/search.ts",
            "/project/notes/MEMORY.md",
            "/project/permissions.yaml"
        ).forEach {
            assertFalse(AgnixFileTypes.isAgnixFilePath(it), it)
        }
    }

    @Test
    fun `matches top-level markdown memory files`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/SKILL.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/CLAUDE.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/CLAUDE.local.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/AGENTS.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/AGENTS.local.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/AGENTS.override.md"))
    }

    @Test
    fun `matches json and extension-based agnix files`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/mcp.json"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/server.mcp.json"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/plugin.json"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.cursor/rules/rule.mdc"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.github/instructions/custom.instructions.md"))
    }

    @Test
    fun `matches claude settings only under dot claude directory`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.claude/settings.json"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.claude/settings.local.json"))

        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/settings.json"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/config/settings.local.json"))
    }

    @Test
    fun `matches copilot instructions only under github directory`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.github/copilot-instructions.md"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/copilot-instructions.md"))
    }

    @Test
    fun `matches cursorrules at any path level`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/.cursorrules"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("/project/subdir/.cursorrules"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("C:\\project\\.cursorrules"))
    }

    @Test
    fun `supports windows paths`() {
        assertTrue(AgnixFileTypes.isAgnixFilePath("C:\\project\\SKILL.md"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("C:\\project\\.claude\\settings.json"))
        assertTrue(AgnixFileTypes.isAgnixFilePath("C:\\project\\.cursor\\rules\\rule.mdc"))
    }

    @Test
    fun `does not match unrelated files`() {
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/README.md"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/src/main.rs"))
        assertFalse(AgnixFileTypes.isAgnixFilePath("/project/package.json"))
    }
}
