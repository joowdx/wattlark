package app.wattlark.attendant

import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The Stock rows of contracts/app-ui.md "Actions that must stay" (AS8-12). */
@RunWith(AndroidJUnit4::class)
class StockActionsTest : ScreenTest() {
    @Before
    fun openStock() {
        shop.answer("POST records/stock", TestShop.STOCKED)
    }

    @Test
    fun as8_12_stock_actions() {
        shop.drop("GET stock")
        showHome()
        openTab("Stock")
        see("Can't reach the shop server")
        shop.answer("GET stock", TestShop.STOCK)
        tap(button("Try again"))

        listOf("Stock in" to "Note (optional)", "Write off" to "Damaged", "Count" to "Leave a product blank").forEach { (action, opens) ->
            tap(spoken("Detergent"))
            tap(sheetButton(action))
            goBackFrom(if (action == "Stock in") field(opens) else hasText(opens, substring = true))
        }
        tap(button("Count the shelf"))
        see("Leave a product blank")
    }

    @Test
    fun as8_12_stock_in_actions() {
        openRow("Stock in")
        tap(spoken("One more Detergent"))
        tap(spoken("One more Detergent"))
        tap(spoken("One less Detergent"))
        see(button("Stock in 2"))
        retype(UNITS, "48")
        type("Note (optional)", "DR 1234")
        goBackFrom(button("Stock in 48"))

        openRow("Stock in", shown = true)
        tap(button("Stock in 48"))
        see("Stock in recorded")
        assertEquals("48", entry()["quantity"]!!.jsonPrimitive.content)
        assertEquals("DR 1234", entry()["note"]!!.jsonPrimitive.content)
    }

    @Test
    fun as8_12_write_off_actions() {
        openRow("Write off")
        tap(spoken("One more Detergent"))
        listOf("Damaged", "Expired", "Used in shop", "Other").forEach { tap(button(it)) }
        type("What happened", "Rain")
        goBackFrom(button("Write off 2"))

        openRow("Write off", shown = true)
        tap(button("Write off 2"))
        see("Write-off recorded")
        assertEquals("2", entry()["quantity"]!!.jsonPrimitive.content)
        assertEquals("other", entry()["reason"]!!.jsonPrimitive.content)
        assertEquals("Rain", entry()["note"]!!.jsonPrimitive.content)
    }

    @Test
    fun as8_12_count_actions() {
        openRow("Count")
        type("Counted Detergent (sachet)", "20")
        type("Counted Bleach (bottle)", "3")
        goBackFrom(hasText("Leave a product blank", substring = true))

        tap(button("Count the shelf"))
        tap(button("Record count"))
        see("Count recorded")
        assertEquals(listOf("20", "3"), entries().map { it["counted"]!!.jsonPrimitive.content })
    }

    @Test
    fun f013_as4_5_a_delivery_is_kept_without_the_server() {
        showHome()
        openTab("Stock")
        see(spoken("Detergent"))
        shop.cutOff()
        see("this tablet")

        tap(spoken("Detergent"))
        see(hasText("22 on hand · sachet · this tablet") and hasAnyAncestor(isDialog()))
        tap(sheetButton("Stock in"))
        see(field(UNITS))
        see(hasText("22 on hand · sachet · this tablet") and hasAnyAncestor(isDialog()))
        retype(UNITS, "48")
        tap(button("Stock in 48"))

        see("Saved on this tablet")
        see(spoken("Detergent, 70 on hand, sachet"))
    }

    /** The marks of 027's contracts/app-ui.md "Stock", with the two fields of a product that comes in packs. */
    @Test
    fun f027_as6_2_a_delivery_is_typed_in_packs() {
        shop.answer("GET stock", PACKED)
        showHome()
        openTab("Stock")
        see(spoken("Repellent Spray, Not sold, -30 on hand, ml, below zero, Below zero. Count it or type in a delivery."))
        tap(spoken("Shoe Cleaner, Not sold, 5500 on hand, ml, 1 jug and 1,500 ml"))
        see("5,500 ml on hand, 1 jug and 1,500 ml")

        tap(sheetButton("Stock in"))
        see("1 jug is 4,000 ml")
        type("Jugs", "2")
        see("Together 8,000 ml")
        tap(button("Stock in 8,000 ml"))

        see("Stock in recorded")
        assertEquals("8000", entry()["quantity"]!!.jsonPrimitive.content)
    }

    private fun openRow(action: String, shown: Boolean = false) {
        if (!shown) {
            showHome()
            openTab("Stock")
        }
        tap(spoken("Detergent"))
        tap(sheetButton(action))
    }

    private fun entries(): List<JsonObject> = shop.sent("POST records/stock")["lines"]!!.jsonArray.map { it.jsonObject }

    private fun entry() = entries().single()

    private companion object {
        const val UNITS = "Units (sachet)"
        const val PACKED = """{"items":[
            {"id":"cleaner","name":"Shoe Cleaner","unit":"ml","on_hand":5500,"low":false,"below_zero":false,"sold":"not_sold","pack":{"name":"jug","units":4000}},
            {"id":"spray","name":"Repellent Spray","unit":"ml","on_hand":-30,"low":true,"below_zero":true,"sold":"not_sold","pack":{"name":"can","units":500}}
        ]}"""
    }
}
