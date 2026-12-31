package app.wattlark.attendant.ui

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollTo
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** Add-ons in the sale (024 US2 and US7). */
class AddOnTilesTest : ScreenTest() {
    @Before
    fun hasAddOns() = shop.answer("GET catalogue", CATALOGUE)

    @Test
    fun f024_as2_2_one_tap_takes_an_add_on_and_the_list_stays_until_done() {
        showHome()
        openAddOns()
        see(spoken("Sole Unyellowing, ₱\u00A0150.00"))
        see(spoken("New laces, ₱\u00A080.00, 12 on hand"))

        tap(spoken("Sole Unyellowing, ₱\u00A0150.00"))
        assertEquals("Picked", stateOf("Sole Unyellowing, ₱\u00A0150.00"))
        tap(spoken("New laces, ₱\u00A080.00"))
        tap(hasContentDescription("One more New laces"))
        assertEquals("2 taken", stateOf("New laces, ₱\u00A080.00"))
        see("₱\u00A0310.00")
        tap(sheetButton("Done"))

        gone(sheetButton("Done"))
        see(button("Confirm ₱\u00A0609.00")).assertIsEnabled()
    }

    @Test
    fun f024_as2_4_what_is_taken_is_under_its_own_single_item() {
        showHome()
        tap(spoken("Deep Cleaning"))
        openAddOns("Add-ons of Deep Cleaning 2")
        tap(spoken("New laces, ₱\u00A080.00"))
        tap(hasContentDescription("One more New laces"))
        tap(sheetButton("Done"))

        val taken = see(hasContentDescription("2 × New laces, ₱\u00A0160.00")).fetchSemanticsNode().positionInRoot.y
        val first = see(hasContentDescription("Add-ons of Deep Cleaning 1")).fetchSemanticsNode().positionInRoot.y
        val second = see(hasContentDescription("Add-ons of Deep Cleaning 2")).fetchSemanticsNode().positionInRoot.y
        assertTrue("$first, $taken, $second", first < taken && taken < second)
        see(button("Confirm ₱\u00A0758.00"))
    }

    @Test
    fun f024_as2_5_all_gives_it_to_each_that_has_none() {
        showHome()
        tap(spoken("Deep Cleaning"))
        openAddOns("Add-ons of Deep Cleaning 2")
        tap(spoken("Sole Unyellowing, ₱\u00A0150.00"))
        tap(hasContentDescription("All 2") or button("All 2"))
        assertEquals("1 of 2", stateOf("Sole Unyellowing, ₱\u00A0150.00"))
        // The sale behind the sheet has it too, under the second one.
        tap(spoken("Sole Unyellowing, ₱\u00A0150.00") and hasAnyAncestor(isDialog()))
        assertEquals("Picked", stateOf("Sole Unyellowing, ₱\u00A0150.00"))
        see("Add-ons for all 2")
        see("₱\u00A0300.00")
    }

    @Test
    fun f024_as7_7_the_cost_and_done_stay_while_the_tiles_scroll() {
        showSmallest { HomeScreen(shop.container) }
        openAddOns()
        tap(spoken("Extra 12, ₱\u00A010.00"))

        see(spoken("Extra 12, ₱\u00A010.00")).assertIsDisplayed()
        see(sheetButton("Done")).assertIsDisplayed()
        see(spoken("Sole Unyellowing, ₱\u00A0150.00")).performScrollTo()
        see(sheetButton("Done")).assertIsDisplayed()
    }

    @Test
    fun f024_as7_8_a_taken_one_has_its_name_and_amount_and_nothing_is_cut() {
        showSmallest { HomeScreen(shop.container) }
        openAddOns()
        tap(spoken("Sole Unyellowing, ₱\u00A0150.00"))
        tap(sheetButton("Done"))

        val row = see(hasContentDescription("Sole Unyellowing, ₱\u00A0150.00")).performScrollTo().fetchSemanticsNode().boundsInRoot
        val screen = compose.onNodeWithTag("screen").fetchSemanticsNode().boundsInRoot
        assertTrue("$row in $screen", row.left >= screen.left && row.right <= screen.right)
    }

    private fun openAddOns(of: String = "Add-ons of Deep Cleaning") {
        tap(spoken("Deep Cleaning"))
        tap(button("Pay"))
        tap(hasContentDescription(of))
    }

    private fun stateOf(tile: String) = see(spoken(tile) and SemanticsMatcher.keyIsDefined(SemanticsProperties.StateDescription))
        .fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription)

    private companion object {
        val EXTRAS = (1..12).joinToString("") { """,{"id":"extra$it","name":"Extra $it","kind":"service","price_minor":1000,"sold":"add_on"}""" }
        val CATALOGUE = """{"items":[
            {"id":"deep","name":"Deep Cleaning","kind":"service","price_minor":29900,"add_ons":["sole","laces",${(1..12).joinToString { "\"extra$it\"" }}]},
            {"id":"sole","name":"Sole Unyellowing","kind":"service","price_minor":15000,"sold":"add_on","one_only":true},
            {"id":"laces","name":"New laces","kind":"product","price_minor":8000,"unit":"pair","on_hand":12,"low":false,"below_zero":false,"sold":"add_on"}
            $EXTRAS
        ],"machines":[]}"""
    }
}
