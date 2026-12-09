package dev.hostmetrics.app.security

import java.security.MessageDigest

/**
 * Certificate fingerprint helpers.
 *
 * The server prints the SHA-256 digest of the leaf certificate DER as uppercase
 * hexadecimal separated by colons. The canonical value stored by the app is
 * lowercase hexadecimal separated by colons; comparisons use the raw bytes and
 * are constant time.
 */
object Fingerprint {
    private val HEX = "0123456789abcdef".toCharArray()

    fun ofCertificate(der: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(der)
        return digest.toHexColon()
    }

    /** Returns the canonical form or null when the input is not a SHA-256 digest. */
    fun normalize(raw: String): String? {
        val hex = raw.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
        if (hex.length != 64) return null
        return hex.lowercase().chunked(2).joinToString(":")
    }

    fun bytes(normalized: String): ByteArray? {
        val hex = normalized.filter { it.isDigit() || it.lowercaseChar() in 'a'..'f' }
        if (hex.length != 64) return null
        return ByteArray(32) { index ->
            hex.substring(index * 2, index * 2 + 2).toInt(16).toByte()
        }
    }

    fun display(normalized: String): String = normalized.uppercase()

    fun matches(expected: ByteArray, der: ByteArray): Boolean {
        val actual = MessageDigest.getInstance("SHA-256").digest(der)
        return MessageDigest.isEqual(expected, actual)
    }

    private fun ByteArray.toHexColon(): String {
        val out = StringBuilder(size * 3 - 1)
        forEachIndexed { index, byte ->
            if (index > 0) out.append(':')
            val value = byte.toInt() and 0xff
            out.append(HEX[value ushr 4]).append(HEX[value and 0x0f])
        }
        return out.toString()
    }
}
