package app.wattlark.attendant

import android.view.View
import android.view.ViewGroup
import android.view.inspector.WindowInspector
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.width
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.pay.QrPattern
import app.wattlark.attendant.pay.withAmount
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.pay.PAYMENT_CARD
import app.wattlark.attendant.ui.pay.PAYMENT_CODE
import kotlin.math.roundToInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** What the customer scans and the attendant records (015 US2, contracts/app-ui.md "Pay with {method}"). */
@RunWith(AndroidJUnit4::class)
class PayScreenTest : ScreenTest() {
    @Before
    fun codes() = shop.answer("GET payment-methods", TestShop.CODED_METHODS)

    @Test
    fun f015_as2_3_the_customer_sees_shop_method_account_and_amount() {
        showHome()
        payBy("BPI")

        see("Pay with BPI")
        listOf("Main St", "BPI", "InstaPay QR", "MA*** S.", "MARIA SANTOS MADEUP", "₱ 15.00").forEach { see(hasText(it)) }
        see(spoken("Code for ₱ 15.00, BPI, InstaPay QR, MA*** S."))
        compose.onAllNodes(hasText("The customer types", substring = true)).assertCountEquals(0)
        assertTrue("the screen stays on", WindowInspector.getGlobalWindowViews().any { it.keepsScreenOn() })

        tap(button("Code not accepted"))
        see("The customer types ₱ 15.00.")
        gone(button("Code not accepted"))
    }

    @Test
    fun f015_as2_3_the_code_on_screen_is_the_shops_with_the_amount() {
        showHome()
        payBy("BPI")
        see(spoken("Code for"))

        val pixels = picture().captureToImage().toPixelMap()
        val pattern = QrPattern.of(withAmount(TestShop.CODE, 1_500)!!)
        val at = { place: Int -> (pixels.width * (0.1f + 0.8f * (place + 0.5f) / pattern.size)).roundToInt() }
        pattern.places().filterNot { (row, col) -> pattern.isInEye(row, col) || pattern.isUnderMark(row, col) }.forEach { (row, col) ->
            assertEquals("row $row, column $col", pattern.isDark(row, col), pixels[at(col), at(row)].luminance() < 0.5f)
        }
        listOf(0, pixels.width - 1).forEach { assertEquals("the edge is white", Color.White, pixels[it, it]) }
    }

    @Test
    fun f015_as2_3_the_code_is_large_enough_on_a_phone() = assertPictureOf(320.dp, DpSize(360.dp, 720.dp))

    @Test
    fun f015_as2_3_the_code_is_large_enough_on_a_tablet() = assertPictureOf(440.dp, DpSize(800.dp, 1200.dp))

    @Test
    fun f015_as2_3_the_code_is_large_enough_on_a_tablet_on_its_side() {
        // Smaller than upright, so that the amount is in view too.
        assertPictureOf(320.dp, DpSize(1000.dp, 600.dp))
        see(hasText("₱ 15.00")).assertIsDisplayed()
        see(button("Code not accepted")).assertIsDisplayed()
    }

    @Test
    fun f015_sc006_the_code_shows_within_a_second() {
        showHome()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see(button("BPI"))

        val start = System.nanoTime()
        tap(button("BPI"))
        picture().assertIsDisplayed()
        val tookMs = (System.nanoTime() - start) / 1_000_000

        assertTrue("$tookMs ms", tookMs < 1_000)
    }

    @Test
    fun f015_all_of_it_can_be_reached_with_the_largest_text() {
        showSmallest { HomeScreen(shop.container) }
        payBy("BPI")
        see(button("Record")).assertIsDisplayed()

        type("Reference number", "7012 345 678901")
        see(field("Reference number")).performScrollTo().assertIsDisplayed()
        see(button("Code not accepted")).performScrollTo().assertIsDisplayed()
        see(button("Record")).assertIsDisplayed().assertIsEnabled()
    }

    @Test
    fun f015_as6_6_a_number_is_shown_as_large_as_the_amount_and_without_a_code() {
        showHome()
        payBy("Card")

        listOf("Main St", "Card", TestShop.NUMBER, "₱ 15.00").forEach { see(hasText(it)) }
        see(spoken("Send ₱ 15.00 to Card, number ${TestShop.NUMBER}."))
        assertEquals(sizeOf("₱ 15.00"), sizeOf(TestShop.NUMBER))
        listOf(hasTestTag(PAYMENT_CODE), hasText("InstaPay QR"), hasText("QR Ph")).forEach {
            compose.onAllNodes(it, useUnmergedTree = true).assertCountEquals(0)
        }
        compose.onAllNodes(hasText("The customer types", substring = true)).assertCountEquals(0)
        gone(field("Reference number"))
        gone(button("Code not accepted"))
        see(button("Record ₱ 15.00")).assertIsEnabled()
    }

