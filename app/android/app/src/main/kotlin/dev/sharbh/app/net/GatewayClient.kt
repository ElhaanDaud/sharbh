package dev.sharbh.app.net

import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONArray
import org.json.JSONObject

/** Authenticated REST, SSE, and WebSocket client for `srx-relay gateway`. */
class GatewayClient(
    var baseUrl: String,
    var token: String,
    var tvKiosk: Boolean = false,
    private val httpClient: OkHttpClient = OkHttpClient(),
) {
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()
    private val cleanBase: String
        get() = baseUrl.trimEnd('/')

    private fun ensureWritable() {
        check(!tvKiosk) { "TV kiosk mode is read-only" }
    }

    private fun buildUrl(path: String, query: Map<String, String> = emptyMap()): String {
        val builder = "$cleanBase$path".toHttpUrl().newBuilder()
        query.forEach { (k, v) -> builder.addQueryParameter(k, v) }
        return builder.build().toString()
    }

    private fun getRaw(path: String, query: Map<String, String> = emptyMap(), auth: Boolean = true): String {
        val req = Request.Builder().url(buildUrl(path, query))
        if (auth && token.isNotEmpty()) {
            req.addHeader("Authorization", "Bearer $token")
        }
        httpClient.newCall(req.build()).execute().use { resp ->
            val body = resp.body?.string().orEmpty()
            check(resp.isSuccessful) { "GET $path failed (${resp.code}): $body" }
            return body
        }
    }

    private fun postRaw(path: String, body: JSONObject, allowInKiosk: Boolean = false): String {
        if (!allowInKiosk) ensureWritable()
        val req = Request.Builder()
            .url(buildUrl(path))
            .post(body.toString().toRequestBody(jsonMedia))
            .addHeader("Content-Type", "application/json")
        if (token.isNotEmpty()) {
            req.addHeader("Authorization", "Bearer $token")
        }
        httpClient.newCall(req.build()).execute().use { resp ->
            val raw = resp.body?.string().orEmpty()
            check(resp.isSuccessful) { "POST $path failed (${resp.code}): $raw" }
            return raw
        }
    }

    fun health(): JSONObject = JSONObject(getRaw("/api/v1/health", auth = false))
    fun status(): JSONObject = JSONObject(getRaw("/api/v1/status"))

    fun listWorktrees(): List<WorktreeRecord> = parseArray(getRaw("/api/v1/worktrees"), WorktreeRecord::fromJson)

    fun createWorktree(slug: String, branch: String? = null, baseRef: String? = null): WorktreeRecord {
        val payload = JSONObject().put("slug", slug).put("cow_seed", false)
        if (branch != null) payload.put("branch", branch)
        if (baseRef != null) payload.put("base_ref", baseRef)
        return WorktreeRecord.fromJson(JSONObject(postRaw("/api/v1/worktrees", payload)))
    }

    fun updateWorktreeCard(id: String, cardState: String): WorktreeRecord =
        WorktreeRecord.fromJson(
            JSONObject(postRaw("/api/v1/worktrees/card", JSONObject().put("id", id).put("card_state", cardState))),
        )

    fun removeWorktree(id: String, force: Boolean = false) {
        postRaw("/api/v1/worktrees/remove", JSONObject().put("id", id).put("force", force))
    }

    fun worktreeDiff(id: String, cached: Boolean = false): WorktreeDiffResp =
        WorktreeDiffResp.fromJson(
            JSONObject(
                postRaw(
                    "/api/v1/worktrees/diff",
                    JSONObject().put("id", id).put("cached", cached),
                    allowInKiosk = true,
                ),
            ),
        )

    fun planGraph(): PlanGraphResp = PlanGraphResp.fromJson(JSONObject(getRaw("/api/v1/plan/graph")))
    fun listPlanItems(): PlanListResp = PlanListResp.fromJson(JSONObject(getRaw("/api/v1/plan/items")))
    fun getPlanItem(key: String): PlanDetailResp =
        PlanDetailResp.fromJson(JSONObject(getRaw("/api/v1/plan/item", query = mapOf("key" to key))))

    fun createPlanTask(
        key: String,
        title: String,
        priority: String? = null,
        dependsOn: List<String> = emptyList(),
    ): PlanMutationResp {
        val payload = JSONObject().put("op", "create_task").put("key", key).put("title", title)
        if (priority != null) payload.put("priority", priority)
        if (dependsOn.isNotEmpty()) payload.put("depends_on", JSONArray(dependsOn))
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun updatePlanTask(
        key: String,
        title: String? = null,
        priority: String? = null,
        bodyMarkdown: String? = null,
        expectedBlake3Hex: String? = null,
    ): PlanMutationResp {
        val payload = JSONObject().put("op", "update_task").put("key", key)
        if (title != null) payload.put("title", title)
        if (priority != null) payload.put("priority", priority)
        if (bodyMarkdown != null) payload.put("body_markdown", bodyMarkdown)
        if (expectedBlake3Hex != null) payload.put("expected_blake3_hex", expectedBlake3Hex)
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun deletePlanTask(key: String, expectedBlake3Hex: String? = null): PlanMutationResp {
        val payload = JSONObject().put("op", "delete_task").put("key", key)
        if (expectedBlake3Hex != null) payload.put("expected_blake3_hex", expectedBlake3Hex)
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun mcpStatus(): McpStatusResp = McpStatusResp.fromJson(JSONObject(getRaw("/api/v1/mcp/status")))

    fun probeMcp(serverId: String? = null): McpProbeResp {
        val payload = JSONObject()
        if (serverId != null) payload.put("server_id", serverId)
        return McpProbeResp.fromJson(JSONObject(postRaw("/api/v1/mcp/probe", payload)))
    }

    fun listMcpGrants(sessionId: String? = null, serverId: String? = null): McpGrantsListResp {
        val query = mutableMapOf<String, String>()
        if (sessionId != null) query["session_id"] = sessionId
        if (serverId != null) query["server_id"] = serverId
        return McpGrantsListResp.fromJson(JSONObject(getRaw("/api/v1/mcp/grants", query)))
    }

    fun grantMcpTool(
        sessionId: String,
        serverId: String,
        toolName: String,
        maxRisk: Int = 0,
        ttlSecs: Int = 3600,
    ): McpGrantDto {
        val payload = JSONObject()
            .put("session_id", sessionId)
            .put("server_id", serverId)
            .put("tool_name", toolName)
            .put("max_risk", maxRisk)
            .put("ttl_secs", ttlSecs)
        return McpGrantDto.fromJson(JSONObject(postRaw("/api/v1/mcp/grant", payload)))
    }

    fun revokeMcpTool(
        sessionId: String,
        serverId: String? = null,
        toolName: String? = null,
    ): McpRevokeResp {
        val payload = JSONObject().put("session_id", sessionId)
        if (serverId != null) payload.put("server_id", serverId)
        if (toolName != null) payload.put("tool_name", toolName)
        return McpRevokeResp.fromJson(JSONObject(postRaw("/api/v1/mcp/revoke", payload)))
    }

    fun callMcpTool(
        sessionId: String,
        serverId: String,
        toolName: String,
        argumentsJson: String = "{}",
        agentMode: String = "build",
    ): McpCallResp {
        val payload = JSONObject()
            .put("session_id", sessionId)
            .put("server_id", serverId)
            .put("tool_name", toolName)
            .put("arguments_json", argumentsJson)
            .put("agent_mode", agentMode)
        return McpCallResp.fromJson(JSONObject(postRaw("/api/v1/mcp/call", payload)))
    }

    fun setPlanTaskStatus(key: String, status: String, expectedBlake3Hex: String? = null): PlanMutationResp {
        val payload = JSONObject().put("op", "set_status").put("key", key).put("status", status)
        if (expectedBlake3Hex != null) payload.put("expected_blake3_hex", expectedBlake3Hex)
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun addPlanDependency(key: String, blockerKey: String, expectedBlake3Hex: String? = null): PlanMutationResp {
        val payload = JSONObject().put("op", "add_dep").put("key", key).put("blocker_key", blockerKey)
        if (expectedBlake3Hex != null) payload.put("expected_blake3_hex", expectedBlake3Hex)
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun removePlanDependency(key: String, blockerKey: String, expectedBlake3Hex: String? = null): PlanMutationResp {
        val payload = JSONObject().put("op", "remove_dep").put("key", key).put("blocker_key", blockerKey)
        if (expectedBlake3Hex != null) payload.put("expected_blake3_hex", expectedBlake3Hex)
        return PlanMutationResp.fromJson(JSONObject(postRaw("/api/v1/plan/mutate", payload)))
    }

    fun listRuns(): List<RunRecord> = parseArray(getRaw("/api/v1/runs"), RunRecord::fromJson)

    fun createRun(name: String, worktreeId: String? = null, maxDepth: Int = 4): RunRecord {
        val payload = JSONObject().put("name", name).put("max_depth", maxDepth)
        if (worktreeId != null) payload.put("worktree_id", worktreeId)
        return RunRecord.fromJson(JSONObject(postRaw("/api/v1/runs", payload)))
    }

    fun updateRun(runId: String, status: String): RunRecord =
        RunRecord.fromJson(
            JSONObject(postRaw("/api/v1/runs/update", JSONObject().put("run_id", runId).put("status", status))),
        )

    fun listTasks(runId: String): List<TaskRecord> =
        parseArray(getRaw("/api/v1/tasks", mapOf("run_id" to runId)), TaskRecord::fromJson)

    fun createTask(runId: String, title: String, spec: String = ""): TaskRecord =
        TaskRecord.fromJson(
            JSONObject(
                postRaw(
                    "/api/v1/tasks",
                    JSONObject()
                        .put("run_id", runId)
                        .put("title", title)
                        .put("spec", spec)
                        .put("depends_on", JSONArray()),
                ),
            ),
        )

    fun updateTask(taskId: String, status: String, note: String? = null): TaskRecord {
        val payload = JSONObject().put("task_id", taskId).put("status", status)
        if (note != null) payload.put("note", note)
        return TaskRecord.fromJson(JSONObject(postRaw("/api/v1/tasks/update", payload)))
    }

    fun startWorker(runId: String, taskId: String, agent: String): JSONObject = JSONObject(
        postRaw(
            "/api/v1/workers/start",
            JSONObject()
                .put("run_id", runId)
                .put("task_id", taskId)
                .put("agent", agent)
                .put("command", JSONArray())
                .put("parent_depth", 0),
        ),
    )

    fun finishWorker(taskId: String, dispatchId: String, outcome: String, summary: String): JSONObject = JSONObject(
        postRaw(
            "/api/v1/workers/done",
            JSONObject()
                .put("task_id", taskId)
                .put("dispatch_id", dispatchId)
                .put("outcome", outcome)
                .put("summary", summary),
        ),
    )

    fun sendInbox(runId: String, sender: String, recipient: String, body: String) {
        postRaw(
            "/api/v1/inbox/send",
            JSONObject()
                .put("run_id", runId)
                .put("sender", sender)
                .put("recipient", recipient)
                .put("body", body),
        )
    }

    fun checkInbox(runId: String, recipient: String, markRead: Boolean = false): JSONArray = JSONArray(
        postRaw(
            "/api/v1/inbox/check",
            JSONObject()
                .put("run_id", runId)
                .put("recipient", recipient)
                .put("mark_read", markRead),
            allowInKiosk = true,
        ),
    )

    fun listGates(runId: String): List<GateRecord> =
        parseArray(getRaw("/api/v1/gates", mapOf("run_id" to runId)), GateRecord::fromJson)

    fun createGate(runId: String, question: String, options: List<String>): GateRecord = GateRecord.fromJson(
        JSONObject(
            postRaw(
                "/api/v1/gates",
                JSONObject().put("run_id", runId).put("question", question).put("options", JSONArray(options)),
            ),
        ),
    )

    fun resolveGate(gateId: String, decision: String, actor: String = "android-operator"): JSONObject = JSONObject(
        postRaw(
            "/api/v1/gates/resolve",
            JSONObject().put("gate_id", gateId).put("actor", actor).put("decision", decision),
        ),
    )

    fun listSessions(): List<LiveSessionInfo> = parseArray(getRaw("/api/v1/sessions"), LiveSessionInfo::fromJson)

    fun spawnSession(worktreeId: String? = null, program: String? = null): LiveSessionInfo {
        val payload = JSONObject().put("args", JSONArray()).put("cols", 100).put("rows", 30)
        if (worktreeId != null) payload.put("worktree_id", worktreeId)
        if (program != null) payload.put("program", program)
        return LiveSessionInfo.fromJson(JSONObject(postRaw("/api/v1/sessions", payload)))
    }

    fun writeSession(sessionId: String, dataUtf8: String) {
        postRaw("/api/v1/sessions/write", JSONObject().put("session_id", sessionId).put("data_utf8", dataUtf8))
    }

    fun readSession(sessionId: String, afterSeq: Int = 0): JSONObject = JSONObject(
        postRaw(
            "/api/v1/sessions/read",
            JSONObject().put("session_id", sessionId).put("after_seq", afterSeq),
            allowInKiosk = true,
        ),
    )

    fun resizeSession(sessionId: String, cols: Int, rows: Int) {
        postRaw("/api/v1/sessions/resize", JSONObject().put("session_id", sessionId).put("cols", cols).put("rows", rows))
    }

    fun killSession(sessionId: String) {
        postRaw("/api/v1/sessions/kill", JSONObject().put("session_id", sessionId))
    }

    fun listApprovals(): List<PendingApprovalRecord> =
        parseArray(getRaw("/api/v1/approvals"), PendingApprovalRecord::fromJson)

    fun decideApproval(
        approvalId: String,
        allow: Boolean,
        actor: String = "android-operator",
    ): PendingApprovalRecord = PendingApprovalRecord.fromJson(
        JSONObject(
            postRaw(
                "/api/v1/approvals/decide",
                JSONObject().put("approval_id", approvalId).put("allow", allow).put("actor", actor),
            ),
        ),
    )

    fun listPairs(): List<PairedDeviceRecord> = parseArray(getRaw("/api/v1/pairs"), PairedDeviceRecord::fromJson)

    fun createPair(surface: String, ttlSecs: Int = 120): PairedDeviceRecord = PairedDeviceRecord.fromJson(
        JSONObject(postRaw("/api/v1/pairs", JSONObject().put("surface", surface).put("ttl_secs", ttlSecs))),
    )

    fun revokePair(deviceId: String) {
        postRaw("/api/v1/pairs/revoke", JSONObject().put("device_id", deviceId))
    }

    fun openSseCall(): okhttp3.Call {
        val query = if (token.isNotEmpty()) mapOf("token" to token) else emptyMap()
        val req = Request.Builder().url(buildUrl("/api/v1/events/sse", query)).build()
        return httpClient.newCall(req)
    }

    fun readSse(call: okhttp3.Call, onSnapshot: (GatewaySnapshot) -> Unit): Response {
        val resp = call.execute()
        check(resp.isSuccessful) { "SSE connect failed (${resp.code})" }
        val source = resp.body?.source() ?: return resp
        val block = StringBuilder()
        while (!call.isCanceled() && !source.exhausted()) {
            val line = source.readUtf8Line() ?: break
            if (line.isEmpty()) {
                parseSseSnapshotBlock(block.toString())?.let(onSnapshot)
                block.setLength(0)
            } else {
                block.append(line).append('\n')
            }
        }
        return resp
    }

    fun connectSse(onSnapshot: (GatewaySnapshot) -> Unit): Response = readSse(openSseCall(), onSnapshot)

    fun close() {
        httpClient.dispatcher.cancelAll()
        httpClient.dispatcher.executorService.shutdown()
        httpClient.connectionPool.evictAll()
    }

    fun connectTerminalWs(sessionId: String, listener: WebSocketListener): WebSocket {
        val wsBase = cleanBase
            .replaceFirst("https://", "wss://")
            .replaceFirst("http://", "ws://")
        val query = buildMap {
            put("id", sessionId)
            if (token.isNotEmpty()) put("token", token)
        }
        val req = Request.Builder()
            .url("$wsBase/api/v1/sessions/ws".replaceFirst("wss://", "https://").replaceFirst("ws://", "http://")
                .toHttpUrl().newBuilder()
                .apply { query.forEach { (k, v) -> addQueryParameter(k, v) } }
                .build()
                .toString()
                .replaceFirst("https://", "wss://")
                .replaceFirst("http://", "ws://"))
            .build()
        return httpClient.newWebSocket(req, listener)
    }

    private fun <T> parseArray(raw: String, mapper: (JSONObject) -> T): List<T> {
        val arr = JSONArray(raw)
        return (0 until arr.length()).mapNotNull { idx -> arr.optJSONObject(idx)?.let(mapper) }
    }

    companion object {
        fun parseSseSnapshotBlock(block: String): GatewaySnapshot? {
            var eventName: String? = null
            val dataLines = mutableListOf<String>()
            for (rawLine in block.split('\n')) {
                val line = rawLine.trimEnd('\r')
                if (line.startsWith("event:")) {
                    eventName = line.substring(6).trim()
                } else if (line.startsWith("data:")) {
                    dataLines.add(line.substring(5).trim())
                }
            }
            if (eventName != "snapshot" || dataLines.isEmpty()) return null
            return GatewaySnapshot.fromJson(JSONObject(dataLines.joinToString("\n")))
        }
    }
}
