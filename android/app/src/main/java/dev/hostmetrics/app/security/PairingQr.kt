package dev.hostmetrics.app.security

import dev.hostmetrics.app.data.model.QrPayload
import kotlinx.serialization.json.Json

/** Parses and validates the QR payload defined by the pairing contract. */
object PairingQr {
    private val json = Json { ignoreUnknownKeys = true }

    fun parse(raw: String): QrPayload? {
        val payload = runCatching { json.decodeFromString<QrPayload>(raw.trim()) }.getOrNull()
            ?: return null
        if (payload.v != 1) return null
        if (!payload.url.startsWith("https://")) return null
        if (Fingerprint.normalize(payload.fingerprintSha256) == null) return null
        if (normalizeCode(payload.code) == null) return null
        return payload.copy(
            fingerprintSha256 = Fingerprint.normalize(payload.fingerprintSha256)!!,
            code = normalizeCode(payload.code)!!,
        )
    }

    /** Normalizes 12 hexadecimal characters to XXXX-XXXX-XXXX. */
    fun normalizeCode(raw: String): String? {
        val hex = raw.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
        if (hex.length != 12) return null
        val upper = hex.uppercase()
        return "${upper.substring(0, 4)}-${upper.substring(4, 8)}-${upper.substring(8, 12)}"
    }

    /** Formats user input as XXXX-XXXX-XXXX while ignoring separators. */
    fun formatCodeInput(raw: String): String {
        val hex = raw.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
            .take(12)
            .uppercase()
        return buildString {
            hex.forEachIndexed { index, char ->
                if (index > 0 && index % 4 == 0) append('-')
                append(char)
            }
        }
    }
}
