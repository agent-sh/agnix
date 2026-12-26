package io.agnix.jetbrains.actions

import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.diagnostic.Logger
import io.agnix.jetbrains.AgnixIcons
import io.agnix.jetbrains.lsp.AgnixServerControl

/**
 * Action to restart the agnix LSP server.
 *
 * Useful when the server becomes unresponsive or after updating the binary.
 */
class RestartLspServerAction : AnAction(
    "Restart Language Server",
    "Restart the agnix language server",
    AgnixIcons.AGNIX
) {
    private val logger = Logger.getInstance(RestartLspServerAction::class.java)

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return

        logger.info("Restarting agnix LSP server")

        AgnixServerControl.restart(project)
    }

    override fun update(e: AnActionEvent) {
        // Always enabled when a project is open
        e.presentation.isEnabledAndVisible = e.project != null
    }
}
