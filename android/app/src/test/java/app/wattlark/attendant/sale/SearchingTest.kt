package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.ui.sale.KindFilter
import app.wattlark.attendant.ui.sale.SaleViewModel
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The search on Sell (025 US2). */
class SearchingTest {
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
    fun f025_as2_7_a_value_finds_the_variants_that_have_it_and_a_tap_adds_one() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)

        sale.search("200 ml")
        sale.tap(sale.found!!.single())

        assertEquals(listOf("Linen Spray, 200 ml" to 1L), sale.sold)
        assertEquals("the search stays for the next one", listOf("Linen Spray, 200 ml"), sale.found?.map { it.name })
    }

    @Test
    fun f025_as2_7_it_finds_what_is_sold_on_its_own_of_every_kind() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.filter(KindFilter.Products)

        sale.search("iron")
        assertEquals(listOf("Ironing"), sale.found?.map { it.name })
        sale.search("softener")
        assertEquals("a choice of a package", emptyList<String>(), sale.found?.map { it.name })
        sale.search(" ")
        assertNull("no word is no search", sale.found)
    }

    @Test
    fun f025_as2_7_the_next_sale_begins_without_a_search() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.search("linen 100")
        sale.tap(sale.found!!.single())
        sale.payCash()
        shop.answerRecords("""{"id":"sale1","ts_ms":1765804000000,"payment":"cash","total_minor":12000,"state":"recorded","lines":[]}""")
        shop.server.enqueue(apiResponse(200, VariantShop.CATALOGUE))

        sale.confirm()
        sale.state.first { it.recorded != null }

        assertEquals("", sale.state.value.searched)
    }

    private val SaleViewModel.found get() = state.value.found
}
