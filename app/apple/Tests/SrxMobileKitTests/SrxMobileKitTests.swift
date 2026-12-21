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
