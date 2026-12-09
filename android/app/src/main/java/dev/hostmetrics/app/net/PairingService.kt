package dev.hostmetrics.app.net

import dev.hostmetrics.app.data.model.PairRequest
import dev.hostmetrics.app.data.model.PairResponse
import dev.hostmetrics.app.security.Fingerprint
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json

data class PairingResult(
    val token: String,
    val deviceId: String,
    val deviceName: String,
    val scopes: List<String>,
)

/** Pairing is separated from the authenticated client: no token exists yet. */
interface PairingGateway {
    /** Connects to `/health` and returns the presented certificate fingerprint. */
    suspend fun probe(url: String): String

    /** Pairs using an already trusted fingerprint. */
    suspend fun pair(
        url: String,
        fingerprint: String,
        code: String,
        deviceName: String,
    ): PairingResult
}

class PairingService(
    private val json: Json = ApiClient.DEFAULT_JSON,
) : PairingGateway {

    override suspend fun probe(url: String): String = withContext(Dispatchers.IO) {
        val baseUrl = ApiClient.parseBaseUrl(url)
        val capture = CapturingTrustManager()
        val http = HttpClients.capturing(capture)
        try {
            ApiClient(http, baseUrl.toString(), token = null, json = json).health()
            capture.capturedFingerprint()
                ?: throw ApiException(ApiErrorKind.TLS, detail = "server did not present a certificate")
        } finally {
            shutdown(http)
        }
    }

    override suspend fun pair(
        url: String,
        fingerprint: String,
        code: String,
        deviceName: String,
    ): PairingResult = withContext(Dispatchers.IO) {
        val baseUrl = ApiClient.parseBaseUrl(url)
        val normalizedFingerprint = Fingerprint.normalize(fingerprint)
            ?: throw ApiException(ApiErrorKind.INVALID_URL, detail = "invalid certificate fingerprint")
        val normalizedCode = normalizeCode(code)
            ?: throw ApiException(ApiErrorKind.PROBLEM, detail = "invalid pairing code")
        val name = deviceName.trim()
        if (name.isEmpty() || name.length > 64 || name.any { it.isISOControl() }) {
            throw ApiException(ApiErrorKind.PROBLEM, detail = "invalid device name")
        }
        val key = Fingerprint.bytes(normalizedFingerprint)
            ?: throw ApiException(ApiErrorKind.INVALID_URL, detail = "invalid certificate fingerprint")
        val http = HttpClients.pinned(key)
        try {
            val response: PairResponse = ApiClient(
                http = http,
                baseUrl = baseUrl.toString(),
                token = null,
                json = json,
            ).pair(PairRequest(code = normalizedCode, deviceName = name))
            if (response.token.isBlank()) {
                throw ApiException(ApiErrorKind.PROTOCOL, detail = "pairing response did not include a token")
            }
            PairingResult(
                token = response.token,
                deviceId = response.device.id,
                deviceName = response.device.name.ifBlank { name },
                scopes = response.scopes,
            )
        } finally {
            shutdown(http)
        }
    }

    private fun normalizeCode(code: String): String? {
        val hex = code.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
        if (hex.length != 12) return null
        val upper = hex.uppercase()
        return "${upper.substring(0, 4)}-${upper.substring(4, 8)}-${upper.substring(8, 12)}"
    }

    private fun shutdown(http: okhttp3.OkHttpClient) {
        http.dispatcher.executorService.shutdown()
        http.connectionPool.evictAll()
    }
}
