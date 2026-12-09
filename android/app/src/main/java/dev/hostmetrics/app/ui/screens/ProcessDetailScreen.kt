package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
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
import dev.hostmetrics.app.ui.components.InfoNote
import dev.hostmetrics.app.ui.components.KeyValueRow
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.PageHeader
import dev.hostmetrics.app.ui.components.ScreenColumn
import dev.hostmetrics.app.ui.components.SectionHeader
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusText
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun ProcessDetailScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val process = state.selectedProcess
    if (process == null) {
        ScreenColumn {
            item {
                EmptyState(
                    title = "Proceso no encontrado",
                    message = "El proceso ya no está en el snapshot actual.",
                ) {
                    androidx.compose.material3.TextButton(onClick = viewModel::backToApps) {
                        Text("Volver a procesos")
                    }
                }
            }
        }
        return
    }
    ScreenColumn {
        item {
            PageHeader(
                title = process.name.ifBlank { "PID ${process.pid}" },
                subtitle = "PID ${process.pid} · /api/v1/processes/${process.pid}",
                badges = { StatusBadge(process.status, StatusText(process.status)) },
                actions = {
                    IconButton(onClick = viewModel::backToApps) {
                        Icon(
                            imageVector = TablerIcons.Outline.ArrowLeft,
                            contentDescription = "Volver a procesos",
                            tint = HostmetricsColors.TextSubtle,
                        )
                    }
                },
            )
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
                ObsidianCard(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "CPU",
                        style = MaterialTheme.typography.labelLarge,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = Format.percent(process.cpuPercent),
                        style = MaterialTheme.typography.displayMedium,
                        color = HostmetricsColors.OnSurface,
                    )
                }
                ObsidianCard(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Memoria RSS",
                        style = MaterialTheme.typography.labelLarge,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = Format.bytes(process.memoryBytes),
                        style = MaterialTheme.typography.displayMedium,
                        color = HostmetricsColors.OnSurface,
                    )
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Información del proceso")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                KeyValueRow("PID / Parent PID", "${process.pid} / ${process.parentPid ?: "—"}")
                KeyValueRow("Ejecutable", process.executable ?: "—")
                KeyValueRow("Memoria virtual", Format.bytes(process.virtualMemoryBytes))
                KeyValueRow("Tiempo en ejecución", Format.duration(process.runTimeSecs))
                KeyValueRow("Usuario", process.user ?: "Oculto por [privacy]")
                KeyValueRow("Línea de comandos", process.cmdline ?: "Oculta por [privacy]")
                KeyValueRow(
                    "Uso de GPU",
                    process.gpuPercent?.let(Format::percent) ?: "N/A en v1",
                )
            }
        }
        item {
            ObsidianCard {
                InfoNote(
                    "Hostmetrics opera en modo read-only: la inspección remota no permite " +
                        "enviar señales ni terminar procesos.",
                )
            }
        }
    }
}
