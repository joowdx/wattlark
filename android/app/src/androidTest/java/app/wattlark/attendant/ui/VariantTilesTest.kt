package app.wattlark.attendant.ui

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** An item with variants on Sell and in the sale (025 US2). */
class VariantTilesTest : ScreenTest() {
    @Before
    fun hasVariants() = shop.answer("GET catalogue", CATALOGUE)

    @Test
    fun f025_as2_1_an_item_with_variants_is_one_card_with_its_prices() {
        showHome()

        find(spoken("Linen Spray"))
        see(spoken("Linen Spray, product, ₱\u00A0120.00 to ₱\u00A0350.00"))
        compose.onAllNodes(spoken("Linen Spray")).assertCountEquals(1)
    }

    @Test
    fun f025_as2_2_one_option_shows_price_and_units_and_a_tap_adds_one_and_closes() {
        showHome()
        find(spoken("Linen Spray"))
        tap(spoken("Linen Spray"))
        see("Size")
        see(hasContentDescription("100 ml, ₱\u00A0120.00, 10 on hand")).assertIsEnabled()
        see(hasContentDescription("500 ml, None on hand")).assertIsNotEnabled()

        tap(spoken("200 ml, ₱\u00A0200.00"))

        gone(spoken("100 ml"))
        see(spoken("Linen Spray, product, ₱\u00A0120.00 to ₱\u00A0350.00, 1 in the sale"))
    }

    @Test
    fun f025_as2_3_the_first_pick_narrows_the_other_option_and_the_last_adds_one() {
        showHome()
        tap(spoken("Shoe Cleaning"))
        see(hasContentDescription("Deep, from ₱\u00A0299.00"))
        see(hasContentDescription("White, from ₱\u00A0199.00"))

        tap(spoken("Premium"))
        see(spoken("Premium")).assertIsSelected()
        see(hasContentDescription("Colored, Not with Premium")).assertIsNotEnabled()
        see(hasContentDescription("White, ₱\u00A0499.00"))
        tap(spoken("Deep"))
        see(hasContentDescription("Colored, ₱\u00A0349.00")).assertIsEnabled()
        tap(spoken("Colored"))

        gone(spoken("White"))
        tap(button("Pay"))
        see(spoken("Shoe Cleaning, Deep, Colored, ₱\u00A0349.00"))
    }

    @Test
    fun f025_as2_4_closing_without_a_full_pick_adds_nothing() {
        showHome()
        tap(spoken("Shoe Cleaning"))
        tap(spoken("Deep"))
        goBackFrom(spoken("White"))

        gone(spoken("White"))
        gone(button("Pay"))
    }

    @Test
    fun f025_as2_6_the_values_under_the_name_change_the_line_with_done() {
        sellDeepWhite()
        tap(hasContentDescription("Shoe Cleaning, Deep, White, change"))
        see(spoken("Deep")).assertIsSelected()
        see(spoken("White")).assertIsSelected()

        tap(spoken("Basic"))
        see("₱\u00A0199.00")
        tap(sheetButton("Done"))

        gone(sheetButton("Done"))
        see(hasContentDescription("Shoe Cleaning, Basic, White, change"))
        see(button("Confirm ₱\u00A0199.00")).assertIsEnabled()
    }

    @Test
    fun f025_as2_11_an_item_that_now_comes_in_variants_asks_for_one() {
        shop.answer("GET catalogue", PLAIN)
        showHome()
        tap(spoken("Linen Spray, product, ₱\u00A0120.00"))
        shop.answer("GET catalogue", CATALOGUE)
        pullDown()
        find(spoken("Linen Spray, product, ₱\u00A0120.00 to ₱\u00A0350.00"))
        tap(button("Pay"))

        see("Now comes in variants. Pick one.")
        see(button("Confirm ₱\u00A0120.00")).assertIsNotEnabled()
        tap(hasContentDescription("Linen Spray, pick one"))
        tap(spoken("200 ml"))

        see(hasContentDescription("Linen Spray, 200 ml, change"))
        see(button("Confirm ₱\u00A0200.00")).assertIsEnabled()
    }

    @Test
    fun f024_as2_18_an_add_on_that_is_not_for_the_variant_is_last_and_says_why() {
        showHome()
        tap(spoken("Shoe Cleaning"))
        tap(spoken("Premium"))
        tap(spoken("White"))
        tap(button("Pay"))
        tap(hasContentDescription("Add-ons of Shoe Cleaning, Premium, White"))

        val refused = see(hasContentDescription("Water Repellent, Not with Premium")).assertIsNotEnabled().fetchSemanticsNode().positionInRoot.x
        assertTrue("after the one that can be taken", refused > see(spoken("Sole Unyellowing")).fetchSemanticsNode().positionInRoot.x)
    }

    @Test
    fun f024_as2_19_an_add_on_that_comes_off_is_named_first() {
        sellDeepWhite()
        tap(hasContentDescription("Add-ons of Shoe Cleaning, Deep, White"))
        tap(spoken("Water Repellent, ₱\u00A099.00"))
        tap(sheetButton("Done"))
        toPremium()

        see("Water Repellent is not offered with Premium and comes off.")
        tap(sheetButton("Keep"))
        see(hasContentDescription("Shoe Cleaning, Deep, White, change"))
        see(button("Confirm ₱\u00A0398.00"))

        toPremium()
        tap(sheetButton("Go on"))
        see(hasContentDescription("Shoe Cleaning, Premium, White, change"))
        see(button("Confirm ₱\u00A0499.00"))
    }

