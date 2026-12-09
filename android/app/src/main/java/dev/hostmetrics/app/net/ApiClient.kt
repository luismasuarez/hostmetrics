package dev.hostmetrics.app.net

import dev.hostmetrics.app.data.model.AppGroup
import dev.hostmetrics.app.data.model.BatterySnapshot
import dev.hostmetrics.app.data.model.ComponentSnapshot
import dev.hostmetrics.app.data.model.CpuSnapshot
import dev.hostmetrics.app.data.model.DiskSnapshot
import dev.hostmetrics.app.data.model.GpuSnapshot
import dev.hostmetrics.app.data.model.HealthResponse
import dev.hostmetrics.app.data.model.InfoResponse
import dev.hostmetrics.app.data.model.MemorySnapshot
import dev.hostmetrics.app.data.model.NetworkSnapshot
import dev.hostmetrics.app.data.model.PairRequest
import dev.hostmetrics.app.data.model.PairResponse
import dev.hostmetrics.app.data.model.ProcessInfo
import dev.hostmetrics.app.data.model.ProcessPage
import dev.hostmetrics.app.data.model.ReadyResponse
import dev.hostmetrics.app.data.model.Snapshot
import dev.hostmetrics.app.data.model.Section
import dev.hostmetrics.app.data.model.SectionData
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import okhttp3.Call
import okhttp3.Callback
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import java.io.IOException

