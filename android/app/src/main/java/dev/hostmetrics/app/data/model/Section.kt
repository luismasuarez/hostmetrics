package dev.hostmetrics.app.data.model

/** Sections exposed both by the snapshot and by dedicated endpoints. */
enum class Section(val path: String) {
    CPU("cpu"),
    MEMORY("memory"),
    GPUS("gpus"),
    NETWORKS("networks"),
    DISKS("disks"),
    BATTERIES("batteries"),
    COMPONENTS("components"),
    APPS("apps"),
}

sealed interface SectionData {
    data class Cpu(val value: CpuSnapshot?) : SectionData
    data class Memory(val value: MemorySnapshot?) : SectionData
    data class Gpus(val items: List<GpuSnapshot>) : SectionData
    data class Networks(val items: List<NetworkSnapshot>) : SectionData
    data class Disks(val items: List<DiskSnapshot>) : SectionData
    data class Batteries(val items: List<BatterySnapshot>) : SectionData
    data class Components(val items: List<ComponentSnapshot>) : SectionData
    data class Apps(val items: List<AppGroup>) : SectionData
}
