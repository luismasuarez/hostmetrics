package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.components.EmptyState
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
fun NetworkDetailScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val networks = state.snapshot?.networks.orEmpty()
    val selected = networks.firstOrNull { it.name == state.selectedNetwork } ?: networks.firstOrNull()
    if (selected == null) {
        ScreenColumn {
            item {
                EmptyState(
                    title = "Interfaz no encontrada",
                    message = "La interfaz ya no está en el snapshot actual.",
                ) {
                    androidx.compose.material3.TextButton(onClick = viewModel::backToResources) {
                        Text("Volver a recursos")
                    }
                }
            }
        }
        return
    }
    ScreenColumn {
        item {
            PageHeader(
                title = selected.name.ifBlank { "Interfaz" },
                subtitle = listOfNotNull(
                    selected.state,
                    selected.linkSpeedBps?.let { "${Format.bytes(it / 8)}/s" },
                ).joinToString(" · ").ifBlank { "Detalle de red" },
                badges = { StatusBadge(selected.state ?: "unknown", StatusText(selected.state ?: "unknown")) },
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
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            ) {
                networks.forEach { network ->
                    FilterChip(
                        selected = network.name == selected.name,
                        onClick = { viewModel.openNetwork(network.name) },
                        label = { Text(network.name) },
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
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.gap)) {
                ObsidianCard(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Recibiendo (RX)",
                        style = MaterialTheme.typography.labelLarge,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = Format.rate(selected.receivedBytesPerSec),
                        style = MaterialTheme.typography.displayMedium,
                        color = HostmetricsColors.OnSurface,
                    )
                }
                ObsidianCard(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Enviando (TX)",
                        style = MaterialTheme.typography.labelLarge,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = Format.rate(selected.transmittedBytesPerSec),
                        style = MaterialTheme.typography.displayMedium,
                        color = HostmetricsColors.OnSurface,
                    )
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Propiedades")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                KeyValueRow("Interfaz", selected.name)
                KeyValueRow("Dirección IP", selected.ipAddresses.joinToString(", ").ifBlank { "—" })
                KeyValueRow("Dirección MAC", selected.macAddress ?: "Oculta por [privacy]")
                KeyValueRow(
                    "Velocidad de conexión",
                    selected.linkSpeedBps?.let { "${Format.bytes(it / 8)}/s" } ?: "—",
                )
                KeyValueRow("Total recibido", Format.bytes(selected.receivedBytesTotal))
                KeyValueRow("Total enviado", Format.bytes(selected.transmittedBytesTotal))
            }
        }
    }
}
