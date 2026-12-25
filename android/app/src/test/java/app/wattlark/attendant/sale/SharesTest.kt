package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SalePart
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What each item of a package cost, by the examples of the server's `shares.rs` (018 research R6). */
class SharesTest {
    @Test
    fun f018_fr020_a_price_is_split_by_the_items_own_prices_to_the_last_cent() {
        assertEquals(listOf(5_400L, 4_500L, 1_350L, 1_350L, 5_400L), shares(18_000, listOf(6_000, 5_000, 1_500, 1_500, 6_000)))
        assertEquals(listOf(34L, 33L, 33L), shares(100, listOf(1, 1, 1)))
        assertEquals(listOf(34L, 34L, 33L), shares(101, listOf(1, 1, 1)))
        assertEquals(listOf(14L, 29L, 57L), shares(100, listOf(1, 2, 4)))
        assertEquals(listOf(0L, 100L), shares(100, listOf(0, 5)))
        assertEquals(listOf(51L, 50L), shares(101, listOf(0, 0)))
        assertEquals(listOf(0L, 0L), shares(0, listOf(3, 5)))
        assertEquals(emptyList<Long>(), shares(100, emptyList()))
    }

    @Test
    fun f018_as4_2_the_items_of_all_the_packages_of_a_line_have_their_price_in_it() {
        val prices = packages(quantity = 2, priceMinor = 8_100, wash = 6_000).partPrices!!

        assertEquals(listOf(PartPrice(2, 6_000, 10_800), PartPrice(4, 1_500, 5_400)), prices)
        assertEquals(listOf(5_400L to true, 1_350L to true), prices.map { it.inPackageMinor to it.lower })
    }

    @Test
    fun f018_as4_2_an_item_that_is_not_cheaper_in_the_package_has_one_price() {
        assertEquals(listOf(false, false), packages(quantity = 1, priceMinor = 9_000, wash = 6_000).partPrices!!.map { it.lower })
        assertEquals(listOf(false, false), packages(quantity = 1, priceMinor = 12_000, wash = 6_000).partPrices!!.map { it.lower })
    }

    @Test
    fun f018_as4_2_a_sale_kept_without_the_items_own_prices_has_none() = assertNull(packages(quantity = 1, priceMinor = 9_000, wash = null).partPrices)

    /** Of a wash and two sachets at 15. */
    private fun packages(quantity: Long, priceMinor: Long, wash: Long?): SaleLine {
        val parts = listOf(
            SalePart("wash", "Wash", ItemKind.Washer, 1, unitPriceMinor = wash),
            SalePart("surf", "Surf", ItemKind.Product, 2, unitPriceMinor = 1_500, choice = "Detergent"),
        )
        return SaleLine("full", "Full", ItemKind.Package, quantity, priceMinor, quantity * priceMinor, parts)
    }
}
