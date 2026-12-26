package io.agnix.jetbrains.lsp

import com.intellij.testFramework.TestActionEvent
import com.intellij.testFramework.fixtures.BasePlatformTestCase
import com.redhat.devtools.lsp4ij.LanguageServersRegistry
import io.agnix.jetbrains.actions.RestartLspServerAction

class ServerControlTest : BasePlatformTestCase() {
    private val server
        get() = LanguageServersRegistry.getInstance().getServerDefinition(AgnixServerControl.SERVER_ID)!!

    override fun tearDown() {
        try {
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
}
