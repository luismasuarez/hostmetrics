package dev.hostmetrics.app.ui.screens

import dev.hostmetrics.app.ui.icons.*
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.hostmetrics.app.data.model.AppGroup
import dev.hostmetrics.app.data.model.ProcessInfo
import dev.hostmetrics.app.ui.AppsTab
import dev.hostmetrics.app.ui.Format
import dev.hostmetrics.app.ui.HostmetricsUiState
import dev.hostmetrics.app.ui.HostmetricsViewModel
import dev.hostmetrics.app.ui.ProcessSort
import dev.hostmetrics.app.ui.components.EmptyState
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
import dev.hostmetrics.app.ui.theme.HostmetricsRadius
import dev.hostmetrics.app.ui.theme.HostmetricsSpacing

@Composable
fun AppsProcessesScreen(
    state: HostmetricsUiState,
    viewModel: HostmetricsViewModel,
) {
    val apps = state.snapshot?.apps.orEmpty()
    val processes = state.snapshot?.processes?.items.orEmpty()
    val query = state.searchQuery.trim()
    val filteredApps = if (query.isBlank()) {
        apps
    } else {
        apps.filter {
            it.name.contains(query, ignoreCase = true) ||
                it.executable?.contains(query, ignoreCase = true) == true ||
                it.id.contains(query, ignoreCase = true)
        }
    }
    val filteredProcesses = if (query.isBlank()) {
        processes
    } else {
        processes.filter {
            it.name.contains(query, ignoreCase = true) ||
                it.executable?.contains(query, ignoreCase = true) == true ||
                it.cmdline?.contains(query, ignoreCase = true) == true ||
                it.pid.toString() == query
        }
    }
    val sortedProcesses = when (state.processSort) {
        ProcessSort.CPU -> filteredProcesses.sortedWith(
            compareByDescending<ProcessInfo> { it.cpuPercent }.thenBy { it.pid },
        )
        ProcessSort.MEMORY -> filteredProcesses.sortedWith(
            compareByDescending<ProcessInfo> { it.memoryBytes }.thenBy { it.pid },
        )
        ProcessSort.PID -> filteredProcesses.sortedBy { it.pid }
        ProcessSort.NAME -> filteredProcesses.sortedWith(
            compareBy<ProcessInfo> { it.name }.thenBy { it.pid },
        )
    }

    ScreenColumn {
        item {
            PageHeader(
                title = "Apps y procesos",
                subtitle = "${apps.size} apps agrupadas · ${processes.size} procesos en el snapshot",
                badges = { ReadOnlyBadge() },
            )
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm)) {
                AppsTab.entries.forEach { tab ->
                    FilterChip(
                        selected = state.appsTab == tab,
                        onClick = { viewModel.selectAppsTab(tab) },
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
        item {
            OutlinedTextField(
                value = state.searchQuery,
                onValueChange = viewModel::setSearch,
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                leadingIcon = {
                    Icon(
                        imageVector = TablerIcons.Outline.Search,
                        contentDescription = null,
                        tint = HostmetricsColors.TextSubtle,
                    )
                },
                placeholder = { Text("Buscar app, proceso, ejecutable o PID") },
                shape = RoundedCornerShape(HostmetricsRadius.full),
                textStyle = MaterialTheme.typography.bodyMedium,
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
        }
        when (state.appsTab) {
            AppsTab.APPS -> {
                item {
                    SectionHeader(
                        title = "Aplicaciones",
                        subtitle = "${filteredApps.size} de ${apps.size}",
                    )
                }
                if (filteredApps.isEmpty()) {
                    item { EmptyState("Sin apps", "No hay apps que coincidan con la búsqueda.") }
                } else {
                    filteredApps.forEach { app ->
                        item {
                            AppRow(app) { viewModel.setSearch(app.name) }
                        }
                    }
                }
            }
            AppsTab.PROCESSES -> {
                item {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    ) {
                        ProcessSort.entries.forEach { sort ->
                            FilterChip(
                                selected = state.processSort == sort,
                                onClick = { viewModel.setProcessSort(sort) },
                                label = { Text(sort.label) },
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
                    SectionHeader(
                        title = "Procesos",
                        subtitle = "${sortedProcesses.size} visibles · orden ${state.processSort.label}",
                    )
                }
                if (sortedProcesses.isEmpty()) {
                    item { EmptyState("Sin procesos", "No hay procesos que coincidan con la búsqueda.") }
                } else {
                    sortedProcesses.forEach { process ->
                        item {
                            ProcessRow(process) { viewModel.openProcess(process.pid) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AppRow(app: AppGroup, onClick: () -> Unit) {
    ObsidianCard(onClick = onClick) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = TablerIcons.Outline.Apps,
                contentDescription = null,
                tint = HostmetricsColors.Primary,
                modifier = Modifier.size(22.dp),
            )
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = app.name.ifBlank { app.id },
                    style = MaterialTheme.typography.titleMedium,
                    color = HostmetricsColors.OnSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = listOfNotNull(
                        "${app.processCount} procesos",
                        app.executable,
                    ).joinToString(" · "),
                    style = MaterialTheme.typography.bodySmall,
                    color = HostmetricsColors.TextSubtle,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md)) {
                    Text(
                        text = "CPU ${Format.percent(app.cpuPercent)}",
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = Format.bytes(app.memoryBytes),
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextSubtle,
                    )
                }
                Spacer(Modifier.height(HostmetricsSpacing.xs))
                ProgressTrack(
                    progress = (app.cpuPercent / 100.0).toFloat().coerceIn(0f, 1f),
                    color = HostmetricsColors.Primary,
                )
            }
            Icon(
                imageVector = TablerIcons.Outline.ChevronRight,
                contentDescription = null,
                tint = HostmetricsColors.TextMuted,
                modifier = Modifier.size(18.dp),
            )
        }
    }
}

@Composable
private fun ProcessRow(process: ProcessInfo, onClick: () -> Unit) {
    ObsidianCard(onClick = onClick) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.sm),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = process.name.ifBlank { "PID ${process.pid}" },
                        style = MaterialTheme.typography.titleMedium,
                        color = HostmetricsColors.OnSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    StatusBadge(process.status, StatusText(process.status))
                }
                Text(
                    text = "PID ${process.pid} · ${process.executable ?: process.cmdline ?: "sin ejecutable"}",
                    style = MaterialTheme.typography.bodySmall,
                    color = HostmetricsColors.TextSubtle,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(HostmetricsSpacing.sm))
                Row(horizontalArrangement = Arrangement.spacedBy(HostmetricsSpacing.md)) {
                    Text(
                        text = "CPU ${Format.percent(process.cpuPercent)}",
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextSubtle,
                    )
                    Text(
                        text = "RSS ${Format.bytes(process.memoryBytes)}",
                        style = MaterialTheme.typography.labelMedium,
                        color = HostmetricsColors.TextSubtle,
                    )
                }
            }
            Icon(
                imageVector = TablerIcons.Outline.ChevronRight,
                contentDescription = null,
                tint = HostmetricsColors.TextMuted,
                modifier = Modifier.size(18.dp),
            )
        }
    }
}