    @Test
    fun f015_as6_6_a_long_number_is_whole_and_no_smaller_with_the_largest_text() {
        val digits = "123456789012345678901234567890"
        val groups = digits.chunked(4)
        val numbers = listOf(digits, groups.joinToString(" "), groups.joinToString("-"))
        shop.answer("GET payment-methods", numbered(numbers))
        showSmallest { HomeScreen(shop.container) }
        tap(spoken("Detergent"))
        tap(button("Pay"))

        numbers.forEachIndexed { i, number ->
            tap(button("Way $i"))
            see(spoken("Send ₱ 15.00 to Way $i, number $number."))
            val layout = layoutOf("1234")
            val text = layout.layoutInput.text.text
            assertEquals(number, text.filter { it.isDigit() || it in " -" })
            assertFalse("$number is cut", layout.hasVisualOverflow)
            assertEquals(number, sizeOf("₱ 15.00"), layout.layoutInput.style.fontSize)
            val lines = (0 until layout.lineCount).map { text.substring(layout.getLineStart(it), layout.getLineEnd(it)) }
            assertTrue("$number is on ${lines.size} lines", lines.size > 1)
            if (number != digits) assertTrue("$lines", lines.dropLast(1).all { !it.last().isDigit() })
            goBackFrom(spoken("Send"))
        }
    }

    @Test
    fun f015_as2_2_a_code_that_cannot_be_shown_says_what_to_do() {
        shop.answer("GET payment-methods", TestShop.CODED_METHODS.replace(TestShop.CODE, TestShop.CODE.dropLast(9)))
        showHome()
        payBy("BPI")

        see("This code cannot be shown. Use another payment method.")
        see(hasText("₱ 15.00"))
    }

    @Test
    fun f015_as2_7_going_back_returns_to_the_sale_with_its_items() {
        showHome()
        payBy("BPI")
        see(button("Record")).assertIsNotEnabled()
        type("Reference number", "7012345678901")
        see(button("Record")).assertIsEnabled()

        goBackFrom(field("Reference number"))
        see(spoken("One more Detergent"))
        see(button("Confirm ₱ 15.00"))
        assertEquals(0, shop.count("POST records/sale"))
    }

    @Test
    fun f015_as2_8_a_used_number_names_its_sale_under_the_field() {
        showHome()
        see(spoken("Detergent"))
        shop.cutOff()
        see(hasText("Prices from", substring = true))
        payBy("BPI")
        type("Reference number", "7012345678901")
        tap(button("Record"))
        gone(button("Record"))

        payBy("BPI")
        type("Reference number", "7012345678901")
        tap(button("Record"))
        see("This reference is already on the ₱ 15.00 sale of ")
        see(button("Record")).assertIsEnabled()
    }

    private fun payBy(method: String) {
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button(method))
    }

    private fun numbered(numbers: List<String>) = numbers.mapIndexed { i, number ->
        """{"id":"m$i","version_id":"m$i-1","name":"Way $i","asks_reference":false,"number":"$number"}"""
    }.joinToString(",", """{"revision":2,"methods":[""", "]}")

    private fun sizeOf(text: String) = layoutOf(text).layoutInput.style.fontSize

    /** How a text of the card is laid out. */
    private fun layoutOf(text: String): TextLayoutResult {
        val card = hasAnyAncestor(hasTestTag(PAYMENT_CARD))
        val node = compose.onNode(hasText(text, substring = true) and card, useUnmergedTree = true).fetchSemanticsNode()
        return mutableListOf<TextLayoutResult>().also { node.config[SemanticsActions.GetTextLayoutResult].action!!(it) }.single()
    }

    private fun assertPictureOf(least: Dp, screen: DpSize) {
        showAt(screen) { HomeScreen(shop.container) }
        payBy("BPI")
        see(spoken("Code for"))
        val width = picture().assertIsDisplayed().getUnclippedBoundsInRoot().width
        assertTrue("$width on $screen", width > least - 1.dp)
    }

    private fun picture() = compose.onAllNodes(hasTestTag(PAYMENT_CODE), useUnmergedTree = true).onFirst()

    private fun View.keepsScreenOn(): Boolean =
        keepScreenOn || this is ViewGroup && (0 until childCount).any { getChildAt(it).keepsScreenOn() }
}
