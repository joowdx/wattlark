package app.wattlark.attendant.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import app.wattlark.attendant.ui.offline.BarTone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.pow

/** SC-009: every pair in the colour tables of contracts/app-ui.md, in both highlights. */
class ThemeContrastTest {
    private val flat = mapOf(
        "background" to AppColors.Background,
        "sheet" to AppColors.Sheet,
        "field" to AppColors.Field,
        "sale foot" to AppColors.SaleFoot,
    )

    private val pictures = websitePictures.colours + PictureColors.Washer + PictureColors.Dryer

    /** What a header really shows at its strongest: its colour at 75 % over the background. */
    private val headers = (HeaderColors.all + pictures.map { it.dark })
        .associate { "header ${hex(it)}" to it.copy(alpha = HEADER_ALPHA).compositeOver(AppColors.Background) }

    /** The sale bar and the top of the sale screen carry the last item's dark colour in full. */
    private val kinds = pictures.associate { "picture ${hex(it.dark)}" to it.dark }

    @Test
    fun sc009_text_on_plain_surfaces() {
        flat.forEach { (name, surface) ->
            assertText("text on $name", AppColors.Text, surface)
            assertText("secondary text on $name", AppColors.SecondaryText, surface)
            assertText("problem on $name", AppColors.Problem, surface)
            assertText("warning on $name", AppColors.Warning, surface)
        }
        assertText("inactive tab on background", AppColors.InactiveTab, AppColors.Background)
        assertText("message", AppColors.OnMessage, AppColors.Message)
        assertText("warning banner", AppColors.OnBanner, AppColors.Warning)
        assertText("problem banner", AppColors.OnBanner, AppColors.Problem)
    }

    @Test
    fun sc009_text_on_colour() {
        (headers + kinds).forEach { (name, surface) ->
            assertText("text on $name", AppColors.Text, surface)
            assertText("secondary text on $name", AppColors.SecondaryOnColor, surface)
            assertText("control on $name", AppColors.Text, AppColors.Control.compositeOver(surface))
        }
        CardColors.all.forEach { assertText("text on card ${hex(it)}", AppColors.Text, it) }
    }

    @Test
    fun sc009_both_highlights() = Highlight.entries.forEach { highlight ->
        assertText("text on ${highlight.name}", highlight.onFill, highlight.fill)
        assertText("${highlight.name} on background", highlight.fill, AppColors.Background)
        val option = AppColors.PaymentOption.compositeOver(AppColors.SaleFoot)
        assertText("${highlight.name} on a payment option", highlight.fill, option)
    }

    @Test
    fun f013_as2_6_the_bar_in_both_highlights() = Highlight.entries.forEach { highlight ->
        BarTone.entries.forEach { tone ->
            val (surface, text) = tone.colors(highlight.scheme())
            assertText("$tone bar with ${highlight.name}", text, surface)
        }
    }

    @Test
    fun sc009_edges_are_seen() = listOf("background", "sheet", "field").forEach { name ->
        val ratio = contrast(AppColors.Edge, flat.getValue(name))
        assertTrue("edge on $name is %.2f:1, below 3:1".format(ratio), ratio >= 2.995)
    }

    @Test
    fun as8_3_warning_and_problem_are_the_same_in_both_highlights() {
        val (green, amber) = Highlight.entries.map { it.scheme() }
        assertEquals(green.error, amber.error)
        assertEquals(AppColors.Problem, green.error)
        assertEquals(Highlight.Green.fill, green.primary)
        assertEquals(Highlight.Amber.fill, amber.primary)
    }

    private fun assertText(pair: String, text: Color, surface: Color) {
        val ratio = contrast(text, surface)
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

    private fun hex(color: Color) = "#%02X%02X%02X".format(
        (color.red * 255).toInt(),
        (color.green * 255).toInt(),
        (color.blue * 255).toInt(),
    )
}
