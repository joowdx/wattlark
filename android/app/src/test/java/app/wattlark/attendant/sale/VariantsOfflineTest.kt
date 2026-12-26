package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.ui.sale.SaleViewModel
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Variants sold while the server is away (025 US7). */
class VariantsOfflineTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f025_as7_1_a_waiting_sale_has_the_full_name_and_price_in_the_shift() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        sale.sellTwoSprays()

        val shown = shop.container.figures.openShift("u1").first()!!

        val sold = shown.shift.sales.single()
        assertEquals("Linen Spray, 200 ml" to 2L, sold.lines.single().run { itemName to quantity })
        assertEquals(40_000, sold.totalMinor)
        assertEquals("cash in the drawer", 40_000L, shown.cashMinor)
    }

    @Test
    fun f025_as7_1_only_the_units_of_that_variant_go_down() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        val kept = Stock(listOf(sprayOf("spray100", 10), sprayOf("spray200", 3)))
        shop.container.cache.keep(Answer.Units, ApiResult.Ok(kept, through = 0))
        sale.sellTwoSprays()

        val prices = shop.container.figures.prices.first()!!
        val units = shop.container.figures.units.first()!!

        assertEquals(listOf(10L, 1L, 0L), prices.value.items.filter { it.family == "spray" }.map { it.onHand })
        assertEquals(listOf(10L, 1L), units.value.items.map { it.onHand })
        assertTrue("this tablet's own count", prices.own && units.own)
    }

    @Test
    fun f025_as7_1_the_picks_go_on_with_the_units_that_are_left() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        sale.sellTwoSprays()
        sale.state.first { it.item("spray200").onHand == 1L }

        repeat(2) { sale.add("spray", "s200") }

        assertEquals(listOf("Linen Spray, 200 ml" to 1L), sale.sold)
    }

    private fun sprayOf(id: String, onHand: Long) = StockItem(id, "Linen Spray", "bottle", onHand, low = false, belowZero = false)

    private suspend fun sellingOffline(): SaleViewModel = shop.selling(VariantShop.CATALOGUE).also { shop.server.close() }

    private suspend fun SaleViewModel.sellTwoSprays() {
        repeat(2) { add("spray", "s200") }
        confirm()
        state.first { it.recorded != null }
    }
}
