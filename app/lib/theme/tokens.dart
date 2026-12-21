import 'package:flutter/material.dart';

/// Compiled Sharbh schema v2 theme identifiers matching `brand/generated/tokens.rs`.
enum SrxThemeId {
  sharbhDark('sharbh-dark', true),
  sharbhLight('sharbh-light', false),
  patraDark('patra-dark', true),
  patraLight('patra-light', false),
  sandhyaDark('sandhya-dark', true),
  sandhyaLight('sandhya-light', false),
  shunyaDark('shunya-dark', true),
  shunyaLight('shunya-light', false),
  sutraDark('sutra-dark', true),
  sutraLight('sutra-light', false),
  aranyaDark('aranya-dark', true),
  aranyaLight('aranya-light', false),
  nalandaDark('nalanda-dark', true),
  nalandaLight('nalanda-light', false),
  yantraDark('yantra-dark', true),
  yantraLight('yantra-light', false),
  shulniDark('shulni-dark', true),
  shulniLight('shulni-light', false),
  prangriDark('prangri-dark', true),
  prangriLight('prangri-light', false),
  hcDark('hc-dark', true),
  hcLight('hc-light', false);

  const SrxThemeId(this.slug, this.isDark);
  final String slug;
  final bool isDark;

  /// Resolves canonical 22-theme slugs, bare family slugs, and legacy aliases.
  static SrxThemeId fromSlug(String raw) {
    final normalized = raw.trim().toLowerCase();
    for (final value in SrxThemeId.values) {
      if (value.slug == normalized) {
        return value;
      }
    }
    return switch (normalized) {
      'dark' || 'sharbh' => SrxThemeId.sharbhDark,
      'light' => SrxThemeId.sharbhLight,
      'parchment' => SrxThemeId.patraLight,
      'patra' => SrxThemeId.patraDark,
      'twilight' || 'sandhya' => SrxThemeId.sandhyaDark,
      'oled' || 'shunya' => SrxThemeId.shunyaDark,
      'sutra' => SrxThemeId.sutraDark,
      'aranya' => SrxThemeId.aranyaDark,
      'nalanda' => SrxThemeId.nalandaDark,
      'yantra' => SrxThemeId.yantraDark,
      'shulni' => SrxThemeId.shulniDark,
      'prangri' => SrxThemeId.prangriDark,
      _ => SrxThemeId.sharbhDark,
    };
  }
}

/// Core color anchors mirrored from `brand/tokens.toml` and `brand/themes/*.toml`.
class SrxPalette {
  static const Color obsidianSlateDark = Color(0xFF0D1117);
  static const Color deepVoidDark = Color(0xFF070A0F);
  static const Color elevatedSlate = Color(0xFF161D29);
  static const Color ironBorder = Color(0xFF30363D);
  static const Color forgedRustDark = Color(0xFFEA580C);
  static const Color moltenAmberDark = Color(0xFFF59E0B);
  static const Color stormCobaltDark = Color(0xFF38BDF8);
  static const Color crimsonFuryDark = Color(0xFFF87171);
  static const Color silverCrescentDark = Color(0xFFF8FAFC);

  static const Color obsidianSlateLight = Color(0xFFFFFFFF);
  static const Color lightElevated = Color(0xFFEEF2F6);
  static const Color lightBorder = Color(0xFFD0D7DE);
  static const Color forgedRustLight = Color(0xFFC2410C);
  static const Color silverCrescentLight = Color(0xFF0F172A);

