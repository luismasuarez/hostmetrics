package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import dev.hostmetrics.app.security.PairingQr
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.components.ErrorBanner
import dev.hostmetrics.app.ui.components.InfoNote
import dev.hostmetrics.app.ui.components.ObsidianCard
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsRadius
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun PairingScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val context = LocalContext.current
    val pairing = state.pairing

    val scanLauncher = rememberLauncherForActivityResult(ScanContract()) { result ->
        val contents = result.contents
        if (contents.isNullOrBlank()) {
            viewModel.reportPairingError("Escaneo cancelado", "No se leyó ningún QR.")
            return@rememberLauncherForActivityResult
        }
        val payload = PairingQr.parse(contents)
        if (payload == null) {
            viewModel.reportPairingError(
                "QR no válido",
                "El código no incluye URL HTTPS, fingerprint o pairing code válidos.",
            )
        } else {
            viewModel.applyQr(payload)
        }
    }
    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            scanLauncher.launch(scanOptions())
        } else {
            viewModel.reportPairingError(
                "Permiso de cámara denegado",
                "Puedes introducir la URL, el fingerprint y el código a mano.",
            )
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(HostmetricsColors.Neutral),
    ) {
        LazyColumn(
            modifier = Modifier
                .align(Alignment.TopCenter)
                .widthIn(max = 720.dp)
                .fillMaxWidth()
                .statusBarsPadding()
                .navigationBarsPadding()
                .padding(horizontal = HostmetricsSpacing.gutter),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(vertical = HostmetricsSpacing.xl),
            verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.lg),
        ) {
            item {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .background(
                                HostmetricsColors.Primary,
                                RoundedCornerShape(HostmetricsRadius.sm),
                            ),
                    )
                    Text(
                        text = "Hostmetrics",
                        style = MaterialTheme.typography.titleLarge,
                        color = HostmetricsColors.OnSurface,
                    )
                    StatusBadge("Read-only", StatusTone.Neutral)
                }
            }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                    Text(
                        text = "Emparejar host",
                        style = MaterialTheme.typography.displayLarge,
                        color = HostmetricsColors.OnSurface,
                    )
                    Text(
                        text = "POST /api/v1/pair · TLS pinning · token en Keystore",
                        style = MaterialTheme.typography.bodyMedium,
                        color = HostmetricsColors.TextSubtle,
                    )
                }
            }
            if (pairing.error != null) {
                item {
                    ErrorBanner(
                        error = pairing.error,
                        onDismiss = viewModel::dismissError,
                    )
                }
            }
            item {
                ObsidianCard {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            imageVector = TablerIcons.Outline.Qrcode,
                            contentDescription = null,
                            tint = HostmetricsColors.Primary,
                            modifier = Modifier.size(24.dp),
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "QR + PIN",
                                style = MaterialTheme.typography.titleMedium,
                                color = HostmetricsColors.OnSurface,
                            )
                            Text(
                                text = "Apunta al QR de hostmetrics pair. Incluye URL, fingerprint SHA-256 y código temporal de 48 bits.",
                                style = MaterialTheme.typography.bodySmall,
                                color = HostmetricsColors.TextSubtle,
                            )
                        }
                    }
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    Button(
                        onClick = {
                            val granted = ContextCompat.checkSelfPermission(
                                context,
                                Manifest.permission.CAMERA,
                            ) == PackageManager.PERMISSION_GRANTED
                            if (granted) {
                                scanLauncher.launch(scanOptions())
                            } else {
                                permissionLauncher.launch(Manifest.permission.CAMERA)
                            }
                        },
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(HostmetricsRadius.sm),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = HostmetricsColors.Primary,
                            contentColor = HostmetricsColors.OnSurface,
                        ),
                    ) {
                        Text("Escanear QR")
                    }
                }
            }
            item {
                ObsidianCard {
                    Text(
                        text = "Ingreso manual",
                        style = MaterialTheme.typography.titleLarge,
                        color = HostmetricsColors.OnSurface,
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    PairingField(
                        label = "URL del agente (LAN o VPN)",
                        value = pairing.url,
                        placeholder = "https://192.168.1.42:7878",
                        onValueChange = viewModel::setPairingUrl,
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    PairingField(
                        label = "Fingerprint SHA-256",
                        value = pairing.fingerprint,
                        placeholder = "9F:4A:81:…:D8:C2",
                        onValueChange = viewModel::setPairingFingerprint,
                        monospace = true,
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    PairingField(
                        label = "Código de pairing",
                        value = pairing.code,
                        placeholder = "A1B2-C3D4-E5F6",
                        onValueChange = viewModel::setPairingCode,
                        monospace = true,
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.md))
                    PairingField(
                        label = "Nombre de este dispositivo",
                        value = pairing.deviceName,
                        placeholder = "Pixel 9",
                        onValueChange = viewModel::setDeviceName,
                    )
                    Spacer(Modifier.height(HostmetricsSpacing.lg))
                    Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                        OutlinedButton(
                            onClick = viewModel::probe,
                            enabled = !pairing.busy,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(HostmetricsRadius.sm),
                        ) {
                            Text("Probar TLS")
                        }
                        Button(
                            onClick = viewModel::pair,
                            enabled = !pairing.busy,
                            modifier = Modifier.weight(1.4f),
                            shape = RoundedCornerShape(HostmetricsRadius.sm),
                            colors = ButtonDefaults.buttonColors(
                                containerColor = HostmetricsColors.Primary,
                                contentColor = HostmetricsColors.OnSurface,
                            ),
                        ) {
                            Text(if (pairing.busy) "Conectando…" else "Vincular y guardar token")
                        }
                    }
                    if (pairing.probeFingerprint != null) {
                        Spacer(Modifier.height(HostmetricsSpacing.md))
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                        ) {
                            Icon(
                                imageVector = TablerIcons.Outline.ShieldCheck,
                                contentDescription = null,
                                tint = HostmetricsColors.Success,
                                modifier = Modifier.size(18.dp),
                            )
                            Text(
                                text = Format.shortFingerprint(pairing.probeFingerprint),
                                style = MaterialTheme.typography.labelLarge,
                                color = HostmetricsColors.TextSubtle,
                                fontFamily = FontFamily.Monospace,
                            )
                        }
                    }
                    if (state.serverUrl.isNotBlank()) {
                        Spacer(Modifier.height(HostmetricsSpacing.md))
                        OutlinedButton(
                            onClick = viewModel::cancelPairing,
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(HostmetricsRadius.sm),
                        ) {
                            Text("Cancelar y volver al host actual")
                        }
                    }
                }
            }
            item {
                ObsidianCard {
                    InfoNote(
                        "El agente usa un certificado autofirmado ECDSA P-256. " +
                            "La app fija su SHA-256 y rechaza cualquier otro certificado. " +
                            "El código dura 5 minutos y admite 5 intentos.",
                    )
                }
            }
            item {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Icon(
                        imageVector = TablerIcons.Outline.Lock,
                        contentDescription = null,
                        tint = HostmetricsColors.TextMuted,
                        modifier = Modifier.size(16.dp),
                    )
                    Text(
                        text = "Sin cleartext · sin CORS · sin administración remota",
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextMuted,
                        textAlign = TextAlign.Start,
                    )
                }
            }
        }
    }
}

