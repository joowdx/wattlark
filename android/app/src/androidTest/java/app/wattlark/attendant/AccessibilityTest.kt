package app.wattlark.attendant

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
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
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.then
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.ui.sale.SaleScreen
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.stock.StockScreen
import app.wattlark.attendant.ui.stock.StockViewModel
import app.wattlark.attendant.ui.theme.AttendantTheme
import app.wattlark.attendant.ui.theme.Highlight
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * FR-021 / contracts/app-ui.md "Motion and accessibility": at 200 % font on a 360 dp portrait
 * screen, in both highlights, every control is at least 48 dp, has a label, and nothing runs off the
 * side; tiles read as one TalkBack item.
 */
@RunWith(AndroidJUnit4::class)
class AccessibilityTest {
    @get:Rule
    val compose = createComposeRule()

    private val shop = TestShop(InstrumentationRegistry.getInstrumentation().targetContext)
    private var highlight by mutableStateOf(Highlight.Green)
    private lateinit var density: Density

    @After
    fun tearDown() = shop.close()

    @Test
    fun sell_screen_at_200_percent_font_on_360_dp() {
        shop.respond(200, TestShop.CATALOGUE)
        val sale = SaleViewModel(shop.container)
        show { SaleScreen(sale, currency = "PHP") }
        compose.waitUntil(5_000) { compose.onAllNodes(hasContentDescription("Detergent", substring = true)).fetchSemanticsNodes().isNotEmpty() }

        bothHighlights {
            val tile = compose.onAllNodes(hasContentDescription("Detergent", substring = true)).fetchSemanticsNodes().single()
            val spoken = tile.config[SemanticsProperties.ContentDescription].single()
            assertTrue(spoken, spoken.startsWith("Detergent, product, "))
            assertTrue(spoken, spoken.endsWith(", 22 on hand, sachet, low stock"))
            checkControls()
        }
    }

    @Test
    fun stock_screen_at_200_percent_font_on_360_dp() {
        shop.respond(200, STOCK)
        val stock = StockViewModel(shop.container)
        show { StockScreen(stock, timeZone = "Asia/Manila") }
        compose.waitUntil(5_000) { compose.onAllNodes(hasText("Detergent")).fetchSemanticsNodes().isNotEmpty() }

        bothHighlights {
            compose.onNode(hasText("Low")).assertExists()
            compose.onNode(hasText("Below zero")).assertExists()
            compose.onNode(hasClickAction() and hasContentDescription("Write off Detergent")).assertExists()
            checkControls()
        }
    }

    private fun show(screen: @Composable () -> Unit) = compose.setContent {
        DeviceConfigurationOverride(DeviceConfigurationOverride.FontScale(2f) then DeviceConfigurationOverride.ForcedSize(DpSize(360.dp, 720.dp))) {
            density = LocalDensity.current
            AttendantTheme(highlight) {
                Box(modifier = Modifier.fillMaxSize().testTag(SCREEN)) { screen() }
            }
        }
    }

    private fun bothHighlights(check: () -> Unit) = Highlight.entries.forEach {
        highlight = it
        compose.waitForIdle()
        check()
    }

    private fun checkControls() {
        val controls = compose.onAllNodes(hasClickAction())
        val nodes = controls.fetchSemanticsNodes()
        assertTrue("no controls on screen", nodes.isNotEmpty())
        val minimum = with(density) { 48.dp.toPx() } - 1f
        nodes.forEach { node ->
            val touch = node.touchBoundsInRoot
            assertTrue("${node.label()} is ${touch.width} x ${touch.height} px", touch.width >= minimum && touch.height >= minimum)
            assertTrue("control ${node.id} has no label", node.label().isNotBlank())
        }

        val screen = compose.onNodeWithTag(SCREEN).fetchSemanticsNode().boundsInRoot
        compose.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = true).fetchSemanticsNodes().forEach { node ->
            assertTrue("${node.label()} runs off the side", node.boundsInRoot.right <= screen.right + 1f)
        }
    }

    private fun SemanticsNode.label(): String =
        (config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() + config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text })
            .joinToString(" ")

    private companion object {
        const val SCREEN = "screen"
        const val STOCK = """{"items":[
            {"id":"soap","name":"Detergent","unit":"sachet","on_hand":22,"low":true,"below_zero":false,"last_count_ms":1765800000000},
            {"id":"bleach","name":"Bleach","unit":"bottle","on_hand":-2,"low":true,"below_zero":true}
        ]}"""
    }
}
