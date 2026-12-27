package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.queue.Stage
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

/** Selling with add-ons while the server is away (024 US6). */
class AddOnsOfflineTest {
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
    fun f024_as6_1_a_waiting_sale_has_its_add_ons_and_whole_total_in_the_shift() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        sale.sellDeepWith("sole", "laces", "laces")

        val shown = shop.container.figures.openShift("u1").first()!!

        val sold = shown.shift.sales.single()
        assertEquals(29_900L + 15_000 + 2 * 8_000, sold.totalMinor)
        assertEquals("cash in the drawer", sold.totalMinor, shown.cashMinor)
        assertEquals("the line is without them", 29_900, sold.lines.single().lineTotalMinor)
        assertEquals(
            listOf(
                SaleAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1, 15_000),
                SaleAddOn(1, "laces", "New laces", ItemKind.Product, 2, 8_000),
            ),
            sold.lines.single().addOns,
        )
    }

    @Test
    fun f024_as6_1_products_that_went_as_add_ons_are_off_the_tablets_own_count() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        shop.container.cache.keep(Answer.Units, ApiResult.Ok(Stock(listOf(StockItem("laces", "New laces", "pair", 3, low = false, belowZero = false))), through = 0))
        sale.sellDeepWith("laces", "laces")

        val prices = shop.container.figures.prices.first()!!
        val units = shop.container.figures.units.first()!!

        assertEquals(1L, prices.value.items.first { it.id == "laces" }.onHand)
        assertEquals(1L, units.value.items.single().onHand)
        assertTrue("this tablet's own count", prices.own && units.own)

        sale.state.first { it.item("laces").onHand == 1L }
        sale.tap("deep")
        sale.openAddOns()
        sale.addOns.tap("laces")
        sale.addOns.more("laces")
        assertEquals("only one is left", listOf(mapOf("laces" to 1L)), sale.takenByEach)
    }

    @Test
    fun f024_as6_1_a_tracked_add_on_makes_an_order_that_waits_in_the_queue() = runTest(timeout = 20.seconds) {
        val sale = sellingOffline()
        sale.sellDeepWith("rush")

        val order = shop.container.queue.orders.first { it.queue.isNotEmpty() }.queue.single()

        assertEquals("Ana", order.order.name)
        assertEquals(Stage.ToDo, order.now.queues.single().stage)
        assertEquals(listOf("Rush Service"), order.order.items.single().addOns.map { it.itemName })
    }

    private suspend fun sellingOffline(): SaleViewModel = shop.selling(AddOnShop.CATALOGUE).also { shop.server.close() }

    private suspend fun SaleViewModel.sellDeepWith(vararg addOns: String) {
        tap("deep")
        openAddOns()
        addOns.toList().groupingBy { it }.eachCount().forEach { (id, count) ->
            this.addOns.tap(id)
            repeat(count - 1) { this.addOns.more(id) }
        }
        this.addOns.close()
        nameChanged("Ana")
        confirm()
        state.first { it.recorded != null }
    }
}
