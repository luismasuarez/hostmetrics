package dev.hostmetrics.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

class FormatTest {
    @Test
    fun formatsBytesAndRates() {
        assertEquals("0 B", Format.bytes(0))
        assertEquals("1.00 KiB", Format.bytes(1024))
        assertEquals("1.00 GiB", Format.bytes(1024L * 1024 * 1024))
        assertEquals("0 B/s", Format.rate(0.0))
        assertEquals("1.00 KiB/s", Format.rate(1024.0))
    }

    @Test
    fun formatsPercentTemperatureAndUptime() {
        assertEquals("—", Format.percent(null))
        assertEquals("12%", Format.percent(12.4))
        assertEquals("9.5%", Format.percent(9.5))
        assertEquals("70%", Format.percent(70.0))
        assertEquals("66 °C", Format.temperature(66.0))
        assertEquals("1 d 2 h", Format.uptime(93_600))
        assertEquals("01:02:03", Format.duration(3_723))
    }

    @Test
    fun shortensFingerprintWithoutLosingEndpoints() {
        val fingerprint =
            "9f:4a:81:c0:7e:12:00:00:00:00:00:00:00:00:00:00:" +
                "00:00:00:00:00:00:00:00:00:00:00:00:00:00:d8:c2"
        val short = Format.shortFingerprint(fingerprint)
        assertEquals("9F:4A:81:C0:…:D8:C2", short)
    }
}
