package io.agnix.jetbrains.lsp

import com.intellij.testFramework.fixtures.BasePlatformTestCase
import com.redhat.devtools.lsp4ij.LanguageServersRegistry
import io.agnix.jetbrains.settings.AgnixSettings

/**
 * Exercises the plugin.xml file name mappings through LSP4IJ's own file name
 * matchers. LSP4IJ reports a file as supported from its name alone, and then
 * hides its language server suggestion banner and swaps the view provider of
 * plain text and TextMate files, so ordinary YAML, JavaScript, TypeScript and
 * text files must not be supported. Whether the server gets a supported file
 * is decided by AgnixDocumentMatcher, which AgnixDocumentMatcherTest and
 * AgnixFileTypesTest cover.
 */
class LspFileMappingTest : BasePlatformTestCase() {
    private var originallyEnabled = true

    override fun setUp() {
        super.setUp()
        // Mapping checks need no server download or network access.
        val settings = AgnixSettings.getInstance()
        originallyEnabled = settings.enabled
        settings.enabled = false
    }

    override fun tearDown() {
        try {
            AgnixSettings.getInstance().enabled = originallyEnabled
        } finally {
            super.tearDown()
        }
    }

    fun testFileNameMappingsCoverEveryMappedKindOfAgentFile() {
        val paths = listOf(
            "SKILL.md",
            "REVIEW.md",
            "REVIEW_RULES.yaml",
            ".codex/config.toml",
            ".claude/settings.json",
            "opencode.jsonc",
            ".kiro/hooks/lint.kiro.hook",
            ".github/workflows/copilot-setup-steps.yml",
            ".cursorignore",
            ".windsurfrules",
            // Case variants the server accepts.
            ".KIRO/HOOKS/global-audit.JSON",
            ".cursor/rules/custom.MDC",
            ".claude/rules/Style.MD",
            ".KIRO/HOOKS/on-save.kiro.hook"
        )
        for (path in paths) {
            val file = myFixture.addFileToProject(path, "").virtualFile
            assertTrue(path, LanguageServersRegistry.getInstance().isFileSupported(file, project))
        }
    }

    fun testOrdinaryYamlScriptAndTextFilesAreNotSupported() {
        val paths = listOf(
            "config/app.yaml",
            ".github/workflows/ci.yml",
            "src/index.js",
            "src/index.ts",
            "notes.txt",
            "tsconfig.jsonc",
            "src/main.rs",
            "data/report.csv",
            // Agent files the plugin leaves out, so that the files above stay untouched.
            ".grok/workflows/survey.js",
            ".opencode/tools/search.ts",
            ".codex/rules/default.rules",
            ".kiro/workflows/plan.workflow.yaml",
            ".agents/skills/review/agents/openai.yaml",
            ".clinerules/hooks/TaskStart"
        )
        for (path in paths) {
            val file = myFixture.addFileToProject(path, "").virtualFile
            assertFalse(path, LanguageServersRegistry.getInstance().isFileSupported(file, project))
        }
    }
}
