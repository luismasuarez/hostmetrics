package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.components.DividerLine
import dev.hostmetrics.app.ui.components.InfoNote
import dev.hostmetrics.app.ui.components.KeyValueRow
import dev.hostmetrics.app.ui.components.LiveBadge
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.PageHeader
import dev.hostmetrics.app.ui.components.ReadOnlyBadge
import dev.hostmetrics.app.ui.components.ScreenColumn
import dev.hostmetrics.app.ui.components.SectionHeader
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusText
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsRadius
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun HostScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    var confirmRotate by remember { mutableStateOf(false) }
    var confirmForget by remember { mutableStateOf(false) }
    val info = state.info
    val host = info?.host ?: state.snapshot?.host

    ScreenColumn {
        item {
            PageHeader(
                title = host?.hostname?.ifBlank { "Host y conexión" } ?: "Host y conexión",
                subtitle = "API ${info?.apiVersion ?: "v1"} · schema ${info?.schemaVersion ?: 1} · " +
                    "servidor ${info?.service?.version ?: "—"}",
                badges = {
                    ReadOnlyBadge()
                    if (state.fingerprint.isNotBlank()) {
                        StatusBadge("Pinned TLS", StatusTone.Success)
                    }
                    LiveBadge(state)
                },
                actions = {
                    IconButton(onClick = viewModel::refresh) {
                        Icon(
                            imageVector = TablerIcons.Outline.Refresh,
                            contentDescription = "Actualizar",
                            tint = HostmetricsColors.TextSubtle,
                        )
                    }
                },
            )
        }
        item {
            ObsidianCard {
                SectionHeader("Conexión", "El fingerprint fija el certificado autofirmado")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                KeyValueRow("URL", state.serverUrl.ifBlank { "—" })
                KeyValueRow("Host ID", info?.hostId ?: "—")
                KeyValueRow(
                    "Estado",
                    when (state.liveMode) {
                        dev.hostmetrics.app.ui.LiveMode.SSE -> "SSE activo"
                        dev.hostmetrics.app.ui.LiveMode.POLLING -> "Polling cada 2 s"
                        dev.hostmetrics.app.ui.LiveMode.OFFLINE -> "Sin conexión"
                    },
                )
                KeyValueRow("Snapshot", state.snapshot?.let { "#${it.snapshotId}" } ?: "—")
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                DividerLine()
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                Row(
                    horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    verticalAlignment = Alignment.Top,
                ) {
                    Icon(
                        imageVector = TablerIcons.Outline.ShieldCheck,
                        contentDescription = null,
                        tint = HostmetricsColors.Success,
                        modifier = Modifier.size(18.dp),
                    )
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Fingerprint ECDSA P-256 (SHA-256)",
                            style = MaterialTheme.typography.labelLarge,
                            color = HostmetricsColors.TextSubtle,
                        )
                        Text(
                            text = Format.fingerprints(state.fingerprint.ifBlank { "—" }),
                            style = MaterialTheme.typography.bodySmall.copy(
                                fontFamily = FontFamily.Monospace,
                            ),
                            color = HostmetricsColors.TextAlt,
                        )
                    }
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Token Bearer", "Guardado cifrado en Android Keystore")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                KeyValueRow("Dispositivo", state.deviceName)
                KeyValueRow(
                    "Capacidades",
                    info?.capabilities?.joinToString(", ") ?: "read",
                )
                KeyValueRow("Token", "••••••••  (AES-GCM, no visible)")
                KeyValueRow(
                    "Última actualización",
                    state.lastUpdatedMillis?.let { "hace ${((System.currentTimeMillis() - it) / 1000).coerceAtLeast(0)} s" }
                        ?: "—",
                )
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                    OutlinedButton(
                        onClick = { confirmRotate = true },
                        modifier = Modifier.weight(1f),
                        shape = androidx.compose.foundation.shape.RoundedCornerShape(HostmetricsRadius.sm),
                    ) {
                        Icon(
                            imageVector = TablerIcons.Outline.Key,
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.size(8.dp))
                        Text("Rotar token")
                    }
                    OutlinedButton(
                        onClick = viewModel::startPairingFromHost,
                        modifier = Modifier.weight(1f),
                        shape = androidx.compose.foundation.shape.RoundedCornerShape(HostmetricsRadius.sm),
                    ) {
                        Icon(
                            imageVector = TablerIcons.Outline.Server,
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.size(8.dp))
                        Text("Nuevo host")
                    }
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader(
                    "Colectores del agente",
                    "${info?.collectors?.size ?: 0} registrados · ${info?.capabilities?.size ?: 0} capacidades",
                )
                Spacer(Modifier.height(HostmetricsSpacing.md))
                if (info?.collectors.isNullOrEmpty()) {
                    Text(
                        text = "Esperando información del agente.",
                        style = MaterialTheme.typography.bodySmall,
                        color = HostmetricsColors.TextSubtle,
                    )
                } else {
                    info.collectors.forEach { collector ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = collector.id,
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = HostmetricsColors.OnSurface,
                                )
                                if (!collector.lastError.isNullOrBlank()) {
                                    Text(
                                        text = collector.lastError,
                                        style = MaterialTheme.typography.labelMedium,
                                        color = HostmetricsColors.Error,
                                    )
                                }
                            }
                            Text(
                                text = "${collector.intervalMs / 1000}s",
                                style = MaterialTheme.typography.labelMedium,
                                color = HostmetricsColors.TextMuted,
                            )
                            StatusBadge(collector.status, StatusText(collector.status))
                        }
                        Spacer(Modifier.height(HostmetricsSpacing.sm))
                    }
                }
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Privacidad del host")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                val process = state.snapshot?.processes?.items?.firstOrNull()
                val network = state.snapshot?.networks?.firstOrNull()
                KeyValueRow(
                    "cmdline y usuarios",
                    if (process?.cmdline == null || process.user == null) "Ocultos" else "Visibles",
                )
                KeyValueRow("Direcciones MAC", if (network?.macAddress == null) "Ocultas" else "Visibles")
                KeyValueRow(
                    "Direcciones IP",
                    if (network?.ipAddresses.isNullOrEmpty()) "Ocultas" else "Visibles",
                )
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                InfoNote(
                    "La redacción se configura en el agente y se aplica antes de publicar " +
                        "el snapshot. Cambiarla requiere reiniciar el daemon.",
                )
            }
        }
        item {
            ObsidianCard {
                SectionHeader("Zona de riesgo", "Operaciones locales sobre este host")
                Spacer(Modifier.height(HostmetricsSpacing.md))
                Button(
                    onClick = { confirmForget = true },
                    modifier = Modifier.fillMaxWidth(),
                    shape = androidx.compose.foundation.shape.RoundedCornerShape(HostmetricsRadius.sm),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = HostmetricsColors.Error,
                        contentColor = HostmetricsColors.Neutral,
                    ),
                ) {
                    Text("Olvidar host y borrar token")
                }
            }
        }
    }

    if (confirmRotate) {
        AlertDialog(
            onDismissRequest = { confirmRotate = false },
            title = { Text("Rotar token de acceso") },
            text = {
                Text(
                    "El agente revocará el token actual y devolverá uno nuevo. " +
                        "La app lo guardará cifrado en Keystore.",
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        confirmRotate = false
                        viewModel.rotateToken()
                    },
                ) { Text("Rotar token") }
            },
            dismissButton = {
                TextButton(onClick = { confirmRotate = false }) { Text("Cancelar") }
            },
        )
    }
    if (confirmForget) {
        AlertDialog(
            onDismissRequest = { confirmForget = false },
            title = { Text("Olvidar este host") },
            text = {
                Text(
                    "Se borrarán el token cifrado, la URL y el fingerprint. " +
                        "Tendrás que volver a emparejar el dispositivo.",
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        confirmForget = false
                        viewModel.forgetHost()
                    },
                ) { Text("Borrar y salir") }
            },
            dismissButton = {
                TextButton(onClick = { confirmForget = false }) { Text("Cancelar") }
            },
        )
    }
}
