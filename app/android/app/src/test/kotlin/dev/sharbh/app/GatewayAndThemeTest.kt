package dev.sharbh.app

import dev.sharbh.app.net.GatewayClient
import dev.sharbh.app.net.PlanDetailResp
import dev.sharbh.app.net.PlanGraphResp
import dev.sharbh.app.net.PlanMutationResp
import dev.sharbh.app.theme.SrxThemeId
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class GatewayAndThemeTest {
    @Test
    fun all22ThemesAndLegacyAliasesResolve() {
        assertEquals(22, SrxThemeId.entries.size)
        assertEquals(SrxThemeId.PATRA_LIGHT, SrxThemeId.fromSlug("parchment"))
        assertEquals(SrxThemeId.SHUNYA_DARK, SrxThemeId.fromSlug("oled"))
        assertEquals(SrxThemeId.SANDHYA_DARK, SrxThemeId.fromSlug("twilight"))
        assertEquals(SrxThemeId.SHARBH_LIGHT, SrxThemeId.fromSlug("light"))
        assertEquals(SrxThemeId.SHARBH_DARK, SrxThemeId.fromSlug("unknown"))
    }

    @Test
    fun tvKioskRejectsMutations() {
        val client = GatewayClient(baseUrl = "http://127.0.0.1:7840", token = "tok", tvKiosk = true)
        assertThrows(IllegalStateException::class.java) { client.createWorktree("blocked") }
        assertThrows(IllegalStateException::class.java) { client.decideApproval("a1", true) }
        assertThrows(IllegalStateException::class.java) { client.createPlanTask("T-1", "Blocked") }
        assertThrows(IllegalStateException::class.java) { client.updatePlanTask("T-1", title = "Blocked Edit") }
        assertThrows(IllegalStateException::class.java) { client.deletePlanTask("T-1") }
    }

    @Test
    fun planDetailAndMutationDeletedDecoding() {
        val detailJson = JSONObject(
            """
            {
              "item": {
                "key": "t-alpha",
                "kind": "task",
                "title": "Alpha task",
                "status": "todo",
                "priority": "p1",
                "depends_on": [],
                "labels": ["plan"],
                "content_blake3_hex": "deadbeef"
              },
              "body_markdown": "# Alpha\nBody text.",
              "truncated": true
            }
            """.trimIndent(),
        )
        val detail = PlanDetailResp.fromJson(detailJson)
        assertEquals("t-alpha", detail.item.key)
        assertEquals("# Alpha\nBody text.", detail.bodyMarkdown)
        assertTrue(detail.truncated)

        val deleted = PlanMutationResp.fromJson(
            JSONObject(
                """
                {
                  "item": {"key": "t-alpha", "title": "Alpha task"},
                  "readme_synced": true,
                  "deleted": true
                }
                """.trimIndent(),
            ),
        )
        assertTrue(deleted.readmeSynced)
        assertTrue(deleted.deleted)

        val updated = PlanMutationResp.fromJson(
            JSONObject(
                """
                {
                  "item": {"key": "t-alpha", "title": "Alpha task"},
                  "readme_synced": false
                }
                """.trimIndent(),
            ),
        )
        assertFalse(updated.readmeSynced)
        assertFalse(updated.deleted)
    }

    @Test
    fun sseSnapshotParsingHandlesSnapshotAndIgnoresHeartbeat() {
        val block = """
            event: snapshot
            data: {"worktrees":[],"runs":[],"sessions":[],"approvals":[{"id":"ap1","title":"Push","scope":"git","status":"pending"}]}
        """.trimIndent()
        val snap = GatewayClient.parseSseSnapshotBlock(block)
        assertNotNull(snap)
        assertEquals(1, snap?.pendingApprovalCount)
        assertNull(GatewayClient.parseSseSnapshotBlock("event: heartbeat\ndata: {}"))
    }

    @Test
    fun mermaidDagStripsUnsafeDirectives() {
        val resp = PlanGraphResp(
            mermaid = """
                ```mermaid
                flowchart TD
                  click A "javascript:alert(1)"
                  A["[done] Foundation"] --> B["[in_progress] Mobile"]
                  B --> C["[todo] Release"]
                ```
            """.trimIndent(),
        )
        val dag = resp.parseDag()
        assertEquals(3, dag.nodes.size)
        assertEquals(2, dag.edges.size)
        assertEquals(0, dag.cycleEdges)
        assertFalse(dag.sanitizedMermaid.lowercase().contains("javascript:"))
    }
}
