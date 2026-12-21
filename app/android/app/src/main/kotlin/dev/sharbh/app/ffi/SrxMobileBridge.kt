package dev.sharbh.app.ffi

import java.io.Closeable
import java.nio.charset.StandardCharsets

/** Host lifecycle phase passed to `srx_mobile_lifecycle`. */
enum class LifecyclePhase(val raw: Int) {
    FOREGROUND(0),
    BACKGROUND_GRACE(1),
    SUSPEND_NOW(2),
    NETWORK_CHANGE(3),
}

/**
 * Kotlin JNI bridge binding all 8 frozen `srx_mobile.h` C-ABI symbols:
 * `srx_abi_version`, `srx_mobile_create`, `srx_mobile_destroy`,
 * `srx_mobile_send_frame`, `srx_mobile_poll_event`, `srx_mobile_lifecycle`,
 * `srx_mobile_last_error`, and `srx_mobile_free_buf` (invoked inside `srx_jni.c`).
 */
class SrxMobileBridge private constructor(
    private var handle: Long,
) : Closeable {
    companion object {
        init {
            System.loadLibrary("srx_jni")
        }

        @JvmStatic
        external fun nativeAbiVersion(): Int

        @JvmStatic
        external fun nativeCreate(): Long

        @JvmStatic
        external fun nativeDestroy(handle: Long): Int

        @JvmStatic
        external fun nativeSendFrame(handle: Long, payload: ByteArray): ByteArray?

        @JvmStatic
        external fun nativePollEvent(handle: Long): ByteArray?

        @JvmStatic
        external fun nativeLifecycle(handle: Long, phase: Int): Int

        @JvmStatic
        external fun nativeLastError(handle: Long): ByteArray?

        fun abiVersion(): Int = nativeAbiVersion()

        fun open(): SrxMobileBridge = SrxMobileBridge(nativeCreate())
    }

    val isOpen: Boolean
        get() = handle != 0L

    fun sendFrame(payload: ByteArray): ByteArray {
        check(handle != 0L) { "srx_mobile handle is closed" }
        return nativeSendFrame(handle, payload)
            ?: error(lastError() ?: "srx_mobile_send_frame failed")
    }

    fun pollEvent(): ByteArray? {
        check(handle != 0L) { "srx_mobile handle is closed" }
        return nativePollEvent(handle)
    }

    fun setLifecycle(phase: LifecyclePhase) {
        check(handle != 0L) { "srx_mobile handle is closed" }
        val rc = nativeLifecycle(handle, phase.raw)
        check(rc == 0) { lastError() ?: "srx_mobile_lifecycle failed ($rc)" }
    }

    fun lastError(): String? {
        if (handle == 0L) return null
        val raw = nativeLastError(handle) ?: return null
        return String(raw, StandardCharsets.UTF_8)
    }

    override fun close() {
        val current = handle
        handle = 0L
        if (current != 0L) {
            nativeDestroy(current)
        }
    }
}
