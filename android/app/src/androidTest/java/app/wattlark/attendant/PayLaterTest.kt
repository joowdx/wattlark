package app.wattlark.attendant

import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.LoadState
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** Orders that are paid later: sold, paid, taken back, and on the shift (014 US8). */
@RunWith(AndroidJUnit4::class)
class PayLaterTest : ScreenTest() {
    private val now = System.currentTimeMillis()
    private val washing = washing(now)
    private val ready = washing.copy(entries = washing.entries + OrderEntry("e2", "k2", QueueStep.Packed, tsMs = now - 5 * MINUTE))

    @Test
    fun f014_as8_1_a_sale_is_recorded_to_be_paid_later() {
        shop.answer("POST records/sale", TestShop.SALE)
        showHome()
        tap(spoken("Regular wash"))
        tap(button("Pay"))
        tap(button("Pay later"))
        see(button("Pay later")).assertIsSelected()
        tap(button("Record, not paid"))

        see("Write 27 on the bag")
        sent("POST records/sale")
        val sale = shop.sent("POST records/sale")
        assertEquals("later", sale["payment"]!!.jsonPrimitive.content)
        assertTrue(sale["version_id"].let { it == null || it == JsonNull })
    }

    @Test
    fun f014_as8_2_products_alone_are_paid_at_once() {
        showHome()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see(button("Confirm"))
        gone(button("Pay later"))
    }

    @Test
    fun f014_as8_3_an_order_is_paid_by_a_method_while_it_is_in_the_machine() {
        openQueue(washing)
        tap(spoken("Order 28"))
        tap(button("Take payment"))
        see(hasText("Order 28, Ben"))
        see(button("GCash"))
        shop.cutOff()
        tap(button("GCash"))
        see("Pay with GCash")
        type("Reference number", "G280028")
        tap(button("Take ₱\u00A0140.00"))

        see(spoken("Order 28, Ben, washing"))
        gone(hasContentDescription("Not paid", substring = true))
        openTab("Shift")
        see(spoken("Order 28, "))
        see("Paid for earlier orders")
    }

    @Test
    fun f014_as8_5_the_payment_comes_before_the_release_and_both_go_in_one_tap() {
        shop.answer("POST records/payment", """{"id":"p1"}""")
        shop.answer("POST records/queue", "{}")
        openQueue(ready)
        tap(spoken("Order 28"))
        tap(sheetButton("Release"))
        tap(button("Take ₱\u00A0140.00 and release"))

        see("Order 28: released")
        sent("POST records/queue")
        val payment = shop.sent("POST records/payment")
        assertEquals("14000", payment["amount_minor"]!!.jsonPrimitive.content)
        assertEquals("cash", payment["payment"]!!.jsonPrimitive.content)
        assertEquals("released", shop.sent("POST records/queue")["steps"]!!.jsonArray.single().jsonObject["step"]!!.jsonPrimitive.content)
    }

    @Test
    fun f014_as8_5_going_back_from_the_payment_changes_nothing() {
        openQueue(ready)
        shop.cutOff()
        tap(spoken("Order 28"))
        tap(sheetButton("Release"))
        see(button("Take ₱\u00A0140.00 and release"))
        tap(hasClickAction() and hasContentDescription("Back"))

        see(button("Take payment"))
        assertEquals(0, shop.count("POST records/payment"))
    }

    @Test
    fun f014_as8_3_money_needs_an_open_shift() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        openQueue(washing)
        tap(spoken("Order 28"))
        tap(button("Take payment"))
        see("Open a shift to take a payment.")
        gone(button("Take ₱\u00A0140.00"))
        tap(button("Open shift"))

        see(tab("Shift")).assertIsSelected()
        see("Open your shift")
    }

    @Test
    fun f014_fr037_a_void_is_asked_for_an_order_that_is_not_paid() {
        openQueue(washing)
        shop.cutOff()
        tap(spoken("Order 28"))
        tap(button("Request void"))
        see("Nothing changes until the request is approved.")
        type("Reason", "Went home")
        tap(button("Send request"))

        see("Void requested")
    }

    @Test
    fun f014_as8_7_the_shift_lists_the_money_for_earlier_orders_and_what_is_not_paid() {
        shop.answer("GET shifts/current", SHIFT)
        showHome()
        openTab("Shift")

        see("Paid for earlier orders")
        see(spoken("Order 12, "))
        see("Not paid")
        see(spoken("Order 15, ₱\u00A070.00"))
    }

    @Test
    fun f014_as8_11_a_payment_is_taken_back_for_a_reason() {
        shop.answer("GET shifts/current", SHIFT)
        showHome()
        openTab("Shift")
        see("Paid for earlier orders")
        shop.cutOff()
        tap(spoken("More for order 12"))
        tap(button("Undo payment"))
        see("The ₱\u00A0140.00 still counts until the request is approved.")
        type("Reason", "Wrong order")
        tap(button("Send request"))

        see("Undo requested")
    }

    @Test
    fun f014_as8_7_a_closed_shift_lists_them_too() {
        shop.answer("GET shifts/current", SHIFT)
        shop.answer("POST records/shift_close", CLOSING)
        showHome()
        openTab("Shift")
        tap(button("Close shift"))
        type("Counted cash", "640")
        tap(sheetButton("Close shift"))

        see("Shift closed")
        see("Paid for earlier orders")
        see("Order 12 · Cash")
        see("Not paid")
        see("Order 15")
    }

    private fun openQueue(vararg orders: Order) {
        shop.container.clock.heard(now)
        shop.hasInQueue(*orders)
        showHome()
        openTab("Queue")
    }

    companion object {
        private const val MINUTE = 60_000L

        /** Its wash is over, and nothing of it is paid. */
        fun washing(now: Long) = Order(
            "o28", saleId = "sale28", number = 28, name = "Ben", soldMs = now - 60 * MINUTE, items = washAndDry(1, 0), owedMinor = 14_000,
            entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, Run(MachineKind.Washer, 1), Ref("w2", "Washer 2"), tsMs = now - 50 * MINUTE)),
            machines = listOf(Load(Run(MachineKind.Washer, 1), "w2", LoadState.Finished, sinceMs = now - 12 * MINUTE, again = false)),
        )

        private const val EARLIER = """"earlier":[{"id":"pay1","key":"pay-key","order":{"id":"o12","number":12},"ts_ms":1765803000000,"amount_minor":14000,"photo":"here"}]"""
        private const val NOT_PAID = """"not_paid":[{"order":{"id":"o15","number":15},"total_minor":7000}]"""
        const val SHIFT = """{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"sales":[],$EARLIER,$NOT_PAID}"""
        const val CLOSING = """{"shift":{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"counted_minor":64000},
            "summary":{"expected_minor":64000,"difference_minor":0,"methods":[],"pending_voids":[],$EARLIER,$NOT_PAID}}"""
    }
}
