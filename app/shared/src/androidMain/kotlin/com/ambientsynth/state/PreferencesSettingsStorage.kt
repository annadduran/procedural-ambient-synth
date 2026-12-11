package com.ambientsynth.state

import android.content.Context
import com.ambientsynth.engine.AndroidAppContext

/** Android storage: app-private SharedPreferences. */
internal class PreferencesSettingsStorage(context: Context) : SettingsStorage {
    private val prefs = context.getSharedPreferences("ambient_synth", Context.MODE_PRIVATE)

    override fun load(): String? = prefs.getString(KEY, null)

    override fun save(text: String) {
        prefs.edit().putString(KEY, text).apply()
    }

    private companion object {
        const val KEY = "settings"
    }
}

actual fun createSettingsStorage(): SettingsStorage =
    AndroidAppContext.context?.let { PreferencesSettingsStorage(it.applicationContext) }
        ?: NoSettingsStorage
