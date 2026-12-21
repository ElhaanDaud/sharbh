import Foundation
import SrxMobileKit

/// Zero-secret sealed push payload helper sized for the `<= 12 MiB` iOS NSE budget.
public enum SrxPushNotificationProcessor {
    /// Maximum accepted sealed push box size matching `crates/srx-mobile` (`2,600` bytes).
    public static let maxPushBoxBytes = 2_600

    /// Validates bounded push payload size and probes the Rust C-ABI cleanly without disk writes.
    public static func prepareWakeSummary(sealedPayload: Data) -> String {
        guard !sealedPayload.isEmpty, sealedPayload.count <= maxPushBoxBytes else {
            return "Sharbh update available"
        }
        let bridge = SrxMobileBridge()
        defer { bridge.close() }
        try? bridge.setLifecycle(.backgroundGrace)
        return "Protected Sharbh action awaiting review"
    }
}

#if canImport(UserNotifications) && os(iOS)
import UserNotifications

/// Lightweight iOS Notification Service Extension (`<= 12 MiB` RSS, zero persisted secrets).
public final class NotificationService: UNNotificationServiceExtension {
    private var contentHandler: ((UNNotificationContent) -> Void)?
    private var bestAttemptContent: UNMutableNotificationContent?

    public override func didReceive(
        _ request: UNNotificationRequest,
        withContentHandler contentHandler: @escaping (UNNotificationContent) -> Void
    ) {
        self.contentHandler = contentHandler
        let copy = (request.content.mutableCopy() as? UNMutableNotificationContent) ?? UNMutableNotificationContent()
        self.bestAttemptContent = copy

        if let encoded = request.content.userInfo["srx_box_b64"] as? String,
           var box = Data(base64Encoded: encoded)
        {
            copy.body = SrxPushNotificationProcessor.prepareWakeSummary(sealedPayload: box)
            box.resetBytes(in: 0..<box.count)
        } else {
            copy.body = "Sharbh update available"
        }
        contentHandler(copy)
    }

    public override func serviceExtensionTimeWillExpire() {
        if let contentHandler, let bestAttemptContent {
            contentHandler(bestAttemptContent)
        }
    }
}
#endif
