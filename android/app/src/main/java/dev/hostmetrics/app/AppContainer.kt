package dev.hostmetrics.app

import android.content.Context
import dev.hostmetrics.app.data.MetricsRepository
import dev.hostmetrics.app.data.store.AndroidKeystoreKeyProvider
import dev.hostmetrics.app.data.store.SecureTokenStore
import dev.hostmetrics.app.data.store.SharedPreferencesKeyValue
import dev.hostmetrics.app.data.store.SharedPreferencesSettingsStore
import dev.hostmetrics.app.net.PairingService

/** Composition root for the Android client. */
class AppContainer(context: Context) {
    private val appContext = context.applicationContext
    private val preferences =
        appContext.getSharedPreferences("hostmetrics", Context.MODE_PRIVATE)

    val repository: MetricsRepository = MetricsRepository(
        settings = SharedPreferencesSettingsStore(preferences),
        tokens = SecureTokenStore(
            store = SharedPreferencesKeyValue(preferences),
            keys = AndroidKeystoreKeyProvider(),
        ),
        pairing = PairingService(),
    )
}
