package app.wattlark.attendant

import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.hasText
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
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
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("Confirm ₱\u00A075.00"))
        see("Saved on this tablet")
        tap(button("Leave it waiting"))
        see(spoken("Detergent, product, ₱\u00A015.00, 21 on hand, sachet, low stock, this tablet"))

        tap(spoken("Shoe cleaning"))
        tap(button("Pay"))
        tap(button("GCash"))
        type("Reference number", "G900009")
        tap(button("Record ₱\u00A0250.00"))
        see(tab("Shift"))

        openTab("Shift")
        see("Includes 2 not sent yet")
        see("Expected cash ₱\u00A0575.00 · GCash ₱\u00A0250.00")
        assertEquals(2, compose.onAllNodes(spoken("")).fetchSemanticsNodes().count { "Waiting to send" in it.config.toString() })
        assertEquals("nothing reached the server", 0, shop.count("POST records/sale"))
    }

    @Test
    fun f015_as7_1_a_sale_by_a_code_is_made_offline_and_sent_later() {
        shop.answer("GET payment-methods", TestShop.CODED_METHODS)
        openShiftThenCutOff()

        tap(spoken("Shoe cleaning"))
        tap(button("Pay"))
        tap(button("BPI"))
        see(spoken("Code for ₱\u00A0250.00, BPI, InstaPay QR, MA*** S."))
        type("Reference number", "7012 345 678901")
        tap(button("Record ₱\u00A0250.00"))
        see("Saved on this tablet")
        assertEquals(0, shop.count("POST records/sale"))

        shop.answer("POST records/sale", TestShop.SALE)
        shop.comeBack()
        sent("POST records/sale")
        val sale = shop.sent("POST records/sale")
        assertEquals("bpi-1", sale["version_id"]!!.jsonPrimitive.content)
        assertEquals("7012 345 678901", sale["reference"]!!.jsonObject["number"]!!.jsonPrimitive.content)
        assertEquals("method", sale["payment"]!!.jsonPrimitive.content)
    }

    @Test
    fun f015_as6_8_a_sale_by_a_number_is_made_offline_and_sent_later() {
        shop.answer("GET payment-methods", TestShop.CODED_METHODS)
        openShiftThenCutOff()

        tap(spoken("Shoe cleaning"))
        tap(button("Pay"))
        tap(button("Card"))
        see(spoken("Send ₱\u00A0250.00 to Card, number ${TestShop.NUMBER}."))
        tap(button("Record ₱\u00A0250.00"))
        see("Saved on this tablet")
        assertEquals(0, shop.count("POST records/sale"))

        shop.answer("POST records/sale", TestShop.SALE)
        shop.comeBack()
        sent("POST records/sale")
        assertEquals("card-1", shop.sent("POST records/sale")["version_id"]!!.jsonPrimitive.content)
    }

    @Test
    fun f015_until_the_methods_are_known_only_cash_can_be_taken_and_a_line_says_so() {
        shop.drop("GET payment-methods")
        showHome()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see("Other payment methods are not available yet.")
        gone(button("GCash"))
        tap(button("Confirm ₱\u00A015.00"))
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

    @Test
    fun f014_as6_1_and_as8_13_an_order_goes_from_the_sale_to_its_release_without_the_server() {
        openShiftThenCutOff()

        tap(spoken("Regular wash"))
        tap(button("Pay"))
        tap(button("Pay later"))
        tap(button("Record, not paid"))
        see("Write 27 on the bag")
        see("Saved on this tablet")
        tap(button("Put in a machine"))
        see("Machine states are not available while offline.")
        tap(spoken("Washer 1"))
        see("27 is in Washer 1")

        see("Changes from other tablets may be missing.")
        see(spoken("Order 27, washing, ")).assertContentDescriptionContains("Waiting to send", substring = true)
        tap(spoken("Order 27"))
        tap(button("Packed"))
        tap(spoken("Order 27, ready"))
        tap(sheetButton("Release"))
        tap(button("Take ₱\u00A060.00 and release"))
        see("Order 27: released")
        see("Nothing in the queue.")
        openTab("Shift")
        see("Expected cash ₱\u00A0560.00")
        assertEquals("nothing reached the server", 0, shop.count("POST records/sale"))

        shop.answer("POST records/sale", TestShop.SALE)
        shop.answer("POST records/queue", "{}")
        shop.answer("POST records/payment", """{"id":"pay1"}""")
        shop.comeBack()
        sent("POST records/queue", times = 3)
        compose.waitForIdle()
        assertEquals("each is sent once", listOf(1, 3, 1), listOf("sale", "queue", "payment").map { shop.count("POST records/$it") })
        val payment = shop.sent("POST records/payment")
        assertEquals("6000", payment["amount_minor"]!!.jsonPrimitive.content)
        assertEquals("by the sale's key, as the tablet knew no id", payment["order"], shop.sent("POST records/queue")["order"])
        assertEquals(setOf("key"), payment["order"]!!.jsonObject.keys)
    }

    private fun openShiftThenCutOff() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        shop.answer("POST records/shift_open", EMPTY_SHIFT)
        showHome()
        openShift()
        see(spoken("Regular wash"))
        shop.cutOff()
        see(hasText("Prices from", substring = true))
    }

    companion object {
        const val EMPTY_SHIFT = """{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"sales":[]}"""
    }
}
