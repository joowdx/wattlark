package app.wattlark.attendant

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.DeviceConfigurationOverride
import androidx.compose.ui.test.FontScale
import androidx.compose.ui.test.ForcedSize
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.then
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.AttendantTheme
import app.wattlark.attendant.ui.theme.Highlight
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * FR-021, SC-009 / contracts/app-ui.md "Motion and accessibility": at 200 % font on a 360 dp portrait
 * screen, in both highlights, every control is at least 48 dp, has a label, and nothing runs off the
 * side; cards and rows read as one TalkBack item. ThemeContrastTest checks the colours.
 */
@RunWith(AndroidJUnit4::class)
class AccessibilityTest : ScreenTest() {
    private var highlight by mutableStateOf(Highlight.Green)
    private lateinit var density: Density

    @Test
    fun sc009_sell_and_the_machine_choice() {
        home()
        see(spoken("Detergent, product, ₱ 15.00, 22 on hand, sachet, low stock"))
        check()
        tap(spoken("Regular wash"))
        see(spoken("Washer 2, Running"))
        check()
    }

    @Test
    fun sc009_the_sale() {
        home()
        tap(spoken("Regular wash"))
        tap(spoken("Washer 2"))
        tap(spoken("Detergent"))
        check()
        tap(button("Pay"))
        tap(button("GCash"))
        check()
    }

    @Test
    fun sc009_the_account_sheet() {
        home()
        tap(spoken("Account, Ana"))
        check()
    }

    @Test
    fun sc009_the_shift() {
        home()
        openTab("Shift")
        see("Your shift")
        check()
        tap(button("Close shift"))
        see("Counted cash")
        check()
    }

    @Test
    fun sc009_a_void_request() {
        home()
        openTab("Shift")
        tap(spoken("More for the sale"))
        check()
        tap(button("Request void"))
        see("The owner decides")
        check()
    }

    @Test
    fun sc009_open_shift_and_shift_closed() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        home()
        see("Open your shift")
        check()

        shop.answer("POST records/shift_open", TestShop.SHIFT)
        shop.answer("GET shifts/current", TestShop.SHIFT)
        shop.answer("POST records/shift_close", TestShop.CLOSING)
        type("Cash in the drawer (₱)", "12345.50")
        tap(button("Open shift"))
        openTab("Shift")
        tap(button("Close shift"))
        type("Counted cash", "655")
        tap(sheetButton("Close shift"))
        see("Shift closed")
        check()
    }

    @Test
    fun sc009_stock_and_its_sheets() {
        home()
        openTab("Stock")
        see(spoken("Detergent, 22 on hand, sachet, low stock"))
        see(spoken("Bleach, -2 on hand, bottle, below zero"))
        check()
        tap(spoken("Detergent"))
        see(sheetButton("Stock in"))
        see(sheetButton("Count"))
        check()
        tap(sheetButton("Write off"))
        tap(button("Other"))
        see(field("What happened"))
        check()
    }

    @Test
    fun sc009_the_count() {
        home()
        openTab("Stock")
        tap(button("Count the shelf"))
        see("Leave a product blank")
        check()
    }

    @Test
    fun sc009_sign_in() {
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        large { SignInScreen(signIn, reason = null) }
        check()
    }

    @Test
    fun sc009_enrolment() {
        val enrol = EnrolViewModel(shop.container).apply { typeInstead(cameraUnavailable = true) }
        large { EnrolScreen(enrol, reason = null) }
        check()
        type("Server address", shop.address)
        type("Enrolment code", "ABCD-EFGH")
        tap(button("Next"))
        see("Check the fingerprint")
        check()
    }

    @Test
    fun sc009_the_blocked_screens() {
        shop.answer("GET me", TestShop.refusal("audit_broken"), 503)
        large { AttendantApp(shop.container) }
        see("Recording has stopped")
        check()
    }

    private fun home() = large { HomeScreen(shop.container) }

    private fun large(screen: @Composable () -> Unit) = compose.setContent {
        DeviceConfigurationOverride(DeviceConfigurationOverride.FontScale(2f) then DeviceConfigurationOverride.ForcedSize(DpSize(360.dp, 720.dp))) {
            density = LocalDensity.current
            AttendantTheme(highlight) {
                Box(modifier = Modifier.fillMaxSize().testTag(SCREEN)) { screen() }
            }
        }
    }

    private fun check() = Highlight.entries.forEach {
        highlight = it
        compose.waitForIdle()
        checkControls()
        checkNothingRunsOff()
    }

    private fun checkControls() {
        val nodes = compose.onAllNodes(hasClickAction()).fetchSemanticsNodes()
        assertTrue("no controls on screen", nodes.isNotEmpty())
        val minimum = with(density) { 48.dp.toPx() } - 1f
        nodes.filterNot { it.boundsInRoot.isEmpty || it.isCutOff() }.forEach { node ->
            val touch = node.touchBoundsInRoot
            assertTrue("${node.label()} is ${touch.width} x ${touch.height} px, not $minimum", touch.width >= minimum && touch.height >= minimum)
            assertTrue("control ${node.id} has no label", node.label().isNotBlank())
        }
    }

    /** A control scrolled partly out of a list is measured when it is all in view. */
    private fun SemanticsNode.isCutOff() = boundsInRoot.height < size.height - 1f

    private fun checkNothingRunsOff() {
        val screen = compose.onNode(hasTestTag(SCREEN)).fetchSemanticsNode()
        val screenRoot = screen.layoutInfo.coordinates.findRootCoordinates()
        compose.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = true).fetchSemanticsNodes().forEach { node ->
            val root = node.layoutInfo.coordinates.findRootCoordinates()
            val room = if (root == screenRoot) screen.boundsInRoot else Rect(0f, 0f, root.size.width.toFloat(), root.size.height.toFloat())
            assertTrue("${node.label()} runs off the side", node.boundsInRoot.right <= room.right + 1f)
        }
    }

    private fun SemanticsNode.label(): String {
        val texts = config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text }
        return (config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() + texts).joinToString(" ")
    }

    private companion object {
        const val SCREEN = "screen"
    }
}
