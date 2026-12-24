package app.wattlark.attendant

import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The thin bar that says how the app stands with the server (013 US2). */
@RunWith(AndroidJUnit4::class)
class OfflineBarTest : ScreenTest() {
    @Test
    fun f013_as2_1_the_bar_is_on_the_tabs_and_what_opens_over_them() {
        showSmallest { HomeScreen(shop.container) }
        see(spoken("Detergent"))
        shop.cutOff()
        coversNothing()

        tap(spoken("Account, Ana"))
        coversNothing(inSheet = true)
        goBackFrom(isDialog())
        tap(spoken("Regular wash"))
        coversNothing(inSheet = true)
        tap(spoken("Washer 1"))
        tap(button("Pay"))
        coversNothing()
        tap(spoken("Back to items"))

        openTab("Shift")
        see("Your shift")
        coversNothing()
        tap(button("Close shift"))
        coversNothing(inSheet = true)
        goBackFrom(isDialog())

        openTab("Stock")
        tap(spoken("Detergent"))
        coversNothing(inSheet = true)
        goBackFrom(isDialog())
        tap(button("Count the shelf"))
        see("Leave a product blank")
        coversNothing()
    }

    @Test
    fun f013_as2_1_the_bar_is_there_before_and_after_a_shift() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        showSmallest { HomeScreen(shop.container) }
        see("Open your shift")
        shop.cutOff()
        coversNothing()

        type("Cash in the drawer (₱)", "500")
        tap(button("Open shift"))
        openTab("Shift")
        tap(button("Close shift"))
        type("Counted cash", "500")
        tap(sheetButton("Close shift"))
        see("Shift closed")
        coversNothing()
    }

    @Test
    fun f013_as2_1_the_bar_is_on_sign_in_where_it_opens_nothing() {
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        showSmallest { SignInScreen(signIn, reason = null) }
        shop.cutOff()

        coversNothing()
        assertFalse(SemanticsActions.OnClick in bar().fetchSemanticsNode().config)
    }

    @Test
    fun f013_as2_4_a_tap_shows_since_when_and_what_waits() {
        showHome()
        see(spoken("Detergent"))
        shop.container.session.start("ben-token", Ref("u2", "Ben"), "sign-in-2", idleLimitMs = 900_000)
        shop.cutOff()
        sell()
        shop.container.session.start("session-token", Ref("u1", "Ana"), "sign-in-1", idleLimitMs = 900_000)
        sell()

        tap(button("Offline · 2 waiting to send"))
        see(hasText("Waiting to send") and hasAnyAncestor(isDialog()))
        see("Offline since")
        see("Everything is sent by itself.")

        val rows = compose.onAllNodes(spoken("Sale, ") and hasAnyAncestor(isDialog())).fetchSemanticsNodes()
        val words = rows.map { it.config[SemanticsProperties.ContentDescription].single() }
        assertEquals(listOf(true, false), words.map { "Ben" in it })
        assertEquals("only Ana's own amount", listOf(false, true), words.map { "₱ 60.00" in it })
        rows.forEach { row ->
            listOf(SemanticsActions.OnClick, SemanticsActions.OnLongClick, SemanticsActions.CustomActions, SemanticsActions.Dismiss)
                .forEach { assertFalse("a row offers ${it.name}", it in row.config) }
        }
        val controls = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Role) and hasClickAction() and hasAnyAncestor(isDialog()))
        assertEquals("nothing in the sheet to press", 0, controls.fetchSemanticsNodes().size)
    }

    @Test
    fun f013_as2_6_a_change_is_spoken_once_and_a_new_count_is_not() {
        runBlocking { shop.container.displayStore.choose(Highlight.Amber) }
        showHome()
        see(spoken("Detergent"))
        assertEquals(emptyList<String>(), spokenByItself())
        shop.cutOff()
        bar()
        assertEquals(listOf("Offline"), spokenByItself())

        sell()
        see(button("Offline · 1 waiting to send"))
        assertEquals("a new count is not spoken", listOf("Offline"), spokenByItself())

        shop.comeBack()
        see(button("Back online · sending 1"))
        assertEquals(listOf("Back online · sending 1"), spokenByItself())
    }

    @Test
    fun f013_as2_3_the_bar_goes_when_nothing_is_left() {
        showHome()
        see(spoken("Detergent"))
        shop.cutOff()
        bar()

        shop.comeBack()
        see(button("Back online"))
        gone(button("Back online"))
        assertEquals(emptyList<String>(), spokenByItself())
    }

    private fun bar() = see(hasText("Offline", substring = true) and hasText("Offline since", substring = true).not())

    /** What a screen reader says without being asked. */
    private fun spokenByItself() = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.LiveRegion)).fetchSemanticsNodes()
        .flatMap { it.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() } }

    /** The bar is in view, and every control is above or below it. */
    private fun coversNothing(inSheet: Boolean = false) {
        val here = if (inSheet) hasAnyAncestor(isDialog()) else hasAnyAncestor(isDialog()).not()
        val inPlace = hasText("Offline", substring = true) and here
        compose.waitUntil("the bar is 32 dp high", WAIT_MS) {
            compose.onAllNodes(inPlace).fetchSemanticsNodes().any { with(density) { it.boundsInRoot.height.toDp() } >= 31.5.dp }
        }
        compose.waitForIdle()
        val bar = compose.onAllNodes(inPlace).fetchSemanticsNodes().single()
        val room = bar.layoutInfo.coordinates.findRootCoordinates().size
        assertTrue("the bar runs off the screen", bar.boundsInRoot.bottom <= room.height + 1f)
        compose.onAllNodes((hasClickAction() or hasSetTextAction()) and here).fetchSemanticsNodes().filter { it.id != bar.id }.forEach { node ->
            val both = node.boundsInRoot.intersect(bar.boundsInRoot)
            val whole = node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }.any { it == "Close sheet" }
            assertTrue("the bar covers ${node.config}", whole || both.width <= 1f || both.height <= 1f)
        }
    }

    private fun sell() = runBlocking {
        val wash = Entry.SaleMade.Line(Ref("wash", "Regular wash"), ItemKind.Washer, Ref("w1", "Washer 1"), 1, 6_000)
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), Payment.Cash, lines = listOf(wash)))
        Unit
    }
}
