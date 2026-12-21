package dev.sharbh.app.ui

import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.sharbh.app.net.GatewayClient
import dev.sharbh.app.net.LiveSessionInfo
import dev.sharbh.app.net.McpCallResp
import dev.sharbh.app.net.McpGrantDto
import dev.sharbh.app.net.McpStatusResp
import dev.sharbh.app.net.PendingApprovalRecord
import dev.sharbh.app.net.PlanDetailResp
import dev.sharbh.app.net.PlanGraphResp
import dev.sharbh.app.net.PlanListItem
import dev.sharbh.app.net.RunRecord
import dev.sharbh.app.net.SwarmEventRecord
import dev.sharbh.app.net.WorktreeRecord
import dev.sharbh.app.theme.SrxPalette
import dev.sharbh.app.theme.SrxThemeId

@Composable
fun SharbhApp(
    client: GatewayClient,
    worktrees: List<WorktreeRecord>,
    runs: List<RunRecord>,
    sessions: List<LiveSessionInfo>,
    approvals: List<PendingApprovalRecord>,
    daemonConnected: Boolean,
    onApproveBiometric: (String, Boolean) -> Unit,
) {
    var themeId by remember { mutableStateOf(SrxThemeId.SHARBH_DARK) }
    var cvdSafe by remember { mutableStateOf(false) }
    var selectedTab by remember { mutableIntStateOf(0) }
    val labels = listOf("Board", "Terminal", "Diff", "Roadmap", "Approvals", "Pair")

    MaterialTheme(colorScheme = SrxPalette.colorScheme(themeId, cvdSafe)) {
        if (client.tvKiosk) {
            TvWallboardScreen(worktrees, runs, approvals, daemonConnected)
            return@MaterialTheme
        }
        BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
            val isWide = maxWidth >= 600.dp
            val content: @Composable (Modifier) -> Unit = { mod ->
                when (selectedTab) {
                    0 -> BoardScreen(mod, client, worktrees, runs)
                    1 -> TerminalScreen(mod, sessions)
                    2 -> DiffScreen(mod, worktrees)
                    3 -> RoadmapScreen(mod, client)
                    4 -> ApprovalsScreen(mod, approvals, onApproveBiometric)
                    else -> PairScreen(mod, client, themeId, cvdSafe, { themeId = it }, { cvdSafe = it })
                }
            }
            if (isWide) {
                Row(modifier = Modifier.fillMaxSize()) {
                    NavigationRail {
                        labels.forEachIndexed { idx, label ->
                            NavigationRailItem(
                                selected = selectedTab == idx,
                                onClick = { selectedTab = idx },
                                icon = { Text(label.take(1)) },
                                label = { Text(label) },
                            )
                        }
                    }
                    content(Modifier.weight(1f).fillMaxSize())
                }
            } else {
                Scaffold(
                    bottomBar = {
                        NavigationBar {
                            labels.forEachIndexed { idx, label ->
                                NavigationBarItem(
                                    selected = selectedTab == idx,
                                    onClick = { selectedTab = idx },
                                    icon = { Text(label.take(1)) },
                                    label = { Text(label) },
                                )
                            }
                        }
                    },
                ) { padding ->
                    content(Modifier.padding(padding).fillMaxSize())
                }
            }
        }
    }
}

@Composable
private fun TvWallboardScreen(
    worktrees: List<WorktreeRecord>,
    runs: List<RunRecord>,
    approvals: List<PendingApprovalRecord>,
    connected: Boolean,
) {
    // Enforce >= 5% overscan safe area margin for 10-foot Android TV displays.
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 48.dp, vertical = 28.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Row(modifier = Modifier.fillMaxWidth()) {
            Text("Sharbh Wallboard", fontSize = 40.sp)
            Spacer(Modifier.weight(1f))
            Text(if (connected) "LIVE" else "STALE", fontSize = 24.sp)
        }
        Text(
            "Read-only kiosk. Protected approvals require companion biometric confirmation.",
            fontSize = 24.sp,
        )
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            WallboardCard(Modifier.weight(1f), "Worktrees (${worktrees.size})", worktrees.map { "${it.slug} [${it.cardState}]" })
            WallboardCard(Modifier.weight(1f), "Runs (${runs.size})", runs.map { "${it.name} (${it.status})" })
            WallboardCard(Modifier.weight(1f), "Approvals (${approvals.size})", approvals.map { "${it.title} [${it.status}]" })
        }
    }
}