    @Test
    fun f024_as7_2_each_option_has_its_name_and_large_tiles_that_are_not_cut() {
        showSmallest { HomeScreen(shop.container) }
        find(spoken("Shoe Cleaning"))
        tap(spoken("Shoe Cleaning"))

        see(hasText("Type"))
        val basic = see(spoken("Basic, from ₱\u00A0199.00")).fetchSemanticsNode()
        val deep = see(spoken("Deep")).fetchSemanticsNode()
        assertEquals("side by side", basic.positionInRoot.y, deep.positionInRoot.y)
        with(density) { assertTrue("${basic.size}", basic.size.height.toDp() >= 48.dp && basic.size.width.toDp() >= 48.dp) }
        listOf("Premium", "from ₱\u00A0499.00").forEach { assertFalse("$it is cut", layoutOf(hasText(it)).isCut) }
        see(hasText("Colour")).performScrollTo()
    }

    @Test
    fun f024_as7_2_three_values_are_in_one_row_on_a_small_device() {
        showAt(DpSize(360.dp, 720.dp)) { HomeScreen(shop.container) }
        tap(spoken("Shoe Cleaning"))

        val rows = listOf("Basic", "Deep", "Premium").map { see(spoken(it)).fetchSemanticsNode().positionInRoot.y }
        assertEquals(1, rows.distinct().size)
    }

    @Test
    fun f025_as5_2_the_picks_of_one_item_are_named_by_their_variant() {
        showHome()
        tap(spoken("Full, package"))
        tap(button("Pay"))
        tap(hasContentDescription("Size of spray: 100 ml, change"))

        tap(spoken("200 ml, 3 on hand"))

        see(hasContentDescription("Size of spray: 200 ml, change"))
        see(button("Confirm ₱\u00A0180.00"))
    }

    private fun sellDeepWhite() {
        showHome()
        tap(spoken("Shoe Cleaning"))
        tap(spoken("Deep"))
        tap(spoken("White"))
        tap(button("Pay"))
    }

    private fun toPremium() {
        tap(hasContentDescription("Shoe Cleaning, Deep, White, change"))
        tap(spoken("Premium"))
        tap(sheetButton("Done"))
    }

    private companion object {
        const val SPRAY = """"kind":"product","unit":"bottle","low":false,"below_zero":false"""
        const val SHOES = """"kind":"service","family":"shoes","add_ons":[{"id":"water","not_for":[]},{"id":"sole","not_for":[]}]"""
        val PREMIUM = SHOES.replace(""""water","not_for":[]""", """"water","not_for":["premium"]""")
        val CATALOGUE = """{"families":[
            {"id":"spray","name":"Linen Spray","options":[
                {"id":"size","name":"Size","values":[{"id":"s100","name":"100 ml"},{"id":"s200","name":"200 ml"},{"id":"s500","name":"500 ml"}]}]},
            {"id":"shoes","name":"Shoe Cleaning","options":[
                {"id":"type","name":"Type","values":[{"id":"basic","name":"Basic"},{"id":"deep","name":"Deep"},{"id":"premium","name":"Premium"}]},
                {"id":"colour","name":"Colour","values":[{"id":"white","name":"White"},{"id":"colored","name":"Colored"}]}]}
        ],"items":[
            {"id":"spray100","name":"Linen Spray, 100 ml","price_minor":12000,"on_hand":10,$SPRAY,"family":"spray","values":["s100"]},
            {"id":"spray200","name":"Linen Spray, 200 ml","price_minor":20000,"on_hand":3,$SPRAY,"family":"spray","values":["s200"]},
            {"id":"spray500","name":"Linen Spray, 500 ml","price_minor":35000,"on_hand":0,$SPRAY,"family":"spray","values":["s500"]},
            {"id":"basicwhite","name":"Shoe Cleaning, Basic, White","price_minor":19900,$SHOES,"values":["basic","white"]},
            {"id":"deepwhite","name":"Shoe Cleaning, Deep, White","price_minor":29900,$SHOES,"values":["deep","white"]},
            {"id":"deepcolored","name":"Shoe Cleaning, Deep, Colored","price_minor":34900,$SHOES,"values":["deep","colored"]},
            {"id":"premiumwhite","name":"Shoe Cleaning, Premium, White","price_minor":49900,$PREMIUM,"values":["premium","white"]},
            {"id":"full","name":"Full","kind":"package","price_minor":18000,"parts":[{"quantity":1,"name":"Size of spray","items":["spray100","spray200"],"usual":"spray100"}]},
            {"id":"sole","name":"Sole Unyellowing","kind":"service","price_minor":15000,"sold":"add_on"},
            {"id":"water","name":"Water Repellent","kind":"service","price_minor":9900,"sold":"add_on"}
        ],"machines":[]}"""
        const val PLAIN = """{"items":[{"id":"spray100","name":"Linen Spray","price_minor":12000,"on_hand":10,$SPRAY}],"machines":[]}"""
    }
}
