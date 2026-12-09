package dev.hostmetrics.app

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.hostmetrics.app.ui.HostmetricsApp
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.HostmetricsViewModelFactory
import dev.hostmetrics.app.ui.theme.HostmetricsTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        val container = (application as HostmetricsApplication).container
        setContent {
            HostmetricsTheme {
                val viewModel: HostmetricsViewModel = viewModel(
                    factory = HostmetricsViewModelFactory(container.repository),
                )
                HostmetricsApp(viewModel)
            }
        }
    }
}