@Composable
private fun WallboardCard(modifier: Modifier, title: String, lines: List<String>) {
    Card(modifier = modifier) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, fontSize = 28.sp)
            lines.take(6).forEach { Text(it, fontSize = 24.sp) }
        }
    }
}

@Composable
private fun BoardScreen(
    modifier: Modifier,
    client: GatewayClient,
    worktrees: List<WorktreeRecord>,
    runs: List<RunRecord>,
) {
    val mainHandler = remember { Handler(Looper.getMainLooper()) }
    var mcpStatus by remember { mutableStateOf<McpStatusResp?>(null) }
    var mcpGrants by remember { mutableStateOf<List<McpGrantDto>>(emptyList()) }
    var lastMcpCall by remember { mutableStateOf<McpCallResp?>(null) }
    var mcpError by remember { mutableStateOf<String?>(null) }

    fun refreshMcp() {
        Thread {
            val statusRes = runCatching { client.mcpStatus() }
            val grantsRes = runCatching { client.listMcpGrants().grants }
            mainHandler.post {
                statusRes
                    .onSuccess {
                        mcpStatus = it
                        mcpError = null
                    }
                    .onFailure { mcpError = it.message ?: "MCP status unavailable" }
                grantsRes.onSuccess { mcpGrants = it }
            }
        }.start()
    }

    LaunchedEffect(client.baseUrl, client.token) {
        refreshMcp()
    }

    LazyColumn(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item { Text("Worktrees (${worktrees.size})", style = MaterialTheme.typography.titleLarge) }
        items(worktrees) { wt ->
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(wt.slug, style = MaterialTheme.typography.titleMedium)
                    Text("${wt.branch} · ${wt.cardState}", style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        item { Text("Runs (${runs.size})", style = MaterialTheme.typography.titleLarge) }
        items(runs) { run ->
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(run.name, style = MaterialTheme.typography.titleMedium)
                    Text("Status: ${run.status}", style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        item {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("MCP Diagnostics", style = MaterialTheme.typography.titleMedium)
                    val mcp = mcpStatus
                    if (mcp != null) {
                        Text(
                            "Proto ${mcp.protocolVersion} · Healthy ${mcp.healthyCount}/${mcp.serverCount} · Tools ${mcp.totalTools}",
                            style = MaterialTheme.typography.bodySmall,
                        )
                        mcp.servers.take(6).forEach { srv ->
                            Text(
                                "${srv.serverId} [${srv.lifecycle}] · ${srv.toolCount} tools",
                                style = MaterialTheme.typography.bodySmall,
                            )
                            val tail = srv.stderrTail
                            if (!tail.isNullOrEmpty()) {
                                Text(
                                    "stderr: $tail",
                                    fontFamily = FontFamily.Monospace,
                                    style = MaterialTheme.typography.bodySmall,
                                )
                            }
                        }
                        mcp.tools.take(6).forEach { tool ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text("${tool.serverId}/${tool.name}", style = MaterialTheme.typography.bodySmall)
                                    if (tool.description.isNotEmpty()) {
                                        Text(tool.description, style = MaterialTheme.typography.bodySmall)
                                    }
                                }
                                if (!client.tvKiosk) {
                                    OutlinedButton(onClick = {
                                        Thread {
                                            val res = runCatching {
                                                client.grantMcpTool(
                                                    sessionId = "android-session",
                                                    serverId = tool.serverId,
                                                    toolName = tool.name,
                                                )
                                            }
                                            mainHandler.post {
                                                res
                                                    .onSuccess {
                                                        mcpError = null
                                                        refreshMcp()
                                                    }
                                                    .onFailure { mcpError = it.message ?: "MCP grant failed" }
                                            }
                                        }.start()
                                    }) { Text("Grant") }
                                }
                            }
                        }
                    } else {
                        Text("No MCP diagnostics loaded.", style = MaterialTheme.typography.bodySmall)
                    }
                    if (mcpGrants.isNotEmpty()) {
                        Text("Active Grants (${mcpGrants.size})", style = MaterialTheme.typography.titleSmall)
                        mcpGrants.take(6).forEach { grant ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text("${grant.serverId}/${grant.toolName}", style = MaterialTheme.typography.bodySmall)
                                    Text("${grant.sessionId} · ${grant.riskLabel()}", style = MaterialTheme.typography.bodySmall)
                                }
                                if (!client.tvKiosk) {
                                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                        OutlinedButton(onClick = {
                                            Thread {
                                                val res = runCatching {
                                                    client.callMcpTool(
                                                        sessionId = grant.sessionId,
                                                        serverId = grant.serverId,
                                                        toolName = grant.toolName,
                                                    )
                                                }
                                                mainHandler.post {
                                                    res
                                                        .onSuccess {
                                                            lastMcpCall = it
                                                            mcpError = null
                                                        }
                                                        .onFailure { mcpError = it.message ?: "MCP call failed" }
                                                }
                                            }.start()
                                        }) { Text("Call") }
                                        OutlinedButton(onClick = {
                                            Thread {
                                                val res = runCatching {
                                                    client.revokeMcpTool(
                                                        sessionId = grant.sessionId,
                                                        serverId = grant.serverId,
                                                        toolName = grant.toolName,
                                                    )
                                                }
                                                mainHandler.post {
                                                    res
                                                        .onSuccess {
                                                            mcpError = null
                                                            refreshMcp()
                                                        }
                                                        .onFailure { mcpError = it.message ?: "MCP revoke failed" }
                                                }
                                            }.start()
                                        }) { Text("Revoke") }
                                    }
                                }
                            }
                        }
                    }
                    val call = lastMcpCall
                    if (call != null) {
                        Text(
                            "Last Call: ok=${call.ok} · ${call.serverId}/${call.toolName} · ${call.policyVerdict} · redacted=${call.redactedSecrets} · ${call.elapsedMs} ms",
                            style = MaterialTheme.typography.bodySmall,
                        )
                        Text(
                            call.resultJson.take(400),
                            fontFamily = FontFamily.Monospace,
                            style = MaterialTheme.typography.bodySmall,
                        )
                        val callErr = call.error
                        if (!callErr.isNullOrEmpty()) {
                            Text(callErr, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                        }
                    }
                    if (mcpError != null) {
                        Text(
                            mcpError.orEmpty(),
                            color = MaterialTheme.colorScheme.error,
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    if (!client.tvKiosk) {
                        OutlinedButton(onClick = {
                            Thread {
                                val res = runCatching {
                                    client.probeMcp()
                                    client.mcpStatus()
                                }
                                mainHandler.post {
                                    res
                                        .onSuccess {
                                            mcpStatus = it
                                            mcpError = null
                                        }
                                        .onFailure { mcpError = it.message ?: "MCP probe failed" }
                                }
                            }.start()
                        }) { Text("Probe MCP") }
                    }
                }
            }
        }
    }
}

