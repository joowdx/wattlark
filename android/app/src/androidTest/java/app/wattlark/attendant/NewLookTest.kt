package app.wattlark.attendant

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.DarkMode
import androidx.compose.ui.test.DeviceConfigurationOverride
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onRoot
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.ui.components.MOVING_TAG
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.theme.AttendantTheme
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

private val ana = Order("o27", number = 27, name = "Ana", soldMs = 1_765_800_000_000, items = washAndDry(1, 1), machines = emptyList())

/** User story 8: one dark look, the highlight, and pictures that move only while a machine runs. */
@RunWith(AndroidJUnit4::class)
class NewLookTest : ScreenTest() {
    @Test
    fun as8_1_the_app_is_dark_on_a_phone_set_to_light() {
        show {
            DeviceConfigurationOverride(DeviceConfigurationOverride.DarkMode(false)) {
                AttendantTheme { Surface(modifier = Modifier.fillMaxSize()) { HomeScreen(shop.container) } }
            }
        }
        see(spoken("Detergent"))

        val pixels = compose.onRoot().captureToImage().toPixelMap()
        assertEquals(Color(0xFF121212), pixels[2, pixels.height * 7 / 10])
    }

    @Test
    fun as8_3_amber_applies_at_once_and_warning_and_problem_stay() {
        lateinit var colors: Triple<Color, Color, Color>
        compose.setContent {
            val highlight = shop.container.displayStore.highlight.collectAsStateWithLifecycle(Highlight.Green)
            AttendantTheme(highlight.value) {
                colors = MaterialTheme.colorScheme.run { Triple(primary, onPrimary, error) }
                HomeScreen(shop.container)
            }
        }
        see(spoken("Detergent"))
        assertEquals(Triple(Color(0xFF4ADE80), Color(0xFF04210F), Color(0xFFFF8080)), colors)

        tap(spoken("Account, Ana"))
        see("Counter 1 · Main St")
        tap(sheetButton("Settings"))
        tap(button("Highlight"))
        see(sheetButton("Green")).assertIsSelected()
        tap(sheetButton("Amber"))
        see(sheetButton("Amber")).assertIsSelected()
        see(sheetButton("Green")).assertIsNotSelected()

        compose.waitUntil(WAIT_MS) { colors == Triple(Color(0xFFFFC247), Color(0xFF1A1200), Color(0xFFFF8080)) }
        assertEquals(Highlight.Amber, runBlocking { shop.container.displayStore.highlight.first() })
    }

    @Test
    fun as8_5_a_running_machine_says_so_and_moves() {
        openWashers()
        see(spoken("Washer 2, Running"))
        assertEquals(1, moving("Washer 2"))
    }

    @Test
    fun as8_6_a_machine_that_is_not_running_is_still() {
        openWashers()
        see(spoken("Washer 1, No cycle seen"))
        assertEquals(0, moving("Washer 1"))
    }

    @Test
    fun as8_6_the_service_cards_say_how_many_run() {
        showHome()
        see(spoken("Regular wash, washing, ₱\u00A060.00, 1 running"))
        see(spoken("Regular dry, drying, ₱\u00A060.00, No cycle seen"))
        assertEquals(1, moving("Regular wash"))
        assertEquals(0, moving("Regular dry"))
    }

    @Test
    fun as8_8_unread_states_are_not_known_and_the_machine_can_still_be_chosen() {
        shop.answer("GET machine-states", "{}", 500)
        shop.hasInQueue(ana)
        showHome()
        see(spoken("Regular wash, washing, ₱\u00A060.00, State not known"))
        sent("GET machine-states")
        openPicker()
        see(spoken("Washer 2, State not known"))
        assertEquals(0, moving("Washer 2"))
        tap(spoken("Washer 2"))
        sent("POST records/queue")
    }

    @Test
    fun as8_9_a_running_machine_can_be_picked() {
        openWashers()
        tap(spoken("Washer 2, Running"))
        tap(button("They are already in it"))
        sent("POST records/queue")
        assertEquals("w2", shop.sent("POST records/queue")["steps"]!!.jsonArray.single().jsonObject["machine_id"]!!.jsonPrimitive.content)
    }

    private fun openWashers() {
        shop.hasInQueue(ana)
        showHome()
        see(spoken("Regular wash, washing, ₱\u00A060.00, 1 running"))
        openPicker()
    }

    private fun openPicker() {
        openTab("Queue")
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))
    }

    private fun moving(name: String): Int =
        compose.onAllNodes(hasTestTag(MOVING_TAG) and hasAnyAncestor(spoken("$name, ")), useUnmergedTree = true).fetchSemanticsNodes().size
}
