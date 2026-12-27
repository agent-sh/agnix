package io.agnix.jetbrains.lsp

import com.intellij.testFramework.TestActionEvent
import com.intellij.testFramework.fixtures.BasePlatformTestCase
import com.redhat.devtools.lsp4ij.LanguageServersRegistry
import com.redhat.devtools.lsp4ij.settings.ProjectLanguageServerSettings
import io.agnix.jetbrains.actions.RestartLspServerAction
import io.agnix.jetbrains.settings.AgnixSettings

class ServerControlTest : BasePlatformTestCase() {
    private val server
        get() = LanguageServersRegistry.getInstance().getServerDefinition(AgnixServerControl.SERVER_ID)!!

    override fun tearDown() {
        try {
            AgnixSettings.getInstance().enabled = true
            AgnixSettings.getInstance().traceLevel = AgnixSettings.TraceLevel.OFF
            AgnixServerControl.applyTraceLevel(project)
            server.setEnabled(true, project)
        } finally {
            super.tearDown()
        }
    }

    fun testRestartLeavesTheServerEnabled() {
        assertTrue(server.isEnabled(project))
        RestartLspServerAction().actionPerformed(TestActionEvent.createTestEvent())
        assertTrue(server.isEnabled(project))
    }

    fun testNoFileGoesToTheServerWhileValidationIsOff() {
        val file = myFixture.addFileToProject("SKILL.md", "").virtualFile
        val matcher = AgnixDocumentMatcher()
        assertTrue(matcher.match(file, project))

        AgnixSettings.getInstance().enabled = false
        assertFalse(matcher.match(file, project))

        // Validation can be turned on again.
        AgnixServerControl.restart(project)
        assertTrue(server.isEnabled(project))
    }

    fun testTurningValidationOffLeavesTheServerEnabled() {
        // LSP4IJ would not start a disabled server for a project opened later.
        AgnixSettings.getInstance().enabled = false
        AgnixServerControl.restart(project)
        assertTrue(server.isEnabled(project))
    }

    fun testTheTraceLevelReachesLsp4ij() {
        val store = ProjectLanguageServerSettings.getInstance(project)
        for (level in listOf(AgnixSettings.TraceLevel.VERBOSE, AgnixSettings.TraceLevel.MESSAGES)) {
            AgnixSettings.getInstance().traceLevel = level
            AgnixServerControl.applyTraceLevel(project)
            val trace = store.getLanguageServerSettings(AgnixServerControl.SERVER_ID)?.serverTrace
            assertEquals(level.name.lowercase(), trace?.name)
        }
    }
}
