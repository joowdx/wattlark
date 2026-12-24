package app.wattlark.attendant.shift

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.record
import app.wattlark.attendant.ui.shift.ShiftProblem
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.time.Duration.Companion.seconds

@OptIn(ExperimentalCoroutinesApi::class)
class ShiftViewModelTest {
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
    fun f013_without_the_server_a_shift_is_opened_and_closed_on_the_tablet() = runTest(timeout = 20.seconds) {
        val shift = offline()
        shift.state.first { it.view == ShiftView.NoShift }
        shift.floatChanged("500")

        shift.openShift()
        val shown = shift.state.filter { !it.busy }.mapNotNull { it.view as? ShiftView.Open }.first().shown
        assertEquals(50_000, shown.shift.floatMinor)
        assertEquals(Which(key = shop.records.records.first().single().made.key), shown.which)

        shift.show(ShiftSheet.Close)
        shift.closeShift("490")
        val closed = shift.state.mapNotNull { it.view as? ShiftView.Closed }.first()

        assertTrue(closed.kept)
        assertEquals(50_000L to -1_000L, closed.closing.summary.expectedMinor to closed.closing.summary.differenceMinor)
        assertEquals(49_000L, closed.closing.shift.countedMinor)
    }

    @Test
    fun f013_a_shift_from_the_last_answer_is_shown_without_the_server() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()

        val shift = offline()

        assertEquals("shift1", shift.state.mapNotNull { it.view as? ShiftView.Open }.first().shown.shift.id)
    }

    @Test
    fun f013_as2_1_a_shift_is_opened_when_the_server_takes_nothing() = runTest(timeout = 20.seconds) {
        listOf(apiResponse(426, "{}"), apiResponse(503, """{"message":"Stopped","code":"audit_broken"}""")).forEach { answer ->
            shop.container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
            server.enqueue(answer)

            val shift = ShiftViewModel(shop.container)

            shift.state.first { it.view == ShiftView.NoShift }
        }
    }

    @Test
    fun f013_a_shift_the_server_no_longer_has_is_not_shown() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()
        server.enqueue(apiResponse(200, ME))
        server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))

        val shift = ShiftViewModel(shop.container)

        shift.state.first { it.view == ShiftView.NoShift }
    }

    @Test
    fun f013_an_opening_is_refused_while_another_attendants_shift_is_open() = runTest(timeout = 20.seconds) {
        server.enqueue(apiResponse(200, ME))
        server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))
        val shift = ShiftViewModel(shop.container)
        shift.state.first { it.view == ShiftView.NoShift }
        shop.answerRecords("""{"message":"Ben has a shift open.","code":"shift_open"}""", outcome = "refused")
        shift.floatChanged("500")

        shift.openShift()

        assertEquals(ShiftProblem.Refused("Ben has a shift open."), shift.state.mapNotNull { it.problem }.first())
        repeat(2) { server.takeRequest() }
        val sent = server.takeRequest().record()
        assertEquals("50000", sent["data"]!!.jsonObject["opening_float_minor"]!!.jsonPrimitive.content)
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_a_full_tablet_does_not_open_a_shift() = runTest(timeout = 20.seconds) {
        val shift = offline()
        shift.state.first { it.view == ShiftView.NoShift }
        shift.floatChanged("500")
        shop.records.disk.full = true

        shift.openShift()

        assertEquals(ShiftProblem.TabletFull, shift.state.mapNotNull { it.problem }.first())
        assertEquals("500", shift.state.value.floatText)
    }

    private suspend fun offline(): ShiftViewModel {
        shop.container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        server.close()
        return ShiftViewModel(shop.container)
    }

    private companion object {
        const val ME = """{"user":{"id":"u1","name":"Ana"},"phone":{"id":"p1","name":"Counter 1"},
            "shop":{"id":"s1","name":"Main St","currency":"PHP","time_zone":"Asia/Manila"}}"""
    }
}
