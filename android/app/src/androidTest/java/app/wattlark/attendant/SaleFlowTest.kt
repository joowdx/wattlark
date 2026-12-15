package app.wattlark.attendant

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.ui.sale.SaleScreen
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.theme.AttendantTheme
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.TimeUnit

/** SC-001: a mixed sale in at most 8 taps from the open sale screen. */
@RunWith(AndroidJUnit4::class)
class SaleFlowTest {
    @get:Rule
    val compose = createComposeRule()

    private val shop = TestShop(InstrumentationRegistry.getInstrumentation().targetContext)
    private val server get() = shop.server
    private var taps = 0

    @After
    fun tearDown() = shop.close()

    @Test
    fun sc001_sale_in_at_most_8_taps() {
        shop.respond(200, TestShop.CATALOGUE)
        shop.respond(201, RECORDED)
        val sale = SaleViewModel(shop.container)
        compose.setContent { AttendantTheme { SaleScreen(sale, currency = "PHP") } }
        compose.waitUntil(5_000) { compose.onAllNodes(tile("Regular wash")).fetchSemanticsNodes().isNotEmpty() }

        tap(tile("Regular wash"))
        tap(hasText("Washer 1"))
        tap(tile("Regular dry"))
        tap(hasText("Dryer 2"))
        tap(tile("Detergent"))
        tap(tile("Softener"))
        tap(hasText("Pay"))
        tap(hasText("Confirm"))

        server.takeRequest(5, TimeUnit.SECONDS)
        val recorded = checkNotNull(server.takeRequest(5, TimeUnit.SECONDS)) { "no sale was sent" }
        assertTrue(recorded.url.encodedPath.endsWith("/sales"))
        val lines = ApiJson.parseToJsonElement(recorded.body!!.utf8()).jsonObject["lines"]!!.jsonArray
        assertEquals(4, lines.size)
        assertTrue("took $taps taps", taps <= 8)
    }

    private fun tap(matcher: SemanticsMatcher) {
        compose.onNode(matcher).performClick()
        compose.waitForIdle()
        taps++
    }

    private fun tile(name: String) = hasContentDescription(name, substring = true)

    private companion object {
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":14700,"state":"recorded",
            "lines":[
                {"item_id":"wash","item_name":"Regular wash","item_kind":"washer","machine":{"id":"w1","name":"Washer 1"},"quantity":1,"unit_price_minor":6000,"line_total_minor":6000},
                {"item_id":"dry","item_name":"Regular dry","item_kind":"dryer","machine":{"id":"d2","name":"Dryer 2"},"quantity":1,"unit_price_minor":6000,"line_total_minor":6000},
                {"item_id":"soap","item_name":"Detergent","item_kind":"product","quantity":1,"unit_price_minor":1500,"line_total_minor":1500},
                {"item_id":"soft","item_name":"Softener","item_kind":"product","quantity":1,"unit_price_minor":1200,"line_total_minor":1200}
            ],"on_hand":{"soap":21,"soft":8}}"""
    }
}
