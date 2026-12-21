package dev.sharbh.app

import android.content.Context
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.activity.compose.setContent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import dev.sharbh.app.ffi.LifecyclePhase
import dev.sharbh.app.ffi.SrxMobileBridge
import dev.sharbh.app.net.GatewayClient
import dev.sharbh.app.net.LiveSessionInfo
import dev.sharbh.app.net.PairedDeviceRecord
import dev.sharbh.app.net.PendingApprovalRecord
import dev.sharbh.app.net.RunRecord
import dev.sharbh.app.net.WorktreeRecord
import dev.sharbh.app.security.HardwareSecurity
import dev.sharbh.app.ui.SharbhApp
import okhttp3.Call

private const val PREFS_NAME = "sharbh_prefs"
private const val PREF_GATEWAY_URL = "gateway_url"
private const val PREF_GATEWAY_TOKEN_ENC = "gateway_token_enc"

class MainActivity : FragmentActivity() {
    private val mainHandler = Handler(Looper.getMainLooper())
    private var bridge: SrxMobileBridge? = null
    private lateinit var client: GatewayClient
    private var sseCall: Call? = null

    private var worktrees by mutableStateOf<List<WorktreeRecord>>(emptyList())
    private var runs by mutableStateOf<List<RunRecord>>(emptyList())
    private var sessions by mutableStateOf<List<LiveSessionInfo>>(emptyList())
    private var approvals by mutableStateOf<List<PendingApprovalRecord>>(emptyList())
    private var pairs by mutableStateOf<List<PairedDeviceRecord>>(emptyList())
    private var daemonConnected by mutableStateOf(false)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        bridge = runCatching { SrxMobileBridge.open() }.getOrNull()

        val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val savedUrl = prefs.getString(PREF_GATEWAY_URL, null)
            ?.takeIf { it.isNotBlank() }
            ?: "http://127.0.0.1:7840"
        val savedToken = prefs.getString(PREF_GATEWAY_TOKEN_ENC, null)
            ?.let { sealed -> runCatching { HardwareSecurity.decryptToken(sealed) }.getOrNull() }
            .orEmpty()
        client = GatewayClient(baseUrl = savedUrl, token = savedToken)

        lifecycle.addObserver(
            LifecycleEventObserver { _, event ->
                val phase = when (event) {
                    Lifecycle.Event.ON_RESUME -> LifecyclePhase.FOREGROUND
                    Lifecycle.Event.ON_PAUSE -> LifecyclePhase.BACKGROUND_GRACE
                    Lifecycle.Event.ON_STOP -> LifecyclePhase.SUSPEND_NOW
                    else -> null
                }
                if (phase != null) {
                    bridge?.setLifecycle(phase)
                }
            },
        )

        restartLiveStream()

        setContent {
            SharbhApp(
                client = client,
                worktrees = worktrees,
                runs = runs,
                sessions = sessions,
                approvals = approvals,
                pairs = pairs,
                daemonConnected = daemonConnected,
                onApproveBiometric = { approvalId, allow ->
                    if (allow) {
                        HardwareSecurity.promptBiometric(this) { ok, _ ->
                            if (ok) {
                                Thread {
                                    runCatching { client.decideApproval(approvalId, true) }
                                    refreshSnapshot()
                                }.start()
                            }
                        }
                    } else {
                        Thread {
                            runCatching { client.decideApproval(approvalId, false) }
                            refreshSnapshot()
                        }.start()
                    }
                },
                onConnectionSaved = { newUrl, newToken ->
                    val normalizedUrl = newUrl.ifBlank { "http://127.0.0.1:7840" }
                    client.baseUrl = normalizedUrl
                    client.token = newToken
                    val editor = prefs.edit().putString(PREF_GATEWAY_URL, normalizedUrl)
                    if (newToken.isEmpty()) {
                        editor.remove(PREF_GATEWAY_TOKEN_ENC)
                    } else {
                        runCatching { HardwareSecurity.encryptToken(newToken) }
                            .onSuccess { sealed -> editor.putString(PREF_GATEWAY_TOKEN_ENC, sealed) }
                    }
                    editor.apply()
                    restartLiveStream()
                },
                onRefresh = { refreshSnapshot() },
            )
        }
    }

    private fun refreshSnapshot() {
        Thread {
            val healthOk = runCatching { client.health().optBoolean("daemon_connected", false) }
                .getOrDefault(false)
            val wtRes = runCatching { client.listWorktrees() }
            val runRes = runCatching { client.listRuns() }
            val sesRes = runCatching { client.listSessions() }
            val apRes = runCatching { client.listApprovals() }
            val prRes = runCatching { client.listPairs() }
            mainHandler.post {
                daemonConnected = healthOk
                wtRes.onSuccess { worktrees = it }
                runRes.onSuccess { runs = it }
                sesRes.onSuccess { sessions = it }
                apRes.onSuccess { approvals = it }
                prRes.onSuccess { pairs = it }
            }
        }.start()
    }

    private fun restartLiveStream() {
        sseCall?.cancel()
        sseCall = null
        refreshSnapshot()
        if (client.token.isEmpty()) return
        val call = runCatching { client.openSseCall() }.getOrNull() ?: return
        sseCall = call
        Thread {
            runCatching {
                client.readSse(call) { snap ->
                    mainHandler.post {
                        worktrees = snap.worktrees
                        runs = snap.runs
                        sessions = snap.sessions
                        approvals = snap.approvals
                        daemonConnected = true
                    }
                }
            }
        }.apply {
            isDaemon = true
            start()
        }
    }

    override fun onDestroy() {
        sseCall?.cancel()
        sseCall = null
        client.close()
        bridge?.close()
        bridge = null
        super.onDestroy()
    }
}
