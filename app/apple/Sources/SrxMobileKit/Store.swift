import Combine
import Foundation

/// Observable application state binding `SrxMobileBridge`, `GatewayClient`, and Keychain.
@MainActor
public final class SharbhStore: ObservableObject {
    public let bridge: SrxMobileBridge
    public let client: GatewayClient
    public let keychain: SrxKeychainStore

    @Published public var themeId: SrxThemeId = .sharbhDark
    @Published public var cvdSafe: Bool = false
    @Published public var daemonConnected: Bool = false
    @Published public var selectedDiffWorktreeId: String?
    @Published public var lastErrorMessage: String?

    @Published public var worktrees: [WorktreeRecord] = []
    @Published public var runs: [RunRecord] = []
    @Published public var sessions: [LiveSessionInfo] = []
    @Published public var approvals: [PendingApprovalRecord] = []
    @Published public var gates: [GateRecord] = []
    @Published public var pairs: [PairedDeviceRecord] = []
    @Published public var planItems: [PlanListItem] = []
    @Published public var planMermaid: String = ""
    @Published public var swarmEvents: [SwarmEventRecord] = []

    private var sseTask: Task<Void, Never>?

    public init(
        baseUrl: String = "http://127.0.0.1:7840",
        token: String = "",
        tvKiosk: Bool = false,
        bridge: SrxMobileBridge = SrxMobileBridge(),
        keychain: SrxKeychainStore = SrxKeychainStore()
    ) {
        self.bridge = bridge
        self.keychain = keychain
        self.client = GatewayClient(baseUrl: baseUrl, token: token, tvKiosk: tvKiosk)
    }

    deinit {
        sseTask?.cancel()
    }

    public func handleLifecycle(_ phase: SrxLifecyclePhase) {
        do {
            try bridge.setLifecycle(phase)
        } catch {
            lastErrorMessage = error.localizedDescription
        }
    }

    public func updateConnection(baseUrl: String, token: String, persistInKeychain: Bool = false) async {
        client.baseUrl = baseUrl
        client.token = token
        if persistInKeychain && !token.isEmpty {
            try? keychain.storeToken(account: "gateway", token: token)
        }
        await refresh()
        startSse()
    }

    public nonisolated static func nextWorktreeCardState(_ current: String) -> String {
        switch current {
        case "todo":
            return "in-progress"
        case "in-progress":
            return "in-review"
        case "in-review":
            return "completed"
        default:
            return "todo"
        }
    }

    public func refresh() async {
        do {
            let health = try await client.health()
            let connected = (health["daemon_connected"] as? Bool) == true
            daemonConnected = connected
            guard connected, !client.token.isEmpty else { return }

            async let wt = client.listWorktrees()
            async let rn = client.listRuns()
            async let ss = client.listSessions()
            async let ap = client.listApprovals()
            async let pr = client.listPairs()

            let (worktreesRes, runsRes, sessionsRes, approvalsRes, pairsRes) = try await (wt, rn, ss, ap, pr)
            worktrees = worktreesRes
            runs = runsRes
            sessions = sessionsRes
            approvals = approvalsRes
            pairs = pairsRes
            var allGates: [GateRecord] = []
            for run in runsRes {
                if allGates.count >= 128 { break }
                if let runGates = try? await client.listGates(runId: run.id) {
                    allGates.append(contentsOf: runGates)
                }
            }
            gates = Array(allGates.prefix(128))
            if let planResp = try? await client.listPlanItems() {
                planItems = planResp.items
            }
            if let graphResp = try? await client.planGraph() {
                planMermaid = graphResp.mermaid
            }
            lastErrorMessage = nil
        } catch {
            daemonConnected = false
            lastErrorMessage = error.localizedDescription
        }
    }

    public func startSse() {
        sseTask?.cancel()
        guard !client.token.isEmpty else { return }
        sseTask = Task { [weak self] in
            guard let self else { return }
            do {
                for try await snapshot in self.client.connectSse() {
                    if Task.isCancelled { break }
                    self.daemonConnected = true
                    self.worktrees = snapshot.worktrees
                    self.runs = snapshot.runs
                    self.sessions = snapshot.sessions
                    self.approvals = snapshot.approvals
                    if !snapshot.planItems.isEmpty || !self.planItems.isEmpty {
                        self.planItems = snapshot.planItems
                    }
                    if !snapshot.planMermaid.isEmpty {
                        self.planMermaid = snapshot.planMermaid
                    }
                    if !snapshot.swarmEvents.isEmpty {
                        self.swarmEvents = snapshot.swarmEvents
                    }
                }
            } catch {
                if !Task.isCancelled {
                    self.daemonConnected = false
                }
            }
        }
    }

    public func decideApproval(id: String, allow: Bool, requireBiometric: Bool = true) async {
        do {
            if allow && requireBiometric {
                try await keychain.authenticateBiometric(reason: "Approve protected Sharbh agent action")
            }
            _ = try await client.decideApproval(approvalId: id, allow: allow)
            await refresh()
        } catch {
            lastErrorMessage = error.localizedDescription
        }
    }
}
