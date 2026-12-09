package dev.hostmetrics.app.ui.components

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.UiError
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsRadius
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing
import androidx.compose.foundation.Canvas

@Composable
fun ScreenColumn(
    modifier: Modifier = Modifier,
    content: androidx.compose.foundation.lazy.LazyListScope.() -> Unit,
) {
    BoxWithConstraints(modifier = modifier.fillMaxSize()) {
        val horizontal = if (maxWidth >= 600.dp) HostmetricsSpacing.xl else HostmetricsSpacing.md
        androidx.compose.foundation.lazy.LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(
                start = horizontal,
                end = horizontal,
                top = HostmetricsSpacing.gutter,
                bottom = HostmetricsSpacing.xl,
            ),
            verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap),
            content = content,
        )
    }
}

@Composable
fun ObsidianCard(
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    Card(
        modifier = modifier.then(
            if (onClick != null) {
                Modifier.clickable(onClick = onClick)
            } else {
                Modifier
            },
        ),
        shape = RoundedCornerShape(HostmetricsRadius.md),
        colors = CardDefaults.cardColors(
            containerColor = HostmetricsColors.Surface,
            contentColor = HostmetricsColors.OnSurface,
        ),
        border = BorderStroke(1.dp, HostmetricsColors.Border),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
    ) {
        Column(
            modifier = Modifier.padding(HostmetricsSpacing.card),
            content = content,
        )
    }
}

@Composable
fun PageHeader(
    title: String,
    subtitle: String,
    badges: @Composable RowScope.() -> Unit = {},
    actions: @Composable RowScope.() -> Unit = {},
) {
    Column(verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.displayMedium,
                    color = HostmetricsColors.OnSurface,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(HostmetricsSpacing.xs))
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodyMedium,
                    color = HostmetricsColors.TextSubtle,
                )
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                verticalAlignment = Alignment.CenterVertically,
                content = actions,
            )
        }
        Row(
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            verticalAlignment = Alignment.CenterVertically,
            content = badges,
        )
    }
}

@Composable
fun SectionHeader(
    title: String,
    subtitle: String? = null,
    action: (@Composable () -> Unit)? = null,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = MaterialTheme.typography.titleLarge,
                color = HostmetricsColors.OnSurface,
            )
            if (subtitle != null) {
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = HostmetricsColors.TextSubtle,
                )
            }
        }
        action?.invoke()
    }
}

enum class StatusTone {
    Success,
    Warning,
    Error,
    Info,
    Neutral,
}

@Composable
fun StatusBadge(text: String, tone: StatusTone) {
    val (background, foreground) = when (tone) {
        StatusTone.Success -> HostmetricsColors.Success to HostmetricsColors.Neutral
        StatusTone.Warning -> HostmetricsColors.Warning to HostmetricsColors.Neutral
        StatusTone.Error -> HostmetricsColors.Error to HostmetricsColors.Neutral
        StatusTone.Info -> HostmetricsColors.InfoStrong to HostmetricsColors.OnSurface
        StatusTone.Neutral -> HostmetricsColors.SurfaceElevated to HostmetricsColors.TextSubtle
    }
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(HostmetricsRadius.full))
            .background(background)
            .padding(horizontal = 12.dp, vertical = 4.dp),
    ) {
        Text(
            text = text.uppercase(),
            style = MaterialTheme.typography.labelSmall,
            color = foreground,
        )
    }
}

@Composable
fun ReadOnlyBadge() = StatusBadge("Read-only", StatusTone.Neutral)

@Composable
fun LiveBadge(state: HostmetricsUiState) {
    val (text, tone) = when (state.liveMode) {
        dev.hostmetrics.app.ui.LiveMode.SSE -> "SSE live" to StatusTone.Success
        dev.hostmetrics.app.ui.LiveMode.POLLING -> "Live · 2 s" to StatusTone.Info
        dev.hostmetrics.app.ui.LiveMode.OFFLINE -> "Sin conexión" to StatusTone.Error
    }
    StatusBadge(text, tone)
}

@Composable
fun ProgressTrack(
    progress: Float,
    color: Color,
    modifier: Modifier = Modifier,
    height: androidx.compose.ui.unit.Dp = 6.dp,
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(RoundedCornerShape(HostmetricsRadius.full))
            .background(HostmetricsColors.Border),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth(progress.coerceIn(0f, 1f))
                .height(height)
                .clip(RoundedCornerShape(HostmetricsRadius.full))
                .background(color),
        )
    }
}

data class MetricCardData(
    val title: String,
    val value: String,
    val subtitle: String,
    val icon: ImageVector,
    val accent: Color = HostmetricsColors.Primary,
    val progress: Float? = null,
    val onClick: (() -> Unit)? = null,
)