/** Typed client for the Hostmetrics `/api/v1` contract. */
class ApiClient(
    private val http: OkHttpClient,
    baseUrl: String,
    private val token: String?,
    private val json: Json = DEFAULT_JSON,
) {
    val baseUrl: HttpUrl = parseBaseUrl(baseUrl)

    private fun url(
        path: String,
        params: Map<String, String> = emptyMap(),
        prefix: String = "api/v1",
    ): HttpUrl {
        val builder = baseUrl.newBuilder()
        if (prefix.isNotBlank()) builder.addPathSegments(prefix.trim('/'))
        builder.addPathSegments(path.trim('/'))
        params.forEach { (name, value) -> builder.addQueryParameter(name, value) }
        return builder.build()
    }

    private fun request(
        path: String,
        params: Map<String, String> = emptyMap(),
        accept: String = "application/json",
        prefix: String = "api/v1",
    ): Request {
        val builder = Request.Builder()
            .url(url(path, params, prefix))
            .header("Accept", accept)
        if (token != null) builder.header("Authorization", "Bearer $token")
        return builder.build()
    }

    suspend fun health(): HealthResponse = getAbsolute("health")
    suspend fun ready(): ReadyResponse = getAbsolute("ready")
    suspend fun snapshot(): Snapshot = get("snapshot")
    suspend fun info(): InfoResponse = get("info")
    suspend fun pair(body: PairRequest): PairResponse = post("pair", json.encodeToString(body))
    suspend fun cpu(): CpuSnapshot? = get("cpu")
    suspend fun memory(): MemorySnapshot? = get("memory")
    suspend fun gpus(): List<GpuSnapshot> = get("gpus")
    suspend fun networks(): List<NetworkSnapshot> = get("networks")
    suspend fun disks(): List<DiskSnapshot> = get("disks")
    suspend fun batteries(): List<BatterySnapshot> = get("batteries")
    suspend fun components(): List<ComponentSnapshot> = get("components")
    suspend fun apps(): List<AppGroup> = get("apps")

    suspend fun processes(sort: String, limit: Int, offset: Int): ProcessPage =
        get("processes", mapOf("sort" to sort, "limit" to limit.toString(), "offset" to offset.toString()))

    suspend fun process(pid: Int): ProcessInfo = get("processes/$pid")

    suspend fun rotate(): PairResponse = post("devices/rotate", body = null)

    suspend fun loadSection(section: Section): SectionData = when (section) {
        Section.CPU -> SectionData.Cpu(cpu())
        Section.MEMORY -> SectionData.Memory(memory())
        Section.GPUS -> SectionData.Gpus(gpus())
        Section.NETWORKS -> SectionData.Networks(networks())
        Section.DISKS -> SectionData.Disks(disks())
        Section.BATTERIES -> SectionData.Batteries(batteries())
        Section.COMPONENTS -> SectionData.Components(components())
        Section.APPS -> SectionData.Apps(apps())
    }

    /**
     * Snapshot stream from `/events`. The SSE framing is parsed locally so that
     * HTTP status codes (401/403/503) and reconnect backoff stay under our
     * control instead of being hidden by an SSE library.
     */
    @OptIn(DelicateCoroutinesApi::class)
    fun events(): Flow<Snapshot> = callbackFlow {
        val call = http.newCall(request("events", accept = "text/event-stream"))
        call.enqueue(object : Callback {
            override fun onFailure(call: Call, e: IOException) {
                if (!isClosedForSend) close(e.toApiException())
            }

            override fun onResponse(call: Call, response: Response) {
                response.use { received ->
                    if (!received.isSuccessful) {
                        val body = runCatching { received.body?.string().orEmpty() }.getOrDefault("")
                        if (!isClosedForSend) {
                            close(apiException(received.code, received.headers, body, json))
                        }
                        return
                    }
                    val parser = SseParser()
                    try {
                        val source = received.body?.source() ?: throw ApiException(
                            ApiErrorKind.PROTOCOL,
                            detail = "empty event stream",
                        )
                        while (!isClosedForSend) {
                            val line = source.readUtf8Line() ?: break
                            val event = parser.line(line) ?: continue
                            if (event.name != "snapshot" && event.name != "message") continue
                            val snapshot = runCatching {
                                json.decodeFromString<Snapshot>(event.data)
                            }.getOrElse {
                                throw ApiException(
                                    ApiErrorKind.PROTOCOL,
                                    detail = "invalid snapshot event",
                                    cause = it,
                                )
                            }
                            trySend(snapshot)
                        }
                        if (!isClosedForSend) close()
                    } catch (e: Throwable) {
                        if (!isClosedForSend) close(e.toApiException())
                    }
                }
            }
        })
        awaitClose { call.cancel() }
    }

    private suspend inline fun <reified T> get(
        path: String,
        params: Map<String, String> = emptyMap(),
    ): T {
        val body = execute(request(path, params))
        return json.decodeFromString(body)
    }

    private suspend inline fun <reified T> getAbsolute(path: String): T {
        val body = execute(request(path, prefix = ""))
        return json.decodeFromString(body)
    }

    private suspend inline fun <reified T> post(path: String, body: String?): T {
        val requestBody = (body ?: "").toRequestBody(JSON_MEDIA_TYPE)
        val request = request(path).newBuilder().post(requestBody).build()
        val response = execute(request)
        return json.decodeFromString(response)
    }

    private suspend fun execute(request: Request): String = withContext(Dispatchers.IO) {
        http.newCall(request).execute().use { response ->
            val body = response.body?.string().orEmpty()
            if (!response.isSuccessful) {
                throw apiException(response.code, response.headers, body, json)
            }
            body
        }
    }

    companion object {
        val JSON_MEDIA_TYPE = "application/json".toMediaType()
        val DEFAULT_JSON = Json {
            ignoreUnknownKeys = true
            explicitNulls = false
            coerceInputValues = true
        }

        fun parseBaseUrl(raw: String): HttpUrl {
            val trimmed = raw.trim().trimEnd('/')
            val parsed = trimmed.toHttpUrlOrNull()
            if (parsed == null) {
                throw ApiException(ApiErrorKind.INVALID_URL, detail = "invalid URL")
            }
            if (!parsed.isHttps) {
                throw ApiException(ApiErrorKind.NOT_HTTPS, detail = "HTTPS is required")
            }
            if (parsed.encodedPath != "/" || parsed.query != null || parsed.fragment != null) {
                throw ApiException(
                    ApiErrorKind.INVALID_URL,
                    detail = "base URL must be an origin without path, query or fragment",
                )
            }
            return parsed.newBuilder().build()
        }
    }
}
