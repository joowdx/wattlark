package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.SaleViewModel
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

/** Another detergent than the usual one (018 US3). */
class PicksTest {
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
    fun f018_as3_3_the_usual_products_are_picked_and_named() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()

        sale.tap("full")

        assertEquals(mapOf("Detergent" to "Ariel", "Fabcon" to "Downy"), sale.line().picks)
    }

    @Test
    fun f018_as3_4_the_products_have_their_units_and_a_pick_keeps_the_price() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        val detergent = sale.line().parts.first { it.choice == "Detergent" }
        assertEquals(listOf("Ariel" to 9L, "Surf" to 5L, "Tide" to 0L), detergent.options.map { it.name to it.onHand })

        sale.pick(sale.line(), "Detergent", "surf")

        assertEquals(mapOf("Detergent" to "Surf", "Fabcon" to "Downy"), sale.line().picks)
        assertEquals(18_000, sale.state.value.totalMinor)
        assertEquals("a pick is no change of the package", emptyList<PackageChange>(), sale.line().changes)
    }

    @Test
    fun f018_as3_6_other_picks_are_another_line_and_the_same_picks_are_one() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()

        sale.tap("full")
        sale.pick(sale.line(), "Detergent", "surf")
        sale.tap("full")

        assertEquals(listOf("Surf" to 1L, "Ariel" to 1L), sale.detergents())
        assertEquals("each line has a key of its own", 2, sale.state.value.lines.distinctBy { it.key }.size)

        sale.tap("full")
        assertEquals(listOf("Surf" to 1L, "Ariel" to 2L), sale.detergents())
        sale.pick(sale.state.value.lines.last(), "Detergent", "surf")
        assertEquals(listOf("Surf" to 3L), sale.detergents())
    }

    @Test
    fun f018_as3_6_a_line_that_is_taken_back_joins_the_one_that_became_the_same() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        sale.pick(sale.line(), "Detergent", "surf")
        sale.tap("full")

        sale.remove(sale.state.value.lines.first())
        sale.pick(sale.line(), "Detergent", "surf")
        sale.undoRemove()

        assertEquals(listOf("Surf" to 2L), sale.detergents())
    }

    @Test
    fun f018_as3_7_a_product_with_none_on_hand_is_picked_and_sold() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        shop.server.close()
        sale.tap("full")

        sale.pick(sale.line(), "Detergent", "tide")
        sale.confirm()
        sale.state.first { it.recorded != null }

        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        assertEquals(listOf("Wash" to null, "Dry" to null, "Tide" to "Detergent", "Downy" to "Fabcon"), kept.lines.single().parts.map { it.item.name to it.choice })
        assertEquals(-1L, sale.state.first { it.unitsAreOwn && it.item("tide").onHand != 0L }.item("tide").onHand)
    }

    @Test
    fun f018_sc002_two_taps_change_a_pick() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")

        // The first tap is on the chip, which opens the products of the choice.
        sale.pick(sale.line(), "Detergent", "surf")

        assertEquals("Surf", sale.line().picks["Detergent"])
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f018_as2_10_a_pick_that_is_gone_must_be_picked_again() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        sale.pick(sale.line(), "Detergent", "surf")

        shop.pricesAre(PackageShop.WITHOUT_SURF)
        val state = sale.state.first { it.banner == Status.PricesChanged }

        assertEquals("Detergent", state.missingPick)
        assertFalse(state.canConfirm)
        assertEquals("the chip says it", emptyList<PackageChange>(), state.lines.single().changes)

        sale.pick(sale.line(), "Detergent", "tide")
        assertTrue(sale.state.value.canConfirm)
        assertEquals(mapOf("Detergent" to "Tide", "Fabcon" to "Downy"), sale.line().picks)
    }

    @Test
    fun f018_as3_6_two_choices_of_the_same_name_keep_their_own_picks() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(PackageShop.TWO_DETERGENTS)
        sale.tap("full")
        assertEquals(listOf("Wash", "Dry", "Ariel", "Surf"), sale.line().contents)

        sale.pick(sale.line(), 2, "tide")
        shop.pricesAre(PackageShop.TWO_DETERGENTS.replace("18000", "18100"))
        sale.state.first { it.totalMinor == 18_100L }

        assertEquals(listOf("Wash", "Dry", "Tide", "Surf"), sale.line().contents)
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f018_as2_10_a_choice_with_a_new_name_must_be_picked_again() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        sale.pick(sale.line(), "Detergent", "surf")

        shop.pricesAre(PackageShop.RENAMED)
        val state = sale.state.first { it.banner == Status.PricesChanged }

        assertEquals("Soap", state.missingPick)
        assertFalse(state.canConfirm)
    }

    private fun SaleViewModel.line() = state.value.lines.single()

    private fun SaleViewModel.detergents() = state.value.lines.map { it.picks["Detergent"] to it.quantity }

    private val DraftLine.picks: Map<String?, String?> get() = parts.filter { it.choice != null }.associate { it.choice to it.item?.name }
}
