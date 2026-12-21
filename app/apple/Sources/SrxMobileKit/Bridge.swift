import CSrxMobile
import Foundation

/// Host lifecycle phases forwarded to `srx_mobile_lifecycle`.
public enum SrxLifecyclePhase: UInt8, CaseIterable, Sendable {
    case foreground = 0
    case backgroundGrace = 1
    case suspendNow = 2
    case networkChange = 3
}

/// Errors returned by the frozen 8-symbol `srx_mobile.h` C-ABI.
public enum SrxMobileError: Error, LocalizedError, Equatable, Sendable {
    case closedHandle
    case invalidHandle
    case invalidArgument
    case decodeError
    case internalError(String)
    case panicInCore
    case unknown(Int32)

    public var errorDescription: String? {
        switch self {
        case .closedHandle:
            return "srx_mobile session handle is closed"
        case .invalidHandle:
            return "srx_mobile rejected an invalid handle"
        case .invalidArgument:
            return "srx_mobile rejected an invalid argument"
        case .decodeError:
            return "srx_mobile failed to decode postcard frame"
        case .internalError(let detail):
            return detail.isEmpty ? "srx_mobile internal error" : detail
        case .panicInCore:
            return "srx_mobile trapped a Rust panic"
        case .unknown(let code):
            return "srx_mobile returned status code \(code)"
        }
    }
}

/// Safe Swift wrapper around the frozen 8-symbol `srx_mobile.h` C-ABI.
public final class SrxMobileBridge: @unchecked Sendable {
    private let lock = NSLock()
    private var handle: UInt64

    /// Returns the frozen C-ABI version integer (`1`).
    public static func abiVersion() -> UInt32 {
        srx_abi_version()
    }

    /// Creates a new opaque Rust mobile session handle.
    public init() {
        self.handle = srx_mobile_create()
    }

    deinit {
        close()
    }

    /// Returns `true` when the underlying Rust handle is open.
    public var isOpen: Bool {
        lock.lock()
        defer { lock.unlock() }
        return handle != 0
    }

    /// Destroys the Rust session handle if it is still open.
    public func close() {
        lock.lock()
        let current = handle
        handle = 0
        lock.unlock()
        if current != 0 {
            _ = srx_mobile_destroy(current)
        }
    }

    /// Sends one `postcard`-encoded `MobileRequest` frame and returns response bytes.
    public func sendFrame(_ payload: Data) throws -> Data {
        lock.lock()
        defer { lock.unlock() }
        guard handle != 0 else {
            throw SrxMobileError.closedHandle
        }

        var outPtr: UnsafeMutablePointer<UInt8>?
        var outLen: Int = 0
        let status: Int32 = payload.withUnsafeBytes { rawBuffer in
            let base = rawBuffer.bindMemory(to: UInt8.self).baseAddress
            return srx_mobile_send_frame(handle, base, payload.count, &outPtr, &outLen)
        }
        defer {
            if let ptr = outPtr {
                srx_mobile_free_buf(ptr, outLen)
            }
        }

        if status != SRX_MOBILE_OK {
            throw mapErrorLocked(status: status)
        }
        guard let ptr = outPtr, outLen > 0 else {
            return Data()
        }
        return Data(bytes: ptr, count: outLen)
    }

    /// Polls one pending `postcard`-encoded `MobileEvent` frame, or `nil` when empty.
    public func pollEvent() throws -> Data? {
        lock.lock()
        defer { lock.unlock() }
        guard handle != 0 else {
            throw SrxMobileError.closedHandle
        }

        var outPtr: UnsafeMutablePointer<UInt8>?
        var outLen: Int = 0
        let status = srx_mobile_poll_event(handle, &outPtr, &outLen)
        defer {
            if let ptr = outPtr {
                srx_mobile_free_buf(ptr, outLen)
            }
        }

        if status != SRX_MOBILE_OK {
            throw mapErrorLocked(status: status)
        }
        guard let ptr = outPtr, outLen > 0 else {
            return nil
        }
        return Data(bytes: ptr, count: outLen)
    }

    /// Delivers a host lifecycle phase transition to the Rust core.
    public func setLifecycle(_ phase: SrxLifecyclePhase) throws {
        lock.lock()
        defer { lock.unlock() }
        guard handle != 0 else {
            throw SrxMobileError.closedHandle
        }
        let status = srx_mobile_lifecycle(handle, phase.rawValue)
        if status != SRX_MOBILE_OK {
            throw mapErrorLocked(status: status)
        }
    }

    /// Reads the last error string recorded by the Rust session handle.
    public func lastError() -> String? {
        lock.lock()
        defer { lock.unlock() }
        return readLastErrorLocked()
    }

    private func readLastErrorLocked() -> String? {
        guard handle != 0 else {
            return nil
        }
        var outPtr: UnsafeMutablePointer<UInt8>?
        var outLen: Int = 0
        let status = srx_mobile_last_error(handle, &outPtr, &outLen)
        defer {
            if let ptr = outPtr {
                srx_mobile_free_buf(ptr, outLen)
            }
        }
        guard status == SRX_MOBILE_OK, let ptr = outPtr, outLen > 0 else {
            return nil
        }
        return String(bytes: UnsafeBufferPointer(start: ptr, count: outLen), encoding: .utf8)
    }

    private func mapErrorLocked(status: Int32) -> SrxMobileError {
        switch status {
        case SRX_MOBILE_ERR_INVALID_HANDLE:
            return .invalidHandle
        case SRX_MOBILE_ERR_INVALID_ARG:
            return .invalidArgument
        case SRX_MOBILE_ERR_DECODE:
            return .decodeError
        case SRX_MOBILE_ERR_INTERNAL:
            return .internalError(readLastErrorLocked() ?? "")
        case SRX_MOBILE_ERR_PANIC:
            return .panicInCore
        default:
            return .unknown(status)
        }
    }
}