@Composable
fun MetricGrid(items: List<MetricCardData>) {
    if (items.isEmpty()) return
    BoxWithConstraints {
        val columns = when {
            maxWidth >= 900.dp -> 3
            maxWidth >= 600.dp -> 2
            else -> 1
        }
        Column(verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
            items.chunked(columns).forEach { rowItems ->
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
                    rowItems.forEach { item ->
                        MetricCard(item, Modifier.weight(1f))
                    }
                    repeat(columns - rowItems.size) {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
        }
    }
}

@Composable
fun MetricCard(data: MetricCardData, modifier: Modifier = Modifier) {
    ObsidianCard(modifier = modifier, onClick = data.onClick) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(RoundedCornerShape(HostmetricsRadius.sm))
                    .background(data.accent.copy(alpha = 0.15f)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = data.icon,
                    contentDescription = null,
                    tint = data.accent,
                    modifier = Modifier.size(18.dp),
                )
            }
            Text(
                text = data.title,
                style = MaterialTheme.typography.labelLarge,
                color = HostmetricsColors.TextSubtle,
                modifier = Modifier.weight(1f),
            )
            Icon(
                imageVector = TablerIcons.Outline.ChevronRight,
                contentDescription = null,
                tint = HostmetricsColors.TextMuted,
                modifier = Modifier.size(18.dp),
            )
        }
        Spacer(Modifier.height(HostmetricsSpacing.md))
        Text(
            text = data.value,
            style = MaterialTheme.typography.displayMedium,
            color = HostmetricsColors.OnSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(HostmetricsSpacing.xs))
        Text(
            text = data.subtitle,
            style = MaterialTheme.typography.bodySmall,
            color = HostmetricsColors.TextSubtle,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
        if (data.progress != null) {
            Spacer(Modifier.height(HostmetricsSpacing.md))
            ProgressTrack(progress = data.progress, color = data.accent)
        }
    }
}

@Composable
fun KeyValueRow(
    label: String,
    value: String,
    valueColor: Color = HostmetricsColors.OnSurface,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
        verticalAlignment = Alignment.Top,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodySmall,
            color = HostmetricsColors.TextSubtle,
            modifier = Modifier.weight(0.45f),
        )
        Text(
            text = value,
            style = MaterialTheme.typography.bodySmall,
            color = valueColor,
            modifier = Modifier.weight(0.55f),
        )
    }
}

@Composable
fun DividerLine() {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(1.dp)
            .background(HostmetricsColors.Border),
    )
}

@Composable
fun DonutGauge(
    percent: Float,
    value: String,
    label: String,
    color: Color = HostmetricsColors.Primary,
    size: androidx.compose.ui.unit.Dp = 148.dp,
) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.size(size)) {
        Canvas(modifier = Modifier.size(size)) {
            val stroke = 12.dp.toPx()
            drawArc(
                color = HostmetricsColors.Border,
                startAngle = -90f,
                sweepAngle = 360f,
                useCenter = false,
                style = Stroke(width = stroke, cap = StrokeCap.Round),
            )
            drawArc(
                color = color,
                startAngle = -90f,
                sweepAngle = 360f * percent.coerceIn(0f, 100f) / 100f,
                useCenter = false,
                style = Stroke(width = stroke, cap = StrokeCap.Round),
            )
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = value,
                style = MaterialTheme.typography.headlineLarge,
                color = HostmetricsColors.OnSurface,
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelLarge,
                color = HostmetricsColors.TextSubtle,
            )
        }
    }
}

@Composable
fun AreaChart(
    values: List<Float>,
    color: Color,
    modifier: Modifier = Modifier,
    maxValue: Float = 100f,
) {
    Canvas(modifier = modifier.fillMaxWidth().height(84.dp)) {
        val height = size.height
        val width = size.width
        if (width <= 0f || height <= 0f) return@Canvas
        val gridColor = HostmetricsColors.TextMuted.copy(alpha = 0.18f)
        for (index in 1..3) {
            val y = height * index / 4f
            drawLine(color = gridColor, start = androidx.compose.ui.geometry.Offset(0f, y), end = androidx.compose.ui.geometry.Offset(width, y), strokeWidth = 1f)
        }
        if (values.size < 2) {
            drawLine(
                color = color.copy(alpha = 0.5f),
                start = androidx.compose.ui.geometry.Offset(0f, height),
                end = androidx.compose.ui.geometry.Offset(width, height),
                strokeWidth = 2.dp.toPx(),
            )
            return@Canvas
        }
        val safeMax = maxValue.coerceAtLeast(1f)
        val step = width / (values.size - 1)
        val line = Path()
        values.forEachIndexed { index, raw ->
            val x = index * step
            val y = height - (raw.coerceIn(0f, safeMax) / safeMax) * height
            if (index == 0) line.moveTo(x, y) else line.lineTo(x, y)
        }
        val fill = Path().apply {
            addPath(line)
            lineTo(width, height)
            lineTo(0f, height)
            close()
        }
        drawPath(
            path = fill,
            brush = Brush.verticalGradient(
                colors = listOf(color.copy(alpha = 0.30f), Color.Transparent),
            ),
        )
        drawPath(
            path = line,
            color = color,
            style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round),
        )
    }
}

