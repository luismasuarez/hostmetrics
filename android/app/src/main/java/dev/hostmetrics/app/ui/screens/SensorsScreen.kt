package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.components.EmptyState
import dev.hostmetrics.app.ui.components.KeyValueRow
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.PageHeader
import dev.hostmetrics.app.ui.components.ProgressTrack
import dev.hostmetrics.app.ui.components.ReadOnlyBadge
import dev.hostmetrics.app.ui.components.ScreenColumn
import dev.hostmetrics.app.ui.components.SectionHeader
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun SensorsScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val components = state.snapshot?.components.orEmpty()
    val hottest = components.maxByOrNull { it.temperatureCelsius ?: Double.NEGATIVE_INFINITY }
    val critical = components.any { component ->
        val current = component.temperatureCelsius
        val limit = component.criticalCelsius
        current != null && limit != null && current >= limit
    }
    ScreenColumn {
        item {
            PageHeader(
                title = "Sensores y temperaturas",
                subtitle = "${state.snapshot?.host?.hostname ?: "Host"} · /api/v1/components",
                badges = {
                    ReadOnlyBadge()
                    StatusBadge(
                        text = if (critical) "Crítico" else "Normal",
                        tone = if (critical) StatusTone.Error else StatusTone.Success,
                    )
                },
                actions = {
                    IconButton(onClick = viewModel::backToResources) {
                        Icon(
                            imageVector = TablerIcons.Outline.ArrowLeft,
                            contentDescription = "Volver a recursos",
                            tint = HostmetricsColors.TextSubtle,
                        )
                    }
                },
            )
        }
        item {
            ObsidianCard {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = TablerIcons.Outline.Temperature,
                        contentDescription = null,
                        tint = if (critical) HostmetricsColors.Error else HostmetricsColors.Success,
                        modifier = Modifier.height(28.dp),
                    )
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Estado térmico general",
                            style = MaterialTheme.typography.titleMedium,
                            color = HostmetricsColors.OnSurface,
                        )
                        Text(
                            text = "${components.size} sensores activos · " +
                                "máximo ${Format.temperature(hottest?.temperatureCelsius)}",
                            style = MaterialTheme.typography.bodySmall,
                            color = HostmetricsColors.TextSubtle,
                        )
                    }
                }
            }
        }
        if (components.isEmpty()) {
            item {
                EmptyState(
                    "Sin sensores",
                    "El agente no encontró componentes con temperatura en este host.",
                )
            }
        } else {
            components.forEach { component ->
                item {
                    ObsidianCard {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.Top,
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
                                    ).joinToString(" · ").ifBlank { "Sin umbrales" },
                                    style = MaterialTheme.typography.bodySmall,
                                    color = HostmetricsColors.TextSubtle,
                                )
                            }
                            Text(
                                text = Format.temperature(component.temperatureCelsius),
                                style = MaterialTheme.typography.headlineMedium,
                                color = if (critical) HostmetricsColors.Error else HostmetricsColors.OnSurface,
                            )
                        }
                        val limit = component.criticalCelsius
                        val current = component.temperatureCelsius
                        if (limit != null && limit > 0 && current != null) {
                            Spacer(Modifier.height(HostmetricsSpacing.sm))
                            ProgressTrack(
                                progress = (current / limit).toFloat().coerceIn(0f, 1f),
                                color = if (critical) HostmetricsColors.Error else HostmetricsColors.Success,
                            )
                        }
                    }
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Diagnóstico del muestreo")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                KeyValueRow(
                    "Endpoint /ready",
                    if (state.readyOk) "200 OK · age ${state.readyAgeSecs ?: "—"} s" else "503 · sin snapshot fresco",
                )
                KeyValueRow(
                    "Refresco",
                    when (state.liveMode) {
                        dev.hostmetrics.app.ui.LiveMode.SSE -> "SSE /api/v1/events"
                        dev.hostmetrics.app.ui.LiveMode.POLLING -> "Polling cada 2 s"
                        dev.hostmetrics.app.ui.LiveMode.OFFLINE -> "Sin conexión"
                    },
                )
                KeyValueRow(
                    "Snapshot",
                    state.snapshot?.let { "#${it.snapshotId} · ${it.capturedAt}" } ?: "—",
                )
            }
        }
    }
}
