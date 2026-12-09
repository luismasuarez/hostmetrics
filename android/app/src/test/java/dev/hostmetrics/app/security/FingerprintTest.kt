package dev.hostmetrics.app.security

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class FingerprintTest {
    @Test
    fun normalizesAndRoundTrips() {
        val normalized = Fingerprint.normalize(
            "9F:4A:81:C0:7E:12:00:00:00:00:00:00:00:00:00:00" +
                ":00:00:00:00:00:00:00:00:00:00:00:00:00:00:D8:C2",
        )
        assertEquals(
            "9f:4a:81:c0:7e:12:00:00:00:00:00:00:00:00:00:00" +
                ":00:00:00:00:00:00:00:00:00:00:00:00:00:00:d8:c2",
            normalized,
        )
        val bytes = Fingerprint.bytes(normalized!!)
        assertEquals(32, bytes?.size)
        assertArrayEquals(bytes, Fingerprint.bytes(Fingerprint.normalize(Fingerprint.display(normalized))!!))
    }

    @Test
    fun rejectsShortOrNonHexFingerprints() {
        assertNull(Fingerprint.normalize(""))
        assertNull(Fingerprint.normalize("aa:bb"))
        assertNull(Fingerprint.normalize("zz".repeat(32)))
    }

    @Test
    fun comparesCertificateDigests() {
        val der = "hostmetrics".toByteArray()
        val digest = Fingerprint.ofCertificate(der)
        val normalized = Fingerprint.normalize(digest)!!
        assertTrue(Fingerprint.matches(Fingerprint.bytes(normalized)!!, der))
        assertFalse(Fingerprint.matches(Fingerprint.bytes(normalized)!!, "other".toByteArray()))
    }
}
