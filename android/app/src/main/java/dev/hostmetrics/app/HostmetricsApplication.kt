package dev.hostmetrics.app

import android.app.Application

class HostmetricsApplication : Application() {
    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
    }
}