@Composable
fun EmptyState(
    title: String,
    message: String,
    action: (@Composable () -> Unit)? = null,
) {
    ObsidianCard(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(vertical = HostmetricsSpacing.lg),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
        ) {
            Icon(
                imageVector = TablerIcons.Outline.InfoCircle,
                contentDescription = null,
                tint = HostmetricsColors.TextMuted,
                modifier = Modifier.size(28.dp),
            )
            Text(
                text = title,
                style = MaterialTheme.typography.titleMedium,
                color = HostmetricsColors.OnSurface,
            )
            Text(
                text = message,
                style = MaterialTheme.typography.bodySmall,
                color = HostmetricsColors.TextSubtle,
            )
            action?.invoke()
        }
    }
}

@Composable
fun ErrorBanner(
    error: UiError,
    onRetry: (() -> Unit)? = null,
    onDismiss: (() -> Unit)? = null,
) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(HostmetricsRadius.md),
        colors = CardDefaults.cardColors(containerColor = HostmetricsColors.Surface),
        border = BorderStroke(1.dp, HostmetricsColors.Error.copy(alpha = 0.6f)),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
    ) {
        Row(
            modifier = Modifier.padding(HostmetricsSpacing.md),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            verticalAlignment = Alignment.Top,
        ) {
            Icon(
                imageVector = TablerIcons.Outline.AlertTriangle,
                contentDescription = null,
                tint = HostmetricsColors.Error,
                modifier = Modifier.size(20.dp),
            )
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = error.title,
                    style = MaterialTheme.typography.titleMedium,
                    color = HostmetricsColors.OnSurface,
                )
                if (!error.detail.isNullOrBlank()) {
                    Text(
                        text = error.detail,
                        style = MaterialTheme.typography.bodySmall,
                        color = HostmetricsColors.TextSubtle,
                    )
                }
                if (!error.requestId.isNullOrBlank()) {
                    Text(
                        text = "request_id: ${error.requestId}",
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextMuted,
                    )
                }
                if (onRetry != null || onDismiss != null) {
                    Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                        if (onRetry != null) {
                            TextButton(onClick = onRetry) {
                                Text("Reintentar")
                            }
                        }
                        if (onDismiss != null) {
                            TextButton(onClick = onDismiss) {
                                Text("Descartar")
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun NoticeBanner(text: String, onDismiss: () -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(HostmetricsRadius.md),
        colors = CardDefaults.cardColors(containerColor = HostmetricsColors.Surface),
        border = BorderStroke(1.dp, HostmetricsColors.Success.copy(alpha = 0.55f)),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
    ) {
        Row(
            modifier = Modifier.padding(HostmetricsSpacing.md),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
        ) {
            Box(
                modifier = Modifier
                    .size(8.dp)
                    .clip(RoundedCornerShape(HostmetricsRadius.full))
                    .background(HostmetricsColors.Success),
            )
            Text(
                text = text,
                style = MaterialTheme.typography.bodySmall,
                color = HostmetricsColors.OnSurface,
                modifier = Modifier.weight(1f),
            )
            TextButton(onClick = onDismiss) {
                Text("Cerrar")
            }
        }
    }
}

@Composable
fun InfoNote(text: String) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
        verticalAlignment = Alignment.Top,
    ) {
        Icon(
            imageVector = TablerIcons.Outline.InfoCircle,
            contentDescription = null,
            tint = HostmetricsColors.Info,
            modifier = Modifier.size(16.dp),
        )
        Text(
            text = text,
            style = MaterialTheme.typography.bodySmall,
            color = HostmetricsColors.TextSubtle,
        )
    }
}

@Composable
fun StatusText(status: String): StatusTone = when (status.lowercase()) {
    "ok", "running", "active", "full", "charging" -> StatusTone.Success
    "degraded", "warning", "discharging", "not_charging" -> StatusTone.Warning
    "disabled", "error", "zombie", "dead" -> StatusTone.Error
    "starting", "sleeping", "idle", "unknown" -> StatusTone.Neutral
    else -> StatusTone.Info
}

@Composable
fun ClickableLink(text: String, onClick: () -> Unit) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelLarge,
        color = HostmetricsColors.Primary,
        modifier = Modifier
            .clip(RoundedCornerShape(HostmetricsRadius.sm))
            .clickable(onClick = onClick)
            .padding(horizontal = 4.dp, vertical = 4.dp),
    )
}
