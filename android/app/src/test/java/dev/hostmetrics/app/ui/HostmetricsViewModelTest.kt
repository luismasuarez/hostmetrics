package dev.hostmetrics.app.ui

import dev.hostmetrics.app.data.MetricsSource
import dev.hostmetrics.app.data.model.CpuCore
import dev.hostmetrics.app.data.model.CpuSnapshot
import dev.hostmetrics.app.data.model.HostInfo
import dev.hostmetrics.app.data.model.InfoResponse
import dev.hostmetrics.app.data.model.MemorySnapshot
import dev.hostmetrics.app.data.model.ReadyResponse
import dev.hostmetrics.app.data.model.Snapshot
import dev.hostmetrics.app.net.ApiErrorKind
import dev.hostmetrics.app.net.ApiException
import dev.hostmetrics.app.net.PairingResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class HostmetricsViewModelTest {
    @Before
    fun setUp() {
        Dispatchers.setMain(UnconfinedTestDispatcher())
    }

    @After
    fun tearDown() {
        Dispatchers.resetMain()
    }

    @Test
    fun startsUnpairedWithoutStoredCredentials() = runTest {
        val source = FakeSource()
        val viewModel = HostmetricsViewModel(source, autoRefresh = false)
        assertFalse(viewModel.state.value.paired)
        assertFalse(source.connected)
    }

    @Test
    fun pairsAndLoadsTheFirstSnapshot() = runTest {
        val source = FakeSource()
        val viewModel = HostmetricsViewModel(source, autoRefresh = false)
        viewModel.setPairingUrl("https://host:7878")
        viewModel.setPairingFingerprint(FINGERPRINT)
        viewModel.setPairingCode("A1B2C3D4E5F6")
        viewModel.setDeviceName("Pixel")
        viewModel.pair()

        assertTrue(viewModel.state.value.paired)
        assertTrue(source.paired)
        assertEquals("Pixel", viewModel.state.value.deviceName)
        assertEquals("https://host:7878/", viewModel.state.value.serverUrl)

        viewModel.refresh()
        val state = viewModel.state.value
        assertNotNull(state.snapshot)
        assertEquals("host", state.snapshot?.host?.hostname)
        assertEquals(1, state.cpuHistory.size)

        viewModel.rotateToken()
        assertTrue(viewModel.state.value.notice?.contains("Token rotado") == true)
    }

    @Test
    fun authFailureReturnsToPairing() = runTest {
        val source = FakeSource().apply { failWith = ApiException(ApiErrorKind.UNAUTHORIZED) }
        val viewModel = HostmetricsViewModel(source, autoRefresh = false)
        viewModel.refresh()
        assertFalse(viewModel.state.value.paired)
        assertTrue(viewModel.state.value.error?.authFailure == true)
    }

    private class FakeSource : MetricsSource {
        var paired = false
        var connected = false
        var failWith: ApiException? = null
        private var url: String? = null
        private var fingerprint: String? = null
        private var deviceName: String? = null

        override fun isPaired(): Boolean = paired
        override fun serverUrl(): String? = url
        override fun fingerprint(): String? = fingerprint
        override fun deviceName(): String? = deviceName
        override fun connect(): Boolean {
            connected = true
            return true
        }

        override fun shutdown() {
            connected = false
        }

        override suspend fun info(): InfoResponse {
            failWith?.let { throw it }
            return InfoResponse(
                apiVersion = "v1",
                hostId = "host-id",
                host = HostInfo(hostname = "host", osName = "Linux"),
                collectors = emptyList(),
                capabilities = listOf("cpu", "memory"),
            )
        }

        override suspend fun snapshot(): Snapshot {
            failWith?.let { throw it }
            return Snapshot(
                schemaVersion = 1,
                snapshotId = 7,
                host = HostInfo(hostname = "host", osName = "Linux"),
                cpu = CpuSnapshot(
                    overallUsagePercent = 25.0,
                    perCore = listOf(CpuCore(id = 0, usagePercent = 25.0, frequencyMhz = 3200)),
                ),
                memory = MemorySnapshot(
                    totalBytes = 100,
                    usedBytes = 40,
                    availableBytes = 60,
                    freeBytes = 50,
                    swapTotalBytes = 0,
                    swapUsedBytes = 0,
                ),
            )
        }

        override suspend fun ready(): ReadyResponse = ReadyResponse(snapshotAgeSecs = 1)
        override fun events(): Flow<Snapshot> = emptyFlow()
        override suspend fun probe(url: String): String = FINGERPRINT

        override suspend fun pair(
            url: String,
            fingerprint: String,
            code: String,
            deviceName: String,
        ): PairingResult {
            this.url = url.trimEnd('/') + "/"
            this.fingerprint = fingerprint
            this.deviceName = deviceName
            paired = true
            connect()
            return PairingResult(
                token = "token",
                deviceId = "device",
                deviceName = deviceName,
                scopes = listOf("read"),
            )
        }

        override suspend fun rotate(): String = "rotated"

        override fun forget() {
            paired = false
            connected = false
            url = null
            fingerprint = null
            deviceName = null
        }
    }

    private companion object {
        const val FINGERPRINT =
            "9f:4a:81:c0:7e:12:00:00:00:00:00:00:00:00:00:00:" +
                "00:00:00:00:00:00:00:00:00:00:00:00:00:00:d8:c2"
    }
}
