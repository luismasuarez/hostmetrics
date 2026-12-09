package dev.hostmetrics.app.ui

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.hostmetrics.app.ui.components.DividerLine
import dev.hostmetrics.app.ui.components.ErrorBanner
import dev.hostmetrics.app.ui.components.LiveBadge
import dev.hostmetrics.app.ui.components.NoticeBanner
import dev.hostmetrics.app.ui.components.ReadOnlyBadge
import dev.hostmetrics.app.ui.components.StatusBadge
import dev.hostmetrics.app.ui.components.StatusTone
import dev.hostmetrics.app.ui.screens.AppsProcessesScreen
import dev.hostmetrics.app.ui.screens.HostScreen
import dev.hostmetrics.app.ui.screens.NetworkDetailScreen
import dev.hostmetrics.app.ui.screens.OverviewScreen
import dev.hostmetrics.app.ui.screens.PairingScreen
import dev.hostmetrics.app.ui.screens.ProcessDetailScreen
import dev.hostmetrics.app.ui.screens.ResourcesScreen
import dev.hostmetrics.app.ui.screens.SensorsScreen
import dev.hostmetrics.app.ui.theme.HostmetricsColors
import dev.hostmetrics.app.ui.theme.HostmetricsRadius
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing
import kotlinx.coroutines.launch

@Composable
fun HostmetricsApp(viewModel: HostmetricsViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    if (!state.paired) {
        PairingScreen(state = state, viewModel = viewModel)
        return
    }
    AppShell(state = state, viewModel = viewModel) { screen ->
        when (screen) {
            Screen.Overview -> OverviewScreen(state, viewModel)
            Screen.Resources -> ResourcesScreen(state, viewModel)
            Screen.Apps -> AppsProcessesScreen(state, viewModel)
            Screen.Sensors -> SensorsScreen(state, viewModel)
            Screen.Host -> HostScreen(state, viewModel)
            is Screen.Process -> ProcessDetailScreen(state, viewModel)
            is Screen.Network -> NetworkDetailScreen(state, viewModel)
        }
    }
}

@Composable
private fun AppShell(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
    content: @Composable (Screen) -> Unit,
) {
    val isWide = LocalConfiguration.current.screenWidthDp >= 900
    val drawerState = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    val hostName = state.snapshot?.host?.hostname
        ?: state.info?.host?.hostname
        ?: "Hostmetrics"

    if (isWide) {
        Row(modifier = Modifier.fillMaxSize().background(HostmetricsColors.Neutral)) {
            Sidebar(
                state = state,
                hostName = hostName,
                onNavigate = viewModel::navigate,
                onOpenResources = viewModel::openResources,
                modifier = Modifier.width(260.dp).fillMaxHeight(),
            )
            MainContent(
                state = state,
                viewModel = viewModel,
                hostName = hostName,
                onMenu = null,
            ) { screen -> content(screen) }
        }
    } else {
        ModalNavigationDrawer(
            drawerState = drawerState,
            drawerContent = {
                ModalDrawerSheet(drawerContainerColor = HostmetricsColors.Surface) {
                    Sidebar(
                        state = state,
                        hostName = hostName,
                        onNavigate = { screen ->
                            viewModel.navigate(screen)
                            scope.launch { drawerState.close() }
                        },
                        onOpenResources = { tab ->
                            viewModel.openResources(tab)
                            scope.launch { drawerState.close() }
                        },
                        modifier = Modifier.width(300.dp).fillMaxHeight(),
                    )
                }
            },
        ) {
            MainContent(
                state = state,
                viewModel = viewModel,
                hostName = hostName,
                onMenu = { scope.launch { drawerState.open() } },
            ) { screen -> content(screen) }
        }
    }
}

@Composable
private fun MainContent(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
    hostName: String,
    onMenu: (() -> Unit)?,
    content: @Composable (Screen) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(HostmetricsColors.Neutral)
            .statusBarsPadding()
            .navigationBarsPadding(),
    ) {
        TopBar(
            state = state,
            viewModel = viewModel,
            hostName = hostName,
            onMenu = onMenu,
        )
        DividerLine()
        Breadcrumbs(state = state)
        if (state.error != null || state.notice != null) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = HostmetricsSpacing.gutter, vertical = HostmetricsSpacing.sm),
                verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            ) {
                if (state.error != null) {
                    ErrorBanner(
                        error = state.error,
                        onRetry = viewModel::refresh,
                        onDismiss = viewModel::dismissError,
                    )
                }
                if (state.notice != null) {
                    NoticeBanner(
                        text = state.notice,
                        onDismiss = viewModel::dismissNotice,
                    )
                }
            }
        }
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            content(state.screen)
        }
        DividerLine()
        Footer(state = state)
    }
}

