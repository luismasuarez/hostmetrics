package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.Key: ImageVector
    get() {
        val current = _key
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.Key",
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
            // M16.555 3.843 l3.602 3.602 a2.877 2.877 0 0 1 0 4.069 l-2.643 2.643 a2.877 2.877 0 0 1 -4.069 0 l-.301 -.301 l-6.558 6.558 a2 2 0 0 1 -1.239 .578 l-.175 .008 h-1.172 a1 1 0 0 1 -.993 -.883 l-.007 -.117 v-1.172 a2 2 0 0 1 .467 -1.284 l.119 -.13 l.414 -.414 h2 v-2 h2 v-2 l2.144 -2.144 l-.301 -.301 a2.877 2.877 0 0 1 0 -4.069 l2.643 -2.643 a2.877 2.877 0 0 1 4.069 0
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 16.555 3.843
                moveTo(x = 16.555f, y = 3.843f)
                // l 3.602 3.602
                lineToRelative(dx = 3.602f, dy = 3.602f)
                // a 2.877 2.877 0 0 1 0 4.069
                arcToRelative(
                    a = 2.877f,
                    b = 2.877f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 0.0f,
                    dy1 = 4.069f,
                )
                // l -2.643 2.643
                lineToRelative(dx = -2.643f, dy = 2.643f)
                // a 2.877 2.877 0 0 1 -4.069 0
                arcToRelative(
                    a = 2.877f,
                    b = 2.877f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -4.069f,
                    dy1 = 0.0f,
                )
                // l -0.301 -0.301
                lineToRelative(dx = -0.301f, dy = -0.301f)
                // l -6.558 6.558
                lineToRelative(dx = -6.558f, dy = 6.558f)
                // a 2 2 0 0 1 -1.239 0.578
                arcToRelative(
                    a = 2.0f,
                    b = 2.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -1.239f,
                    dy1 = 0.578f,
                )
                // l -0.175 0.008
                lineToRelative(dx = -0.175f, dy = 0.008f)
                // h -1.172
                horizontalLineToRelative(dx = -1.172f)
                // a 1 1 0 0 1 -0.993 -0.883
                arcToRelative(
                    a = 1.0f,
                    b = 1.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -0.993f,
                    dy1 = -0.883f,
                )
                // l -0.007 -0.117
                lineToRelative(dx = -0.007f, dy = -0.117f)
                // v -1.172
                verticalLineToRelative(dy = -1.172f)
                // a 2 2 0 0 1 0.467 -1.284
                arcToRelative(
                    a = 2.0f,
                    b = 2.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 0.467f,
                    dy1 = -1.284f,
                )
                // l 0.119 -0.13
                lineToRelative(dx = 0.119f, dy = -0.13f)
                // l 0.414 -0.414
                lineToRelative(dx = 0.414f, dy = -0.414f)
                // h 2
                horizontalLineToRelative(dx = 2.0f)
                // v -2
                verticalLineToRelative(dy = -2.0f)
                // h 2
                horizontalLineToRelative(dx = 2.0f)
                // v -2
                verticalLineToRelative(dy = -2.0f)
                // l 2.144 -2.144
                lineToRelative(dx = 2.144f, dy = -2.144f)
                // l -0.301 -0.301
                lineToRelative(dx = -0.301f, dy = -0.301f)
                // a 2.877 2.877 0 0 1 0 -4.069
                arcToRelative(
                    a = 2.877f,
                    b = 2.877f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 0.0f,
                    dy1 = -4.069f,
                )
                // l 2.643 -2.643
                lineToRelative(dx = 2.643f, dy = -2.643f)
                // a 2.877 2.877 0 0 1 4.069 0
                arcToRelative(
                    a = 2.877f,
                    b = 2.877f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = 4.069f,
                    dy1 = 0.0f,
                )
            }
            // M15 9 h.01
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 15 9
                moveTo(x = 15.0f, y = 9.0f)
                // h 0.01
                horizontalLineToRelative(dx = 0.01f)
            }
        }.build().also { _key = it }
    }

@Suppress("ObjectPropertyName")
private var _key: ImageVector? = null
