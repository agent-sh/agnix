package io.agnix.jetbrains.lsp

import io.agnix.jetbrains.filetype.AgnixFileTypes
import io.agnix.jetbrains.filetype.AgnixSamplePaths
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test

class AgnixDocumentMatcherTest {

    @Test
    fun `WSL mode excludes files from another distribution`() {
        assertFalse(
            matches(
                path = "//wsl.localhost/Debian/home/me/project/SKILL.md",
                projectBasePath = "//wsl.localhost/Ubuntu/home/me/project"
            )
        )
    }

    @Test
    fun `WSL mode includes mappable files from the active distribution`() {
        assertTrue(
            matches(
                path = "//wsl.localhost/Ubuntu/home/me/project/SKILL.md",
                projectBasePath = "//wsl.localhost/Ubuntu/home/me/project"
            )
        )
    }

    @Test
    fun `synced WSL preference is ignored on non Windows hosts`() {
        assertTrue(
            matches(
                path = "/home/me/project/SKILL.md",
                projectBasePath = "/home/me/project",
                wslHostSupported = false
            )
        )
    }

    @Test
    fun `invalid active WSL configuration does not attach documents`() {
        assertFalse(
            matches(
                path = "//wsl.localhost/Ubuntu/home/me/project/SKILL.md",
                projectBasePath = "//wsl.localhost/Ubuntu/home/me/project",
                lspPath = "relative/agnix-lsp"
            )
        )
    }

    @Test
    fun `attaches review instructions and Kiro reviewer rules`() {
        listOf(
            "/home/me/project/REVIEW.md",
            "/home/me/project/services/billing/REVIEW.md",
            "/home/me/project/REVIEW_RULES.yaml",
            "/home/me/project/.claude/rules/style.md",
            "/home/me/project/.codex/config.toml"
        ).forEach {
            assertTrue(matches(path = it, projectBasePath = "/home/me/project", wslEnabled = false), it)
        }
    }

    @Test
    fun `does not attach unrelated Markdown YAML and JavaScript files`() {
        listOf(
            "/home/me/project/README.md",
            "/home/me/project/docs/guide.md",
            "/home/me/project/.github/workflows/ci.yml",
            "/home/me/project/config/app.yaml",
            "/home/me/project/src/index.js",
            "/home/me/project/src/index.ts",
            "/home/me/project/notes.txt"
        ).forEach {
            assertFalse(matches(path = it, projectBasePath = "/home/me/project", wslEnabled = false), it)
        }
    }

    @Test
    fun `WSL mode attaches review files from the active distribution`() {
        assertTrue(
            matches(
                path = "//wsl.localhost/Ubuntu/home/me/project/REVIEW_RULES.yaml",
                projectBasePath = "//wsl.localhost/Ubuntu/home/me/project"
            )
        )
        assertTrue(
            matches(
                path = "//wsl.localhost/Ubuntu/home/me/project/REVIEW.md",
                projectBasePath = "//wsl.localhost/Ubuntu/home/me/project"
            )
        )
    }

    @Test
    fun `plugin xml maps a file name pattern for every sample path the plugin sends`() {
        val patterns = fileNamePatterns()
        assertTrue(patterns.isNotEmpty(), "plugin.xml should declare fileNamePatternMapping patterns")
        for ((fileType, paths) in AgnixSamplePaths.DETECTED) {
            for (path in paths) {
                assertTrue(AgnixFileTypes.isAgnixFilePath(path), "$path ($fileType) should match")
                val fileName = path.replace('\\', '/').substringAfterLast('/')
                assertTrue(
                    patterns.any { fileNameMatches(it, fileName) },
                    "$path ($fileType): no fileNamePatternMapping in plugin.xml covers $fileName"
                )
            }
        }
    }

    @Test
    fun `plugin xml maps no file name pattern for sample paths the plugin does not send`() {
        val patterns = fileNamePatterns()
        val unsent = AgnixSamplePaths.NOT_SENT.values.flatten() +
            listOf("config/app.yaml", "src/index.js", "src/index.ts", "notes.txt", "Cargo.lock", "tsconfig.jsonc")
        for (path in unsent) {
            val fileName = path.replace('\\', '/').substringAfterLast('/')
            assertFalse(patterns.any { fileNameMatches(it, fileName) }, "$path: plugin.xml maps $fileName")
        }
    }

    @Test
    fun `plugin xml patterns are the file names AgnixFileTypes accepts`() {
        val patterns = fileNamePatterns()
        val suffixes = patterns.filter { it.startsWith("*") }.map { it.removePrefix("*") }.toSet()
        val names = patterns.filterNot { it.contains('*') }.toSet()
        assertEquals(patterns.size, suffixes.size + names.size, "patterns should be *.suffix or an exact name")
        assertEquals(AgnixFileTypes.MAPPED_SUFFIXES.toSet(), suffixes)
        assertEquals(AgnixFileTypes.MAPPED_NAMES, names)
    }

    @Test
    fun `plugin xml has no extension wide mapping beyond Markdown JSON and TOML`() {
        val extensionWide = fileNamePatterns().filter { it.startsWith("*.") }.toSet()
        assertEquals(setOf("*.md", "*.mdc", "*.json", "*.toml", "*.kiro.hook"), extensionWide)
    }

    @Test
    fun `every plugin xml mapping goes through the document matcher`() {
        val mappings = Regex("<fileNamePatternMapping\\b[^>]*>").findAll(pluginXml()).map { it.value }.toList()
        assertTrue(mappings.isNotEmpty())
        for (mapping in mappings) {
            assertTrue(
                mapping.contains("documentMatcher=\"io.agnix.jetbrains.lsp.AgnixDocumentMatcher\""),
                "mapping without the path-aware matcher: $mapping"
            )
        }
    }

    /** The plugin descriptor of this plugin, among the descriptors on the test classpath. */
    private fun pluginXml(): String =
        javaClass.classLoader.getResources("META-INF/plugin.xml").asSequence()
            .map { it.readText() }
            .first { it.contains("<id>io.agnix.jetbrains</id>") }

    private fun fileNamePatterns(): List<String> =
        Regex("<fileNamePatternMapping\\s+patterns=\"([^\"]*)\"").findAll(pluginXml())
            .flatMap { it.groupValues[1].split(';') }
            .toList()

    /** IntelliJ file name matchers: a name with no wildcard is exact, `*` matches any run. */
    private fun fileNameMatches(pattern: String, fileName: String): Boolean {
        if (!pattern.contains('*')) return pattern == fileName
        val source = pattern.split('*').joinToString(".*") { Regex.escape(it) }
        return Regex(source, RegexOption.IGNORE_CASE).matches(fileName)
    }

    private fun matches(
        path: String,
        projectBasePath: String?,
        wslEnabled: Boolean = true,
        wslHostSupported: Boolean = true,
        lspPath: String = "/home/me/.cargo/bin/agnix-lsp"
    ): Boolean = AgnixDocumentMatcher.matchesPath(
        path = path,
        projectBasePath = projectBasePath,
        wslEnabled = wslEnabled,
        wslHostSupported = wslHostSupported,
        distribution = "Ubuntu",
        lspPath = lspPath
    )
}
