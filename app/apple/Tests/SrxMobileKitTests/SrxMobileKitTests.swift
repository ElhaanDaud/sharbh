import XCTest
@testable import SrxMobileKit
@testable import SrxNotificationService

final class SrxMobileKitTests: XCTestCase {
    func testLiveCAbiLifecycleAndVersion() throws {
        XCTAssertEqual(SrxMobileBridge.abiVersion(), 1)
        let bridge = SrxMobileBridge()
        XCTAssertTrue(bridge.isOpen)

        for phase in SrxLifecyclePhase.allCases {
            try bridge.setLifecycle(phase)
            let event = try bridge.pollEvent()
            XCTAssertNotNil(event, "Expected lifecycle event for \(phase)")
        }

        bridge.close()
        XCTAssertFalse(bridge.isOpen)
        XCTAssertThrowsError(try bridge.setLifecycle(.foreground))
    }

    func testAll22ThemesAndLegacyAliases() {
        XCTAssertEqual(SrxThemeId.allCases.count, 22)
        XCTAssertEqual(SrxThemeId.fromSlug("parchment"), .patraLight)
        XCTAssertEqual(SrxThemeId.fromSlug("oled"), .shunyaDark)
        XCTAssertEqual(SrxThemeId.fromSlug("twilight"), .sandhyaDark)
        XCTAssertEqual(SrxThemeId.fromSlug("light"), .sharbhLight)
        XCTAssertEqual(SrxThemeId.fromSlug("unknown-value"), .sharbhDark)
    }

    func testTvKioskRejectsMutations() async {
        let client = GatewayClient(baseUrl: "http://127.0.0.1:7840", token: "tok", tvKiosk: true)
        do {
            _ = try await client.createWorktree(slug: "blocked")
            XCTFail("Expected readOnlyTvKiosk error")
        } catch {
            XCTAssertEqual(error as? GatewayError, .readOnlyTvKiosk)
        }

        do {
            _ = try await client.decideApproval(approvalId: "a1", allow: true)
            XCTFail("Expected readOnlyTvKiosk error")
        } catch {
            XCTAssertEqual(error as? GatewayError, .readOnlyTvKiosk)
        }

        do {
            _ = try await client.createPlanTask(key: "T-1", title: "Blocked")
            XCTFail("Expected readOnlyTvKiosk error")
        } catch {
            XCTAssertEqual(error as? GatewayError, .readOnlyTvKiosk)
        }

        do {
            _ = try await client.updatePlanTask(key: "T-1", title: "Blocked Edit")
            XCTFail("Expected readOnlyTvKiosk error")
        } catch {
            XCTAssertEqual(error as? GatewayError, .readOnlyTvKiosk)
        }

        do {
            _ = try await client.deletePlanTask(key: "T-1")
            XCTFail("Expected readOnlyTvKiosk error")
        } catch {
            XCTAssertEqual(error as? GatewayError, .readOnlyTvKiosk)
        }
    }

    func testPlanDetailAndDeleteResponseDecoding() throws {
        let decoder = JSONDecoder()
        let detailJson = Data("""
        {
          "item": {
            "key": "t-alpha",
            "kind": "task",
            "title": "Alpha task",
            "status": "todo",
            "priority": "p1",
            "epic": null,
            "depends_on": [],
            "labels": ["plan"],
            "content_blake3_hex": "deadbeef"
          },
          "body_markdown": "# Alpha\\nBody text.",
          "truncated": true
        }
        """.utf8)
        let detail = try decoder.decode(PlanDetailResp.self, from: detailJson)
        XCTAssertEqual(detail.item.key, "t-alpha")
        XCTAssertEqual(detail.bodyMarkdown, "# Alpha\nBody text.")
        XCTAssertTrue(detail.truncated)

        let deletedJson = Data("""
        {
          "item": {
            "key": "t-alpha",
            "kind": "task",
            "title": "Alpha task",
            "status": "todo",
            "priority": "p1",
            "epic": null,
            "depends_on": [],
            "labels": [],
            "content_blake3_hex": "deadbeef"
          },
          "readme_synced": true,
          "deleted": true
        }
        """.utf8)
        let deleted = try decoder.decode(PlanMutationResp.self, from: deletedJson)
        XCTAssertTrue(deleted.readmeSynced)
        XCTAssertTrue(deleted.deleted)

        let updatedJson = Data("""
        {
          "item": {
            "key": "t-alpha",
            "kind": "task",
            "title": "Alpha task",
            "status": "todo",
            "priority": "p0",
            "epic": null,
            "depends_on": [],
            "labels": [],
            "content_blake3_hex": "cafebabe"
          },
          "readme_synced": false
        }
        """.utf8)
        let updated = try decoder.decode(PlanMutationResp.self, from: updatedJson)
        XCTAssertFalse(updated.readmeSynced)
        XCTAssertFalse(updated.deleted)
    }

    func testSseSnapshotParsing() {
        let block = """
        event: snapshot
        data: {"worktrees":[],"runs":[],"sessions":[],"approvals":[{"id":"ap1","title":"Push","scope":"git","status":"pending"}]}
        """
        let snap = GatewayClient.parseSseSnapshotBlock(block)
        XCTAssertNotNil(snap)
        XCTAssertEqual(snap?.pendingApprovalCount, 1)
        XCTAssertNil(GatewayClient.parseSseSnapshotBlock("event: heartbeat\ndata: {}"))
    }

    func testPlanMermaidDagParsingAndSanitization() {
        let resp = PlanGraphResp(mermaid: """
        ```mermaid
        flowchart TD
          click A "javascript:alert(1)"
          A["[done] Foundation"] --> B["[in_progress] Mobile"]
          B --> C["[todo] Release"]
        ```
        """)
        let dag = resp.parseDag()
        XCTAssertEqual(dag.nodes.count, 3)
        XCTAssertEqual(dag.edges.count, 2)
        XCTAssertEqual(dag.cycleEdges, 0)
        XCTAssertFalse(dag.sanitizedMermaid.lowercased().contains("javascript:"))
    }

    func testPushNotificationProcessorRespectsCeiling() {
        let valid = Data(repeating: 0xAA, count: 128)
        XCTAssertEqual(
            SrxPushNotificationProcessor.prepareWakeSummary(sealedPayload: valid),
            "Protected Sharbh action awaiting review"
        )
        let oversized = Data(repeating: 0xBB, count: SrxPushNotificationProcessor.maxPushBoxBytes + 1)
        XCTAssertEqual(
            SrxPushNotificationProcessor.prepareWakeSummary(sealedPayload: oversized),
            "Sharbh update available"
        )
    }
}
