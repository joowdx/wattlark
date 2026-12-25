package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordResult
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.washAndDry
import java.io.IOException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class RecorderTest {
    private val disk = MemoryRecordStore.Disk()
    private val store = MemoryRecordStore(disk)
    private val tablet = FakeTablet()
    private val asked = mutableListOf<RecordsRequest>()
    private var away = false
    private var server: suspend (RecordsRequest) -> ApiResult<RecordsAnswer> = { ApiResult.Unreachable(IOException()) }

    private val ana = Seller("sign-in-1", Ref("u1", "Ana"))
    private val wash = Entry.SaleMade(
        shift = Which(id = "shift1"),
        paid = Paid.Cash,
        lines = listOf(Entry.SaleMade.Line(Ref("wash", "Regular wash"), ItemKind.Washer, 1, 6_000)),
    )

    @Test
    fun f013_as1_1_a_sale_without_the_server_is_kept_and_the_next_one_can_start() = runTest {
        val recorder = recorder()

        assertEquals(Recorded.Kept, recorder.record(ana, wash))
        assertEquals(Recorded.Kept, recorder.record(ana, wash))

        val kept = store.records.first()
        assertEquals(listOf(1L to RecordState.Waiting, 2L to RecordState.Waiting), kept.map { it.seq to it.state })
        assertEquals(wash, kept.first().entry())
        assertEquals("older records go first, so the second is not asked for", 1, asked.size)
    }

    @Test
    fun f013_as1_1_what_waits_for_an_earlier_server_holds_up_no_sale() = runTest {
        val old = store.enrol("p0", "old-token", Ref("s0", "Old St"), ServerAddress("192.168.1.9", 8731, "pin"))
        store.add(old, wash.madeBy(ana, tablet), RecordState.Waiting)
        val recorder = recorder()
        store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        server = { stored(it) }

        assertTrue(recorder.record(ana, wash) is Recorded.Stored)
    }

    @Test
    fun f013_as1_3_a_sale_without_an_answer_is_kept_after_3_seconds() = runTest {
        server = { awaitCancellation() }

        assertEquals(Recorded.Kept, recorder().record(ana, wash))

        assertEquals(3_000, currentTime)
        assertEquals(RecordState.Waiting, store.records.first().single().state)
    }

    @Test
    fun f013_sc002_nothing_is_waited_for_when_the_server_is_known_to_be_away() = runTest {
        away = true
        server = { awaitCancellation() }

        assertEquals(Recorded.Kept, recorder().record(ana, wash))

        assertEquals(0, currentTime)
        assertTrue(asked.isEmpty())
    }

    @Test
    fun f013_a_record_is_on_the_tablet_before_the_server_hears_of_it() = runTest {
        var before = emptyList<KeptRecord>()
        server = { request ->
            before = store.records.first()
            stored(request)
        }

        val answer = recorder().record(ana, wash)

        assertEquals(RecordState.Asking, before.single().state)
        assertEquals("sale1", (answer as Recorded.Stored).body["id"]!!.jsonPrimitive.content)
        assertTrue(store.records.first().isEmpty())
        val sent = asked.single().records.single()
        assertTrue(asked.single().attended)
        assertEquals(before.single().made.key, sent.key)
        assertEquals(listOf("sign-in-1", "u1"), listOf(sent.signInId, sent.attendant))
        assertEquals("shift1", sent.data["shift"]!!.jsonObject["id"]!!.jsonPrimitive.content)
    }

    @Test
    fun f013_a_clear_refusal_gives_the_record_back_and_frees_its_number() = runTest {
        server = { result(it, RecordOutcome.Refused) { put("code", "price_changed"); put("message", "Prices changed.") } }
        val recorder = recorder()

        val answer = recorder.record(ana, wash) as Recorded.Refused

        assertEquals(ErrorCode.PriceChanged to "Prices changed.", answer.why.code to answer.why.message)
        assertTrue(store.records.first().isEmpty())
        server = ::stored
        recorder.record(ana, wash)
        assertEquals(listOf(1L, 1L), asked.map { it.records.single().seq })
    }

    @Test
    fun f013_a_server_error_does_not_give_the_record_back() = runTest {
        for (failure in listOf(ApiResult.Refused(500, ErrorCode.Unknown, null), ApiResult.Refused(503, ErrorCode.AuditBroken, null), ApiResult.AppOutdated)) {
            server = { failure }
            assertEquals(Recorded.Kept, recorder().record(ana, wash))
            assertEquals(RecordState.Waiting, store.records.first().single().state)
            store.sent(store.records.first().single())
        }
        assertEquals(3, asked.size)
    }

    @Test
    fun f013_a_full_tablet_says_that_the_record_is_not_saved() = runTest {
        val recorder = recorder()
        disk.full = true

        assertEquals(Recorded.Full, recorder.record(ana, wash))
        assertTrue(asked.isEmpty())
    }

    @Test
    fun f013_two_records_at_once_are_asked_for_one_after_the_other() = runTest {
        server = {
            delay(1_000)
            result(it, RecordOutcome.Refused) { put("code", "price_changed") }
        }
        val recorder = recorder()

        val answers = List(2) { async { recorder.record(ana, wash) } }.map { it.await() }

        assertTrue(answers.all { it is Recorded.Refused })
        assertEquals(2_000, currentTime)
        assertTrue(store.records.first().isEmpty())
    }

    @Test
    fun f013_a_record_goes_on_when_its_screen_is_closed() = runTest {
        server = {
            delay(1_000)
            stored(it)
        }
        val recorder = recorder()

        val screen = async { recorder.record(ana, wash) }
        delay(500)
        screen.cancel()
        delay(1_000)

        assertEquals(1, asked.size)
        assertTrue(store.records.first().isEmpty())
    }

    @Test
    fun f013_a_stored_sale_stays_in_the_shift_when_the_server_goes_away_next() = runTest {
        server = ::stored
        val recorder = recorder()
        cache().keep(Answer.OpenShift("u1"), ApiResult.Ok(Shift("shift1", openedMs = 1, openedBy = ana.user, floatMinor = 50_000), through = 0))

        recorder.record(ana, wash)

        val kept = cache.last(Answer.OpenShift("u1"))!!
        assertEquals(listOf("sale1"), kept.value.sales.map { it.id })
        assertEquals(1, kept.through)
    }

    @Test
    fun f014_a_refused_step_shows_the_order_as_it_is_now() = runTest {
        val recorder = recorder()
        val order = Order("o1", number = 27, soldMs = 1, items = washAndDry(1, 0), machines = emptyList())
        cache().keep(Answer.InQueue, ApiResult.Ok(Queue(5, listOf(order)), through = 0))
        val now = order.copy(entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, Run(MachineKind.Washer, 1), Ref("w2", "Washer 2"), tsMs = 2)))
        server = {
            result(it, RecordOutcome.Refused) {
                put("code", "order_changed")
                put("order", ApiJson.encodeToJsonElement(now))
            }
        }

        val answer = recorder.record(ana, Entry.OrderMarked(Which(id = "o1"), after = null, steps = listOf(Entry.OrderMarked.Mark(QueueStep.Packed))))

        assertEquals(ErrorCode.OrderChanged, (answer as Recorded.Refused).why.code)
        val kept = cache.last(Answer.InQueue)!!.value
        assertEquals(listOf(now), kept.orders)
        assertTrue("the whole list is asked for again", kept.revision != 5L)
    }

    private lateinit var cache: ShopCache

    private fun TestScope.cache(): ShopCache = cache.also { testScheduler.runCurrent() }

    private suspend fun TestScope.recorder(): Recorder {
        if (store.enrolments().isEmpty()) store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        val clock = MadeClock(store, tablet, backgroundScope)
        cache = ShopCache(store, clock)
        return Recorder(store, tablet, clock, cache, backgroundScope, { away }) { request ->
            asked += request
            server(request)
        }
    }

    private fun stored(request: RecordsRequest) = result(request, RecordOutcome.Stored) {
        put("id", "sale1")
        put("ts_ms", 5L)
        put("payment", "cash")
        put("total_minor", 6_000L)
        put("state", "recorded")
        put("lines", JsonArray(emptyList()))
    }

    private fun result(request: RecordsRequest, outcome: RecordOutcome, body: JsonObjectBuilder.() -> Unit): ApiResult<RecordsAnswer> {
        val record = request.records.single()
        return ApiResult.Ok(RecordsAnswer(listOf(RecordResult(record.seq, record.key, outcome, buildJsonObject(body))), record.seq))
    }
}
