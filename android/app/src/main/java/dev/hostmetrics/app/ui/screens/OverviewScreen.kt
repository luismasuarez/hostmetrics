package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.ResourceTab
import dev.hostmetrics.app.ui.Screen
import dev.hostmetrics.app.ui.components.AreaChart
import dev.hostmetrics.app.ui.components.ErrorBanner
import dev.hostmetrics.app.ui.components.LiveBadge
import dev.hostmetrics.app.ui.components.MetricCardData
import dev.hostmetrics.app.ui.components.MetricGrid
import dev.hostmetrics.app.ui.components.NoticeBanner
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.PageHeader
import dev.hostmetrics.app.ui.components.ReadOnlyBadge
import dev.hostmetrics.app.ui.components.ScreenColumn
import dev.hostmetrics.app.ui.components.SectionHeader
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusText
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun OverviewScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val snapshot = state.snapshot
    val host = snapshot?.host ?: state.info?.host
    val cpu = snapshot?.cpu
    val memory = snapshot?.memory
    val gpu = snapshot?.gpus?.firstOrNull()
    val battery = snapshot?.batteries?.firstOrNull()
    val disks = snapshot?.disks.orEmpty()
    val networks = snapshot?.networks.orEmpty()
    val primaryNetwork = networks.firstOrNull { it.state == "up" } ?: networks.firstOrNull()
    val diskTotal = disks.sumOf { it.totalBytes }
    val diskUsed = disks.sumOf { it.usedBytes }
    val memoryPercent = memory?.let {
        if (it.totalBytes > 0) it.usedBytes.toDouble() / it.totalBytes * 100.0 else 0.0
    }
    val processCount = snapshot?.processes?.total ?: 0
    val appCount = snapshot?.apps?.size ?: 0

    ScreenColumn {
        item {
            PageHeader(
                title = host?.hostname?.ifBlank { "Host sin nombre" } ?: "Hostmetrics",
                subtitle = listOfNotNull(
                    host?.osName?.takeIf { it.isNotBlank() },
                    host?.osVersion?.takeIf { it.isNotBlank() },
                    host?.kernelVersion?.takeIf { it.isNotBlank() }?.let { "Kernel $it" },
                    host?.uptimeSecs?.let { "Uptime ${Format.uptime(it)}" },
                ).joinToString(" · ").ifBlank { "Esperando el primer snapshot" },
                badges = {
                    ReadOnlyBadge()
                    LiveBadge(state)
                    if (snapshot != null) {
                        StatusBadge("Snapshot #${snapshot.snapshotId}", StatusTone.Neutral)
                    }
                },
                actions = {
                    IconButton(onClick = viewModel::refresh) {
                        Icon(
                            imageVector = TablerIcons.Outline.Refresh,
                            contentDescription = "Actualizar métricas",
                            tint = HostmetricsColors.TextSubtle,
                        )
                    }
                },
            )
        }
        item {
            MetricGrid(
                listOf(
                    MetricCardData(
                        title = "Procesador",
                        value = Format.percent(cpu?.overallUsagePercent),
                        subtitle = listOfNotNull(
                            cpu?.perCore?.size?.let { "$it hilos" },
                            cpu?.frequencyMhz?.let { "$it MHz" },
                            cpu?.loadAverage?.one?.let { "Load ${String.format(java.util.Locale.US, "%.2f", it)}" },
                        ).joinToString(" · ").ifBlank { "Sin datos de CPU" },
                        icon = TablerIcons.Outline.Gauge,
                        accent = HostmetricsColors.Primary,
                        progress = cpu?.overallUsagePercent?.let { (it / 100.0).toFloat() },
                        onClick = { viewModel.openResources(ResourceTab.CPU) },
                    ),
                    MetricCardData(
                        title = "Memoria",
                        value = Format.percent(memoryPercent),
                        subtitle = memory?.let {
                            "${Format.bytes(it.usedBytes)} / ${Format.bytes(it.totalBytes)}"
                        } ?: "Sin datos de memoria",
                        icon = TablerIcons.Outline.Cpu,
                        accent = HostmetricsColors.Info,
                        progress = memoryPercent?.let { (it / 100.0).toFloat() },
                        onClick = { viewModel.openResources(ResourceTab.MEMORY) },
                    ),
                    MetricCardData(
                        title = "GPU",
                        value = gpu?.usagePercent?.let(Format::percent) ?: "—",
                        subtitle = gpu?.let {
                            listOfNotNull(
                                it.model ?: it.vendor,
                                it.memoryUsedBytes?.let { used ->
                                    it.memoryTotalBytes?.let { total ->
                                        "${Format.bytes(used)} / ${Format.bytes(total)}"
                                    }
                                },
                            ).joinToString(" · ").ifBlank { it.id }
                        } ?: "Sin GPU detectada",
                        icon = TablerIcons.Outline.DeviceGamepad2,
                        accent = HostmetricsColors.Secondary,
                        progress = gpu?.usagePercent?.let { (it / 100.0).toFloat() },
                        onClick = { viewModel.openResources(ResourceTab.GPU) },
                    ),
                    MetricCardData(
                        title = "Batería",
                        value = battery?.percentage?.let(Format::percent) ?: "—",
                        subtitle = battery?.let {
                            listOfNotNull(it.id, it.state, it.powerWatts?.let(Format::watts))
                                .joinToString(" · ")
                        } ?: "Sin batería detectada",
                        icon = TablerIcons.Outline.Battery4,
                        accent = HostmetricsColors.Success,
                        progress = battery?.percentage?.let { (it / 100.0).toFloat() },
                        onClick = { viewModel.openResources(ResourceTab.BATTERY) },
                    ),
                    MetricCardData(
                        title = "Discos",
                        value = Format.bytes(diskUsed),
                        subtitle = if (disks.isEmpty()) {
                            "Sin discos detectados"
                        } else {
                            "${disks.size} montajes · ${Format.bytes(diskTotal)} total"
                        },
                        icon = TablerIcons.Outline.Database,
                        accent = HostmetricsColors.Warning,
                        progress = if (diskTotal > 0) diskUsed.toFloat() / diskTotal else null,
                        onClick = { viewModel.openResources(ResourceTab.DISKS) },
                    ),
                    MetricCardData(
                        title = "Red",
                        value = primaryNetwork?.let { Format.rate(it.receivedBytesPerSec) } ?: "—",
                        subtitle = primaryNetwork?.let {
                            "${it.name} · TX ${Format.rate(it.transmittedBytesPerSec)}"
                        } ?: "Sin interfaces detectadas",
                        icon = TablerIcons.Outline.TopologyStar3,
                        accent = HostmetricsColors.Tertiary,
                        onClick = { viewModel.openResources(ResourceTab.NETWORK) },
                    ),
                ),
            )
        }
        item {
            BoxWithConstraints {
                if (maxWidth >= 760.dp) {
                    Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
                        ActivityCard(
                            title = "CPU",
                            values = state.cpuHistory,
                            color = HostmetricsColors.Primary,
                            current = Format.percent(cpu?.overallUsagePercent),
                            modifier = Modifier.weight(1f),
                        )
                        ActivityCard(
                            title = "Memoria",
                            values = state.memoryHistory,
                            color = HostmetricsColors.Info,
                            current = Format.percent(memoryPercent),
                            modifier = Modifier.weight(1f),
                        )
                    }
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
                        ActivityCard(
                            title = "CPU",
                            values = state.cpuHistory,
                            color = HostmetricsColors.Primary,
                            current = Format.percent(cpu?.overallUsagePercent),
                        )
                        ActivityCard(
                            title = "Memoria",
                            values = state.memoryHistory,
                            color = HostmetricsColors.Info,
                            current = Format.percent(memoryPercent),
                        )
                    }
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader(
                    title = "Colectores",
                    subtitle = "${state.info?.collectors?.size ?: 0} registrados · ${processCount} procesos · ${appCount} apps",
                )
                Spacer(Modifier.height(HostmetricsSpacing.md))
                if (state.info?.collectors.isNullOrEmpty()) {
                    Text(
                        text = "Esperando información del agente.",
                        style = MaterialTheme.typography.bodySmall,
                        color = HostmetricsColors.TextSubtle,
                    )
                } else {
                    state.info.collectors.take(10).forEach { collector ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = collector.id,
                                style = MaterialTheme.typography.bodySmall,
                                color = HostmetricsColors.OnSurface,
                                modifier = Modifier.weight(1f),
                            )
                            Text(
                                text = "${collector.intervalMs / 1000}s",
                                style = MaterialTheme.typography.labelMedium,
                                color = HostmetricsColors.TextMuted,
                            )
                            StatusBadge(
                                text = collector.status,
                                tone = StatusText(collector.status),
                            )
                        }
                        Spacer(Modifier.height(HostmetricsSpacing.sm))
                    }
                }
            }
        }
        item {
            SectionHeader(title = "Accesos rápidos")
            Spacer(Modifier.height(HostmetricsSpacing.sm))
            Column(verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                    QuickButton("Recursos", TablerIcons.Outline.Database, Modifier.weight(1f)) {
                        viewModel.openResources(ResourceTab.CPU)
                    }
                    QuickButton("Apps", TablerIcons.Outline.Apps, Modifier.weight(1f)) {
                        viewModel.navigate(Screen.Apps)
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                    QuickButton("Sensores", TablerIcons.Outline.Temperature, Modifier.weight(1f)) {
                        viewModel.navigate(Screen.Sensors)
                    }
                    QuickButton("Host", TablerIcons.Outline.Server, Modifier.weight(1f)) {
                        viewModel.navigate(Screen.Host)
                    }
                }
            }
        }
    }
}