@Composable
private fun TopBar(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
    hostName: String,
    onMenu: (() -> Unit)?,
) {
    val isWide = LocalConfiguration.current.screenWidthDp >= 900
    Surface(color = HostmetricsColors.Surface) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(64.dp)
                .padding(horizontal = HostmetricsSpacing.md),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (onMenu != null) {
                IconButton(onClick = onMenu) {
                    Icon(
                        imageVector = TablerIcons.Outline.Menu2,
                        contentDescription = "Abrir navegación",
                        tint = HostmetricsColors.TextSubtle,
                    )
                }
            }
            Column(modifier = Modifier.widthIn(min = 120.dp, max = 220.dp)) {
                Text(
                    text = "Hostmetrics",
                    style = MaterialTheme.typography.titleMedium,
                    color = HostmetricsColors.OnSurface,
                )
                Text(
                    text = hostName,
                    style = MaterialTheme.typography.labelMedium,
                    color = HostmetricsColors.TextMuted,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (isWide) {
                OutlinedTextField(
                    value = state.searchQuery,
                    onValueChange = viewModel::setSearch,
                    modifier = Modifier.weight(1f).height(44.dp),
                    singleLine = true,
                    leadingIcon = {
                        Icon(
                            imageVector = TablerIcons.Outline.Search,
                            contentDescription = null,
                            tint = HostmetricsColors.TextMuted,
                            modifier = Modifier.size(18.dp),
                        )
                    },
                    placeholder = { Text("Buscar apps o procesos") },
                    textStyle = MaterialTheme.typography.bodySmall,
                    shape = RoundedCornerShape(HostmetricsRadius.full),
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = HostmetricsColors.Primary,
                        unfocusedBorderColor = HostmetricsColors.Border,
                        focusedContainerColor = HostmetricsColors.SurfaceElevated,
                        unfocusedContainerColor = HostmetricsColors.SurfaceElevated,
                        focusedTextColor = HostmetricsColors.OnSurface,
                        unfocusedTextColor = HostmetricsColors.OnSurface,
                        cursorColor = HostmetricsColors.Primary,
                    ),
                )
            } else {
                Spacer(Modifier.weight(1f))
            }
            ReadOnlyBadge()
            LiveBadge(state)
            IconButton(onClick = viewModel::refresh) {
                Icon(
                    imageVector = TablerIcons.Outline.Refresh,
                    contentDescription = "Actualizar",
                    tint = HostmetricsColors.TextSubtle,
                )
            }
            if (isWide) {
                IconButton(onClick = { viewModel.navigate(Screen.Host) }) {
                    Icon(
                        imageVector = TablerIcons.Outline.Settings,
                        contentDescription = "Host y conexión",
                        tint = HostmetricsColors.TextSubtle,
                    )
                }
            }
        }
    }
}

@Composable
private fun Breadcrumbs(state: HostmetricsUiState) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = HostmetricsSpacing.gutter, vertical = HostmetricsSpacing.sm),
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.xs),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = "Hostmetrics",
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextMuted,
        )
        Text(
            text = "/",
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextMuted,
        )
        Text(
            text = screenLabel(state.screen),
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextSubtle,
        )
        Spacer(Modifier.weight(1f))
        state.snapshot?.let { snapshot ->
            Text(
                text = "snapshot #${snapshot.snapshotId}",
                style = MaterialTheme.typography.labelMedium,
                color = HostmetricsColors.TextMuted,
            )
        }
    }
}

