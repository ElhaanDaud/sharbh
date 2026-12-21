import 'package:flutter/material.dart';

/// Compiled Sharbh theme identifiers matching `brand/tokens.toml`.
enum SrxThemeId {
  dark('dark'),
  light('light'),
  hcDark('hc-dark'),
  hcLight('hc-light'),
  parchment('parchment'),
  twilight('twilight'),
  oled('oled');

  const SrxThemeId(this.slug);
  final String slug;

  static SrxThemeId fromSlug(String raw) => SrxThemeId.values.firstWhere(
        (t) => t.slug == raw,
        orElse: () => SrxThemeId.dark,
      );
}

/// Core color anchors mirrored from `brand/tokens.toml`.
class SrxPalette {
  static const Color obsidianSlateDark = Color(0xFF0D1117);
  static const Color deepVoidDark = Color(0xFF070A0F);
  static const Color elevatedSlate = Color(0xFF161D29);
  static const Color ironBorder = Color(0xFF30363D);
  static const Color forgedRustDark = Color(0xFFEA580C);
  static const Color moltenAmberDark = Color(0xFFF59E0B);
  static const Color stormCobaltDark = Color(0xFF38BDF8);
  static const Color emeraldSealDark = Color(0xFF16A34A);
  static const Color crimsonFuryDark = Color(0xFFF87171);
  static const Color silverCrescentDark = Color(0xFFF8FAFC);

  static const Color obsidianSlateLight = Color(0xFFFFFFFF);
  static const Color deepVoidLight = Color(0xFFF6F8FA);
  static const Color lightElevated = Color(0xFFEEF2F6);
  static const Color lightBorder = Color(0xFFD0D7DE);
  static const Color forgedRustLight = Color(0xFFC2410C);
  static const Color silverCrescentLight = Color(0xFF0F172A);

  /// Builds a Material 3 [ThemeData] for [id] and optional [cvdSafe] signal colors.
  static ThemeData buildTheme(SrxThemeId id, {bool cvdSafe = false}) {
    final isLight = id == SrxThemeId.light || id == SrxThemeId.hcLight || id == SrxThemeId.parchment;
    final bg = switch (id) {
      SrxThemeId.dark => obsidianSlateDark,
      SrxThemeId.light => obsidianSlateLight,
      SrxThemeId.hcDark => const Color(0xFF000000),
      SrxThemeId.hcLight => const Color(0xFFFFFFFF),
      SrxThemeId.parchment => const Color(0xFFFAF6EE),
      SrxThemeId.twilight => const Color(0xFF121526),
      SrxThemeId.oled => const Color(0xFF000000),
    };
    final surface = switch (id) {
      SrxThemeId.dark => elevatedSlate,
      SrxThemeId.light => lightElevated,
      SrxThemeId.hcDark => const Color(0xFF0D1117),
      SrxThemeId.hcLight => const Color(0xFFF2F4F8),
      SrxThemeId.parchment => const Color(0xFFF1EADA),
      SrxThemeId.twilight => const Color(0xFF1C213A),
      SrxThemeId.oled => deepVoidDark,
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
      fontFamily: 'monospace',
    );
  }
}
