package app.wattlark.attendant.ui

import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.ui.home.HomeScreen
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Test

/** Variants on Stock (025 US3). */
class VariantStockTest : ScreenTest() {
    @Before
    fun hasVariants() {
        shop.answer("GET stock", STOCK)
        shop.answer("POST records/stock", TestShop.STOCKED)
    }

    @Test
    fun f025_as3_1_variants_are_under_the_name_of_their_item_each_with_its_units() {
        openStock()

        see(hasText("Linen Spray"))
        see(spoken("Linen Spray, 100 ml, 8 on hand, bottle, Not counted yet"))
        see(spoken("Linen Spray, 200 ml, 3 on hand, bottle, low stock, Not counted yet"))
    }

    @Test
    fun f025_as3_2_units_are_received_for_the_one_that_was_tapped() {
        openStock()
        tap(spoken("Linen Spray, 200 ml"))
        see(hasText("Linen Spray, 200 ml") and hasAnyAncestor(isDialog()))
        tap(sheetButton("Stock in"))
        retype("Units (bottle)", "12")
        tap(button("Stock in 12"))

        see("Stock in recorded")
        val line = shop.sent("POST records/stock")["lines"]!!.jsonArray.single().jsonObject
        assertEquals("s200", line["item_id"]!!.jsonPrimitive.content)
        assertEquals("12", line["quantity"]!!.jsonPrimitive.content)
    }

    @Test
    fun f025_as3_2_each_variant_is_counted_on_its_own() {
        openStock()
        tap(button("Count the shelf"))
        type("Counted Linen Spray, 100 ml (bottle)", "7")
        type("Counted Linen Spray, 200 ml (bottle)", "4")
        tap(button("Record count"))

        see("Count recorded")
        val lines = shop.sent("POST records/stock")["lines"]!!.jsonArray.map { it.jsonObject }
        assertEquals(listOf("s100" to "7", "s200" to "4"), lines.map { it["item_id"]!!.jsonPrimitive.content to it["counted"]!!.jsonPrimitive.content })
    }

    @Test
    fun f025_as3_1_the_names_are_not_cut_on_the_smallest_screen() {
        showSmallest { HomeScreen(shop.container) }
        openTab("Stock")

        find(spoken("Linen Spray, 200 ml"))
        listOf("Linen Spray", "200 ml").forEach { assertFalse("$it is cut", layoutOf(hasText(it)).hasVisualOverflow) }
    }

    /** The marks of 027's contracts/app-ui.md "Stock", on variants. */
    @Test
    fun f027_as6_2_variants_have_their_marks_and_packs() {
        shop.answer("GET stock", BAGS)
        openStock()
        see(spoken("Bag, Small, Not sold, -5 on hand, pc, below zero, Below zero. Count it or type in a delivery."))
        see(spoken("Bag, Large, Not sold, 250 on hand, pc, 2 bundles and 50 pc, Not counted yet"))

        tap(button("Count the shelf"))
        type("Counted Bag, Large (Bundles)", "2")
        type("Counted Bag, Large (pc)", "10")
        see("Together 210 pc")
        tap(button("Record count"))

        see("Count recorded")
        val line = shop.sent("POST records/stock")["lines"]!!.jsonArray.single().jsonObject
        assertEquals("large" to "210", line["item_id"]!!.jsonPrimitive.content to line["counted"]!!.jsonPrimitive.content)
    }

    private fun openStock() {
        showHome()
        openTab("Stock")
    }

    private companion object {
        const val BAG = """"unit":"pc","low":false,"sold":"not_sold","family":{"id":"bag","name":"Bag"},"pack":{"name":"bundle","units":100}"""
        const val BAGS = """{"items":[
            {"id":"small","name":"Bag, Small","on_hand":-5,"below_zero":true,$BAG,"values":["Small"]},
            {"id":"large","name":"Bag, Large","on_hand":250,"below_zero":false,$BAG,"values":["Large"]}
        ]}"""
        const val SPRAY = """"unit":"bottle","below_zero":false,"family":{"id":"spray","name":"Linen Spray"}"""
        const val STOCK = """{"items":[
            {"id":"soap","name":"Detergent","unit":"sachet","on_hand":22,"low":false,"below_zero":false},
            {"id":"s100","name":"Linen Spray, 100 ml","on_hand":8,"low":false,$SPRAY,"values":["100 ml"]},
            {"id":"s200","name":"Linen Spray, 200 ml","on_hand":3,"low":true,$SPRAY,"values":["200 ml"]}
        ]}"""
    }
}
