package dev.hostmetrics.app.ui

import dev.hostmetrics.app.data.model.InfoResponse
import dev.hostmetrics.app.data.model.ProcessInfo
import dev.hostmetrics.app.data.model.Snapshot

sealed interface Screen {
    data object Overview : Screen
    data object Resources : Screen
    data object Apps : Screen
    data object Sensors : Screen
    data object Host : Screen
    data class Process(val pid: Int) : Screen
    data class Network(val name: String) : Screen
}

enum class ResourceTab(val label: String) {
    CPU("CPU"),
    MEMORY("Memoria"),
    GPU("GPU"),
    DISKS("Discos"),
    NETWORK("Red"),
    BATTERY("Batería"),
    SENSORS("Sensores"),
}

enum class AppsTab(val label: String) {
    APPS("Aplicaciones"),
    PROCESSES("Procesos"),
}

enum class ProcessSort(val label: String, val wire: String) {
    CPU("CPU", "cpu"),
    MEMORY("Memoria", "memory"),
    PID("PID", "pid"),
    NAME("Nombre", "name"),
}

enum class LiveMode {
    SSE,
    POLLING,
    OFFLINE,
}

data class UiError(
    val title: String,
    val detail: String? = null,
    val requestId: String? = null,
    val authFailure: Boolean = false,
)

data class PairingUiState(
    val url: String = "",
    val fingerprint: String = "",
    val code: String = "",
    val deviceName: String = "Android",
    val probeFingerprint: String? = null,
    val busy: Boolean = false,
    val error: UiError? = null,
)

data class HostmetricsUiState(
    val paired: Boolean = false,
    val loading: Boolean = false,
    val info: InfoResponse? = null,
    val snapshot: Snapshot? = null,
    val readyOk: Boolean = false,
    val readyAgeSecs: Long? = null,
    val error: UiError? = null,
    val notice: String? = null,
    val screen: Screen = Screen.Overview,
    val resourceTab: ResourceTab = ResourceTab.CPU,
    val appsTab: AppsTab = AppsTab.APPS,
    val processSort: ProcessSort = ProcessSort.CPU,
    val searchQuery: String = "",
    val selectedProcess: ProcessInfo? = null,
    val selectedNetwork: String? = null,
    val cpuHistory: List<Float> = emptyList(),
    val memoryHistory: List<Float> = emptyList(),
    val lastUpdatedMillis: Long? = null,
    val liveMode: LiveMode = LiveMode.OFFLINE,
    val deviceName: String = "Android",
    val serverUrl: String = "",
    val fingerprint: String = "",
    val pairing: PairingUiState = PairingUiState(),
)
