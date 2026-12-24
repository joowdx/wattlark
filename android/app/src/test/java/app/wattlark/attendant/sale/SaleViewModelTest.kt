package app.wattlark.attendant.sale

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.json
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.RecordedSale
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import mockwebserver3.SocketEffect
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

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
    fun as1_5_a_sale_without_an_answer_is_kept_once_with_the_key_that_was_sent() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.enqueue(MockResponse.Builder().onResponseStart(SocketEffect.ShutdownConnection).build())

        sale.confirm()
        sale.confirm()
        val recorded = sale.state.mapNotNull { it.recorded }.first()

        assertEquals(RecordedSale(7_500, kept = true), recorded)
        val kept = shop.records.records.first().single()
        assertEquals(RecordState.Waiting, kept.state)
        assertEquals(kept.made.key, server.takeRequest().record()["key"]!!.jsonPrimitive.content)
    }

    @Test
    fun as1_6_without_the_server_the_sale_is_kept_and_the_next_one_can_start() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.close()

        sale.confirm()
        val state = sale.state.first { !it.busy && it.recorded != null }

        assertTrue(state.recorded!!.kept)
        assertTrue(state.lines.isEmpty())
        assertFalse(state.sheetOpen)
        assertNull(state.problem)
        assertEquals("the sachet is off the shelf", 21L, sale.state.first { it.unitsAreOwn }.catalogue!!.items.last().onHand)
        sale.tap(state.catalogue!!.items.last())
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f013_as1_2_without_the_server_the_last_prices_and_machines_are_shown_with_their_time() = runTest(timeout = 20.seconds) {
        val before = drafted().state.value.catalogue
        server.close()
        val contact = launch { shop.container.keepContact() }

        val state = SaleViewModel(shop.container).state.first { it.offline && it.catalogue != null }

        assertEquals(before, state.catalogue)
        assertEquals(shop.container.cache.last(Answer.Prices)!!.receivedMs, state.pricesFromMs)
        assertNull("the bar says it", state.banner)
        contact.cancel()
    }

    @Test
    fun f013_a_stored_sale_is_recorded_as_before() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        shop.answerRecords(RECORDED)

        sale.confirm()

        assertEquals(RecordedSale(7_500, kept = false), sale.state.mapNotNull { it.recorded }.first())
        val request = server.takeRequest()
        assertEquals("phone-token", request.headers["X-Wattlark-Phone"])
        assertEquals("sale", request.record()["kind"]!!.jsonPrimitive.content)
        assertEquals("shift1", request.record()["data"]!!.jsonObject["shift"]!!.jsonObject["id"]!!.jsonPrimitive.content)
        assertTrue(shop.records.records.first().isEmpty())
        assertEquals(listOf("sale1"), shop.container.cache.last(Answer.OpenShift("u1"))!!.value.sales.map { it.id })
    }

    @Test
    fun f013_a_refused_sale_keeps_the_draft_and_nothing_else() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val lines = sale.state.value.lines
        shop.answerRecords("""{"message":"Used before.","code":"gcash_ref_used"}""", outcome = "refused")

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.Refused("Used before."), state.problem)
        assertEquals(lines, state.lines)
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_a_full_tablet_keeps_the_draft_and_says_so() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val lines = sale.state.value.lines
        shop.records.disk.full = true

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.TabletFull, state.problem)
        assertEquals(lines, state.lines)
    }

    /** A wash on Washer 1 and a sachet, from a freshly loaded catalogue. */
    private suspend fun drafted(): SaleViewModel {
        shop.hasOpenShift()
        server.enqueue(apiResponse(200, CATALOGUE))
        val sale = SaleViewModel(shop.container)
        val catalogue = sale.state.first { it.catalogue != null }.catalogue!!
        server.takeRequest()
        sale.tap(catalogue.items.first { it.id == "wash" })
        sale.chooseMachine(catalogue.machines.first())
        sale.tap(catalogue.items.first { it.id == "soap" })
        return sale
    }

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
