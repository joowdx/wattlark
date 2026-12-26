package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Sold
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.records.Pack
import app.wattlark.attendant.ui.sale.KindFilter
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A product that the shop only uses (027 US3). */
class NotSoldTest {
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
    fun f027_as3_2_what_is_not_sold_is_not_on_sell_nor_found_by_the_search() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE)

        assertEquals(Sold.NotSold, sale.state.value.item("cleaner").sold)
        assertEquals(listOf("wash", "clean", "full", "ariel"), sale.state.value.items.map { it.id })
        sale.filter(KindFilter.Products)
        assertEquals(listOf("ariel"), sale.state.value.sellCards.map { it.item.id })
        sale.search("shoe")
        assertEquals("only the service", listOf("clean"), sale.state.value.found?.map { it.id })
    }

    @Test
    fun f027_as3_2_a_product_in_the_sale_that_is_no_longer_sold_stops_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE)
        sale.tap("ariel")

        shop.pricesAre(UsesShop.CATALOGUE.replace("\"id\":\"ariel\",\"name\":\"Ariel\",\"kind\":\"product\",\"price_minor\":1200", "\"id\":\"ariel\",\"name\":\"Ariel\",\"kind\":\"product\",\"sold\":\"not_sold\",\"price_minor\":null"))

        val state = sale.state.first { it.catalogue?.items?.any { item -> item.id == "ariel" && item.sold == Sold.NotSold } == true }
        assertFalse(state.canConfirm)
    }

    @Test
    fun f027_as3_6_the_stock_answer_says_what_is_not_sold_and_its_pack() {
        val items = ApiJson.decodeFromString<Stock>(
            """{"items":[
                {"id":"cleaner","name":"Shoe Cleaner","unit":"ml","on_hand":-30,"low":true,"below_zero":true,"sold":"not_sold","pack":{"name":"jug","units":4000}},
                {"id":"soap","name":"Detergent","unit":"sachet","on_hand":22,"low":false,"below_zero":false,"sold":"alone","pack":null}]}""",
        ).items

        assertEquals(listOf(Sold.NotSold to Pack("jug", 4_000), Sold.Alone to null), items.map { it.sold to it.pack })
    }

    @Test
    fun f027_answers_kept_from_before_have_everything_sold_and_nothing_used() {
        val items = ApiJson.decodeFromString<Catalogue>(PackageShop.CATALOGUE).items

        assertTrue(items.all { it.sold == Sold.Alone && it.uses.isEmpty() && it.leftOut.isEmpty() })
    }
}