  /// Builds a Material 3 [ThemeData] for [id] and optional [cvdSafe] signal colors.
  static ThemeData buildTheme(SrxThemeId id, {bool cvdSafe = false}) {
    final isLight = !id.isDark;
    final bg = switch (id) {
      SrxThemeId.sharbhDark => obsidianSlateDark,
      SrxThemeId.sharbhLight => obsidianSlateLight,
      SrxThemeId.patraDark => const Color(0xFF181512),
      SrxThemeId.patraLight => const Color(0xFFFAF6EE),
      SrxThemeId.sandhyaDark => const Color(0xFF121526),
      SrxThemeId.sandhyaLight => const Color(0xFFF4F1FA),
      SrxThemeId.shunyaDark => const Color(0xFF000000),
      SrxThemeId.shunyaLight => const Color(0xFFFFFFFF),
      SrxThemeId.sutraDark => const Color(0xFF111318),
      SrxThemeId.sutraLight => const Color(0xFFF7F8FA),
      SrxThemeId.aranyaDark => const Color(0xFF101815),
      SrxThemeId.aranyaLight => const Color(0xFFF2F7F4),
      SrxThemeId.nalandaDark => const Color(0xFF14131D),
      SrxThemeId.nalandaLight => const Color(0xFFF7F5FB),
      SrxThemeId.yantraDark => const Color(0xFF12161C),
      SrxThemeId.yantraLight => const Color(0xFFF3F6FA),
      SrxThemeId.shulniDark => const Color(0xFF0F1419),
      SrxThemeId.shulniLight => const Color(0xFFF5F7F9),
      SrxThemeId.prangriDark => const Color(0xFF161318),
      SrxThemeId.prangriLight => const Color(0xFFF9F4F6),
      SrxThemeId.hcDark => const Color(0xFF000000),
      SrxThemeId.hcLight => const Color(0xFFFFFFFF),
    };
    final surface = switch (id) {
      SrxThemeId.sharbhDark => elevatedSlate,
      SrxThemeId.sharbhLight => lightElevated,
      SrxThemeId.patraDark => const Color(0xFF221D18),
      SrxThemeId.patraLight => const Color(0xFFF1EADA),
      SrxThemeId.sandhyaDark => const Color(0xFF1C213A),
      SrxThemeId.sandhyaLight => const Color(0xFFE9E4F5),
      SrxThemeId.shunyaDark => deepVoidDark,
      SrxThemeId.shunyaLight => const Color(0xFFF3F4F6),
      SrxThemeId.sutraDark => const Color(0xFF1A1E26),
      SrxThemeId.sutraLight => const Color(0xFFECEFF4),
      SrxThemeId.aranyaDark => const Color(0xFF182420),
      SrxThemeId.aranyaLight => const Color(0xFFE5EFE9),
      SrxThemeId.nalandaDark => const Color(0xFF1E1C2B),
      SrxThemeId.nalandaLight => const Color(0xFFECE8F4),
      SrxThemeId.yantraDark => const Color(0xFF1B212A),
      SrxThemeId.yantraLight => const Color(0xFFE7ECF2),
      SrxThemeId.shulniDark => const Color(0xFF171E26),
      SrxThemeId.shulniLight => const Color(0xFFE9EEF2),
      SrxThemeId.prangriDark => const Color(0xFF211C24),
      SrxThemeId.prangriLight => const Color(0xFFF0E8EC),
      SrxThemeId.hcDark => obsidianSlateDark,
      SrxThemeId.hcLight => const Color(0xFFF2F4F8),
    };
    final primary = cvdSafe ? stormCobaltDark : (isLight ? forgedRustLight : forgedRustDark);
    final scheme = ColorScheme(
      brightness: isLight ? Brightness.light : Brightness.dark,
      primary: primary,
      onPrimary: Colors.white,
      secondary: cvdSafe ? moltenAmberDark : stormCobaltDark,
      onSecondary: isLight ? silverCrescentLight : silverCrescentDark,
      error: cvdSafe ? const Color(0xFFE69F00) : crimsonFuryDark,
      onError: Colors.black,
      surface: surface,
      onSurface: isLight ? silverCrescentLight : silverCrescentDark,
    );
    return ThemeData(
      useMaterial3: true,
      colorScheme: scheme,
      scaffoldBackgroundColor: bg,
      cardColor: surface,
      dividerColor: isLight ? lightBorder : ironBorder,
    );
  }
}
