package com.ambientsynth.state

/** Where the user's settings text is kept (a file on desktop, SharedPreferences on Android). */
interface SettingsStorage {
    fun load(): String?
    fun save(text: String)
}

/** Storage that remembers nothing. Used in tests and as a safe fallback. */
object NoSettingsStorage : SettingsStorage {
    override fun load(): String? = null
    override fun save(text: String) = Unit
}

/** Creates the platform-specific storage. */
expect fun createSettingsStorage(): SettingsStorage
