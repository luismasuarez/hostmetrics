package dev.hostmetrics.app.ui

import java.util.Locale
import kotlin.math.roundToInt

object Format {
    private val units = listOf("B", "KiB", "MiB", "GiB", "TiB", "PiB")

    fun bytes(value: Long): String {
        var amount = value.coerceAtLeast(0).toDouble()
        var unit = 0
        while (amount >= 1024.0 && unit < units.lastIndex) {
            amount /= 1024.0
            unit++
        }
        val pattern = if (amount >= 100 || unit == 0) "%.0f %s" else "%.2f %s"
        return String.format(Locale.US, pattern, amount, units[unit])
    }

    fun rate(bytesPerSecond: Double): String =
        if (!bytesPerSecond.isFinite() || bytesPerSecond <= 0.0) {
            "0 B/s"
        } else {
            "${bytes(bytesPerSecond.toLong())}/s"
        }

    fun percent(value: Double?): String {
        if (value == null || !value.isFinite()) return "—"
        return if (value >= 10.0) {
            String.format(Locale.US, "%.0f%%", value)
        } else {
            String.format(Locale.US, "%.1f%%", value)
        }
    }

    fun percentValue(value: Double?): Float =
        (value?.takeIf { it.isFinite() } ?: 0.0).coerceIn(0.0, 100.0).toFloat()

    fun temperature(value: Double?): String =
        if (value == null || !value.isFinite()) "—" else String.format(Locale.US, "%.0f °C", value)

    fun watts(value: Double?): String =
        if (value == null || !value.isFinite()) "—" else String.format(Locale.US, "%.1f W", value)

    fun uptime(seconds: Long): String {
        val total = seconds.coerceAtLeast(0)
        val days = total / 86_400
        val hours = (total % 86_400) / 3_600
        val minutes = (total % 3_600) / 60
        return when {
            days > 0 -> "${days} d ${hours} h"
            hours > 0 -> "${hours} h ${minutes} min"
            else -> "${minutes} min"
        }
    }

    fun duration(seconds: Long): String {
        val total = seconds.coerceAtLeast(0)
        val hours = total / 3_600
        val minutes = (total % 3_600) / 60
        val secs = total % 60
        return String.format(Locale.US, "%02d:%02d:%02d", hours, minutes, secs)
    }

    fun shortFingerprint(fingerprint: String): String {
        val compact = fingerprint.replace(":", "")
        if (compact.length < 20) return fingerprint
        return buildString {
            append(compact.take(8).chunked(2).joinToString(":").uppercase())
            append(":…:")
            append(compact.takeLast(4).chunked(2).joinToString(":").uppercase())
        }
    }

    fun fingerprints(fingerprint: String): String = fingerprint.uppercase()

    fun rounded(value: Double): Int = value.roundToInt()
}
