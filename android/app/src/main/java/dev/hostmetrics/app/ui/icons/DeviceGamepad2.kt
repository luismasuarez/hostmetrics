package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.DeviceGamepad2: ImageVector
    get() {
        val current = _deviceGamepad2
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.DeviceGamepad2",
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
            // M12 5 h3.5 a5 5 0 0 1 0 10 h-5.5 l-4.015 4.227 a2.3 2.3 0 0 1 -3.923 -2.035 l1.634 -8.173 a5 5 0 0 1 4.904 -4.019 h3.4
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 12 5
                moveTo(x = 12.0f, y = 5.0f)
                // h 3.5
                horizontalLineToRelative(dx = 3.5f)
                // a 5 5 0 0 1 0 10
                arcToRelative(
                    a = 5.0f,
                    b = 5.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 0.0f,
                    dy1 = 10.0f,
                )
                // h -5.5
                horizontalLineToRelative(dx = -5.5f)
                // l -4.015 4.227
                lineToRelative(dx = -4.015f, dy = 4.227f)
                // a 2.3 2.3 0 0 1 -3.923 -2.035
                arcToRelative(
                    a = 2.3f,
                    b = 2.3f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -3.923f,
                    dy1 = -2.035f,
                )
                // l 1.634 -8.173
                lineToRelative(dx = 1.634f, dy = -8.173f)
                // a 5 5 0 0 1 4.904 -4.019
                arcToRelative(
                    a = 5.0f,
                    b = 5.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 4.904f,
                    dy1 = -4.019f,
                )
                // h 3.4
                horizontalLineToRelative(dx = 3.4f)
            }
            // M14 15 l4.07 4.284 a2.3 2.3 0 0 0 3.925 -2.023 l-1.6 -8.232
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 14 15
                moveTo(x = 14.0f, y = 15.0f)
                // l 4.07 4.284
                lineToRelative(dx = 4.07f, dy = 4.284f)
                // a 2.3 2.3 0 0 0 3.925 -2.023
                arcToRelative(
                    a = 2.3f,
                    b = 2.3f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 3.925f,
                    dy1 = -2.023f,
                )
                // l -1.6 -8.232
                lineToRelative(dx = -1.6f, dy = -8.232f)
            }
            // M8 9 v2
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 8 9
                moveTo(x = 8.0f, y = 9.0f)
                // v 2
                verticalLineToRelative(dy = 2.0f)
            }
            // M7 10 h2
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 7 10
                moveTo(x = 7.0f, y = 10.0f)
                // h 2
                horizontalLineToRelative(dx = 2.0f)
            }
            // M14 10 h2
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 14 10
                moveTo(x = 14.0f, y = 10.0f)
                // h 2
                horizontalLineToRelative(dx = 2.0f)
            }
        }.build().also { _deviceGamepad2 = it }
    }

@Suppress("ObjectPropertyName")
private var _deviceGamepad2: ImageVector? = null