@Composable
private fun TerminalScreen(modifier: Modifier, sessions: List<LiveSessionInfo>) {
    Column(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Terminal Sessions (${sessions.size})", style = MaterialTheme.typography.titleLarge)
        sessions.forEach { s ->
            Card(modifier = Modifier.fillMaxWidth()) {
                Text(
                    "${s.program} (pid ${s.pid}) · ${if (s.alive) "alive" else "exited"}",
                    modifier = Modifier.padding(12.dp),
                )
            }
        }
    }
}

@Composable
private fun DiffScreen(modifier: Modifier, worktrees: List<WorktreeRecord>) {
    Column(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Worktree Diffs", style = MaterialTheme.typography.titleLarge)
        Text("Select one of ${worktrees.size} worktrees to inspect unified diffs.")
    }
}

@Composable
private fun RoadmapScreen(modifier: Modifier, client: GatewayClient) {
    val mainHandler = remember { Handler(Looper.getMainLooper()) }
    var items by remember { mutableStateOf<List<PlanListItem>>(emptyList()) }
    var cycleEdges by remember { mutableIntStateOf(0) }
    var swarmEvents by remember { mutableStateOf<List<SwarmEventRecord>>(emptyList()) }
    var newKey by remember { mutableStateOf("") }
    var newTitle by remember { mutableStateOf("") }
    var newPriority by remember { mutableStateOf("p2") }
    var selectedDetail by remember { mutableStateOf<PlanDetailResp?>(null) }
    var editTitle by remember { mutableStateOf("") }
    var editPriority by remember { mutableStateOf("p2") }
    var editBody by remember { mutableStateOf("") }
    var errorMessage by remember { mutableStateOf<String?>(null) }

    fun refreshRoadmap() {
        Thread {
            val loadedItems = runCatching { client.listPlanItems().items }.getOrNull()
            val loadedCycles = runCatching { client.planGraph().parseDag().cycleEdges }.getOrNull()
            mainHandler.post {
                if (loadedItems != null) items = loadedItems
                if (loadedCycles != null) cycleEdges = loadedCycles
            }
        }.start()
    }

    LaunchedEffect(client.baseUrl, client.token) {
        refreshRoadmap()
    }

    DisposableEffect(client.baseUrl, client.token) {
        if (client.token.isEmpty()) {
            onDispose {}
        } else {
            val sseCall = client.openSseCall()
            val sseThread = Thread {
                runCatching {
                    client.readSse(sseCall) { snap ->
                        val parsedCycles = if (snap.planMermaid.isNotEmpty()) {
                            PlanGraphResp(mermaid = snap.planMermaid).parseDag().cycleEdges
                        } else {
                            null
                        }
                        mainHandler.post {
                            if (snap.planItems.isNotEmpty() || items.isNotEmpty()) {
                                items = snap.planItems
                            }
                            if (parsedCycles != null) {
                                cycleEdges = parsedCycles
                            }
                            if (snap.swarmEvents.isNotEmpty()) {
                                swarmEvents = snap.swarmEvents.takeLast(6)
                            }
                        }
                    }
                }
            }.apply {
                isDaemon = true
                start()
            }
            onDispose {
                sseCall.cancel()
                sseThread.interrupt()
            }
        }
    }

    LazyColumn(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item {
            Text("Roadmap Tasks (${items.size})", style = MaterialTheme.typography.titleLarge)
            if (cycleEdges > 0) {
                Text(
                    "Detected $cycleEdges dependency cycle edge(s).",
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            if (errorMessage != null) {
                Text(
                    errorMessage.orEmpty(),
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
        if (swarmEvents.isNotEmpty()) {
            item {
                Card(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("Live Swarm Events (${swarmEvents.size})", style = MaterialTheme.typography.titleSmall)
                        swarmEvents.forEach { ev ->
                            Text(
                                if (ev.isPlanEvent) "[plan] ${ev.kind}" else ev.kind,
                                fontFamily = FontFamily.Monospace,
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }
                    }
                }
            }
        }
        items(items, key = { it.key }) { task ->
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable {
                        Thread {
                            val result = runCatching { client.getPlanItem(task.key) }
                            mainHandler.post {
                                result
                                    .onSuccess { detail ->
                                        editTitle = detail.item.title
                                        editPriority = detail.item.priority
                                        editBody = detail.bodyMarkdown
                                        errorMessage = null
                                        selectedDetail = detail
                                    }
                                    .onFailure { err ->
                                        errorMessage = err.message ?: "Failed to load task detail"
                                    }
                            }
                        }.start()
                    },
            ) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text("${task.key} · ${task.title}", style = MaterialTheme.typography.titleMedium)
                    Text(
                        "Status: ${task.status} · Priority: ${task.priority}",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
        if (!client.tvKiosk) {
            item {
                Card(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text("Create Task", style = MaterialTheme.typography.titleMedium)
                        OutlinedTextField(
                            value = newKey,
                            onValueChange = { newKey = it },
                            label = { Text("Task key (e.g. t-100)") },
                            singleLine = true,
                        )
                        OutlinedTextField(
                            value = newTitle,
                            onValueChange = { newTitle = it },
                            label = { Text("Task title") },
                            singleLine = true,
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            listOf("p0", "p1", "p2", "p3").forEach { level ->
                                OutlinedButton(onClick = { newPriority = level }) {
                                    Text(if (newPriority == level) "${level.uppercase()}*" else level.uppercase())
                                }
                            }
                        }
                        Button(onClick = {
                            val key = newKey.trim()
                            val title = newTitle.trim()
                            if (key.isEmpty() || title.isEmpty()) {
                                errorMessage = "Task key and title are required."
                            } else {
                                Thread {
                                    val res = runCatching {
                                        client.createPlanTask(
                                            key = key,
                                            title = title,
                                            priority = newPriority,
                                        )
                                    }
                                    mainHandler.post {
                                        res
                                            .onSuccess {
                                                newKey = ""
                                                newTitle = ""
                                                newPriority = "p2"
                                                errorMessage = null
                                                refreshRoadmap()
                                            }
                                            .onFailure { err ->
                                                errorMessage = err.message ?: "Failed to create task"
                                            }
                                    }
                                }.start()
                            }
                        }) {
                            Text("Add Task")
                        }
                    }
                }
            }
        }
    }

    val detail = selectedDetail
    if (detail != null) {
        AlertDialog(
            onDismissRequest = { selectedDetail = null },
            title = { Text("${detail.item.key} · ${detail.item.status}") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (detail.truncated) {
                        Text(
                            "Preview truncated to 32 KiB.",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                    Text(
                        detail.bodyMarkdown.ifEmpty { "No Markdown body." },
                        fontFamily = FontFamily.Monospace,
                        style = MaterialTheme.typography.bodySmall,
                    )
                    if (!client.tvKiosk) {
                        OutlinedTextField(
                            value = editTitle,
                            onValueChange = { editTitle = it },
                            label = { Text("Title") },
                            singleLine = true,
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            listOf("p0", "p1", "p2", "p3").forEach { level ->
                                OutlinedButton(onClick = { editPriority = level }) {
                                    Text(if (editPriority == level) "${level.uppercase()}*" else level.uppercase())
                                }
                            }
                        }
                        OutlinedTextField(
                            value = editBody,
                            onValueChange = { editBody = it },
                            label = { Text("Markdown Body") },
                            minLines = 3,
                        )
                    }
                }
            },
            confirmButton = {
                if (!client.tvKiosk) {
                    Button(onClick = {
                        Thread {
                            val res = runCatching {
                                client.updatePlanTask(
                                    key = detail.item.key,
                                    title = editTitle,
                                    priority = editPriority,
                                    bodyMarkdown = editBody,
                                    expectedBlake3Hex = detail.item.contentBlake3Hex,
                                )
                            }
                            mainHandler.post {
                                res
                                    .onSuccess {
                                        errorMessage = null
                                        selectedDetail = null
                                        refreshRoadmap()
                                    }
                                    .onFailure { err ->
                                        errorMessage = err.message ?: "Failed to update task"
                                    }
                            }
                        }.start()
                    }) {
                        Text("Save")
                    }
                } else {
                    TextButton(onClick = { selectedDetail = null }) { Text("Close") }
                }
            },
            dismissButton = {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (!client.tvKiosk) {
                        OutlinedButton(onClick = {
                            Thread {
                                val res = runCatching {
                                    client.deletePlanTask(
                                        key = detail.item.key,
                                        expectedBlake3Hex = detail.item.contentBlake3Hex,
                                    )
                                }
                                mainHandler.post {
                                    res
                                        .onSuccess {
                                            errorMessage = null
                                            selectedDetail = null
                                            refreshRoadmap()
                                        }
                                        .onFailure { err ->
                                            errorMessage = err.message ?: "Failed to delete task"
                                        }
                                }
                            }.start()
                        }) {
                            Text("Delete")
                        }
                        TextButton(onClick = { selectedDetail = null }) { Text("Close") }
                    }
                }
            },
        )
    }
}

@Composable
private fun ApprovalsScreen(
    modifier: Modifier,
    approvals: List<PendingApprovalRecord>,
    onApproveBiometric: (String, Boolean) -> Unit,
) {
    LazyColumn(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item { Text("Cedar Approvals (${approvals.size})", style = MaterialTheme.typography.titleLarge) }
        items(approvals) { ap ->
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(ap.title, style = MaterialTheme.typography.titleMedium)
                    Text("Scope: ${ap.scope} · ${ap.status}", style = MaterialTheme.typography.bodySmall)
                    if (ap.status == "pending") {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = { onApproveBiometric(ap.id, true) }) { Text("Approve") }
                            OutlinedButton(onClick = { onApproveBiometric(ap.id, false) }) { Text("Deny") }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PairScreen(
    modifier: Modifier,
    client: GatewayClient,
    themeId: SrxThemeId,
    cvdSafe: Boolean,
    onThemeChange: (SrxThemeId) -> Unit,
    onCvdChange: (Boolean) -> Unit,
) {
    var url by remember { mutableStateOf(client.baseUrl) }
    Column(modifier = modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Pairing & Appearance", style = MaterialTheme.typography.titleLarge)
        OutlinedTextField(value = url, onValueChange = { url = it; client.baseUrl = it }, label = { Text("Gateway URL") })
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("Theme: ${themeId.slug}")
            Button(onClick = {
                val next = SrxThemeId.entries[(themeId.ordinal + 1) % SrxThemeId.entries.size]
                onThemeChange(next)
            }) { Text("Cycle Theme") }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("CVD-Safe Mode")
            Switch(checked = cvdSafe, onCheckedChange = onCvdChange)
        }
    }
}
