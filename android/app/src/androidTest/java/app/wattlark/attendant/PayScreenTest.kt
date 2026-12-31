package app.wattlark.attendant

import android.view.View
import android.view.ViewGroup
import android.view.inspector.WindowInspector
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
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
        listOf("Main St", "BPI", "InstaPay QR", "MA*** S.", "MARIA SANTOS MADEUP", "₱\u00A015.00").forEach { see(hasText(it)) }
        see(spoken("Code for ₱\u00A015.00, BPI, InstaPay QR, MA*** S."))
        compose.onAllNodes(hasText("The customer types", substring = true)).assertCountEquals(0)
        assertTrue("the screen stays on", WindowInspector.getGlobalWindowViews().any { it.keepsScreenOn() })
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
        val mark = pattern.places().filter { (row, col) -> pattern.isUnderMark(row, col) }.map { (row, col) -> pixels[at(col), at(row)] }.toList()
        assertTrue("the launcher icon's bird is in the middle", mark.count { it == Color(0xFF111111) } > mark.size / 5)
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
        see(hasText("₱\u00A015.00")).assertIsDisplayed()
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
        see(button("Record")).assertIsDisplayed().assertIsEnabled()
    }

    @Test
    fun f015_as6_6_a_number_is_shown_as_large_as_the_amount_and_without_a_code() {
        showHome()
        payBy("Card")

        listOf("Main St", "Card", TestShop.NUMBER, "₱\u00A015.00").forEach { see(hasText(it)) }
        see(spoken("Send ₱\u00A015.00 to Card, number ${TestShop.NUMBER}."))
        assertEquals(sizeOf("₱\u00A015.00"), sizeOf(TestShop.NUMBER))
        listOf(hasTestTag(PAYMENT_CODE), hasText("InstaPay QR"), hasText("QR Ph")).forEach {
            compose.onAllNodes(it, useUnmergedTree = true).assertCountEquals(0)
        }
        compose.onAllNodes(hasText("The customer types", substring = true)).assertCountEquals(0)
        gone(field("Reference number"))
        gone(button("Code not accepted"))
        see(button("Record ₱\u00A015.00")).assertIsEnabled()
    }

    @Test
    fun f015_as6_6_a_long_number_is_whole_and_no_smaller_with_the_largest_text() {
        val digits = "123456789012345678901234567890"
        val groups = digits.chunked(4)
        val numbers = listOf(digits, groups.joinToString(" "), groups.joinToString("-"))
        shop.answer("GET payment-methods", numbered(numbers))
        showSmallest { HomeScreen(shop.container) }
        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        tap(button("Pay"))

        numbers.forEachIndexed { i, number ->
            tap(button("Way $i"))
            see(spoken("Send ₱\u00A015.00 to Way $i, number $number."))
            val layout = layoutOf("1234")
            val text = layout.layoutInput.text.text
            assertEquals(number, text.filter { it.isDigit() || it in " -" })
            assertFalse("$number is cut", layout.isCut)
            assertEquals(number, sizeOf("₱\u00A015.00"), layout.layoutInput.style.fontSize)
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
        see(hasText("₱\u00A015.00"))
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
        see(button("Confirm ₱\u00A015.00"))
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
        see("This reference is already on the ₱\u00A015.00 sale of ")
        see(button("Record")).assertIsEnabled()
    }

    @Test
    fun f026_as5_6_what_was_read_stands_under_the_reference_and_cannot_be_changed() {
        photographed("Paid to", "LIZA MADEUP", "******4471", "Amount PHP 15.00", "Fee PHP 10.00", "InstaPay Ref. No. 305917", "Ref No. 7012345678901", "Dec 20, 2020 4:15 PM")

        val reference = see(field("Reference number")).assertTextEquals("7012345678901").getUnclippedBoundsInRoot()
        listOf("Amount" to "₱\u00A015.00", "Date" to "Dec 20, 2020", "InstaPay" to "305917", "Paid to" to "ends in 4471, LIZA MADEUP").forEach { (label, value) ->
            val fact = see(hasText(label) and hasText(value, substring = true)).performScrollTo()
            fact.assert(hasClickAction().not())
            assertTrue(label, fact.getUnclippedBoundsInRoot().top >= reference.top)
        }
        gone(hasText("10.00", substring = true))
    }

    @Test
    fun f026_as5_6_what_was_not_read_is_not_listed() {
        photographed("Ref No. 7012345678901")

        see(field("Reference number"))
        listOf("Amount", "Date", "InstaPay", "Paid to").forEach { gone(hasText(it)) }
    }

    @Test
    fun f026_as6_1_another_amount_is_told_but_not_when_it_is_the_fee() {
        photographed("Amount PHP 25.00", "Fee PHP 10.00", "Ref No. 7012345678901", again = listOf("Amount PHP 26.00", "Fee PHP 10.00", "Ref No. 7012345678901"))
        see(field("Reference number"))
        gone(hasText("The receipt says", substring = true))

        tap(button("Take again"))
        see("The receipt says ₱\u00A026.00. The payment is ₱\u00A015.00.")
    }

    @Test
    fun f026_as6_2_an_old_receipt_is_told() {
        photographed("Ref No. 7012345678901", "Dec 20, 2020 4:15 PM")

        see("The receipt is from Dec 20, 2020, 4:15")
    }

    @Test
    fun f026_as6_3_another_account_is_told_with_that_of_the_shop() {
        photographed("Paid to", "0917 *** 7719", "Ref No. 7012345678901")

        see("The receipt was paid to an account that ends in 7719. GCash of the shop is 0917 555 0142.")
    }

    @Test
    fun f026_as6_4_a_payment_that_failed_or_is_processing_is_told() {
        photographed("Payment failed", "Ref No. 7012345678901", again = listOf("Your transfer is processing", "Ref No. 7012345678901"))
        see("The receipt says that the payment failed.")

        tap(button("Take again"))
        see("The receipt says that the payment is still processing.")
    }

    @Test
    fun f026_as6_6_all_that_does_not_fit_stands_above_the_reference_and_the_attendant_decides() {
        photographed("Payment failed", "Amount PHP 26.00", "Paid to", "0917 *** 7719", "Ref No. 7012345678901", "Dec 20, 2020 4:15 PM")

        val tops = listOf("The receipt says that the payment failed.", "The receipt says ₱\u00A026.00.", "The receipt was paid to", "The receipt is from")
            .map { see(hasText(it, substring = true)).getUnclippedBoundsInRoot().top }
        assertEquals("the most important first", tops.sorted(), tops)
        assertTrue(tops.last() < see(field("Reference number")).getUnclippedBoundsInRoot().top)

        tap(button("Use this number"))
        see("The receipt says that the payment failed.")
        tap(readyButton("Record"))
        sent("POST records/sale")
    }

    /** At "Check the number" for ₱ 15.00 by GCash; [again] is the receipt of the next photo. */
    private fun photographed(vararg lines: String, again: List<String>? = null) {
        shop.container.clock.heard(System.currentTimeMillis())
        shop.answer("GET payment-methods", TestShop.METHODS.replace(""""name":"GCash"""", """"name":"GCash","account":"0917 555 0142""""))
        shop.answer("POST records/sale", TestShop.SALE)
        val receipts = listOfNotNull(lines.toList(), again).map { madeUpReceipt(*it.toTypedArray()) }
        show { HomeScreen(shop.container, inTurn(*receipts.toTypedArray())) }
        payBy("GCash")
        tap(button("Take photo"))
        see("Check the number")
    }

    private fun numbered(numbers: List<String>) = numbers.mapIndexed { i, number ->
        """{"id":"m$i","version_id":"m$i-1","name":"Way $i","asks_reference":false,"number":"$number"}"""
    }.joinToString(",", """{"revision":2,"methods":[""", "]}")

    private fun sizeOf(text: String) = layoutOf(text).layoutInput.style.fontSize

    /** How a text of the card is laid out. */
    private fun layoutOf(text: String): TextLayoutResult =
        layoutOf(hasText(text, substring = true) and hasAnyAncestor(hasTestTag(PAYMENT_CARD)))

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
