package app.wattlark.attendant

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderSale
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.ui.home.HomeScreen
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

/** Adding to an order that was sold already, from the Queue tab, and what the Shift tab says of it (024 US8). */
@RunWith(AndroidJUnit4::class)
class AddToOrderTest : ScreenTest() {
    private val now = System.currentTimeMillis()

    @Test
    fun f024_as8_1_each_single_item_has_add_ons_until_the_order_is_released() {
        openOrder(cleaning(quantity = 2))
        see(hasContentDescription(OF_FIRST))
        see(hasContentDescription("Add-ons of Deep Cleaning 2"))
        tap(sheetButton("Release"))
        see("Order 41: released")

        find(spoken("Order 41"))
        tap(spoken("Order 41"))
        see(button("Not released"))
        gone(hasContentDescription(OF_FIRST))
    }

    @Test
    fun f024_as8_2_what_it_has_is_marked_and_cannot_be_taken_off_or_taken_again() {
        openOrder(cleaning(quantity = 2, SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1)))
        see(inSheet("Sole Unyellowing"))
        tap(hasContentDescription(OF_FIRST))
        see("Has it already")
        see(spoken("Sole Unyellowing, ₱\u00A0150.00")).assertIsNotEnabled()
        see(sheetButton("Go on")).assertIsNotEnabled()

