package dev.hostmetrics.app.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * Obsidian Dashboard tokens from DESIGN.md.
 *
 * The app is intentionally dark-only: the design system forbids light mode and
 * non-purple primary accents.
 */
object HostmetricsColors {
    val Primary = Color(0xFF6345FF)
    val PrimaryHover = Color(0xFF4E33D8)
    val Secondary = Color(0xFF8C5FFF)
    val Tertiary = Color(0xFF3B82F6)
    val Info = Color(0xFF3B82F6)
    val InfoStrong = Color(0xFF2F6FE0)
    val Success = Color(0xFF10B981)
    val Warning = Color(0xFFF59E0B)
    val Error = Color(0xFFEF4444)
    val Neutral = Color(0xFF0B0C10)
    val Surface = Color(0xFF12131A)
    val SurfaceElevated = Color(0xFF181922)
    val Border = Color(0xFF232530)
    val OnSurface = Color(0xFFFFFFFF)
    val TextSubtle = Color(0xFF9CA3AF)
    val TextAlt = Color(0xFFA1A1AA)
    val TextMuted = Color(0xFF6B7280)
}

object HostmetricsSpacing {
    val xs = 4.dp
    val sm = 8.dp
    val md = 16.dp
    val lg = 20.dp
    val xl = 32.dp
    val gutter = 24.dp
    val card = 20.dp
    val gap = 20.dp
}

object HostmetricsRadius {
    val sm = 8.dp
    val md = 12.dp
    val full = 9999.dp
}

private val Sans = FontFamily.SansSerif

/** Inter is the reference typeface; the platform sans is the documented fallback. */
val ObsidianTypography = Typography(
    displayLarge = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Bold,
        fontSize = 36.sp,
        lineHeight = 43.sp,
        letterSpacing = (-0.72).sp,
        fontFeatureSettings = "tnum",
    ),
    displayMedium = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Bold,
        fontSize = 28.sp,
        lineHeight = 34.sp,
        letterSpacing = (-0.4).sp,
        fontFeatureSettings = "tnum",
    ),
    headlineLarge = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Bold,
        fontSize = 24.sp,
        lineHeight = 30.sp,
        letterSpacing = (-0.2).sp,
    ),
    headlineMedium = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Bold,
        fontSize = 20.sp,
        lineHeight = 26.sp,
    ),
    titleLarge = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Medium,
        fontSize = 18.sp,
        lineHeight = 24.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Medium,
        fontSize = 16.sp,
        lineHeight = 22.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 21.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    bodySmall = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Normal,
        fontSize = 12.sp,
        lineHeight = 18.sp,
    ),
    labelLarge = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Medium,
        fontSize = 12.sp,
        lineHeight = 12.sp,
        letterSpacing = 0.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
        lineHeight = 12.sp,
        letterSpacing = 0.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = Sans,
        fontWeight = FontWeight.Medium,
        fontSize = 10.sp,
        lineHeight = 12.sp,
        letterSpacing = 0.4.sp,
    ),
)

private val ObsidianShapes = Shapes(
    extraSmall = RoundedCornerShape(HostmetricsRadius.sm),
    small = RoundedCornerShape(HostmetricsRadius.sm),
    medium = RoundedCornerShape(HostmetricsRadius.md),
    large = RoundedCornerShape(HostmetricsRadius.md),
    extraLarge = RoundedCornerShape(16.dp),
)

private val ObsidianScheme = darkColorScheme(
    primary = HostmetricsColors.Primary,
    onPrimary = HostmetricsColors.OnSurface,
    primaryContainer = Color(0xFF2B1E6B),
    onPrimaryContainer = HostmetricsColors.OnSurface,
    secondary = HostmetricsColors.Secondary,
    onSecondary = HostmetricsColors.Neutral,
    secondaryContainer = HostmetricsColors.SurfaceElevated,
    onSecondaryContainer = HostmetricsColors.OnSurface,
    tertiary = HostmetricsColors.Tertiary,
    onTertiary = HostmetricsColors.Neutral,
    background = HostmetricsColors.Neutral,
    onBackground = HostmetricsColors.OnSurface,
    surface = HostmetricsColors.Surface,
    onSurface = HostmetricsColors.OnSurface,
    surfaceVariant = HostmetricsColors.SurfaceElevated,
    onSurfaceVariant = HostmetricsColors.TextSubtle,
    outline = HostmetricsColors.Border,
    outlineVariant = HostmetricsColors.Border,
    error = HostmetricsColors.Error,
    onError = HostmetricsColors.Neutral,
    errorContainer = Color(0xFF4A1518),
    onErrorContainer = HostmetricsColors.OnSurface,
    scrim = Color.Black,
)

@Composable
fun HostmetricsTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = ObsidianScheme,
        typography = ObsidianTypography,
        shapes = ObsidianShapes,
        content = content,
    )
}
