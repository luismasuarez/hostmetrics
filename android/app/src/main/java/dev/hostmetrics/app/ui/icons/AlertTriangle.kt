package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.AlertTriangle: ImageVector
    get() {
        val current = _alertTriangle
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.AlertTriangle",
            defaultWidth = 24.0.dp,
            defaultHeight = 24.0.dp,
            viewportWidth = 24.0f,
            viewportHeight = 24.0f,
        ).apply {
            // M0 0 h24 v24 H0z
            path(
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 0 0
                moveTo(x = 0.0f, y = 0.0f)
                // h 24
                horizontalLineToRelative(dx = 24.0f)
                // v 24
                verticalLineToRelative(dy = 24.0f)
                // H 0z
                horizontalLineTo(x = 0.0f)
                close()
            }
            // M12 9 v4
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 12 9
                moveTo(x = 12.0f, y = 9.0f)
                // v 4
                verticalLineToRelative(dy = 4.0f)
            }
            // M10.363 3.591 l-8.106 13.534 a1.914 1.914 0 0 0 1.636 2.871 h16.214 a1.914 1.914 0 0 0 1.636 -2.87 l-8.106 -13.536 a1.914 1.914 0 0 0 -3.274 0
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 10.363 3.591
                moveTo(x = 10.363f, y = 3.591f)
                // l -8.106 13.534
                lineToRelative(dx = -8.106f, dy = 13.534f)
                // a 1.914 1.914 0 0 0 1.636 2.871
                arcToRelative(
                    a = 1.914f,
                    b = 1.914f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 1.636f,
                    dy1 = 2.871f,
                )
                // h 16.214
                horizontalLineToRelative(dx = 16.214f)
                // a 1.914 1.914 0 0 0 1.636 -2.87
                arcToRelative(
                    a = 1.914f,
                    b = 1.914f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 1.636f,
                    dy1 = -2.87f,
                )
                // l -8.106 -13.536
                lineToRelative(dx = -8.106f, dy = -13.536f)
                // a 1.914 1.914 0 0 0 -3.274 0
                arcToRelative(
                    a = 1.914f,
                    b = 1.914f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -3.274f,
                    dy1 = 0.0f,
                )
            }
            // M12 16 h.01
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 12 16
                moveTo(x = 12.0f, y = 16.0f)
                // h 0.01
                horizontalLineToRelative(dx = 0.01f)
            }
        }.build().also { _alertTriangle = it }
    }

@Suppress("ObjectPropertyName")
private var _alertTriangle: ImageVector? = null
