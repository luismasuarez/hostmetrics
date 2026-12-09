package dev.hostmetrics.app.net

import dev.hostmetrics.app.security.Fingerprint
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.concurrent.atomic.AtomicReference
import javax.net.ssl.X509TrustManager

/** Thrown when the presented leaf certificate does not match the pinned digest. */
class PinMismatchException : CertificateException("certificate fingerprint mismatch")

/**
 * Trusts exactly one self-signed leaf certificate, identified by the SHA-256
 * digest of its DER encoding. It never falls back to the platform trust store:
 * a different certificate means the user must pair again.
 */
class FingerprintTrustManager(
    private val expected: ByteArray,
) : X509TrustManager {
    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        throw CertificateException("client certificates are not accepted")
    }

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        val leaf = chain?.firstOrNull() ?: throw CertificateException("empty certificate chain")
        if (!Fingerprint.matches(expected, leaf.encoded)) {
            throw PinMismatchException()
        }
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

/**
 * Accepts the presented certificate and records its fingerprint. It is used
 * only for the manual pairing probe, whose result the user must confirm.
 */
class CapturingTrustManager : X509TrustManager {
    private val captured = AtomicReference<String?>(null)

    fun capturedFingerprint(): String? = captured.get()

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        throw CertificateException("client certificates are not accepted")
    }

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        val leaf = chain?.firstOrNull() ?: throw CertificateException("empty certificate chain")
        captured.set(Fingerprint.ofCertificate(leaf.encoded))
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}
