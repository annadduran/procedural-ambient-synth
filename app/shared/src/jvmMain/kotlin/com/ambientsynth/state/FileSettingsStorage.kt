package com.ambientsynth.state

import java.io.File

/** Desktop storage: a small text file in the user's home folder. */
internal class FileSettingsStorage(private val file: File) : SettingsStorage {
    override fun load(): String? = try {
        if (file.isFile) file.readText() else null
    } catch (error: Exception) {
        System.err.println("could not read settings: ${error.message}")
        null
    }

    override fun save(text: String) {
        try {
            file.parentFile?.mkdirs()
            file.writeText(text)
        } catch (error: Exception) {
            System.err.println("could not save settings: ${error.message}")
        }
    }
}

actual fun createSettingsStorage(): SettingsStorage =
    FileSettingsStorage(File(System.getProperty("user.home"), ".procedural-ambient-synth/settings.txt"))
