package dev.hostmetrics.app.data.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

// Wire models for the /api/v1 contract. Every field is optional or has a
// default so additive server changes never break an older client.

@Serializable
data class Snapshot(
    @SerialName("schema_version") val schemaVersion: Int = 0,
    @SerialName("snapshot_id") val snapshotId: Long = 0,
    @SerialName("captured_at") val capturedAt: String = "",
    val host: HostInfo = HostInfo(),
    val cpu: CpuSnapshot? = null,
    val memory: MemorySnapshot? = null,
    val gpus: List<GpuSnapshot> = emptyList(),
    val networks: List<NetworkSnapshot> = emptyList(),
    val disks: List<DiskSnapshot> = emptyList(),
    val batteries: List<BatterySnapshot> = emptyList(),
    val components: List<ComponentSnapshot> = emptyList(),
    val processes: ProcessSnapshot? = null,
    val apps: List<AppGroup> = emptyList(),
    val extensions: JsonElement? = null,
)

@Serializable
data class HostInfo(
    val hostname: String = "",
    @SerialName("os_name") val osName: String = "",
    @SerialName("os_version") val osVersion: String = "",
    @SerialName("kernel_version") val kernelVersion: String = "",
    val arch: String = "",
    @SerialName("uptime_secs") val uptimeSecs: Long = 0,
    @SerialName("boot_time") val bootTime: String? = null,
)

@Serializable
data class CpuSnapshot(
    @SerialName("overall_usage_percent") val overallUsagePercent: Double = 0.0,
    @SerialName("per_core") val perCore: List<CpuCore> = emptyList(),
    @SerialName("frequency_mhz") val frequencyMhz: Long? = null,
    @SerialName("load_average") val loadAverage: LoadAverage? = null,
)

@Serializable
data class CpuCore(
    val id: Int = 0,
    @SerialName("usage_percent") val usagePercent: Double = 0.0,
    @SerialName("frequency_mhz") val frequencyMhz: Long = 0,
)

@Serializable
data class LoadAverage(
    val one: Double = 0.0,
    val five: Double = 0.0,
    val fifteen: Double = 0.0,
)

@Serializable
data class MemorySnapshot(
    @SerialName("total_bytes") val totalBytes: Long = 0,
    @SerialName("used_bytes") val usedBytes: Long = 0,
    @SerialName("available_bytes") val availableBytes: Long = 0,
    @SerialName("free_bytes") val freeBytes: Long = 0,
    @SerialName("swap_total_bytes") val swapTotalBytes: Long = 0,
    @SerialName("swap_used_bytes") val swapUsedBytes: Long = 0,
    @SerialName("cached_bytes") val cachedBytes: Long? = null,
    @SerialName("buffers_bytes") val buffersBytes: Long? = null,
)

@Serializable
data class GpuSnapshot(
    val id: String = "",
    val vendor: String? = null,
    val model: String? = null,
    @SerialName("pci_id") val pciId: String? = null,
    @SerialName("usage_percent") val usagePercent: Double? = null,
    @SerialName("memory_total_bytes") val memoryTotalBytes: Long? = null,
    @SerialName("memory_used_bytes") val memoryUsedBytes: Long? = null,
    @SerialName("temperature_celsius") val temperatureCelsius: Double? = null,
    @SerialName("power_watts") val powerWatts: Double? = null,
)

@Serializable
data class NetworkSnapshot(
    @SerialName("interface") val interfaceName: String = "",
    @SerialName("ip_addresses") val ipAddresses: List<String> = emptyList(),
    @SerialName("mac_address") val macAddress: String? = null,
    @SerialName("link_speed_bps") val linkSpeedBps: Long? = null,
    val state: String? = null,
    @SerialName("received_bytes_total") val receivedBytesTotal: Long = 0,
    @SerialName("transmitted_bytes_total") val transmittedBytesTotal: Long = 0,
    @SerialName("received_bytes_per_sec") val receivedBytesPerSec: Double = 0.0,
    @SerialName("transmitted_bytes_per_sec") val transmittedBytesPerSec: Double = 0.0,
) {
    // The wire field is reserved in Java/Kotlin, so it is mapped explicitly.
    // Kept as a computed alias to avoid leaking the mangled name into the UI.
    val name: String get() = interfaceName
}

@Serializable
data class DiskSnapshot(
    val name: String = "",
    @SerialName("mount_point") val mountPoint: String = "",
    @SerialName("file_system") val fileSystem: String? = null,
    val kind: String? = null,
    val id: String? = null,
    @SerialName("total_bytes") val totalBytes: Long = 0,
    @SerialName("used_bytes") val usedBytes: Long = 0,
    @SerialName("available_bytes") val availableBytes: Long = 0,
    @SerialName("removable") val isRemovable: Boolean = false,
    @SerialName("read_only") val isReadOnly: Boolean = false,
    @SerialName("read_bytes_total") val readBytesTotal: Long? = null,
    @SerialName("written_bytes_total") val writtenBytesTotal: Long? = null,
    @SerialName("read_bytes_per_sec") val readBytesPerSec: Double? = null,
    @SerialName("written_bytes_per_sec") val writtenBytesPerSec: Double? = null,
)

