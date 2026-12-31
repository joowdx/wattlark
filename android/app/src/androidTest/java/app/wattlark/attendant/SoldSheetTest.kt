package app.wattlark.attendant

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.performScrollTo
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Test

/** What a tapped row of the Shift tab says was sold (018 US4). */
class SoldSheetTest : ScreenTest() {
    @Test
    fun f018_as4_7_the_menu_keeps_its_three_actions_and_does_not_open_the_sheet() {
        shop.answer("GET shifts/current", PAID_LATER)
        showHome()
        openTab("Shift")

        tap(spoken("More for the sale"))

        listOf("Photo", "Undo payment", "Request void").forEach { see(sheetButton(it)) }
        gone(inSheet("Total"))
    }

    @Test
    fun f018_as4_1_a_row_is_a_button_that_shows_what_was_sold() {
        showHome()
        openTab("Shift")

        see(spoken("Regular wash, Detergent ×2")).assert(says("Show what was sold"))
        tap(spoken("Regular wash, Detergent ×2"))

        listOf("Regular wash", "Detergent", "2 × ₱\u00A07.50", "Total", "₱\u00A075.00", "GCash · G1").forEach { see(inSheet(it)) }
    }

    @Test
    fun f018_as4_2_a_package_has_its_items_under_it_each_with_its_price_in_it() {
        shop.answer("GET shifts/current", packageAt(8_100, wash = ""","unit_price_minor":6000""", surf = ""","unit_price_minor":1500"""))
        showHome()
        openTab("Shift")

        tap(spoken("Full,"))

        see(row("Full", "₱\u00A081.00", "1 × ₱\u00A081.00"))
        see(row("Wash", "₱\u00A054.00", "1 × ₱\u00A060.00 ₱\u00A054.00"))
        see(row("Surf", "₱\u00A027.00", "2 × ₱\u00A015.00 ₱\u00A013.50"))
    }

    @Test
    fun f018_as4_2_items_of_a_sale_kept_without_their_own_prices_have_no_amounts() {
        shop.answer("GET shifts/current", packageAt(8_100))
        showHome()
        openTab("Shift")

        tap(spoken("Full,"))

        see(row("Wash", "× 1"))
        see(row("Surf", "× 2"))
    }

    @Test
    fun f018_as4_6_an_order_of_an_earlier_shift_and_one_that_is_not_paid() {
        shop.answer("GET shifts/current", PayLaterTest.SHIFT)
        showHome()
        openTab("Shift")

        listOf("Order 12, ", "Order 15, ").forEach { order ->
            see(spoken(order)).assert(says("Show what was sold"))
            tap(spoken(order))
            see(inSheet("This needs the connection. The sale was made in an earlier shift."))
            goBackFrom(inSheet("Total"))
        }
    }

    @Test
    fun f018_as4_8_a_row_has_the_customers_name_beside_the_number() {
        shop.answer("GET shifts/current", PAID_LATER)
        shop.hasInQueue(ApiJson.decodeFromString("""{"id":"o28","number":28,"name":"Mira","sold_ms":1765801000000,"items":[],"machines":[]}"""))
        showHome()
        openTab("Shift")

        see(spoken("Regular wash, Order 28, Mira, "))
    }

    @Test
    fun f018_as4_1_a_long_sale_scrolls_with_large_text() {
        shop.answer("GET shifts/current", LONG)
        showSmallest { HomeScreen(shop.container) }
        openTab("Shift")
        find(spoken("Item 1,"))
        tap(spoken("Item 1,"))

        see(inSheet("Item 20")).performScrollTo().assertIsDisplayed()
        see(inSheet("GCash · 1234567890123")).performScrollTo().assertIsDisplayed()
        see(inSheet("Sold by Rosa (owner)")).performScrollTo().assertIsDisplayed()
    }

    private fun row(vararg texts: String) = texts.map { hasText(it) }.reduce { all, text -> all and text } and hasAnyAncestor(isDialog())

    private fun inSheet(text: String) = hasText(text, substring = true) and hasAnyAncestor(isDialog())

    /** What TalkBack says that a double tap does. */
    private fun says(label: String) = SemanticsMatcher("is a button to \"$label\"") { node ->
        node.config.getOrNull(SemanticsProperties.Role) == Role.Button && node.config.getOrNull(SemanticsActions.OnClick)?.label == label
    }

    private companion object {
        const val SHIFT = """"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000"""
        const val PAID_LATER = """{$SHIFT,"sales":[
            {"id":"sale1","ts_ms":1765801000000,"payment":"later","paid":"later","total_minor":6000,"state":"recorded","order":{"id":"o28","number":28},
             "taken":{"id":"pay1","key":"pay-key","order":{"id":"o28","number":28},"ts_ms":1765803000000,"amount_minor":6000,"photo":"here"},
             "lines":[{"item_id":"wash","item_name":"Regular wash","item_kind":"washer","quantity":1,"unit_price_minor":6000,"line_total_minor":6000}]}]}"""
        fun packageAt(minor: Long, wash: String = "", surf: String = "") = """{$SHIFT,"sales":[
            {"id":"sale1","ts_ms":1765801000000,"payment":"cash","total_minor":$minor,"state":"recorded","lines":[
                {"item_id":"full","item_name":"Full","item_kind":"package","quantity":1,"unit_price_minor":$minor,"line_total_minor":$minor,"parts":[
                    {"item_id":"wash","item_name":"Wash","item_kind":"washer","quantity":1$wash},
                    {"item_id":"surf","item_name":"Surf","item_kind":"product","quantity":2$surf,"choice":"Detergent"}]}]}]}"""
        val LINES = (1..20).joinToString(",") {
            """{"item_id":"i$it","item_name":"Item $it","item_kind":"service","quantity":1,"unit_price_minor":123456,"line_total_minor":123456}"""
        }
        val LONG = """{$SHIFT,"sales":[
            {"id":"sale1","ts_ms":1765801000000,"payment":"method","method":{"id":"gcash","name":"GCash"},"reference":"1234567890123",
             "total_minor":2469120,"state":"recorded","recorded_by":"Rosa","by_owner":true,"lines":[$LINES]}]}"""
    }
}
