package dev.hostmetrics.app.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import dev.hostmetrics.app.data.MetricsSource
import dev.hostmetrics.app.data.model.InfoResponse
import dev.hostmetrics.app.data.model.Snapshot
import dev.hostmetrics.app.net.ApiErrorKind
import dev.hostmetrics.app.net.ApiException
import dev.hostmetrics.app.net.isAuthFailure
import dev.hostmetrics.app.net.toApiException
import dev.hostmetrics.app.security.PairingQr
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * One state holder for the single-activity app. SSE is the primary stream;
 * when it cannot stay open, a polling loop keeps the dashboard usable.
 */
class HostmetricsViewModel(
    private val source: MetricsSource,
    private val autoRefresh: Boolean = true,
) : ViewModel() {
    private val _state = MutableStateFlow(initialState())
    val state: StateFlow<HostmetricsUiState> = _state.asStateFlow()

    private var streamJob: Job? = null
    private var pollJob: Job? = null
    private var infoJob: Job? = null

    init {
        if (autoRefresh && _state.value.paired) {
            startConnected()
        }
    }

    private fun initialState(): HostmetricsUiState {
        val paired = source.isPaired()
        val url = source.serverUrl().orEmpty()
        val fingerprint = source.fingerprint().orEmpty()
        val deviceName = source.deviceName()?.takeIf { it.isNotBlank() } ?: "Android"
        return HostmetricsUiState(
            paired = paired,
            deviceName = deviceName,
            serverUrl = url,
            fingerprint = fingerprint,
            pairing = PairingUiState(
                url = url,
                fingerprint = fingerprint,
                deviceName = deviceName,
            ),
        )
    }

    private fun startConnected() {
        if (!source.connect()) {
            _state.update {
                it.copy(
                    paired = false,
                    loading = false,
                    error = UiError(
                        title = "No se pudo iniciar la conexión",
                        detail = "Revisa la URL, el fingerprint y el token guardado.",
                    ),
                )
            }
            return
        }
        _state.update { it.copy(paired = true, loading = it.snapshot == null) }
        if (!autoRefresh) return
        refresh()
        startStreaming()
        startInfoTicker()
    }

    fun refresh() {
        viewModelScope.launch { loadOnce(showLoading = true) }
    }

    private suspend fun loadOnce(showLoading: Boolean) {
        if (showLoading) {
            _state.update { it.copy(loading = it.snapshot == null) }
        }
        try {
            val info = source.info()
            val snapshot = source.snapshot()
            val ready = runCatching { source.ready() }.getOrNull()
            applyLoaded(info, snapshot, ready?.snapshotAgeSecs, ready != null)
        } catch (error: Throwable) {
            handleError(error)
        }
    }

    private fun applyLoaded(
        info: InfoResponse,
        snapshot: Snapshot,
        readyAgeSecs: Long?,
        readyOk: Boolean,
    ) {
        _state.update { current ->
            current.copy(
                info = info,
                snapshot = snapshot,
                readyOk = readyOk,
                readyAgeSecs = readyAgeSecs,
                deviceName = current.deviceName,
                loading = false,
                error = null,
                lastUpdatedMillis = System.currentTimeMillis(),
                cpuHistory = appendHistory(
                    current.cpuHistory,
                    snapshot.cpu?.overallUsagePercent?.toFloat(),
                ),
                memoryHistory = appendHistory(
                    current.memoryHistory,
                    snapshot.memory?.let { memory ->
                        if (memory.totalBytes > 0) {
                            (memory.usedBytes.toDouble() / memory.totalBytes * 100.0).toFloat()
                        } else {
                            null
                        }
                    },
                ),
            )
        }
    }

    private fun startStreaming() {
        streamJob?.cancel()
        streamJob = viewModelScope.launch {
            delay(400)
            while (isActive) {
                try {
                    source.events().collect { snapshot ->
                        pollJob?.cancel()
                        pollJob = null
                        applySnapshot(snapshot)
                        _state.update {
                            it.copy(
                                liveMode = LiveMode.SSE,
                                loading = false,
                                error = null,
                            )
                        }
                    }
                } catch (error: Throwable) {
                    if (!isActive) break
                    val api = error.toApiException()
                    if (api.isAuthFailure()) {
                        handleAuthFailure(api)
                        break
                    }
                    if (_state.value.snapshot != null) {
                        _state.update { it.copy(liveMode = LiveMode.POLLING) }
                    }
                }
                if (!isActive) break
                startPolling()
                delay(STREAM_RETRY_MILLIS)
            }
        }
    }

    private fun startPolling() {
        if (pollJob?.isActive == true) return
        _state.update { it.copy(liveMode = LiveMode.POLLING) }
        pollJob = viewModelScope.launch {
            while (isActive) {
                loadOnce(showLoading = false)
                delay(POLL_INTERVAL_MILLIS)
            }
        }
    }

    private fun startInfoTicker() {
        infoJob?.cancel()
        infoJob = viewModelScope.launch {
            while (isActive) {
                delay(INFO_REFRESH_MILLIS)
                try {
                    val info = source.info()
                    _state.update { it.copy(info = info) }
                } catch (error: Throwable) {
                    if (error.toApiException().isAuthFailure()) {
                        handleAuthFailure(error.toApiException())
                        break
                    }
                }
            }
        }
    }

    private fun applySnapshot(snapshot: Snapshot) {
        _state.update { current ->
            current.copy(
                snapshot = snapshot,
                loading = false,
                error = null,
                lastUpdatedMillis = System.currentTimeMillis(),
                cpuHistory = appendHistory(
                    current.cpuHistory,
                    snapshot.cpu?.overallUsagePercent?.toFloat(),
                ),
                memoryHistory = appendHistory(
                    current.memoryHistory,
                    snapshot.memory?.let { memory ->
                        if (memory.totalBytes > 0) {
                            (memory.usedBytes.toDouble() / memory.totalBytes * 100.0).toFloat()
                        } else {
                            null
                        }
                    },
                ),
            )
        }
    }

    private fun handleError(error: Throwable) {
        val api = error.toApiException()
        if (api.isAuthFailure()) {
            handleAuthFailure(api)
            return
        }
        _state.update {
            it.copy(
                loading = false,
                error = api.toUiError(),
                liveMode = if (it.snapshot == null) LiveMode.OFFLINE else it.liveMode,
            )
        }
    }

    private fun handleAuthFailure(api: ApiException) {
        stopJobs()
        source.shutdown()
        _state.update {
            it.copy(
                paired = false,
                loading = false,
                liveMode = LiveMode.OFFLINE,
                error = api.toUiError(),
                pairing = it.pairing.copy(
                    url = it.serverUrl,
                    fingerprint = it.fingerprint,
                    deviceName = it.deviceName,
                ),
            )
        }
    }

    private fun stopJobs() {
        streamJob?.cancel()
        pollJob?.cancel()
        infoJob?.cancel()
        streamJob = null
        pollJob = null
        infoJob = null
    }

    fun navigate(screen: Screen) {
        _state.update { it.copy(screen = screen, error = null) }
    }

    fun openResources(tab: ResourceTab) {
        _state.update { it.copy(screen = Screen.Resources, resourceTab = tab, error = null) }
    }

    fun selectResourceTab(tab: ResourceTab) {
        _state.update { it.copy(resourceTab = tab) }
    }

    fun selectAppsTab(tab: AppsTab) {
        _state.update { it.copy(appsTab = tab) }
    }

    fun setProcessSort(sort: ProcessSort) {
        _state.update { it.copy(processSort = sort) }
    }

    fun setSearch(query: String) {
        _state.update {
            it.copy(
                searchQuery = query,
                screen = if (query.isNotBlank() && it.screen !is Screen.Process) {
                    Screen.Apps
                } else {
                    it.screen
                },
            )
        }
    }

    fun openProcess(pid: Int) {
        val process = _state.value.snapshot?.processes?.items?.firstOrNull { it.pid == pid }
        _state.update {
            it.copy(
                screen = Screen.Process(pid),
                selectedProcess = process,
                error = null,
            )
        }
    }

    fun openNetwork(name: String) {
        _state.update {
            it.copy(
                screen = Screen.Network(name),
                selectedNetwork = name,
                error = null,
            )
        }
    }

    fun backToApps() {
        _state.update { it.copy(screen = Screen.Apps, selectedProcess = null) }
    }

    fun backToResources() {
        _state.update { it.copy(screen = Screen.Resources, selectedNetwork = null) }
    }

    fun dismissError() {
        _state.update { it.copy(error = null, pairing = it.pairing.copy(error = null)) }
    }

    fun dismissNotice() {
        _state.update { it.copy(notice = null) }
    }

    fun setPairingUrl(value: String) = updatePairing { it.copy(url = value, error = null) }
    fun setPairingFingerprint(value: String) =
        updatePairing { it.copy(fingerprint = value, error = null) }

    fun setPairingCode(value: String) =
        updatePairing { it.copy(code = rawCode(value), error = null) }

    fun setDeviceName(value: String) = updatePairing { it.copy(deviceName = value, error = null) }

    fun applyQr(payload: dev.hostmetrics.app.data.model.QrPayload) {
        updatePairing {
            it.copy(
                url = payload.url,
                fingerprint = payload.fingerprintSha256,
                code = rawCode(payload.code),
                probeFingerprint = payload.fingerprintSha256,
                error = null,
            )
        }
    }

    private fun rawCode(value: String): String =
        value.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
            .take(12)
            .uppercase()

    fun reportPairingError(title: String, detail: String? = null) {
        updatePairing { it.copy(error = UiError(title, detail)) }
    }

    private fun updatePairing(transform: (PairingUiState) -> PairingUiState) {
        _state.update { it.copy(pairing = transform(it.pairing)) }
    }

    fun probe() {
        val url = _state.value.pairing.url.trim()
        if (!url.startsWith("https://")) {
            updatePairing {
                it.copy(error = UiError("URL inválida", "La URL debe empezar por https://."))
            }
            return
        }
        viewModelScope.launch {
            updatePairing { it.copy(busy = true, error = null) }
            try {
                val fingerprint = source.probe(url)
                updatePairing {
                    it.copy(
                        fingerprint = fingerprint,
                        probeFingerprint = fingerprint,
                        busy = false,
                    )
                }
            } catch (error: Throwable) {
                updatePairing {
                    it.copy(busy = false, error = error.toApiException().toUiError())
                }
            }
        }
    }

    fun pair() {
        val pairing = _state.value.pairing
        val url = pairing.url.trim()
        val code = PairingQr.normalizeCode(pairing.code)
        val fingerprint = dev.hostmetrics.app.security.Fingerprint.normalize(pairing.fingerprint)
        val name = pairing.deviceName.trim()

        if (!url.startsWith("https://")) {
            updatePairing {
                it.copy(error = UiError("URL inválida", "La URL debe empezar por https://."))
            }
            return
        }
        if (fingerprint == null) {
            updatePairing {
                it.copy(
                    error = UiError(
                        "Fingerprint inválido",
                        "Introduce el SHA-256 que imprime el agente.",
                    ),
                )
            }
            return
        }
        if (code == null) {
            updatePairing {
                it.copy(
                    error = UiError(
                        "Código inválido",
                        "El código tiene 12 caracteres hexadecimales.",
                    ),
                )
            }
            return
        }
        if (name.isEmpty() || name.length > 64) {
            updatePairing {
                it.copy(error = UiError("Nombre inválido", "Usa entre 1 y 64 caracteres."))
            }
            return
        }

        viewModelScope.launch {
            updatePairing { it.copy(busy = true, error = null) }
            try {
                val result = source.pair(
                    url = url,
                    fingerprint = fingerprint,
                    code = code,
                    deviceName = name,
                )
                _state.update {
                    it.copy(
                        paired = true,
                        serverUrl = source.serverUrl().orEmpty(),
                        fingerprint = source.fingerprint().orEmpty(),
                        deviceName = result.deviceName,
                        pairing = PairingUiState(
                            url = source.serverUrl().orEmpty(),
                            fingerprint = source.fingerprint().orEmpty(),
                            deviceName = result.deviceName,
                        ),
                        screen = Screen.Overview,
                        loading = true,
                        error = null,
                        notice = "Host emparejado. Token guardado en Keystore.",
                    )
                }
                startConnected()
            } catch (error: Throwable) {
                updatePairing {
                    it.copy(busy = false, error = error.toApiException().toUiError())
                }
            }
        }
    }

    fun cancelPairing() {
        if (!source.isPaired()) {
            _state.update { it.copy(screen = Screen.Overview) }
            return
        }
        _state.update {
            it.copy(
                paired = true,
                error = null,
                pairing = PairingUiState(
                    url = it.serverUrl,
                    fingerprint = it.fingerprint,
                    deviceName = it.deviceName,
                ),
            )
        }
        startConnected()
    }

    fun startPairingFromHost() {
        stopJobs()
        _state.update {
            it.copy(
                paired = false,
                error = null,
                screen = Screen.Overview,
                pairing = PairingUiState(
                    url = it.serverUrl,
                    fingerprint = it.fingerprint,
                    deviceName = it.deviceName,
                ),
            )
        }
    }

    fun forgetHost() {
        stopJobs()
        val url = _state.value.serverUrl
        val fingerprint = _state.value.fingerprint
        val deviceName = _state.value.deviceName
        source.forget()
        _state.value = HostmetricsUiState(
            paired = false,
            pairing = PairingUiState(
                url = url,
                fingerprint = fingerprint,
                deviceName = deviceName,
            ),
        )
    }

    fun rotateToken() {
        viewModelScope.launch {
            stopJobs()
            try {
                source.rotate()
                startConnected()
                _state.update {
                    it.copy(notice = "Token rotado. El anterior quedó revocado.")
                }
            } catch (error: Throwable) {
                startConnected()
                _state.update { it.copy(error = error.toApiException().toUiError()) }
            }
        }
    }

    override fun onCleared() {
        stopJobs()
        source.shutdown()
        super.onCleared()
    }

    private fun appendHistory(values: List<Float>, value: Float?): List<Float> {
        if (value == null || !value.isFinite()) return values
        return (values + value.coerceIn(0f, 100f)).takeLast(HISTORY_SIZE)
    }

    private fun ApiException.toUiError(): UiError {
        val title = when (kind) {
            ApiErrorKind.PINNING_MISMATCH -> "El certificado no coincide"
            ApiErrorKind.UNAUTHORIZED -> "Sesión no válida"
            ApiErrorKind.FORBIDDEN -> "Dispositivo revocado"
            ApiErrorKind.RATE_LIMITED -> "Demasiados intentos"
            ApiErrorKind.UNAVAILABLE -> "Agente no disponible"
            ApiErrorKind.NETWORK -> "Sin conexión con el agente"
            ApiErrorKind.TLS -> "Error de TLS"
            ApiErrorKind.INVALID_URL -> "URL inválida"
            ApiErrorKind.NOT_HTTPS -> "HTTPS es obligatorio"
            ApiErrorKind.NOT_FOUND -> "Recurso no encontrado"
            ApiErrorKind.PROTOCOL -> "Respuesta no válida"
            ApiErrorKind.PROBLEM -> this.title ?: "Error del agente"
        }
        return UiError(
            title = title,
            detail = detail ?: this.title,
            requestId = requestId,
            authFailure = isAuthFailure(),
        )
    }

    companion object {
        private const val POLL_INTERVAL_MILLIS = 2_000L
        private const val STREAM_RETRY_MILLIS = 10_000L
        private const val INFO_REFRESH_MILLIS = 15_000L
        private const val HISTORY_SIZE = 60
    }
}

class HostmetricsViewModelFactory(
    private val source: MetricsSource,
) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T =
        HostmetricsViewModel(source) as T
}
