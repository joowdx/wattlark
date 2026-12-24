package app.wattlark.attendant.stock

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.json
import app.wattlark.attendant.record
import app.wattlark.attendant.records.data
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.stock.SavedStock
import app.wattlark.attendant.ui.stock.StockProblem
import app.wattlark.attendant.ui.stock.StockSheet
import app.wattlark.attendant.ui.stock.StockViewModel
import app.wattlark.attendant.ui.stock.WriteOffReason
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

@OptIn(ExperimentalCoroutinesApi::class)
class StockViewModelTest {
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
    fun as5_4_count_sends_only_counted_products_in_one_submission() = runTest(timeout = 20.seconds) {
        val stock = loaded()
        stock.open(StockSheet.Count(focus = "soap"))
        stock.countChanged("soap", "19")
        stock.countChanged("soft", " ")
        shop.answerRecords("""{"entries":[],"on_hand":{"soap":19}}""")
        server.enqueue(apiResponse(200, STOCK))

        stock.submit()
        val state = stock.state.first { it.saved != null }

        val body = server.takeRequest().record()["data"]!!.jsonObject
        assertEquals("count", body["type"]!!.jsonPrimitive.content)
        val entries = body["lines"]!!.jsonArray
        assertEquals(1, entries.size)
        assertEquals("soap", entries[0].jsonObject["item_id"]!!.jsonPrimitive.content)
        assertEquals(19, entries[0].jsonObject["counted"]!!.jsonPrimitive.long)
        assertEquals(SavedStock(StockEntryType.Count, kept = false), state.saved)
        assertFalse(state.open)
        assertNull(state.draft)
    }

    @Test
    fun f013_a_write_off_without_the_server_is_kept_and_leaves_the_shelf() = runTest(timeout = 20.seconds) {
        val stock = loaded()
        stock.open(StockSheet.WriteOff(stock.state.value.items!!.first()))
        stock.quantityChanged("2")
        stock.reasonChosen(WriteOffReason.Other)
        stock.noteChanged("Spilled")
        server.close()

        stock.submit()
        val state = stock.state.first { it.saved != null && it.unitsAreOwn }

        assertEquals(SavedStock(StockEntryType.WriteOff, kept = true), state.saved)
        assertNull(state.draft)
        assertEquals(20L, state.items!!.first().onHand)
        assertEquals("write_off", shop.records.records.first().single().entry()!!.data()["type"]!!.jsonPrimitive.content)
    }

    @Test
    fun f013_a_full_tablet_keeps_the_stock_draft_and_says_so() = runTest(timeout = 20.seconds) {
        val stock = loaded()
        val item = stock.state.value.items!!.first()
        stock.open(StockSheet.StockIn(item))
        stock.quantityChanged("48")
        shop.records.disk.full = true

        stock.submit()
        assertEquals(StockProblem.TabletFull, stock.state.first { it.problem != null }.problem)

        stock.close()
        stock.open(StockSheet.StockIn(item))
        assertEquals("48", stock.state.value.draft!!.quantity)
    }

    @Test
    fun refused_line_shows_the_server_message() = runTest(timeout = 20.seconds) {
        val stock = loaded()
        stock.open(StockSheet.StockIn(stock.state.value.items!!.first()))
        stock.quantityChanged("0")
        shop.answerRecords(
            """{"message":"Check the entries.","code":"invalid","errors":{"entries":["Each quantity is a whole number from 1 to 100000."]}}""",
            outcome = "refused",
        )

        stock.submit()
        val state = stock.state.first { !it.busy && it.problem != null }

        assertEquals(StockProblem.Refused("Each quantity is a whole number from 1 to 100000."), state.problem)
        assertEquals("0", state.draft!!.quantity)
        assertEquals("stock_in", server.takeRequest().record()["data"]!!.jsonObject["type"]!!.jsonPrimitive.content)
    }

    private suspend fun loaded(): StockViewModel {
        server.enqueue(apiResponse(200, STOCK))
        val stock = StockViewModel(shop.container)
        stock.state.first { it.items != null }
        server.takeRequest()
        return stock
    }

    private companion object {
        const val STOCK = """{"items":[
            {"id":"soap","name":"Detergent","unit":"sachet","on_hand":22,"low":false,"below_zero":false,"last_count_ms":null},
            {"id":"soft","name":"Softener","unit":"sachet","on_hand":3,"low":true,"below_zero":false}
        ]}"""
    }
}
