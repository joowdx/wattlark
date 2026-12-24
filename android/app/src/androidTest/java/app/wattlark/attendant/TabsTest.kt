package app.wattlark.attendant

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.ui.home.HomeScreen
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The tabs with and without an open shift (014 research R18). */
class TabsTest : ScreenTest() {
    private val openShift = Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)

    private fun withoutShift() = shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)

    @Test
    fun f014_fr014_without_a_shift_the_app_opens_on_the_queue() {
        withoutShift()

        showHome()

        see(tab("Queue")).assertIsSelected()
        see("Nothing in the queue.")
        gone(button("Open shift"))
    }

    @Test
    fun f014_the_other_tabs_open_a_shift_first() {
        withoutShift()
        shop.answer("POST records/shift_open", TestShop.SHIFT)
        showHome()

        listOf("Sell", "Shift", "Stock").forEach { name ->
            openTab(name)
            see(button("Open shift"))
        }
        type("Cash in the drawer (₱)", "500")
        tap(button("Open shift"))

        gone(button("Open shift"))
        see(tab("Stock")).assertIsSelected()
        see("Detergent")
    }

    @Test
    fun f014_a_shift_that_comes_late_opens_sell_unless_a_tab_was_picked() {
        withoutShift()
        showHome()
        see("Nothing in the queue.")

        runBlocking { shop.container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(openShift, through = 0)) }
        see(spoken("Detergent"))
        openTab("Queue")
        runBlocking { shop.container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(openShift.copy(floatMinor = 0), through = 0)) }
        see("Nothing in the queue.")
    }

    @Test
    fun f014_the_tabs_names_stay_whole_with_the_largest_text() {
        showSmallest { HomeScreen(shop.container) }
        see(tab("Queue"))

        listOf("Sell", "Queue", "Shift", "Stock").forEach {
            val name = layoutOf(hasText(it) and hasAnyAncestor(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Tab)))
            assertEquals(1, name.lineCount)
            assertTrue("$it is as wide as its tab at most", name.multiParagraph.maxIntrinsicWidth <= name.layoutInput.constraints.maxWidth)
        }
    }

    @Test
    fun f014_with_a_shift_the_app_opens_on_sell() {
        showHome()

        see(tab("Sell")).assertIsSelected()
        openTab("Queue")
        see("Nothing in the queue.")
    }
}
