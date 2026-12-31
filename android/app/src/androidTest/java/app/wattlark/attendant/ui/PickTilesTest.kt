package app.wattlark.attendant.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.components.PickTiles
import app.wattlark.attendant.ui.components.Tile
import app.wattlark.attendant.ui.components.TileMark
import app.wattlark.attendant.ui.components.TileSteps
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The tiles of a choice and of the add-ons (024 US7). */
class PickTilesTest : ScreenTest() {
    @Test
    fun f024_as7_1_tiles_say_what_it_is_and_what_it_costs_three_in_a_row() {
        showTiles(tile(REPELLENT, price = "₱\u00A060.00"), tile(SOLE, price = "₱\u00A0150.00"), tile(LACES, price = "₱\u00A099.00"), tile(SOAP))

        val (first, second, third, fourth) = listOf("Water Repellent, ₱\u00A060.00, 34 on hand, bottle", "Sole Unyellowing, ₱\u00A0150.00", "New laces, ₱\u00A099.00", "Soap, 9 on hand").map { see(spoken(it)).fetchSemanticsNode() }

        assertEquals(listOf(first.positionInRoot.y, first.positionInRoot.y), listOf(second.positionInRoot.y, third.positionInRoot.y))
        assertTrue("the fourth is in the next row", fourth.positionInRoot.y > first.positionInRoot.y)
        val width = with(density) { first.size.width.toDp() }
        assertTrue("$width", width in 95.dp..125.dp)
    }

    @Test
    fun f024_as7_3_a_picked_one_is_read_as_picked() {
        showTiles(tile(REPELLENT, TileMark.Taken(2)), tile(SOLE, TileMark.Picked), tile(LACES))

        see(spoken("Sole Unyellowing")).assert(hasStateDescription("Picked"))
        see(spoken("Water Repellent")).assert(hasStateDescription("2 taken"))
        see(spoken("New laces")).assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.StateDescription))
    }

    @Test
    fun f024_as7_4_one_that_cannot_be_picked_stays_in_its_place_with_the_reason() {
        var taps = 0
        showTiles(tile(REPELLENT), Tile(SOAP.copy(onHand = 0), onTap = { taps++ }, reason = "None on hand"), tile(LACES))

        val none = see(hasContentDescription("Soap, None on hand")).assertIsNotEnabled()
        val order = listOf("Water Repellent", "Soap", "New laces").map { see(spoken(it)).fetchSemanticsNode().positionInRoot.x }

        tap(spoken("Soap"))
        assertEquals(order.sorted(), order)
        assertTrue(none.fetchSemanticsNode().size.width > 0)
        assertEquals(0, taps)
    }

    @Test
    fun f024_as7_10_nothing_is_cut_at_200_percent_font_and_two_are_in_a_row() {
        showSmallest { Tiles(tile(REPELLENT, TileMark.Some(1, 10), price = "₱\u00A01,060.00"), tile(SOLE, TileMark.Taken(99), steps()), tile(LACES)) }

        val (first, second, third) = listOf("Water Repellent", "Sole Unyellowing", "New laces").map { see(spoken(it)).fetchSemanticsNode() }
        assertEquals("side by side", first.positionInRoot.y, second.positionInRoot.y)
        assertTrue("the third is below", third.positionInRoot.y > first.positionInRoot.y)
        listOf("Water Repellent", "₱\u00A01,060.00", "1 of 10", "99", "Sole Unyellowing").forEach { text ->
            val written = layoutOf(hasText(text))
            assertFalse("$text is cut", written.isCut)
        }
        listOf(spoken("One less"), spoken("One more")).forEach { see(it).assertLargeEnough() }
    }

    @Test
    fun f024_as7_12_how_many_is_in_the_corner_with_less_and_more_at_the_foot() {
        var count = 2L
        showTiles(tile(REPELLENT, TileMark.Taken(2), TileSteps(onLess = { count-- }, onMore = { count += 10 }, canAdd = true)), tile(SOLE, TileMark.Picked))

        tap(hasContentDescription("One more Water Repellent"))
        assertEquals(12, count)
        tap(hasContentDescription("One less Water Repellent"))
        assertEquals(11, count)

        val picture = see(spoken("Water Repellent")).assertHasClickAction().fetchSemanticsNode()
        val less = see(hasContentDescription("One less Water Repellent")).fetchSemanticsNode()
        assertEquals("at its foot, on the left", picture.positionInRoot.x, less.positionInRoot.x, 1f)
        compose.onAllNodes(spoken("One more")).assertCountEquals(1)
    }

    private fun showTiles(vararg tiles: Tile) = showAt(DpSize(360.dp, 720.dp)) { Tiles(*tiles) }

    @Composable
    private fun Tiles(vararg tiles: Tile) = PickTiles(tiles.toList(), ownUnits = false, Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp))

    private fun SemanticsNodeInteraction.assertLargeEnough() {
        val size = fetchSemanticsNode().size
        with(density) { assertTrue("$size", size.width.toDp() >= 47.9.dp && size.height.toDp() >= 47.9.dp) }
    }

    private fun steps() = TileSteps(onLess = {}, onMore = {}, canAdd = true)

    private fun tile(item: CatalogueItem, mark: TileMark = TileMark.Free, steps: TileSteps? = null, price: String? = null) =
        Tile(item, onTap = {}, mark, price, steps = steps)

    private companion object {
        val REPELLENT = CatalogueItem("repel", "Water Repellent", ItemKind.Product, 6000, unit = "bottle", onHand = 34)
        val SOLE = CatalogueItem("sole", "Sole Unyellowing", ItemKind.Service, 15000)
        val LACES = CatalogueItem("laces", "New laces", ItemKind.Service, 9900)
        val SOAP = CatalogueItem("soap", "Soap", ItemKind.Product, 1500, unit = "sachet", onHand = 9)
    }
}
