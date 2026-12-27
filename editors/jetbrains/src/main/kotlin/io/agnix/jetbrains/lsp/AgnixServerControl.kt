package io.agnix.jetbrains.lsp

import com.intellij.openapi.project.Project
import com.redhat.devtools.lsp4ij.LanguageServerManager
import com.redhat.devtools.lsp4ij.LanguageServersRegistry
import com.redhat.devtools.lsp4ij.settings.LanguageServerSettings.LanguageServerDefinitionSettings
import com.redhat.devtools.lsp4ij.settings.ProjectLanguageServerSettings
import com.redhat.devtools.lsp4ij.settings.ServerTrace
import io.agnix.jetbrains.settings.AgnixSettings

/** Applies the plugin settings to the server of a project. */
object AgnixServerControl {
    /** Id of the server in plugin.xml. */
    const val SERVER_ID = "io.agnix.lsp"

    /**
     * Restart the server, or start it when an agent file is open. With agnix
     * validation off, stop it and take its findings out of the open editors.
     *
     * Only the stop that also disables the server removes the findings: LSP4IJ
     * does not redraw the editors after a plain stop. A disabled server would
     * not start for a project opened later, so it is enabled right after. No
     * file matches it while validation is off.
     */
    fun restart(project: Project) {
        val manager = LanguageServerManager.getInstance(project)
        if (AgnixSettings.getInstance().enabled) {
            manager.start(SERVER_ID)
        } else {
            manager.stop(SERVER_ID)
            LanguageServersRegistry.getInstance().getServerDefinition(SERVER_ID)?.setEnabled(true, project)
        }
    }

    /**
     * Hand the trace level to LSP4IJ, which keeps one per project and shows the
     * messages in its console.
     */
    fun applyTraceLevel(project: Project) {
        val trace = ServerTrace.get(AgnixSettings.getInstance().traceLevel.name.lowercase())
        val store = ProjectLanguageServerSettings.getInstance(project)
        val current = store.getLanguageServerSettings(SERVER_ID)
        if (current != null) {
            current.setServerTrace(trace)
        } else {
            store.updateSettings(SERVER_ID, LanguageServerDefinitionSettings().setServerTrace(trace))
        }
    }
}
