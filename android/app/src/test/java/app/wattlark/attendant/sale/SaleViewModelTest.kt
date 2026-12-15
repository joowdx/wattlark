package app.wattlark.attendant.sale

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.json
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.SaleViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import mockwebserver3.SocketEffect
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.time.Duration.Companion.seconds

@OptIn(ExperimentalCoroutinesApi::class)
class SaleViewModelTest {
    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val server get() = shop.server

    @Before
    fun setUp() {
        Dispatchers.setMain(UnconfinedTestDispatcher())
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
        Dispatchers.resetMain()
    }

    @Test
    fun as1_5_retry_reuses_submit_key() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val key = sale.submitKey
        server.enqueue(MockResponse.Builder().onResponseStart(SocketEffect.ShutdownConnection).build())
        server.enqueue(apiResponse(201, RECORDED))

        sale.confirm()
        sale.state.first { !it.busy && it.banner == Status.Unreachable }
        assertEquals(2, sale.state.value.lines.size)

        sale.confirm()
        sale.state.first { it.recorded != null }

        assertEquals(key, server.takeRequest().submitKey())
        assertEquals(key, server.takeRequest().submitKey())
        assertTrue(sale.state.value.lines.isEmpty())
        assertTrue(sale.submitKey != key)
    }

    @Test
    fun as1_6_unreachable_keeps_draft() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val key = sale.submitKey
        val lines = sale.state.value.lines
        server.close()

        sale.confirm()
        val state = sale.state.first { !it.busy && it.banner == Status.Unreachable }

        assertEquals(lines, state.lines)
        assertEquals(key, sale.submitKey)
        assertNull(state.recorded)
        assertNull(state.problem)
    }

    /** A wash on Washer 1 and a sachet, from a freshly loaded catalogue. */
    private suspend fun drafted(): SaleViewModel {
        server.enqueue(apiResponse(200, CATALOGUE))
        val sale = SaleViewModel(shop.container)
        val catalogue = sale.state.first { it.catalogue != null }.catalogue!!
        server.takeRequest()
        sale.tap(catalogue.items.first { it.id == "wash" })
        sale.chooseMachine(catalogue.machines.first())
        sale.tap(catalogue.items.first { it.id == "soap" })
        return sale
    }

    private fun RecordedRequest.submitKey() = json()["submit_key"]!!.jsonPrimitive.content

    private companion object {
        const val CATALOGUE = """{"items":[
            {"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000},
            {"id":"soap","name":"Detergent","kind":"product","price_minor":1500,"unit":"sachet","on_hand":22,"low":false,"below_zero":false}
        ],"machines":[{"id":"w1","name":"Washer 1","kind":"washer"}]}"""
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":7500,"state":"recorded",
            "lines":[
                {"item_id":"wash","item_name":"Regular wash","item_kind":"washer","machine":{"id":"w1","name":"Washer 1"},"quantity":1,"unit_price_minor":6000,"line_total_minor":6000},
                {"item_id":"soap","item_name":"Detergent","item_kind":"product","quantity":1,"unit_price_minor":1500,"line_total_minor":1500}
            ],"on_hand":{"soap":21}}"""
    }
}
