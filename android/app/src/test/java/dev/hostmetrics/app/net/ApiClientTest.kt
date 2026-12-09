package dev.hostmetrics.app.net

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ApiClientTest {
    @Test
    fun acceptsHttpsOrigin() {
        val url = ApiClient.parseBaseUrl("https://192.168.1.42:7878/")
        assertEquals("https", url.scheme)
        assertEquals(7878, url.port)
        assertEquals("/", url.encodedPath)
    }

    @Test
    fun rejectsHttpAndPaths() {
        val http = runCatching { ApiClient.parseBaseUrl("http://host:7878") }
        assertTrue(http.exceptionOrNull() is ApiException)
        assertEquals(
            ApiErrorKind.NOT_HTTPS,
            (http.exceptionOrNull() as ApiException).kind,
        )

        val path = runCatching { ApiClient.parseBaseUrl("https://host:7878/api") }
        assertEquals(
            ApiErrorKind.INVALID_URL,
            (path.exceptionOrNull() as ApiException).kind,
        )
    }
}
