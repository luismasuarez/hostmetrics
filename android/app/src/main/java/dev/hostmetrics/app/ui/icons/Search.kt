package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.Search: ImageVector
    get() {
        val current = _search
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.Search",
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
            // M3 10 a7 7 0 1 0 14 0 a7 7 0 1 0 -14 0
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 3 10
                moveTo(x = 3.0f, y = 10.0f)
                // a 7 7 0 1 0 14 0
                arcToRelative(
                    a = 7.0f,
                    b = 7.0f,
                    theta = 0.0f,
                    isMoreThanHalf = true,
                    isPositiveArc = false,
                    dx1 = 14.0f,
                    dy1 = 0.0f,
                )
                // a 7 7 0 1 0 -14 0
                arcToRelative(
                    a = 7.0f,
                    b = 7.0f,
                    theta = 0.0f,
                    isMoreThanHalf = true,
                    isPositiveArc = false,
                    dx1 = -14.0f,
                    dy1 = 0.0f,
                )
            }
            // M21 21 l-6 -6
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 21 21
                moveTo(x = 21.0f, y = 21.0f)
                // l -6 -6
                lineToRelative(dx = -6.0f, dy = -6.0f)
            }
        }.build().also { _search = it }
    }

@Suppress("ObjectPropertyName")
private var _search: ImageVector? = null
