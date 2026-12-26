package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Sold
import app.wattlark.attendant.ui.sale.KindFilter
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What the owner sells only as an add-on or in a choice (024 US3). */
class SoldAloneTest {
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
    fun f024_as3_2_only_what_is_sold_alone_is_among_the_items_to_sell() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(CATALOGUE)

        assertEquals(listOf("deep"), sale.state.value.items.map { it.id })
        sale.filter(KindFilter.Products)
        assertTrue(sale.state.value.items.isEmpty())
    }

    @Test
    fun f024_as3_7_a_product_that_is_not_sold_alone_keeps_its_units() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(CATALOGUE)

        assertEquals(12L, sale.state.value.item("laces").onHand)
        assertEquals(5L, sale.state.value.item("conditioner").onHand)
    }

    @Test
    fun f024_a_price_list_from_before_add_ons_has_everything_sold_alone() {
        val items = ApiJson.decodeFromString<Catalogue>(PackageShop.CATALOGUE).items

        assertTrue(items.all { it.sold == Sold.Alone && !it.oneOnly && it.addOns.isEmpty() })
    }

    private companion object {
        const val CATALOGUE = """{"items":[
            {"id":"deep","name":"Deep Cleaning","kind":"service","price_minor":29900,"sold":"alone","add_ons":["sole","laces"]},
            {"id":"sole","name":"Sole Unyellowing","kind":"service","price_minor":15000,"sold":"add_on","one_only":true},
            {"id":"laces","name":"New laces","kind":"product","price_minor":8000,"unit":"pair","on_hand":12,"low":false,"below_zero":false,"sold":"add_on"},
            {"id":"conditioner","name":"Conditioner","kind":"product","price_minor":1000,"unit":"sachet","on_hand":5,"low":false,"below_zero":false,"sold":"choice"}
        ],"machines":[]}"""
    }
}