@Composable
private fun PairingField(
    label: String,
    value: String,
    placeholder: String,
    onValueChange: (String) -> Unit,
    monospace: Boolean = false,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        label = { Text(label) },
        placeholder = { Text(placeholder) },
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(HostmetricsRadius.md),
        textStyle = MaterialTheme.typography.bodyMedium.copy(
            fontFamily = if (monospace) FontFamily.Monospace else FontFamily.Default,
        ),
        colors = OutlinedTextFieldDefaults.colors(
            focusedBorderColor = HostmetricsColors.Primary,
            unfocusedBorderColor = HostmetricsColors.Border,
            focusedContainerColor = HostmetricsColors.SurfaceElevated,
            unfocusedContainerColor = HostmetricsColors.SurfaceElevated,
            focusedTextColor = HostmetricsColors.OnSurface,
            unfocusedTextColor = HostmetricsColors.OnSurface,
            focusedLabelColor = HostmetricsColors.Primary,
            unfocusedLabelColor = HostmetricsColors.TextSubtle,
            cursorColor = HostmetricsColors.Primary,
        ),
    )
}

private fun scanOptions(): ScanOptions = ScanOptions()
    .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
    .setPrompt("Apunta al QR de hostmetrics pair")
    .setBeepEnabled(false)
    .setOrientationLocked(false)
