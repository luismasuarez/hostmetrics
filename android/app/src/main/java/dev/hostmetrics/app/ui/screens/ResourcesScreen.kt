package dev.hostmetrics.app.ui.screens

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.ResourceTab
import dev.hostmetrics.app.ui.Screen
import dev.hostmetrics.app.ui.components.DonutGauge
import dev.hostmetrics.app.ui.components.EmptyState
import dev.hostmetrics.app.ui.components.KeyValueRow
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.PageHeader
import dev.hostmetrics.app.ui.components.ProgressTrack
import dev.hostmetrics.app.ui.components.ReadOnlyBadge
import dev.hostmetrics.app.ui.components.ScreenColumn
import dev.hostmetrics.app.ui.components.SectionHeader
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusText
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun ResourcesScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val snapshot = state.snapshot
    ScreenColumn {
        item {
            PageHeader(
                title = "Recursos",
                subtitle = "${snapshot?.host?.hostname ?: "Host"} · telemetría en vivo",
                badges = { ReadOnlyBadge() },
            )
        }
        item {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            ) {
                ResourceTab.entries.forEach { tab ->
                    FilterChip(
                        selected = state.resourceTab == tab,
                        onClick = { viewModel.selectResourceTab(tab) },
                        label = { Text(tab.label) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = HostmetricsColors.Primary.copy(alpha = 0.2f),
                            selectedLabelColor = HostmetricsColors.OnSurface,
                            containerColor = HostmetricsColors.SurfaceElevated,
                            labelColor = HostmetricsColors.TextSubtle,
                        ),
                    )
                }
            }
        }
        when (state.resourceTab) {
            ResourceTab.CPU -> cpuSection(state)
            ResourceTab.MEMORY -> memorySection(state)
            ResourceTab.GPU -> gpuSection(state)
            ResourceTab.DISKS -> diskSection(state, viewModel)
            ResourceTab.NETWORK -> networkSection(state, viewModel)
            ResourceTab.BATTERY -> batterySection(state)
            ResourceTab.SENSORS -> sensorSection(state, viewModel)
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.cpuSection(state: HostmetricsUiState) {
    val cpu = state.snapshot?.cpu
    item {
        ObsidianCard {
            Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.lg)) {
                DonutGauge(
                    percent = Format.percentValue(cpu?.overallUsagePercent),
                    value = Format.percent(cpu?.overallUsagePercent),
                    label = "CPU",
                    color = HostmetricsColors.Primary,
                )
                Column(modifier = Modifier.weight(1f)) {
                    KeyValueRow("Frecuencia", cpu?.frequencyMhz?.let { "$it MHz" } ?: "—")
                    KeyValueRow("Núcleos", cpu?.perCore?.size?.toString() ?: "—")
                    KeyValueRow(
                        "Load 1/5/15",
                        cpu?.loadAverage?.let {
                            String.format(java.util.Locale.US, "%.2f / %.2f / %.2f", it.one, it.five, it.fifteen)
                        } ?: "—",
                    )
                }
            }
        }
    }
    item {
        ObsidianCard {
            val cores = cpu?.perCore.orEmpty()
            SectionHeader("Uso por núcleo", "${cores.size} lógicos")
            Spacer(Modifier.height(HostmetricsSpacing.md))
            if (cores.isEmpty()) {
                Text("Sin datos por núcleo.", color = HostmetricsColors.TextSubtle)
            } else {
                cores.forEach { core ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    ) {
                        Text(
                            text = "CPU ${core.id + 1}",
                            style = MaterialTheme.typography.labelMedium,
                            color = HostmetricsColors.TextSubtle,
                            modifier = Modifier.size(width = 64.dp, height = 20.dp),
                        )
                        ProgressTrack(
                            progress = Format.percentValue(core.usagePercent) / 100f,
                            color = HostmetricsColors.Primary,
                            modifier = Modifier.weight(1f),
                        )
                        Text(
                            text = Format.percent(core.usagePercent),
                            style = MaterialTheme.typography.labelMedium,
                            color = HostmetricsColors.OnSurface,
                            modifier = Modifier.size(width = 48.dp, height = 20.dp),
                        )
                    }
                    Spacer(Modifier.height(HostmetricsSpacing.xs))
                }
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.memorySection(state: HostmetricsUiState) {
    val memory = state.snapshot?.memory
    val usedPercent = memory?.let {
        if (it.totalBytes > 0) it.usedBytes.toDouble() / it.totalBytes * 100.0 else 0.0
    }
    item {
        ObsidianCard {
            Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.lg)) {
                DonutGauge(
                    percent = usedPercent?.toFloat() ?: 0f,
                    value = Format.percent(usedPercent),
                    label = "RAM",
                    color = HostmetricsColors.Info,
                )
                Column(modifier = Modifier.weight(1f)) {
                    KeyValueRow("Usada", memory?.let { Format.bytes(it.usedBytes) } ?: "—")
                    KeyValueRow("Total", memory?.let { Format.bytes(it.totalBytes) } ?: "—")
                    KeyValueRow("Disponible", memory?.let { Format.bytes(it.availableBytes) } ?: "—")
                }
            }
        }
    }
    item {
        ObsidianCard {
            SectionHeader("Detalle de memoria")
            Spacer(Modifier.height(HostmetricsSpacing.md))
            KeyValueRow("Libre", memory?.let { Format.bytes(it.freeBytes) } ?: "—")
            KeyValueRow("Caché", memory?.cachedBytes?.let(Format::bytes) ?: "—")
            KeyValueRow("Buffers", memory?.buffersBytes?.let(Format::bytes) ?: "—")
            KeyValueRow("Swap total", memory?.let { Format.bytes(it.swapTotalBytes) } ?: "—")
            KeyValueRow("Swap usada", memory?.let { Format.bytes(it.swapUsedBytes) } ?: "—")
            val swapPercent = memory?.let {
                if (it.swapTotalBytes > 0) it.swapUsedBytes.toFloat() / it.swapTotalBytes else null
            }
            if (swapPercent != null) {
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                ProgressTrack(progress = swapPercent, color = HostmetricsColors.Warning)
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.gpuSection(state: HostmetricsUiState) {
    val gpus = state.snapshot?.gpus.orEmpty()
    if (gpus.isEmpty()) {
        item {
            EmptyState(
                title = "Sin GPU detectada",
                message = "El agente no encontró una GPU compatible con sysinfo. La capacidad sigue anunciada en /api/v1/info.",
            )
        }
    } else {
        gpus.forEach { gpu ->
            item {
                ObsidianCard {
                    SectionHeader(gpu.model ?: gpu.vendor ?: gpu.id, gpu.pciId)
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.lg)) {
                        DonutGauge(
                            percent = gpu.usagePercent?.toFloat() ?: 0f,
                            value = gpu.usagePercent?.let(Format::percent) ?: "—",
                            label = "GPU",
                            color = HostmetricsColors.Secondary,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            KeyValueRow("VRAM usada", gpu.memoryUsedBytes?.let(Format::bytes) ?: "—")
                            KeyValueRow("VRAM total", gpu.memoryTotalBytes?.let(Format::bytes) ?: "—")
                            KeyValueRow("Temperatura", Format.temperature(gpu.temperatureCelsius))
                            KeyValueRow("Potencia", Format.watts(gpu.powerWatts))
                        }
                    }
                }
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.diskSection(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val disks = state.snapshot?.disks.orEmpty()
    if (disks.isEmpty()) {
        item { EmptyState("Sin discos", "No hay discos o sistemas de archivos visibles.") }
    } else {
        disks.forEach { disk ->
            item {
                ObsidianCard {
                    SectionHeader(
                        title = disk.name.ifBlank { disk.mountPoint },
                        subtitle = listOfNotNull(disk.mountPoint, disk.fileSystem, disk.kind)
                            .joinToString(" · "),
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    KeyValueRow("Capacidad", Format.bytes(disk.totalBytes))
                    KeyValueRow("Usado", "${Format.bytes(disk.usedBytes)} · ${Format.percent(
                        if (disk.totalBytes > 0) disk.usedBytes.toDouble() / disk.totalBytes * 100.0 else 0.0,
                    )}")
                    KeyValueRow("Disponible", Format.bytes(disk.availableBytes))
                    KeyValueRow("Lectura", "${Format.rate(disk.readBytesPerSec ?: 0.0)} · total ${disk.readBytesTotal?.let(Format::bytes) ?: "—"}")
                    KeyValueRow("Escritura", "${Format.rate(disk.writtenBytesPerSec ?: 0.0)} · total ${disk.writtenBytesTotal?.let(Format::bytes) ?: "—"}")
                    if (disk.totalBytes > 0) {
                        Spacer(Modifier.height(HostmetricsSpacing.sm))
                        ProgressTrack(
                            progress = disk.usedBytes.toFloat() / disk.totalBytes,
                            color = HostmetricsColors.Warning,
                        )
                    }
                }
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.networkSection(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val networks = state.snapshot?.networks.orEmpty()
    if (networks.isEmpty()) {
        item { EmptyState("Sin interfaces", "No hay interfaces de red visibles.") }
    } else {
        networks.forEach { network ->
            item {
                ObsidianCard(onClick = { viewModel.openNetwork(network.name) }) {
                    SectionHeader(
                        title = network.name.ifBlank { "Interfaz" },
                        subtitle = listOfNotNull(network.state, network.linkSpeedBps?.let {
                            "${Format.bytes(it / 8)}/s"
                        }).joinToString(" · "),
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    KeyValueRow("RX", "${Format.rate(network.receivedBytesPerSec)} · total ${Format.bytes(network.receivedBytesTotal)}")
                    KeyValueRow("TX", "${Format.rate(network.transmittedBytesPerSec)} · total ${Format.bytes(network.transmittedBytesTotal)}")
                    KeyValueRow("IP", network.ipAddresses.joinToString(", ").ifBlank { "—" })
                    KeyValueRow("MAC", network.macAddress ?: "Oculta por privacidad")
                }
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.batterySection(state: HostmetricsUiState) {
    val batteries = state.snapshot?.batteries.orEmpty()
    if (batteries.isEmpty()) {
        item {
            EmptyState(
                "Sin batería",
                "No hay baterías ni UPS en /sys/class/power_supply. Es normal en un servidor.",
            )
        }
    } else {
        batteries.forEach { battery ->
            item {
                ObsidianCard {
                    SectionHeader(battery.id, battery.state)
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.lg)) {
                        DonutGauge(
                            percent = battery.percentage?.toFloat() ?: 0f,
                            value = battery.percentage?.let(Format::percent) ?: "—",
                            label = "Batería",
                            color = HostmetricsColors.Success,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            KeyValueRow("Energía", battery.energyNowWh?.let { String.format(java.util.Locale.US, "%.2f Wh", it) } ?: "—")
                            KeyValueRow("Capacidad", battery.energyFullWh?.let { String.format(java.util.Locale.US, "%.2f Wh", it) } ?: "—")
                            KeyValueRow("Potencia", Format.watts(battery.powerWatts))
                            KeyValueRow("Voltaje", battery.voltageVolts?.let { String.format(java.util.Locale.US, "%.2f V", it) } ?: "—")
                            KeyValueRow("Tiempo restante", battery.timeToEmptySecs?.let(Format::duration) ?: "—")
                            KeyValueRow("Tiempo a lleno", battery.timeToFullSecs?.let(Format::duration) ?: "—")
                        }
                    }
                }
            }
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.sensorSection(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val components = state.snapshot?.components.orEmpty()
    item {
        SectionHeader(
            title = "Sensores",
            subtitle = "${components.size} detectados · cadencia del agente",
            action = {
                TextButton(onClick = { viewModel.navigate(Screen.Sensors) }) {
                    Text("Ver detalle")
                }
            },
        )
    }
    if (components.isEmpty()) {
        item { EmptyState("Sin sensores", "No hay componentes con temperatura visibles.") }
    } else {
        components.take(6).forEach { component ->
            item {
                ObsidianCard {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = component.label.ifBlank { component.id ?: "Sensor" },
                                style = MaterialTheme.typography.titleMedium,
                                color = HostmetricsColors.OnSurface,
                            )
                            Text(
                                text = listOfNotNull(
                                    component.maxCelsius?.let { "Máx ${Format.temperature(it)}" },
                                    component.criticalCelsius?.let { "Crítico ${Format.temperature(it)}" },
                                ).joinToString(" · "),
                                style = MaterialTheme.typography.bodySmall,
                                color = HostmetricsColors.TextSubtle,
                            )
                        }
                        Text(
                            text = Format.temperature(component.temperatureCelsius),
                            style = MaterialTheme.typography.headlineMedium,
                            color = HostmetricsColors.OnSurface,
                        )
                    }
                }
            }
        }
    }
}
