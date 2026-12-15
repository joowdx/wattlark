package app.wattlark.attendant.ui.theme

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.pow

class ThemeContrastTest {

    @Test
    fun textPairsMeetAaInDarkTheme() = assertTextPairs("dark", DarkPalette)

    @Test
    fun textPairsMeetAaInLightTheme() = assertTextPairs("light", LightPalette)

    @Test
    fun whiteTextMeetsAaOnEveryKindTile() {
        listOf(
            "washer" to KindColors.Washer,
            "dryer" to KindColors.Dryer,
            "product" to KindColors.Product,
            "service" to KindColors.Service,
        ).forEach { (kind, tile) ->
            assertContrast("white on $kind tile", KindColors.OnKindTile, tile)
        }
    }

    private fun assertTextPairs(theme: String, p: AttendantPalette) {
        listOf(
            Triple("on-surface on background", p.onSurface, p.background),
            Triple("on-surface on surface", p.onSurface, p.surface),
            Triple("on-surface on surface-high", p.onSurface, p.surfaceHigh),
            Triple("on-surface-variant on background", p.onSurfaceVariant, p.background),
            Triple("on-surface-variant on surface", p.onSurfaceVariant, p.surface),
            Triple("on-surface-variant on surface-high", p.onSurfaceVariant, p.surfaceHigh),
            Triple("primary on background", p.primary, p.background),
            Triple("on-primary on primary", p.onPrimary, p.primary),
            Triple("error on background", p.error, p.background),
            Triple("error on surface", p.error, p.surface),
            Triple("on-error on error", p.onError, p.error),
        ).forEach { (pair, text, background) ->
            assertContrast("$pair ($theme)", text, background)
        }
    }

    private fun assertContrast(pair: String, text: Color, background: Color) {
        val ratio = contrast(text, background)
        println("%s: %.2f:1".format(pair, ratio))
        assertTrue("$pair is %.2f:1, below 4.5:1".format(ratio), ratio >= 4.5)
    }

    private fun contrast(a: Color, b: Color): Double {
        val (light, dark) = listOf(luminance(a), luminance(b)).sortedDescending()
        return (light + 0.05) / (dark + 0.05)
    }

    private fun luminance(color: Color): Double {
        fun channel(c: Float): Double =
            if (c <= 0.04045f) c / 12.92 else ((c + 0.055) / 1.055).pow(2.4)
        return 0.2126 * channel(color.red) + 0.7152 * channel(color.green) + 0.0722 * channel(color.blue)
    }
}
