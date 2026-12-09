package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.Refresh: ImageVector
    get() {
        val current = _refresh
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.Refresh",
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
            // M20 11 a8.1 8.1 0 0 0 -15.5 -2 m-.5 -4 v4 h4
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 20 11
                moveTo(x = 20.0f, y = 11.0f)
                // a 8.1 8.1 0 0 0 -15.5 -2
                arcToRelative(
                    a = 8.1f,
                    b = 8.1f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -15.5f,
                    dy1 = -2.0f,
                )
                // m -0.5 -4
                moveToRelative(dx = -0.5f, dy = -4.0f)
                // v 4
                verticalLineToRelative(dy = 4.0f)
                // h 4
                horizontalLineToRelative(dx = 4.0f)
            }
            // M4 13 a8.1 8.1 0 0 0 15.5 2 m.5 4 v-4 h-4
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 4 13
                moveTo(x = 4.0f, y = 13.0f)
                // a 8.1 8.1 0 0 0 15.5 2
                arcToRelative(
                    a = 8.1f,
                    b = 8.1f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 15.5f,
                    dy1 = 2.0f,
                )
                // m 0.5 4
                moveToRelative(dx = 0.5f, dy = 4.0f)
                // v -4
                verticalLineToRelative(dy = -4.0f)
                // h -4
                horizontalLineToRelative(dx = -4.0f)
            }
        }.build().also { _refresh = it }
    }

@Suppress("ObjectPropertyName")
private var _refresh: ImageVector? = null
