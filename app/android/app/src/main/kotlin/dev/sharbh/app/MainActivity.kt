package dev.sharbh.app

import android.os.Bundle
import androidx.activity.compose.setContent
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import dev.sharbh.app.ffi.LifecyclePhase
import dev.sharbh.app.ffi.SrxMobileBridge
import dev.sharbh.app.net.GatewayClient
import dev.sharbh.app.security.HardwareSecurity
import dev.sharbh.app.ui.SharbhApp

class MainActivity : FragmentActivity() {
    private var bridge: SrxMobileBridge? = null
    private lateinit var client: GatewayClient

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        bridge = runCatching { SrxMobileBridge.open() }.getOrNull()
        client = GatewayClient(baseUrl = "http://127.0.0.1:7840", token = "")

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

        setContent {
            SharbhApp(
                client = client,
                worktrees = emptyList(),
                runs = emptyList(),
                sessions = emptyList(),
                approvals = emptyList(),
                daemonConnected = false,
                onApproveBiometric = { approvalId, allow ->
                    if (allow) {
                        HardwareSecurity.promptBiometric(this) { ok, _ ->
                            if (ok) {
                                Thread { runCatching { client.decideApproval(approvalId, true) } }.start()
                            }
                        }
                    } else {
                        Thread { runCatching { client.decideApproval(approvalId, false) } }.start()
                    }
                },
            )
        }
    }

    override fun onDestroy() {
        bridge?.close()
        bridge = null
        super.onDestroy()
    }
}
