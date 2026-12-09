package dev.hostmetrics.app.data.store

import android.content.SharedPreferences

enum class ThemeMode {
    SYSTEM,
    LIGHT,
    DARK,
}

interface SettingsStore {
    fun serverUrl(): String?
    fun fingerprint(): String?
    fun deviceId(): String?
    fun deviceName(): String?
    fun themeMode(): ThemeMode

    fun savePairing(
        serverUrl: String,
        fingerprint: String,
        deviceId: String,
        deviceName: String,
    )

    fun setThemeMode(mode: ThemeMode)
    fun clear()
}

class SharedPreferencesSettingsStore(
    private val prefs: SharedPreferences,
) : SettingsStore {
    override fun serverUrl(): String? = prefs.getString(KEY_SERVER_URL, null)
    override fun fingerprint(): String? = prefs.getString(KEY_FINGERPRINT, null)
    override fun deviceId(): String? = prefs.getString(KEY_DEVICE_ID, null)
    override fun deviceName(): String? = prefs.getString(KEY_DEVICE_NAME, null)

    override fun themeMode(): ThemeMode =
        ThemeMode.entries.firstOrNull { it.name == prefs.getString(KEY_THEME, null) }
            ?: ThemeMode.SYSTEM

    override fun savePairing(
        serverUrl: String,
        fingerprint: String,
        deviceId: String,
        deviceName: String,
    ) {
        val committed = prefs.edit()
            .putString(KEY_SERVER_URL, serverUrl)
            .putString(KEY_FINGERPRINT, fingerprint)
            .putString(KEY_DEVICE_ID, deviceId)
            .putString(KEY_DEVICE_NAME, deviceName)
            .commit()
        if (!committed) throw IllegalStateException("could not persist pairing")
    }

    override fun setThemeMode(mode: ThemeMode) {
        prefs.edit().putString(KEY_THEME, mode.name).apply()
    }

    override fun clear() {
        prefs.edit().clear().commit()
    }

    companion object {
        private const val KEY_SERVER_URL = "server_url"
        private const val KEY_FINGERPRINT = "fingerprint"
        private const val KEY_DEVICE_ID = "device_id"
        private const val KEY_DEVICE_NAME = "device_name"
        private const val KEY_THEME = "theme"
    }
}
