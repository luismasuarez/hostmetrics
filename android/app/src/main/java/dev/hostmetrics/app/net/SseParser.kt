package dev.hostmetrics.app.net

/** One parsed Server-Sent Events frame. */
data class SseEvent(val name: String, val data: String)

/**
 * Incremental parser for the small SSE subset used by `/api/v1/events`:
 * `event:`, `data:` and comment lines. It is pure so it can be unit tested
 * without sockets.
 */
class SseParser {
    private var name = "message"
    private val data = StringBuilder()

    fun line(raw: String?): SseEvent? {
        if (raw == null || raw.isEmpty()) return dispatch()
        if (raw.startsWith(":")) return null
        val colon = raw.indexOf(':')
        val field = if (colon < 0) raw else raw.substring(0, colon)
        val value = if (colon < 0) "" else raw.substring(colon + 1).removePrefix(" ")
        when (field) {
            "event" -> name = value
            "data" -> {
                if (data.isNotEmpty()) data.append('\n')
                data.append(value)
            }
        }
        return null
    }

    fun dispatch(): SseEvent? {
        if (data.isEmpty()) {
            name = "message"
            return null
        }
        val event = SseEvent(name, data.toString())
        name = "message"
        data.clear()
        return event
    }
}
