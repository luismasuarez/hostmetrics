package dev.hostmetrics.app.ui.icons

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

val TablerIcons.Outline.Settings: ImageVector
    get() {
        val current = _settings
        if (current != null) return current

        return ImageVector.Builder(
            name = "HostmetricsTheme.Settings",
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
            // M10.325 4.317 c.426 -1.756 2.924 -1.756 3.35 0 a1.724 1.724 0 0 0 2.573 1.066 c1.543 -.94 3.31 .826 2.37 2.37 a1.724 1.724 0 0 0 1.065 2.572 c1.756 .426 1.756 2.924 0 3.35 a1.724 1.724 0 0 0 -1.066 2.573 c.94 1.543 -.826 3.31 -2.37 2.37 a1.724 1.724 0 0 0 -2.572 1.065 c-.426 1.756 -2.924 1.756 -3.35 0 a1.724 1.724 0 0 0 -2.573 -1.066 c-1.543 .94 -3.31 -.826 -2.37 -2.37 a1.724 1.724 0 0 0 -1.065 -2.572 c-1.756 -.426 -1.756 -2.924 0 -3.35 a1.724 1.724 0 0 0 1.066 -2.573 c-.94 -1.543 .826 -3.31 2.37 -2.37 c1 .608 2.296 .07 2.572 -1.065
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 10.325 4.317
                moveTo(x = 10.325f, y = 4.317f)
                // c 0.426 -1.756 2.924 -1.756 3.35 0
                curveToRelative(
                    dx1 = 0.426f,
                    dy1 = -1.756f,
                    dx2 = 2.924f,
                    dy2 = -1.756f,
                    dx3 = 3.35f,
                    dy3 = 0.0f,
                )
                // a 1.724 1.724 0 0 0 2.573 1.066
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 2.573f,
                    dy1 = 1.066f,
                )
                // c 1.543 -0.94 3.31 0.826 2.37 2.37
                curveToRelative(
                    dx1 = 1.543f,
                    dy1 = -0.94f,
                    dx2 = 3.31f,
                    dy2 = 0.826f,
                    dx3 = 2.37f,
                    dy3 = 2.37f,
                )
                // a 1.724 1.724 0 0 0 1.065 2.572
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 1.065f,
                    dy1 = 2.572f,
                )
                // c 1.756 0.426 1.756 2.924 0 3.35
                curveToRelative(
                    dx1 = 1.756f,
                    dy1 = 0.426f,
                    dx2 = 1.756f,
                    dy2 = 2.924f,
                    dx3 = 0.0f,
                    dy3 = 3.35f,
                )
                // a 1.724 1.724 0 0 0 -1.066 2.573
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -1.066f,
                    dy1 = 2.573f,
                )
                // c 0.94 1.543 -0.826 3.31 -2.37 2.37
                curveToRelative(
                    dx1 = 0.94f,
                    dy1 = 1.543f,
                    dx2 = -0.826f,
                    dy2 = 3.31f,
                    dx3 = -2.37f,
                    dy3 = 2.37f,
                )
                // a 1.724 1.724 0 0 0 -2.572 1.065
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -2.572f,
                    dy1 = 1.065f,
                )
                // c -0.426 1.756 -2.924 1.756 -3.35 0
                curveToRelative(
                    dx1 = -0.426f,
                    dy1 = 1.756f,
                    dx2 = -2.924f,
                    dy2 = 1.756f,
                    dx3 = -3.35f,
                    dy3 = 0.0f,
                )
                // a 1.724 1.724 0 0 0 -2.573 -1.066
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -2.573f,
                    dy1 = -1.066f,
                )
                // c -1.543 0.94 -3.31 -0.826 -2.37 -2.37
                curveToRelative(
                    dx1 = -1.543f,
                    dy1 = 0.94f,
                    dx2 = -3.31f,
                    dy2 = -0.826f,
                    dx3 = -2.37f,
                    dy3 = -2.37f,
                )
                // a 1.724 1.724 0 0 0 -1.065 -2.572
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -1.065f,
                    dy1 = -2.572f,
                )
                // c -1.756 -0.426 -1.756 -2.924 0 -3.35
                curveToRelative(
                    dx1 = -1.756f,
                    dy1 = -0.426f,
                    dx2 = -1.756f,
                    dy2 = -2.924f,
                    dx3 = 0.0f,
                    dy3 = -3.35f,
                )
                // a 1.724 1.724 0 0 0 1.066 -2.573
                arcToRelative(
                    a = 1.724f,
                    b = 1.724f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = 1.066f,
                    dy1 = -2.573f,
                )
                // c -0.94 -1.543 0.826 -3.31 2.37 -2.37
                curveToRelative(
                    dx1 = -0.94f,
                    dy1 = -1.543f,
                    dx2 = 0.826f,
                    dy2 = -3.31f,
                    dx3 = 2.37f,
                    dy3 = -2.37f,
                )
                // c 1 0.608 2.296 0.07 2.572 -1.065
                curveToRelative(
                    dx1 = 1.0f,
                    dy1 = 0.608f,
                    dx2 = 2.296f,
                    dy2 = 0.07f,
                    dx3 = 2.572f,
                    dy3 = -1.065f,
                )
            }
            // M9 12 a3 3 0 1 0 6 0 a3 3 0 0 0 -6 0
            path(
                stroke = SolidColor(Color(0xFF000000)),
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                strokeLineWidth = 2.0f,
            ) {
                // M 9 12
                moveTo(x = 9.0f, y = 12.0f)
                // a 3 3 0 1 0 6 0
                arcToRelative(
                    a = 3.0f,
                    b = 3.0f,
                    theta = 0.0f,
                    isMoreThanHalf = true,
                    isPositiveArc = false,
                    dx1 = 6.0f,
                    dy1 = 0.0f,
                )
                // a 3 3 0 0 0 -6 0
                arcToRelative(
                    a = 3.0f,
                    b = 3.0f,
                    theta = 0.0f,
                    isMoreThanHalf = false,
                    isPositiveArc = false,
                    dx1 = -6.0f,
                    dy1 = 0.0f,
                )
            }
        }.build().also { _settings = it }
    }

@Suppress("ObjectPropertyName")
private var _settings: ImageVector? = null
