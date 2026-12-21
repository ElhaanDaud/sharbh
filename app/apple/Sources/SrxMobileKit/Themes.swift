import Foundation

/// Compiled Sharbh schema v2 theme identifiers matching `brand/generated/tokens.rs`.
public enum SrxThemeId: String, CaseIterable, Identifiable, Sendable {
    case sharbhDark = "sharbh-dark"
    case sharbhLight = "sharbh-light"
    case patraDark = "patra-dark"
    case patraLight = "patra-light"
    case sandhyaDark = "sandhya-dark"
    case sandhyaLight = "sandhya-light"
    case shunyaDark = "shunya-dark"
    case shunyaLight = "shunya-light"
    case sutraDark = "sutra-dark"
    case sutraLight = "sutra-light"
    case aranyaDark = "aranya-dark"
    case aranyaLight = "aranya-light"
    case nalandaDark = "nalanda-dark"
    case nalandaLight = "nalanda-light"
    case yantraDark = "yantra-dark"
    case yantraLight = "yantra-light"
    case shulniDark = "shulni-dark"
    case shulniLight = "shulni-light"
    case prangriDark = "prangri-dark"
    case prangriLight = "prangri-light"
    case hcDark = "hc-dark"
    case hcLight = "hc-light"

    public var id: String { rawValue }
    public var slug: String { rawValue }

    public var isDark: Bool {
        rawValue.hasSuffix("-dark")
    }

    /// Resolves canonical 22-theme slugs, bare family slugs, and legacy aliases.
    public static func fromSlug(_ raw: String) -> SrxThemeId {
        let normalized = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if let exact = SrxThemeId(rawValue: normalized) {
            return exact
        }
        switch normalized {
        case "dark", "sharbh": return .sharbhDark
        case "light": return .sharbhLight
        case "parchment": return .patraLight
        case "patra": return .patraDark
        case "twilight", "sandhya": return .sandhyaDark
        case "oled", "shunya": return .shunyaDark
        case "sutra": return .sutraDark
        case "aranya": return .aranyaDark
        case "nalanda": return .nalandaDark
        case "yantra": return .yantraDark
        case "shulni": return .shulniDark
        case "prangri": return .prangriDark
        default: return .sharbhDark
        }
    }
}

/// Platform-neutral RGB hex colors derived from `brand/tokens.toml`.
public struct SrxThemeColors: Equatable, Sendable {
    public let backgroundHex: UInt32
    public let surfaceHex: UInt32
    public let borderHex: UInt32
    public let primaryHex: UInt32
    public let secondaryHex: UInt32
    public let errorHex: UInt32
    public let foregroundHex: UInt32
    public let isDark: Bool

    public static func resolve(_ id: SrxThemeId, cvdSafe: Bool = false) -> SrxThemeColors {
        let bg: UInt32
        let surface: UInt32
        switch id {
        case .sharbhDark: (bg, surface) = (0x0D1117, 0x161D29)
        case .sharbhLight: (bg, surface) = (0xFFFFFF, 0xEEF2F6)
        case .patraDark: (bg, surface) = (0x181512, 0x221D18)
        case .patraLight: (bg, surface) = (0xFAF6EE, 0xF1EADA)
        case .sandhyaDark: (bg, surface) = (0x121526, 0x1C213A)
        case .sandhyaLight: (bg, surface) = (0xF4F1FA, 0xE9E4F5)
        case .shunyaDark: (bg, surface) = (0x000000, 0x070A0F)
        case .shunyaLight: (bg, surface) = (0xFFFFFF, 0xF3F4F6)
        case .sutraDark: (bg, surface) = (0x111318, 0x1A1E26)
        case .sutraLight: (bg, surface) = (0xF7F8FA, 0xECEFF4)
        case .aranyaDark: (bg, surface) = (0x101815, 0x182420)
        case .aranyaLight: (bg, surface) = (0xF2F7F4, 0xE5EFE9)
        case .nalandaDark: (bg, surface) = (0x14131D, 0x1E1C2B)
        case .nalandaLight: (bg, surface) = (0xF7F5FB, 0xECE8F4)
        case .yantraDark: (bg, surface) = (0x12161C, 0x1B212A)
        case .yantraLight: (bg, surface) = (0xF3F6FA, 0xE7ECF2)
        case .shulniDark: (bg, surface) = (0x0F1419, 0x171E26)
        case .shulniLight: (bg, surface) = (0xF5F7F9, 0xE9EEF2)
        case .prangriDark: (bg, surface) = (0x161318, 0x211C24)
        case .prangriLight: (bg, surface) = (0xF9F4F6, 0xF0E8EC)
        case .hcDark: (bg, surface) = (0x000000, 0x0D1117)
        case .hcLight: (bg, surface) = (0xFFFFFF, 0xF2F4F8)
        }
        let isDark = id.isDark
        let primary: UInt32 = cvdSafe ? 0x38BDF8 : (isDark ? 0xEA580C : 0xC2410C)
        let secondary: UInt32 = cvdSafe ? 0xF59E0B : 0x38BDF8
        let error: UInt32 = cvdSafe ? 0xE69F00 : 0xF87171
        return SrxThemeColors(
            backgroundHex: bg,
            surfaceHex: surface,
            borderHex: isDark ? 0x30363D : 0xD0D7DE,
            primaryHex: primary,
            secondaryHex: secondary,
            errorHex: error,
            foregroundHex: isDark ? 0xF8FAFC : 0x0F172A,
            isDark: isDark
        )
    }
}
