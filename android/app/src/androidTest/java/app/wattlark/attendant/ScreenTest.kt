package app.wattlark.attendant

import android.content.res.Configuration
import android.view.KeyEvent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.DeviceConfigurationOverride
import androidx.compose.ui.test.FontScale
import androidx.compose.ui.test.ForcedSize
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.then
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.offline.OfflineBarHost
import app.wattlark.attendant.ui.theme.AttendantTheme
import app.wattlark.attendant.ui.theme.Highlight
import org.junit.After
import org.junit.Rule

/** Drives the screens the way an attendant does: find by what is written or read out, then tap or type. */
abstract class ScreenTest(enrolled: Boolean = true) {
    @get:Rule
    val compose = createComposeRule()

    protected val shop = TestShop(InstrumentationRegistry.getInstrumentation().targetContext, enrolled)

    @After
    fun tearDown() = shop.close()

    protected fun show(screen: @Composable () -> Unit) = compose.setContent { Themed(screen) }

    @Composable
    private fun Themed(screen: @Composable () -> Unit) {
        val highlight by shop.container.displayStore.highlight.collectAsStateWithLifecycle(Highlight.Green)
        AttendantTheme(highlight) { OfflineBarHost(shop.container, screen) }
    }

    /** [screen] at 360 dp and 200 % font, the smallest it has to work at; [tag] marks its edges. */
    protected fun showSmallest(tag: String = "screen", screen: @Composable () -> Unit) = showAt(DpSize(360.dp, 720.dp), fontScale = 2f, tag, screen)

    protected fun showAt(size: DpSize, fontScale: Float = 1f, tag: String = "screen", screen: @Composable () -> Unit) = compose.setContent {
        // The theme goes by the width of the device, so a small size on a tablet would get the tablet's cards.
        val device = Configuration(LocalConfiguration.current).apply { screenWidthDp = size.width.value.toInt() }
        CompositionLocalProvider(LocalConfiguration provides device) {
            Themed {
                DeviceConfigurationOverride(DeviceConfigurationOverride.FontScale(fontScale) then DeviceConfigurationOverride.ForcedSize(size)) {
                    density = LocalDensity.current
                    Box(modifier = Modifier.fillMaxSize().testTag(tag)) { screen() }
                }
            }
        }
    }

    /** Of the last [showAt]. */
    protected lateinit var density: Density
        private set

    protected fun showHome() = show { HomeScreen(shop.container) }

    protected fun openTab(name: String) = tap(tab(name))

    protected fun openShift(float: String = "500") {
        openTab("Sell")
        type("Cash in the drawer (₱)", float)
        tap(button("Open shift"))
    }

    /** One Detergent of ₱ 15.00 on Sell, up to what the customer pays by. */
    protected fun payBy(method: String) {
        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button(method))
    }

    protected fun tab(name: String) =
        hasText(name) and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Tab)

    /** A card, row or icon button, by the start of what TalkBack reads. */
    protected fun spoken(start: String) = SemanticsMatcher("is read as \"$start…\"") { node ->
        node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }.any { it.startsWith(start) }
    }

    protected fun button(label: String) = hasClickAction() and hasText(label, substring = true)

    /** Once it can be pressed: a button that records waits a moment after the screen before. */
    protected fun readyButton(label: String) = button(label) and isEnabled()

    /** The button of an open sheet, when the screen behind it has one with the same words. */
    protected fun sheetButton(label: String) = button(label) and hasAnyAncestor(isDialog())

    protected fun field(label: String) = hasSetTextAction() and hasContentDescription(label)

    protected fun see(matcher: SemanticsMatcher): SemanticsNodeInteraction {
        compose.waitUntil(WAIT_MS) { compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty() }
        return compose.onAllNodes(matcher).onFirst()
    }

    /** Written or read out: a row that is read as one sentence hides its separate words. */
    protected fun see(text: String) = see(hasText(text, substring = true) or hasContentDescription(text, substring = true))

    protected fun gone(matcher: SemanticsMatcher) =
        compose.waitUntil(WAIT_MS) { compose.onAllNodes(matcher).fetchSemanticsNodes().isEmpty() }

    protected fun tap(matcher: SemanticsMatcher) {
        reach(matcher).performClick()
        compose.waitForIdle()
    }

    /** Scrolls the list of the open tab until [matcher] is in it: only what is near the screen is there. */
    protected fun find(matcher: SemanticsMatcher) {
        compose.waitUntil(WAIT_MS) {
            runCatching { compose.onAllNodes(hasScrollToNodeAction()).onFirst().performScrollToNode(matcher) }.isSuccess
        }
        compose.waitForIdle()
    }

    /** How a written text is laid out. */
    protected fun layoutOf(matcher: SemanticsMatcher): TextLayoutResult {
        val node = compose.onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
        return mutableListOf<TextLayoutResult>().also { node.config[SemanticsActions.GetTextLayoutResult].action!!(it) }.single()
    }

    /** `hasVisualOverflow` is also true for a short text with room beside it: asked for its layout, Compose lays it out again in all of that room. */
    protected val TextLayoutResult.isCut: Boolean
        get() = didOverflowHeight || (0 until lineCount).any { isLineEllipsized(it) || getLineRight(it) - getLineLeft(it) > size.width + 1 }

    protected fun type(label: String, text: String) = reach(field(label)).performTextInput(text)

    protected fun retype(label: String, text: String) = reach(field(label)).performTextReplacement(text)

    protected fun pullDown() {
        see(hasScrollAction()).performTouchInput { swipeDown(startY = top + height * 0.2f, endY = bottom) }
        compose.waitForIdle()
    }

    /** Goes back until [shown] is gone: the first Back only closes the keyboard, when it is up. */
    protected fun goBackFrom(shown: SemanticsMatcher) {
        see(shown)
        repeat(2) {
            if (compose.onAllNodes(shown).fetchSemanticsNodes().isEmpty()) return
            InstrumentationRegistry.getInstrumentation().sendKeyDownUpSync(KeyEvent.KEYCODE_BACK)
            runCatching { compose.waitUntil(2_000) { compose.onAllNodes(shown).fetchSemanticsNodes().isEmpty() } }
        }
        gone(shown)
    }

    protected fun sent(call: String, times: Int = 1) = compose.waitUntil(WAIT_MS) { shop.count(call) >= times }

    private fun reach(matcher: SemanticsMatcher) = see(matcher).also { node ->
        // Not everything is in a list that scrolls.
        runCatching { node.performScrollTo() }
    }

    protected companion object {
        const val WAIT_MS = 10_000L
    }
}