        tap(hasContentDescription("Deep Cleaning 2"))
        tap(spoken("Sole Unyellowing, ₱\u00A0150.00"))
        assertEquals("Picked", stateOf("Sole Unyellowing, ₱\u00A0150.00"))
    }

    @Test
    fun f024_as8_3_only_the_new_ones_and_their_cost_are_paid() {
        openOrder(cleaning(quantity = 1, SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1)))
        takeLaces("Add-ons of Deep Cleaning")

        see("Add to order 41")
        see("New laces")
        gone(hasText("Sole Unyellowing", substring = true))
        see(button("Cash"))
        see(button("GCash"))
        see(button("Confirm ₱\u00A080.00"))
        tap(button("Pay later"))
        see(button("Add, pay later"))
    }

    @Test
    fun f024_as8_3_the_button_stays_in_sight_with_large_text() {
        prepare(cleaning(quantity = 1))
        showSmallest { HomeScreen(shop.container) }
        openInQueue()
        takeLaces("Add-ons of Deep Cleaning")

        see(button("Confirm ₱\u00A080.00")).assertIsDisplayed()
        see(button("Pay later")).performScrollTo().assertIsDisplayed()
        see(button("Confirm ₱\u00A080.00")).assertIsDisplayed()
    }

    @Test
    fun f024_as8_4_it_is_recorded_as_a_sale_that_names_the_order_and_the_single_item() {
        shop.answer("POST records/sale", EXTRA)
        openOrder(cleaning(quantity = 2))
        takeLaces("Add-ons of Deep Cleaning 2")
        tap(button("Confirm ₱\u00A080.00"))
        sent("POST records/sale")

        val sale = shop.sent("POST records/sale")
        assertEquals("o41", sale["order"]!!.jsonObject["id"]!!.jsonPrimitive.content)
        val addOn = sale["add_ons"]!!.jsonArray.single().jsonObject
        assertEquals(listOf("1", "2"), listOf("line", "piece").map { addOn[it]!!.jsonPrimitive.content })
        assertNull("no lines of its own", sale["lines"])
        assertNull("no number either", sale["order_number"])
    }

    @Test
    fun f024_as8_5_it_is_under_its_single_item_when_the_order_is_shown_again() {
        openOrder(cleaning(quantity = 1))
        shop.cutOff()
        takeLaces("Add-ons of Deep Cleaning")
        tap(button("Confirm ₱\u00A080.00"))

        see(inSheet("New laces"))
        see(hasContentDescription("Add-ons of Deep Cleaning"))
    }

    @Test
    fun f024_as8_5_the_sale_names_its_order_and_leads_to_it() {
        shop.answer("GET shifts/current", """{$SHIFT,"sales":[$EXTRA]}""")
        prepare(cleaning(quantity = 1))
        showHome()
        openTab("Shift")
        find(spoken("New laces"))
        tap(spoken("New laces"))

        see("Added to order 41")
        see(inSheet("New laces"))
        see(inSheet("Deep Cleaning 1"))
        tap(sheetButton("Show order"))
        see(inSheet("Bought"))
        see(hasContentDescription("Add-ons of Deep Cleaning"))
    }

    @Test
    fun f024_as8_6_what_was_added_unpaid_is_owed_with_the_rest_and_paid_at_once() {
        openOrder(cleaning(quantity = 1).copy(saleId = "sale1", owedMinor = 29_900, sales = listOf(OrderSale("sale1", totalMinor = 29_900, paid = false))))
        shop.cutOff()
        takeLaces("Add-ons of Deep Cleaning")
        tap(button("Pay later"))
        tap(button("Add, pay later"))

        see("₱\u00A0379.00")
        tap(sheetButton("Take payment"))
        see(button("Take ₱\u00A0379.00"))
    }

    @Test
    fun f027_as2_7_too_little_of_what_an_add_on_uses_is_said_and_does_not_stop_it() {
        prepare(cleaning(quantity = 1), WITH_USES)
        showHome()
        openInQueue()
        takeLaces("Add-ons of Deep Cleaning")

        see("Lace Wax: only 5 ml left in stock")
        see(button("Confirm ₱\u00A080.00")).assertIsEnabled()
    }

    private fun prepare(order: Order, catalogue: String = CATALOGUE) {
        shop.answer("GET catalogue", catalogue)
        shop.container.clock.heard(now)
        shop.hasInQueue(order)
    }

    private fun openOrder(order: Order) {
        prepare(order)
        showHome()
        openInQueue()
    }

    private fun openInQueue() {
        openTab("Queue")
        tap(spoken("Services, 1"))
        tap(spoken("Order 41"))
    }

    private fun takeLaces(of: String) {
        tap(hasContentDescription(of))
        tap(spoken("New laces, ₱\u00A080.00"))
        tap(sheetButton("Go on"))
    }

    private fun inSheet(text: String) = (hasText(text, substring = true) or hasContentDescription(text, substring = true)) and hasAnyAncestor(isDialog())

    private fun stateOf(tile: String) = see(spoken(tile) and SemanticsMatcher.keyIsDefined(SemanticsProperties.StateDescription))
        .fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription)

    /** It is ready, so that Release is the next step. */
    private fun cleaning(quantity: Long, vararg had: SoldAddOn) = Order(
        "o41", number = 41, name = "Ben", soldMs = now - 600_000,
        items = listOf(SoldItem(ItemKind.Service, "Deep Cleaning", quantity, itemId = "deep", tracked = true, line = 1, addOns = had.toList())), machines = emptyList(),
        entries = listOf(OrderEntry("s1", "k1", QueueStep.Started, tsMs = now - 500_000), OrderEntry("s2", "k2", QueueStep.Finished, tsMs = now - 400_000)),
    )

    private companion object {
        const val OF_FIRST = "Add-ons of Deep Cleaning 1"
        const val SHIFT = """"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000"""
        const val EXTRA = """{"id":"sale9","ts_ms":1765804000000,"payment":"cash","total_minor":8000,"state":"recorded","recorded_by":"Ana","lines":[],
            "adds_to":{"id":"o41","number":41,"sale_id":"sale1"},
            "add_ons":[{"line":1,"with":"Deep Cleaning","piece":1,"item_id":"laces","item_name":"New laces","item_kind":"product","quantity":1,"unit_price_minor":8000}]}"""
        const val CATALOGUE = """{"items":[
            {"id":"deep","name":"Deep Cleaning","kind":"service","price_minor":29900,"tracked":true,"add_ons":["sole","laces"]},
            {"id":"sole","name":"Sole Unyellowing","kind":"service","price_minor":15000,"sold":"add_on","one_only":true},
            {"id":"laces","name":"New laces","kind":"product","price_minor":8000,"unit":"pair","on_hand":12,"low":false,"below_zero":false,"sold":"add_on"}
        ],"machines":[]}"""

        /** New laces use 10 ml, and there are 5. */
        val WITH_USES = CATALOGUE
            .replace(""""id":"laces",""", """"id":"laces","uses":[{"item_id":"wax","amount":10}],""")
            .replace("""],"machines"""", """,{"id":"wax","name":"Lace Wax","kind":"product","sold":"not_sold","price_minor":null,"unit":"ml","on_hand":5}],"machines"""")
    }
}
