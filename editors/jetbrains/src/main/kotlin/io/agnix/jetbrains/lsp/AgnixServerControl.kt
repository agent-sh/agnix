package io.agnix.jetbrains.lsp

import com.intellij.openapi.project.Project
import com.redhat.devtools.lsp4ij.LanguageServerManager
import io.agnix.jetbrains.settings.AgnixSettings

/** Starts and stops the server of a project. */
object AgnixServerControl {
    /** Id of the server in plugin.xml. */
    const val SERVER_ID = "io.agnix.lsp"

    /**
     * Restart the server, or start it when an agent file is open. With agnix
     * validation off, stop it.
     *
     * LSP4IJ's `stop(id)` would also disable the server for the rest of the IDE
     * session, so nothing would start it again.
     */
    fun restart(project: Project) {
        val manager = LanguageServerManager.getInstance(project)
        if (AgnixSettings.getInstance().enabled) {
            manager.start(SERVER_ID)
        } else {
            manager.stop(SERVER_ID, LanguageServerManager.StopOptions().setWillDisable(false))
        }
    }
}
