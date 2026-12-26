package io.agnix.jetbrains.lsp

import com.intellij.testFramework.TestActionEvent
import com.intellij.testFramework.fixtures.BasePlatformTestCase
import com.redhat.devtools.lsp4ij.LanguageServersRegistry
import io.agnix.jetbrains.actions.RestartLspServerAction
import io.agnix.jetbrains.settings.AgnixSettings

class ServerControlTest : BasePlatformTestCase() {
    private val server
        get() = LanguageServersRegistry.getInstance().getServerDefinition(AgnixServerControl.SERVER_ID)!!

    override fun tearDown() {
        try {
            AgnixSettings.getInstance().enabled = true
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
}
