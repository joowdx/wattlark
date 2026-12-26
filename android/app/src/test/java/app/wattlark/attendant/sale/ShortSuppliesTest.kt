package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.record
import app.wattlark.attendant.ui.sale.SaleScreenState
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.sale.variantSheet
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What the attendant sees and does when a sale uses products (027 US2). */
class ShortSuppliesTest {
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
    fun f027_as2_6_a_service_that_uses_products_is_sold_with_the_same_taps_and_a_record_that_does_not_name_them() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE)
        sale.tap("clean")

        assertTrue(sale.state.value.canConfirm)
        assertNull(sale.state.value.lack)
        assertTrue("nothing is said of what it uses", sale.state.value.shortSupplies.isEmpty())
        assertEquals(
            ApiJson.decodeFromString<JsonElement>("""[{"item_id":"clean","quantity":1,"shown_minor":15000}]"""),
            sale.recordedLines(),
        )
    }

    @Test
    fun f027_as2_7_too_little_of_what_a_sale_uses_warns_and_the_sale_is_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.NO_ARIEL)
        sale.tap("wash")

        assertEquals(listOf("Ariel" to null), sale.state.value.warnings)
        assertNull(sale.state.value.lack)
        assertTrue(sale.state.value.canConfirm)
        assertTrue("a tap adds one more", sale.state.value.run { hasOneMoreOf(lines.single()) })
        assertEquals(ApiJson.decodeFromString<JsonElement>("""[{"item_id":"wash","quantity":1,"shown_minor":7000,"asks_name":"optional"}]"""), sale.recordedLines())
    }

    @Test
    fun f027_as2_7_the_warning_says_how_much_is_left_with_the_unit_of_what_is_measured() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.LITTLE_CLEANER)
        sale.tap("wash")
        sale.tap("clean")
        assertTrue("one of each can be made", sale.state.value.warnings.isEmpty())

        sale.tap("wash")
        sale.tap("clean")

        assertEquals(listOf("Ariel" to "1", "Shoe Cleaner" to "40 ml"), sale.state.value.warnings)
    }

    @Test
    fun f027_as2_8_a_product_below_zero_is_shown_so_and_cannot_be_sold_on_its_own() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE.replace("\"on_hand\":1,\"low\":false,\"below_zero\":false", "\"on_hand\":-3,\"low\":true,\"below_zero\":true"))
        sale.tap("wash")

        assertEquals("below zero as it was", -3L, sale.state.value.shownUnits("ariel"))
        assertNull(sale.state.value.run { oneOf(item("ariel")) })
        assertEquals(listOf("Ariel" to null), sale.state.value.warnings)
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f027_as2_9_the_last_one_can_still_be_sold_beside_a_wash_that_uses_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE)
        sale.tap("wash")
        assertEquals("the card shows what is left after uses", 0L, sale.state.value.shownUnits("ariel"))

        sale.tap("ariel")

        assertEquals(listOf("wash", "ariel"), sale.state.value.lines.map { it.item.id })
        assertNull(sale.state.value.lack)
        assertTrue(sale.state.value.canConfirm)
        assertEquals(listOf("Ariel" to null), sale.state.value.warnings)
        assertNull("a second one is more than there is", sale.state.value.run { oneOf(item("ariel")) })
    }

    @Test
    fun f027_as2_9_a_package_that_brings_its_own_leaves_out_what_its_parts_use() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(UsesShop.CATALOGUE)
        sale.tap("full")

        assertTrue(sale.state.value.warnings.isEmpty())
        assertEquals(0L, sale.state.value.shownUnits("ariel"))
    }

    @Test
    fun f027_as2_9_the_units_of_a_variant_go_down_with_what_the_sale_uses() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE.replace(""""id":"iron",""", """"id":"iron","uses":[{"item_id":"spray200","amount":1}],"""))
        repeat(3) { sale.tap("iron") }

        sale.search("linen")
        assertEquals(listOf(10L, 0L, 0L), sale.state.value.run { found!!.map { shown(it).onHand } })
        sale.variants.open("spray")
        val tile = sale.state.value.variantSheet!!.options.single()[1]
        assertEquals("the tile of the 200 ml", 0L, tile.onHand)
        assertTrue("what is used stops nothing", tile.canTap)

        sale.pickValues("s200")
        assertEquals(listOf("Ironing" to 3L, "Linen Spray, 200 ml" to 1L), sale.sold)
        assertEquals(listOf("Linen Spray, 200 ml" to "2"), sale.state.value.warnings)
    }

    private val SaleScreenState.warnings get() = shortSupplies.map { it.name to it.leftText }

    private fun SaleScreenState.shownUnits(id: String) = shown(sellCards.first { it.item.id == id }).item.onHand

    private suspend fun SaleViewModel.recordedLines(): JsonElement? {
        shop.answerRecords("""{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":1,"state":"recorded","lines":[],"on_hand":{}}""")
        confirm()
        state.first { it.recorded != null }
        return shop.taken("/records").record()["data"]!!.jsonObject["lines"]
    }
}