@Composable
private fun ActivityCard(
    title: String,
    values: List<Float>,
    color: Color,
    current: String,
    modifier: Modifier = Modifier,
) {
    ObsidianCard(modifier = modifier) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column {
                Text(
                    text = title,
                    style = MaterialTheme.typography.labelLarge,
                    color = HostmetricsColors.TextSubtle,
                )
                Text(
                    text = current,
                    style = MaterialTheme.typography.headlineMedium,
                    color = HostmetricsColors.OnSurface,
                )
            }
            BoxWithConstraints {
                Icon(
                    imageVector = if (title == "CPU") TablerIcons.Outline.Gauge else TablerIcons.Outline.Cpu,
                    contentDescription = null,
                    tint = color,
                    modifier = Modifier.size(20.dp),
                )
            }
        }
        Spacer(Modifier.height(HostmetricsSpacing.md))
        AreaChart(values = values, color = color)
        Text(
            text = if (values.isEmpty()) "Sin histórico todavía" else "Últimos ${values.size} samples",
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextMuted,
        )
    }
}

@Composable
private fun QuickButton(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    OutlinedButton(onClick = onClick, modifier = modifier) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            modifier = Modifier.size(16.dp),
        )
        Spacer(Modifier.size(8.dp))
        Text(label)
    }
}
