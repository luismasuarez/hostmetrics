package dev.hostmetrics.app.data.model

import dev.hostmetrics.app.net.ApiClient
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DtoTest {
    @Test
    fun decodesASnapshotWithAdditiveFields() {
        val json = """
            {
              "schema_version": 1,
              "snapshot_id": 42,
              "captured_at": "2026-12-09T00:00:00Z",
              "host": {
                "hostname": "host",
                "os_name": "Linux",
                "os_version": "7.0",
                "kernel_version": "7.0.0",
                "arch": "x86_64",
                "uptime_secs": 60
              },
              "cpu": {"overall_usage_percent": 12.5, "per_core": []},
              "memory": {"total_bytes": 100, "used_bytes": 40, "available_bytes": 60, "free_bytes": 50},
              "apps": [{"id": "demo", "name": "Demo", "pids": [1], "process_count": 1, "cpu_percent": 1.0, "memory_bytes": 2}],
              "future_section": {"ignored": true}
            }
        """.trimIndent()
        val snapshot = ApiClient.DEFAULT_JSON.decodeFromString<Snapshot>(json)
        assertEquals(1, snapshot.schemaVersion)
        assertEquals(42, snapshot.snapshotId)
        assertEquals("host", snapshot.host.hostname)
        assertEquals(12.5, snapshot.cpu?.overallUsagePercent ?: 0.0, 0.001)
        assertEquals(1, snapshot.apps.size)
        assertNull(snapshot.gpus.firstOrNull())
    }

    @Test
    fun decodesProblemDetailsAndPairingResponse() {
        val problem = ApiClient.DEFAULT_JSON.decodeFromString<ProblemDetails>(
            """{"type":"urn:hostmetrics:problem:unauthorized","title":"Unauthorized","status":401,"detail":"bad token","request_id":"r1"}""",
        )
        assertEquals(401, problem.status)
        assertEquals("r1", problem.requestId)

        val paired = ApiClient.DEFAULT_JSON.decodeFromString<PairResponse>(
            """{"token_type":"Bearer","token":"abc","device":{"id":"d1","name":"Pixel","scopes":["read"],"created_at":"2026-12-09T00:00:00Z","last_seen_at":"2026-12-09T00:00:00Z"},"scopes":["read"]}""",
        )
        assertEquals("abc", paired.token)
        assertEquals("Pixel", paired.device.name)
        assertTrue(paired.scopes.contains("read"))
    }
}
