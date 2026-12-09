package dev.hostmetrics.app.data.store

import android.content.SharedPreferences

/** Minimal key/value surface so storage can be tested without Android. */
interface KeyValueStore {
    fun getString(key: String): String?
    fun putString(key: String, value: String)
    fun remove(key: String)
}

class SharedPreferencesKeyValue(
    private val prefs: SharedPreferences,
) : KeyValueStore {
    override fun getString(key: String): String? = prefs.getString(key, null)

    override fun putString(key: String, value: String) {
        if (!prefs.edit().putString(key, value).commit()) {
            throw IllegalStateException("could not persist value")
        }
    }

    override fun remove(key: String) {
        if (!prefs.edit().remove(key).commit()) {
            throw IllegalStateException("could not remove value")
        }
    }
}
