package app.wattlark.attendant.ui

import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.PackageSaleTest
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.ServicePhotoTest
import app.wattlark.attendant.ui.components.LINE_PICTURE_TAG
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

/** The choices of a package in the sale (024 US7). */
class ChoiceTilesTest : ScreenTest() {
    @Before
    fun hasPackages() = shop.answer("GET catalogue", CATALOGUE)

    @Test
    fun f024_as7_5_a_tap_on_a_choice_opens_that_one_alone_and_a_tile_picks_and_closes() {
        sell("Full, package")
        tap(hasContentDescription("Detergent: Ariel, change"))
        see("In Full, at the same price")
        see(spoken("Ariel, 9 on hand")).assertIsSelected()
        gone(spoken("Softener, 3 on hand"))
        tap(spoken("Surf, 5 on hand"))

        gone(spoken("Surf, 5 on hand"))
        see(hasContentDescription("Detergent: Surf, change"))
        see(button("Confirm ₱\u00A0180.00")).assertIsEnabled()
    }

    @Test
    fun f024_as7_6_a_pick_that_is_gone_asks_for_another_before_the_sale_can_be_recorded() {
        showHome()
        tap(spoken("Full, package"))
        shop.answer("GET catalogue", PackageSaleTest.CHANGED)
        pullDown()
        see(spoken("Full, package, ₱\u00A0190.00"))
        tap(button("Pay"))

        see(hasContentDescription("Choose detergent"))
        see(button("Confirm ₱\u00A0190.00")).assertIsNotEnabled()
        tap(hasContentDescription("Choose detergent"))
        tap(spoken("Surf, 5 on hand"))
        see(button("Confirm ₱\u00A0190.00")).assertIsEnabled()
    }

    @Test
    fun f024_as7_11_the_picture_is_level_with_the_name_and_all_below_has_one_small_indent() {
        showAt(DpSize(360.dp, 720.dp)) { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        find(spoken(LONG_NAME))
        tap(spoken(LONG_NAME))
        tap(button("Skip"))
        find(spoken("Full, package"))
        tap(spoken("Full, package"))
        tap(button("Pay"))

        val pictures = compose.onAllNodes(hasTestTag(LINE_PICTURE_TAG), useUnmergedTree = true).fetchSemanticsNodes().map { it.positionInRoot.y }
        val names = listOf("$LONG_NAME, ₱\u00A0450.00", "Full, ₱\u00A0180.00").map { see(spoken(it)).fetchSemanticsNode().positionInRoot.y }
        assertEquals(names.sorted(), pictures.sorted())
        val indents = listOf("Detergent: Ariel, change", "Take a photo of $LONG_NAME").map { see(hasContentDescription(it)).fetchSemanticsNode().positionInRoot.x }
        assertEquals(with(density) { listOf(40.dp.toPx(), 40.dp.toPx()) }, indents)
    }

    private fun sell(card: String) {
        showHome()
        tap(spoken(card))
        tap(button("Pay"))
    }

    private companion object {
        const val LONG_NAME = "Deep cleaning of the very best shoes"
        val CATALOGUE = PackageSaleTest.CATALOGUE.replace("{\"items\":[", """{"items":[{"id":"deep","name":"$LONG_NAME","kind":"service","price_minor":45000,"asks_photo":"optional"},""")
    }
}