@Composable
private fun Footer(state: HostmetricsUiState) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = HostmetricsSpacing.gutter, vertical = HostmetricsSpacing.sm),
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(7.dp)
                .background(
                    when (state.liveMode) {
                        LiveMode.SSE -> HostmetricsColors.Success
                        LiveMode.POLLING -> HostmetricsColors.Info
                        LiveMode.OFFLINE -> HostmetricsColors.Error
                    },
                    RoundedCornerShape(HostmetricsRadius.full),
                ),
        )
        Text(
            text = when (state.liveMode) {
                LiveMode.SSE -> "SSE conectado"
                LiveMode.POLLING -> "Polling 2 s"
                LiveMode.OFFLINE -> "Sin conexión"
            },
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextSubtle,
        )
        Spacer(Modifier.weight(1f))
        Text(
            text = "Hostmetrics · API v1 · read-only",
            style = MaterialTheme.typography.labelMedium,
            color = HostmetricsColors.TextMuted,
        )
    }
}

@Composable
private fun Sidebar(
    state: HostmetricsUiState,
    hostName: String,
    onNavigate: (Screen) -> Unit,
    onOpenResources: (ResourceTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier
            .background(HostmetricsColors.Surface)
            .statusBarsPadding()
            .navigationBarsPadding()
            .padding(vertical = HostmetricsSpacing.md),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = HostmetricsSpacing.md),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .background(HostmetricsColors.Primary, RoundedCornerShape(HostmetricsRadius.sm)),
            )
            Column {
                Text(
                    text = "Hostmetrics",
                    style = MaterialTheme.typography.titleMedium,
                    color = HostmetricsColors.OnSurface,
                )
                Text(
                    text = "Obsidian",
                    style = MaterialTheme.typography.labelMedium,
                    color = HostmetricsColors.TextMuted,
                )
            }
        }
        Spacer(Modifier.height(HostmetricsSpacing.xl))
        SidebarItem(
            label = "Resumen",
            icon = TablerIcons.Outline.LayoutDashboard,
            selected = state.screen == Screen.Overview,
            onClick = { onNavigate(Screen.Overview) },
        )
        SidebarItem(
            label = "Recursos",
            icon = TablerIcons.Outline.Database,
            selected = state.screen == Screen.Resources,
            onClick = { onOpenResources(state.resourceTab) },
        )
        SidebarItem(
            label = "Apps",
            icon = TablerIcons.Outline.Apps,
            selected = state.screen == Screen.Apps || state.screen is Screen.Process,
            onClick = { onNavigate(Screen.Apps) },
        )
        SidebarItem(
            label = "Sensores",
            icon = TablerIcons.Outline.Temperature,
            selected = state.screen == Screen.Sensors,
            onClick = { onNavigate(Screen.Sensors) },
        )
        SidebarItem(
            label = "Host",
            icon = TablerIcons.Outline.Server,
            selected = state.screen == Screen.Host,
            onClick = { onNavigate(Screen.Host) },
        )
        Spacer(Modifier.weight(1f))
        Column(
            modifier = Modifier.padding(horizontal = HostmetricsSpacing.md),
            verticalArrangement = Arrangement.spacedBy(HostmetricsSpacing.xs),
        ) {
            Text(
                text = hostName,
                style = MaterialTheme.typography.labelLarge,
                color = HostmetricsColors.TextSubtle,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            StatusBadge("Read-only", StatusTone.Neutral)
            Text(
                text = "v0.1.0 · build ${state.liveMode.name.lowercase()}",
                style = MaterialTheme.typography.labelMedium,
                color = HostmetricsColors.TextMuted,
            )
        }
    }
}

@Composable
private fun SidebarItem(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = HostmetricsSpacing.sm, vertical = 2.dp)
            .background(
                if (selected) HostmetricsColors.Primary.copy(alpha = 0.20f) else HostmetricsColors.Surface,
                RoundedCornerShape(HostmetricsRadius.sm),
            )
            .clickable(onClick = onClick)
            .padding(horizontal = HostmetricsSpacing.md, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = if (selected) HostmetricsColors.Primary else HostmetricsColors.TextSubtle,
            modifier = Modifier.size(18.dp),
        )
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            color = if (selected) HostmetricsColors.OnSurface else HostmetricsColors.TextSubtle,
        )
    }
}

private fun screenLabel(screen: Screen): String = when (screen) {
    Screen.Overview -> "Resumen"
    Screen.Resources -> "Recursos"
    Screen.Apps -> "Apps y procesos"
    Screen.Sensors -> "Sensores"
    Screen.Host -> "Host y conexión"
    is Screen.Process -> "Detalle de proceso"
    is Screen.Network -> "Detalle de red"
}
