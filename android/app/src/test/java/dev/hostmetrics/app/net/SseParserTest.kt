package dev.hostmetrics.app.net

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SseParserTest {
    @Test
    fun parsesEventAndData() {
        val parser = SseParser()
        assertNull(parser.line("event: snapshot"))
        assertNull(parser.line("data: {\"a\":1}"))
        val event = parser.line("")
        assertEquals("snapshot", event?.name)
        assertEquals("{\"a\":1}", event?.data)
    }

    @Test
    fun joinsMultipleDataLinesAndIgnoresComments() {
        val parser = SseParser()
        parser.line(": keep-alive")
        parser.line("data: first")
        parser.line("data: second")
        val event = parser.line(null)
        assertEquals("message", event?.name)
        assertEquals("first\nsecond", event?.data)
    }

    @Test
    fun emptyDispatchReturnsNull() {
        assertNull(SseParser().dispatch())
    }
}
