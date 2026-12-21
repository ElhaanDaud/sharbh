package dev.sharbh.app.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color

/** Compiled Sharbh schema v2 theme identifiers matching `brand/generated/tokens.rs`. */
enum class SrxThemeId(val slug: String, val isDark: Boolean) {
    SHARBH_DARK("sharbh-dark", true),
    SHARBH_LIGHT("sharbh-light", false),
    PATRA_DARK("patra-dark", true),
    PATRA_LIGHT("patra-light", false),
    SANDHYA_DARK("sandhya-dark", true),
    SANDHYA_LIGHT("sandhya-light", false),
    SHUNYA_DARK("shunya-dark", true),
    SHUNYA_LIGHT("shunya-light", false),
    SUTRA_DARK("sutra-dark", true),
    SUTRA_LIGHT("sutra-light", false),
    ARANYA_DARK("aranya-dark", true),
    ARANYA_LIGHT("aranya-light", false),
    NALANDA_DARK("nalanda-dark", true),
    NALANDA_LIGHT("nalanda-light", false),
    YANTRA_DARK("yantra-dark", true),
    YANTRA_LIGHT("yantra-light", false),
    SHULNI_DARK("shulni-dark", true),
    SHULNI_LIGHT("shulni-light", false),
    PRANGRI_DARK("prangri-dark", true),
    PRANGRI_LIGHT("prangri-light", false),
    HC_DARK("hc-dark", true),
    HC_LIGHT("hc-light", false);

    companion object {
        fun fromSlug(raw: String): SrxThemeId {
            val normalized = raw.trim().lowercase()
            entries.firstOrNull { it.slug == normalized }?.let { return it }
            return when (normalized) {
                "dark", "sharbh" -> SHARBH_DARK
                "light" -> SHARBH_LIGHT
                "parchment" -> PATRA_LIGHT
                "patra" -> PATRA_DARK
                "twilight", "sandhya" -> SANDHYA_DARK
                "oled", "shunya" -> SHUNYA_DARK
                "sutra" -> SUTRA_DARK
                "aranya" -> ARANYA_DARK
                "nalanda" -> NALANDA_DARK
                "yantra" -> YANTRA_DARK
                "shulni" -> SHULNI_DARK
                "prangri" -> PRANGRI_DARK
                else -> SHARBH_DARK
            }
        }
    }
}

object SrxPalette {
    fun colorScheme(id: SrxThemeId, cvdSafe: Boolean = false): ColorScheme {
        val (bg, surface) = when (id) {
            SrxThemeId.SHARBH_DARK -> 0xFF0D1117L to 0xFF161D29L
            SrxThemeId.SHARBH_LIGHT -> 0xFFFFFFFFL to 0xFFEEF2F6L
            SrxThemeId.PATRA_DARK -> 0xFF181512L to 0xFF221D18L
            SrxThemeId.PATRA_LIGHT -> 0xFFFAF6EEL to 0xFFF1EADAL
            SrxThemeId.SANDHYA_DARK -> 0xFF121526L to 0xFF1C213AL
            SrxThemeId.SANDHYA_LIGHT -> 0xFFF4F1FAL to 0xFFE9E4F5L
            SrxThemeId.SHUNYA_DARK -> 0xFF000000L to 0xFF070A0FL
            SrxThemeId.SHUNYA_LIGHT -> 0xFFFFFFFFL to 0xFFF3F4F6L
            SrxThemeId.SUTRA_DARK -> 0xFF111318L to 0xFF1A1E26L
            SrxThemeId.SUTRA_LIGHT -> 0xFFF7F8FAL to 0xFFECEFF4L
            SrxThemeId.ARANYA_DARK -> 0xFF101815L to 0xFF182420L
            SrxThemeId.ARANYA_LIGHT -> 0xFFF2F7F4L to 0xFFE5EFE9L
            SrxThemeId.NALANDA_DARK -> 0xFF14131DL to 0xFF1E1C2BL
            SrxThemeId.NALANDA_LIGHT -> 0xFFF7F5FBL to 0xFFECE8F4L
            SrxThemeId.YANTRA_DARK -> 0xFF12161CL to 0xFF1B212AL
            SrxThemeId.YANTRA_LIGHT -> 0xFFF3F6FAL to 0xFFE7ECF2L
            SrxThemeId.SHULNI_DARK -> 0xFF0F1419L to 0xFF171E26L
            SrxThemeId.SHULNI_LIGHT -> 0xFFF5F7F9L to 0xFFE9EEF2L
            SrxThemeId.PRANGRI_DARK -> 0xFF161318L to 0xFF211C24L
            SrxThemeId.PRANGRI_LIGHT -> 0xFFF9F4F6L to 0xFFF0E8ECL
            SrxThemeId.HC_DARK -> 0xFF000000L to 0xFF0D1117L
            SrxThemeId.HC_LIGHT -> 0xFFFFFFFFL to 0xFFF2F4F8L
        }
        val primary = Color(if (cvdSafe) 0xFF38BDF8L else if (id.isDark) 0xFFEA580CL else 0xFFC2410CL)
        val secondary = Color(if (cvdSafe) 0xFFF59E0BL else 0xFF38BDF8L)
        val error = Color(if (cvdSafe) 0xFFE69F00L else 0xFFF87171L)
        return if (id.isDark) {
            darkColorScheme(
                primary = primary,
                secondary = secondary,
                error = error,
                background = Color(bg),
                surface = Color(surface),
                onBackground = Color(0xFFF8FAFCL),
                onSurface = Color(0xFFF8FAFCL),
            )
        } else {
            lightColorScheme(
                primary = primary,
                secondary = secondary,
                error = error,
                background = Color(bg),
                surface = Color(surface),
                onBackground = Color(0xFF0F172AL),
                onSurface = Color(0xFF0F172AL),
            )
        }
    }
}
