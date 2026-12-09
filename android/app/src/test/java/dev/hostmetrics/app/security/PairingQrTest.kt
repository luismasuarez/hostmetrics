package dev.hostmetrics.app.security

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class PairingQrTest {
    private val fingerprint =
        "9F:4A:81:C0:7E:12:00:00:00:00:00:00:00:00:00:00:" +
            "00:00:00:00:00:00:00:00:00:00:00:00:00:00:D8:C2"

    @Test
    fun parsesAndNormalizesAValidPayload() {
        val payload = PairingQr.parse(
            """{"v":1,"url":"https://192.168.1.42:7878","fingerprint_sha256":"$fingerprint","code":"a1b2-c3d4-e5f6"}""",
        )
        assertNotNull(payload)
        assertEquals("https://192.168.1.42:7878", payload?.url)
        assertEquals("A1B2-C3D4-E5F6", payload?.code)
        assertEquals(
            "9f:4a:81:c0:7e:12:00:00:00:00:00:00:00:00:00:00:" +
                "00:00:00:00:00:00:00:00:00:00:00:00:00:00:d8:c2",
            payload?.fingerprintSha256,
        )
    }

    @Test
    fun rejectsWrongVersionHttpAndInvalidCode() {
        val base =
            """{"v":1,"url":"https://host:7878","fingerprint_sha256":"$fingerprint","code":"A1B2-C3D4-E5F6"}"""
        assertNull(PairingQr.parse(base.replace("\"v\":1", "\"v\":2")))
        assertNull(PairingQr.parse(base.replace("https://", "http://")))
        assertNull(PairingQr.parse(base.replace("A1B2-C3D4-E5F6", "nope")))
    }

    @Test
    fun formatsCodeInput() {
        assertEquals("A1B2-C3D4-E5F6", PairingQr.formatCodeInput("a1b2c3d4e5f6"))
        assertEquals("A1B2-C3D4", PairingQr.formatCodeInput("a1b2c3d4"))
        assertEquals("", PairingQr.formatCodeInput("zzzz"))
    }
}
