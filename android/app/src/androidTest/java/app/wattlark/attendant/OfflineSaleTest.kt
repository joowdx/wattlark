package app.wattlark.attendant

import androidx.compose.ui.test.hasText
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** Selling with the server gone, on the real screens (013 US1). */
@RunWith(AndroidJUnit4::class)
class OfflineSaleTest : ScreenTest() {
    @Test
    fun f013_as1_1_sales_without_the_server_are_kept_and_counted() {
        openShiftThenCutOff()

        tap(spoken("Regular wash"))
        see("Machine states are not known while offline.")
        tap(spoken("Washer 1"))
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("Confirm ₱ 75.00"))
        see("Saved on this tablet")
        see(spoken("Detergent, product, ₱ 15.00, 21 on hand, sachet, low stock, this tablet"))

        tap(spoken("Shoe cleaning"))
        tap(button("Pay"))
        tap(button("GCash"))
        type("GCash reference number", "G-9")
        tap(button("Confirm ₱ 250.00"))
        see(tab("Shift"))

        openTab("Shift")
        see("Includes 2 not sent yet")
        see("Expected cash ₱ 575.00 · GCash ₱ 250.00")
        assertEquals(2, compose.onAllNodes(spoken("")).fetchSemanticsNodes().count { "Waiting to send" in it.config.toString() })
        assertEquals("nothing reached the server", 0, shop.count("POST records/sale"))
    }

    @Test
    fun f015_until_the_methods_are_known_only_cash_can_be_taken_and_a_line_says_so() {
        shop.drop("GET payment-methods")
        showHome()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see("Other payment methods are not available yet.")
        gone(button("GCash"))
        tap(button("Confirm ₱ 15.00"))
        see(tab("Shift"))
    }

    @Test
    fun f013_as1_6_a_shift_is_closed_without_the_server() {
        openShiftThenCutOff()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("Confirm"))

        openTab("Shift")
        tap(spoken("More for the sale"))
        tap(button("Request void"))
        type("Reason", "Wrong item")
        tap(button("Send request"))
        see("Waiting to send · Void requested")

        tap(button("Close shift"))
        type("Counted cash", "515")
        tap(sheetButton("Close shift"))
        see("Shift closed")
        see("These can still change when everything is sent.")
        see(button("Sign out"))
        gone(button("Done"))
    }

    private fun openShiftThenCutOff() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        shop.answer("POST records/shift_open", EMPTY_SHIFT)
        showHome()
        type("Cash in the drawer (₱)", "500")
        tap(button("Open shift"))
        see(spoken("Regular wash"))
        shop.cutOff()
        see(hasText("Prices from", substring = true))
    }

    companion object {
        const val EMPTY_SHIFT = """{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"sales":[]}"""
    }
}
