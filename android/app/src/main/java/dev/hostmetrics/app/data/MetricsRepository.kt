package dev.hostmetrics.app.data

import dev.hostmetrics.app.data.model.InfoResponse
import dev.hostmetrics.app.data.model.ReadyResponse
import dev.hostmetrics.app.data.model.Snapshot
import dev.hostmetrics.app.data.store.SettingsStore
import dev.hostmetrics.app.data.store.TokenStore
import dev.hostmetrics.app.net.ApiClient
import dev.hostmetrics.app.net.HttpClients
import dev.hostmetrics.app.net.PairingGateway
import dev.hostmetrics.app.net.PairingResult
import dev.hostmetrics.app.security.Fingerprint
import kotlinx.coroutines.flow.Flow
import okhttp3.OkHttpClient

/** Read side used by the UI; a fake implementation keeps ViewModel tests offline. */
interface MetricsSource {
    fun isPaired(): Boolean
    fun serverUrl(): String?
    fun fingerprint(): String?
    fun deviceName(): String?

    fun connect(): Boolean
    fun shutdown()

    suspend fun info(): InfoResponse
    suspend fun snapshot(): Snapshot
    suspend fun ready(): ReadyResponse
    fun events(): Flow<Snapshot>

    suspend fun probe(url: String): String
    suspend fun pair(
        url: String,
        fingerprint: String,
        code: String,
        deviceName: String,
    ): PairingResult

    suspend fun rotate(): String
    fun forget()
}

/**
 * Owns the pinned OkHttp client and the pairing/token stores. There is exactly
 * one authenticated client at a time; changing server or rotating a token
 * replaces it.
 */
class MetricsRepository(
    private val settings: SettingsStore,
    private val tokens: TokenStore,
    private val pairing: PairingGateway,
) : MetricsSource {
    private var http: OkHttpClient? = null
    private var client: ApiClient? = null

    override fun isPaired(): Boolean =
        !settings.serverUrl().isNullOrBlank() &&
            !settings.fingerprint().isNullOrBlank() &&
            tokens.read() != null

    override fun serverUrl(): String? = settings.serverUrl()
    override fun fingerprint(): String? = settings.fingerprint()
    override fun deviceName(): String? = settings.deviceName()

    override fun connect(): Boolean {
        if (client != null) return true
        val url = settings.serverUrl() ?: return false
        val fingerprint = settings.fingerprint() ?: return false
        val token = tokens.read() ?: return false
        val pinned = Fingerprint.bytes(fingerprint) ?: return false
        val http = HttpClients.pinned(pinned)
        val client = runCatching { ApiClient(http, url, token) }.getOrNull()
        if (client == null) {
            shutdownHttp(http)
            return false
        }
        this.http = http
        this.client = client
        return true
    }

    override fun shutdown() {
        client = null
        http?.let(::shutdownHttp)
        http = null
    }

    override suspend fun info(): InfoResponse = requireClient().info()
    override suspend fun snapshot(): Snapshot = requireClient().snapshot()
    override suspend fun ready(): ReadyResponse = requireClient().ready()
    override fun events(): Flow<Snapshot> = requireClient().events()

    override suspend fun probe(url: String): String = pairing.probe(url)

    override suspend fun pair(
        url: String,
        fingerprint: String,
        code: String,
        deviceName: String,
    ): PairingResult {
        val result = pairing.pair(url, fingerprint, code, deviceName)
        val normalizedUrl = ApiClient.parseBaseUrl(url).toString()
        val normalizedFingerprint = Fingerprint.normalize(fingerprint)
            ?: throw IllegalArgumentException("invalid fingerprint")
        tokens.write(result.token)
        settings.savePairing(
            serverUrl = normalizedUrl,
            fingerprint = normalizedFingerprint,
            deviceId = result.deviceId,
            deviceName = result.deviceName.ifBlank { deviceName },
        )
        shutdown()
        connect()
        return result
    }

    override suspend fun rotate(): String {
        val response = requireClient().rotate()
        if (response.token.isBlank()) {
            throw IllegalStateException("rotation returned an empty token")
        }
        tokens.write(response.token)
        // Rebuild the client so subsequent requests use the new bearer token.
        shutdown()
        connect()
        return response.token
    }

    override fun forget() {
        shutdown()
        tokens.clear()
        settings.clear()
    }

    private fun requireClient(): ApiClient =
        client ?: throw IllegalStateException("client is not connected")

    private fun shutdownHttp(client: OkHttpClient) {
        // shutdown() only stops the dispatcher. connectionPool.evictAll() closes
        // TLS sockets and can perform network I/O, which StrictMode forbids on
        // the main thread; idle connections are evicted by OkHttp itself.
        client.dispatcher.executorService.shutdown()
    }
}
