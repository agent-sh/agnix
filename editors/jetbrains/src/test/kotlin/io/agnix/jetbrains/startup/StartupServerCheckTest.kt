package io.agnix.jetbrains.startup

import com.intellij.notification.Notification
import com.intellij.notification.Notifications
import com.intellij.openapi.util.io.FileUtil
import com.intellij.testFramework.fixtures.BasePlatformTestCase
import io.agnix.jetbrains.binary.AgnixBinaryResolver
import io.agnix.jetbrains.settings.AgnixSettings
import kotlinx.coroutines.runBlocking
import java.io.File

/** The check at project open looks for the server that would start. */
class StartupServerCheckTest : BasePlatformTestCase() {
    private val home = System.getProperty("user.home")
    private val shown = mutableListOf<String>()

    override fun setUp() {
        super.setUp()
        AgnixBinaryResolver.clearCache()
        System.setProperty("user.home", FileUtil.createTempDirectory("agnix", "home").path)
        AgnixSettings.getInstance().autoDownload = false
        project.messageBus.connect(testRootDisposable).subscribe(
            Notifications.TOPIC,
            object : Notifications {
                override fun notify(notification: Notification) {
                    shown += notification.title
                }
            }
        )
    }

    override fun tearDown() {
        try {
            System.setProperty("user.home", home)
            AgnixSettings.getInstance().lspPath = ""
            AgnixSettings.getInstance().autoDownload = true
            AgnixBinaryResolver.clearCache()
        } finally {
            super.tearDown()
        }
    }

    fun testAConfiguredServerIsNotReportedMissing() {
        val server = File(FileUtil.createTempDirectory("agnix", "server"), AgnixBinaryResolver.getBinaryName())
        server.writeText("")
        server.setExecutable(true)
        AgnixSettings.getInstance().lspPath = server.path

        runBlocking { AgnixStartupActivity().execute(project) }

        assertEmpty(shown)
    }
}
