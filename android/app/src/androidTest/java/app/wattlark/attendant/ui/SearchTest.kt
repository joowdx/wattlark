package app.wattlark.attendant.ui

import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasText
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Test

/** The search on Sell (025 US2). */
class SearchTest : ScreenTest() {
    @Before
    fun hasVariants() = shop.answer("GET catalogue", CATALOGUE)

    @Test
    fun f025_as2_7_what_is_typed_shows_rows_and_a_tap_adds_one() {
        showHome()
        type("Search items", "spray")
        see(spoken("Linen Spray, 100 ml, ₱\u00A0120.00, 10 on hand, bottle")).assertIsEnabled()
        see(spoken("Linen Spray, 500 ml, ₱\u00A0350.00, 0 on hand, bottle")).assertIsNotEnabled()
        gone(spoken("Ironing"))

        tap(spoken("Linen Spray, 200 ml, ₱\u00A0200.00, 3 on hand, bottle"))

        see(spoken("Linen Spray, 200 ml, ₱\u00A0200.00, 2 on hand, bottle, 1 in the sale"))
        tap(spoken("Clear the search"))
        see(spoken("Ironing"))
    }

    @Test
    fun f025_as2_7_nothing_found_is_said() {
        showHome()
        type("Search items", "300 ml")

        see(hasText("Nothing found for “300 ml”."))
    }

    @Test
    fun f027_as3_2_what_is_not_sold_is_not_found() {
        shop.answer("GET catalogue", NOT_SOLD)
        showHome()
        type("Search items", "linen")

        see(spoken("Linen Spray, 100 ml"))
        gone(spoken("Linen Spray, 200 ml"))
    }

    @Test
    fun f025_as2_7_a_full_name_is_never_cut_off() {
        showSmallest { HomeScreen(shop.container) }
        type("Search items", "premium")

        see(spoken("Shoe Cleaning, Premium, White")).assertHeightIsAtLeast(48.dp)
        assertFalse(layoutOf(hasText("Shoe Cleaning, Premium, White")).isCut)
    }

    private companion object {
        const val SPRAY = """"kind":"product","unit":"bottle","low":false,"below_zero":false,"family":"spray""""
        const val CATALOGUE = """{"families":[
            {"id":"spray","name":"Linen Spray","options":[
                {"id":"size","name":"Size","values":[{"id":"s100","name":"100 ml"},{"id":"s200","name":"200 ml"},{"id":"s500","name":"500 ml"}]}]},
            {"id":"shoes","name":"Shoe Cleaning","options":[
                {"id":"type","name":"Type","values":[{"id":"premium","name":"Premium"}]},{"id":"colour","name":"Colour","values":[{"id":"white","name":"White"}]}]}
        ],"items":[
            {"id":"iron","name":"Ironing","kind":"service","price_minor":5000},
            {"id":"spray100","name":"Linen Spray, 100 ml","price_minor":12000,"on_hand":10,$SPRAY,"values":["s100"]},
            {"id":"spray200","name":"Linen Spray, 200 ml","price_minor":20000,"on_hand":3,$SPRAY,"values":["s200"]},
            {"id":"spray500","name":"Linen Spray, 500 ml","price_minor":35000,"on_hand":0,$SPRAY,"values":["s500"]},
            {"id":"premiumwhite","name":"Shoe Cleaning, Premium, White","kind":"service","price_minor":49900,"family":"shoes","values":["premium","white"]}
        ],"machines":[]}"""
        val NOT_SOLD = CATALOGUE.replace(""""price_minor":20000""", """"price_minor":null,"sold":"not_sold"""")
    }
}
