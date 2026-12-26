package io.agnix.jetbrains.lsp

import com.intellij.openapi.util.io.FileUtil
import com.intellij.testFramework.fixtures.BasePlatformTestCase
import io.agnix.jetbrains.binary.AgnixBinaryResolver
import java.io.File

/**
 * The installer decides that a server is there, the descriptor starts it. Both
 * have to mean the same file.
 */
class ServerResolutionTest : BasePlatformTestCase() {
    private val home = System.getProperty("user.home")

    override fun setUp() {
        super.setUp()
        AgnixBinaryResolver.clearCache()
    }

    override fun tearDown() {
        try {
            System.setProperty("user.home", home)
            AgnixBinaryResolver.clearCache()
        } finally {
            super.tearDown()
        }
    }

    fun testAServerInstalledWithCargoIsTheOneThatStarts() {
        val userHome = FileUtil.createTempDirectory("agnix", "home")
        val server = File(userHome, ".cargo/bin/${AgnixBinaryResolver.getBinaryName()}")
        server.parentFile.mkdirs()
        server.writeText("")
        server.setExecutable(true)
        System.setProperty("user.home", userHome.path)

        // A server on PATH comes first, and would be found on this machine too.
        val installed = AgnixBinaryResolver.resolve()

        assertNotNull(installed)
        assertEquals(installed, AgnixLspServerDescriptor(project).commandLine?.exePath)
    }
}
