package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.ShieldCheck: ImageVector
    get() {
        val current = _shieldCheck
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.ShieldCheck",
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
            // M11.46 20.846 a12 12 0 0 1 -7.96 -14.846 a12 12 0 0 0 8.5 -3 a12 12 0 0 0 8.5 3 a12 12 0 0 1 -.09 7.06
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 11.46 20.846
                moveTo(x = 11.46f, y = 20.846f)
                // a 12 12 0 0 1 -7.96 -14.846
                arcToRelative(
                    a = 12.0f,
                    b = 12.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -7.96f,
                    dy1 = -14.846f,
                )
                // a 12 12 0 0 0 8.5 -3
                arcToRelative(
                    a = 12.0f,
                    b = 12.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 8.5f,
                    dy1 = -3.0f,
                )
                // a 12 12 0 0 0 8.5 3
                arcToRelative(
                    a = 12.0f,
                    b = 12.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 8.5f,
                    dy1 = 3.0f,
                )
                // a 12 12 0 0 1 -0.09 7.06
                arcToRelative(
                    a = 12.0f,
                    b = 12.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = true,
                    dx1 = -0.09f,
                    dy1 = 7.06f,
                )
            }
            // M15 19 l2 2 l4 -4
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 15 19
                moveTo(x = 15.0f, y = 19.0f)
                // l 2 2
                lineToRelative(dx = 2.0f, dy = 2.0f)
                // l 4 -4
                lineToRelative(dx = 4.0f, dy = -4.0f)
            }
        }.build().also { _shieldCheck = it }
    }

@Suppress("ObjectPropertyName")
private var _shieldCheck: ImageVector? = null