@Serializable
data class BatterySnapshot(
    val id: String = "",
    val state: String? = null,
    val percentage: Double? = null,
    @SerialName("energy_now_wh") val energyNowWh: Double? = null,
    @SerialName("energy_full_wh") val energyFullWh: Double? = null,
    @SerialName("power_watts") val powerWatts: Double? = null,
    @SerialName("voltage_volts") val voltageVolts: Double? = null,
    @SerialName("time_to_empty_secs") val timeToEmptySecs: Long? = null,
    @SerialName("time_to_full_secs") val timeToFullSecs: Long? = null,
)

@Serializable
data class ComponentSnapshot(
    val id: String? = null,
    val label: String = "",
    @SerialName("temperature_celsius") val temperatureCelsius: Double? = null,
    @SerialName("max_celsius") val maxCelsius: Double? = null,
    @SerialName("critical_celsius") val criticalCelsius: Double? = null,
)

@Serializable
data class ProcessInfo(
    val pid: Int = 0,
    @SerialName("parent_pid") val parentPid: Int? = null,
    val name: String = "",
    val status: String = "unknown",
    @SerialName("cpu_percent") val cpuPercent: Double = 0.0,
    @SerialName("memory_bytes") val memoryBytes: Long = 0,
    @SerialName("virtual_memory_bytes") val virtualMemoryBytes: Long = 0,
    @SerialName("start_time") val startTime: String? = null,
    @SerialName("run_time_secs") val runTimeSecs: Long = 0,
    val executable: String? = null,
    val user: String? = null,
    val cmdline: String? = null,
    @SerialName("gpu_percent") val gpuPercent: Double? = null,
    @SerialName("gpu_memory_bytes") val gpuMemoryBytes: Long? = null,
)

@Serializable
data class ProcessSnapshot(
    val total: Int = 0,
    val items: List<ProcessInfo> = emptyList(),
)

@Serializable
data class ProcessPage(
    val total: Int = 0,
    val offset: Int = 0,
    val limit: Int = 0,
    val items: List<ProcessInfo> = emptyList(),
)

@Serializable
data class AppGroup(
    val id: String = "",
    val name: String = "",
    val executable: String? = null,
    val pids: List<Int> = emptyList(),
    @SerialName("process_count") val processCount: Int = 0,
    @SerialName("cpu_percent") val cpuPercent: Double = 0.0,
    @SerialName("memory_bytes") val memoryBytes: Long = 0,
    @SerialName("gpu_percent") val gpuPercent: Double? = null,
)

@Serializable
data class InfoResponse(
    @SerialName("api_version") val apiVersion: String = "",
    val service: ServiceInfo = ServiceInfo(),
    @SerialName("host_id") val hostId: String = "",
    @SerialName("schema_version") val schemaVersion: Int = 0,
    @SerialName("snapshot_id") val snapshotId: Long = 0,
    @SerialName("snapshot_age_secs") val snapshotAgeSecs: Long? = null,
    @SerialName("started_at") val startedAt: String = "",
    @SerialName("generated_at") val generatedAt: String? = null,
    val host: HostInfo = HostInfo(),
    val collectors: List<CollectorStatus> = emptyList(),
    val capabilities: List<String> = emptyList(),
)

@Serializable
data class ServiceInfo(
    val name: String = "",
    val version: String = "",
)

@Serializable
data class CollectorStatus(
    val id: String = "",
    val version: String = "",
    @SerialName("interval_ms") val intervalMs: Long = 0,
    val status: String = "unknown",
    @SerialName("consecutive_failures") val consecutiveFailures: Int = 0,
    @SerialName("last_error") val lastError: String? = null,
    @SerialName("last_success") val lastSuccess: String? = null,
)

@Serializable
data class PairRequest(
    val code: String,
    @SerialName("device_name") val deviceName: String,
)

@Serializable
data class PairResponse(
    @SerialName("token_type") val tokenType: String = "Bearer",
    val token: String = "",
    val device: DeviceDto = DeviceDto(),
    val scopes: List<String> = emptyList(),
    @SerialName("expires_at") val expiresAt: String? = null,
)

@Serializable
data class DeviceDto(
    val id: String = "",
    val name: String = "",
    val scopes: List<String> = emptyList(),
    @SerialName("created_at") val createdAt: String = "",
    @SerialName("last_seen_at") val lastSeenAt: String = "",
    @SerialName("revoked_at") val revokedAt: String? = null,
)

@Serializable
data class ProblemDetails(
    val type: String = "",
    val title: String = "",
    val status: Int = 0,
    val detail: String = "",
    @SerialName("request_id") val requestId: String? = null,
)

@Serializable
data class HealthResponse(
    val status: String = "",
    val version: String = "",
    @SerialName("uptime_secs") val uptimeSecs: Long = 0,
)

@Serializable
data class ReadyResponse(
    val status: String = "",
    @SerialName("snapshot_age_secs") val snapshotAgeSecs: Long = 0,
)

@Serializable
data class QrPayload(
    val v: Int = 0,
    val url: String = "",
    @SerialName("fingerprint_sha256") val fingerprintSha256: String = "",
    val code: String = "",
)
