package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.device.ServerAddress
import java.io.IOException
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SenderTest {
    private val store = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val ana = Seller("sign-in-1", Ref("u1", "Ana"))
    private val server = RecordingServer()
    private val asked = mutableListOf<RecordsRequest>()
    private val askedAt = mutableListOf<Long>()
    private var answer: suspend (RecordsRequest) -> ApiResult<RecordsAnswer> = { server.answer(it) }

    @Test
    fun f013_as3_1_what_waited_is_sent_by_itself_in_the_order_made() = runTest {
        kept(3)
        opened()

        assertEquals(listOf(1L, 2L, 3L), server.records.map { it.seq })
        assertFalse("nobody can be asked any more", asked.single().attended)
        assertEquals(store.records.first(), emptyList<KeptRecord>())
    }

    @Test
    fun f013_as3_1_a_record_that_starts_to_wait_is_sent_by_itself() = runTest {
        opened()
        kept(1)
        runCurrent()

        assertEquals(1, server.records.size)
    }

    @Test
    fun f013_as3_3_sending_goes_on_from_the_first_record_the_server_does_not_have() = runTest {
        kept(5)
        answer = { if (asked.size == 1) server.answer(it, failsAt = 2) else server.answer(it) }
        opened()

        assertEquals(listOf(1L, 2L, 3L, 4L, 5L), asked.first().records.map { it.seq })
        assertEquals(listOf(3L, 4L, 5L), asked.last().records.map { it.seq })
        assertEquals(listOf(1L, 2L, 3L, 4L, 5L), server.records.map { it.seq })
    }

    @Test
    fun f013_as3_2_a_record_whose_answer_was_lost_is_sent_again_with_its_key() = runTest {
        kept(2)
        answer = { request -> server.answer(request).let { if (asked.size == 1) GONE else it } }
        opened()
        assertEquals("nothing goes without an answer", 2, store.records.first().size)

        advanceTimeBy(2.seconds)

        assertEquals(asked[0].records.map { it.key }, asked[1].records.map { it.key })
        assertEquals(2, server.records.size)
        assertTrue(store.records.first().isEmpty())
    }

    @Test
    fun f013_as3_7_a_held_record_leaves_and_those_after_it_are_sent() = runTest {
        val holding = RecordingServer { if (it.seq == 2L) RecordOutcome.Held else RecordOutcome.Stored }
        answer = { holding.answer(it) }
        kept(3)
        opened()

        assertEquals(3, holding.records.size)
        assertTrue(store.records.first().isEmpty())
    }

    @Test
    fun f013_as3_8_a_new_sale_does_not_wait_for_the_sending() = runTest {
        kept(3)
        val goOn = CompletableDeferred<Unit>()
        answer = { request ->
            goOn.await()
            server.answer(request)
        }
        val sender = opened()
        assertEquals(1, asked.size)
        val recorder = Recorder(store, tablet, clock(), cache(), backgroundScope, { false }) { error("asked past those that wait") }

        assertEquals(Recorded.Kept, recorder.record(ana, entry(9)))
        assertEquals(0, currentTime)

        goOn.complete(Unit)
        runCurrent()
        assertEquals(listOf(1L, 2L, 3L, 4L), server.records.map { it.seq })
    }

    @Test
    fun f013_the_pause_grows_to_30_seconds_while_the_server_does_not_answer() = runTest {
        kept(1)
        answer = { GONE }
        opened()
        advanceTimeBy(125.seconds)

        assertEquals(listOf(0L, 1, 3, 7, 15, 31, 61, 91, 121), askedAt.map { it / 1_000 })
    }

    @Test
    fun f013_the_pause_ends_when_the_server_is_found_again() = runTest {
        kept(1)
        answer = { GONE }
        val sender = opened()
        advanceTimeBy(40.seconds)
        answer = { server.answer(it) }

        sender.tryNow()
        runCurrent()

        assertEquals(1, server.records.size)
    }

    @Test
    fun f013_the_pause_starts_again_from_1_second_when_some_were_stored() = runTest {
        kept(3)
        answer = { GONE }
        opened()
        advanceTimeBy(10.seconds)
        askedAt.clear()
        answer = { server.answer(it, failsAt = if (server.records.isEmpty()) 1 else 0) }
        advanceTimeBy(9.seconds)

        assertEquals(listOf(15L, 15, 16, 18), askedAt.map { it / 1_000 })
        assertEquals(1, server.records.size)
    }

    @Test
    fun f013_at_most_50_go_at_once() = runTest {
        kept(120)
        opened()

        assertEquals(listOf(50, 50, 20), asked.map { it.records.size })
    }

    @Test
    fun f013_sc004_100_records_are_sent_within_a_minute() = runTest {
        kept(100)
        answer = { GONE }
        val sender = opened()
        advanceTimeBy(200.seconds)
        val from = currentTime
        answer = { request ->
            delay(5.seconds)
            server.answer(request)
        }

        while (store.records.first().isNotEmpty()) advanceTimeBy(1.seconds)

        assertTrue("took ${currentTime - from} ms", currentTime - from <= 60_000)
    }

    @Test
    fun f017_as3_7_after_a_rebuild_the_tablet_sends_its_next_record() = runTest {
        opened()
        kept(3)
        runCurrent()
        val rebuilt = RecordingServer()
        answer = { rebuilt.answer(it) }

        kept(1)
        runCurrent()

        assertEquals(listOf(4L), rebuilt.records.map { it.seq })
        assertTrue(store.records.first().isEmpty())
    }

    @Test
    fun f013_only_one_sender_works_at_a_time() = runTest {
        kept(2)
        answer = { request ->
            delay(2.seconds)
            server.answer(request)
        }
        val sender = opened()
        val job = backgroundScope.launch { assertTrue(sender.sendWaiting()) }
        advanceTimeBy(5.seconds)

        assertTrue(job.isCompleted)
        assertEquals("the job found nothing left to send", 1, asked.size)
    }

    @Test
    fun f013_a_record_the_attendant_waits_for_is_left_alone() = runTest {
        store.add(enrolment(), entry(1).madeBy(ana, tablet), RecordState.Asking)
        opened()
        assertTrue(asked.isEmpty())
    }

    @Test
    fun f013_a_server_that_does_not_know_the_tablet_loses_nothing() = runTest {
        kept(2)
        answer = { ApiResult.Refused(401, ErrorCode.NotEnrolled, "Not enrolled") }

        assertFalse(sender().sendWaiting())

        assertEquals(2, store.records.first().size)
    }

    @Test
    fun f013_an_answer_that_names_no_record_is_no_reason_to_ask_without_a_pause() = runTest {
        kept(1)
        answer = { ApiResult.Ok(RecordsAnswer(emptyList(), through = 0)) }
        opened()
        advanceTimeBy(2.seconds)

        assertEquals(2, asked.size)
    }

    private suspend fun enrolment() = store.enrolments().lastOrNull()
        ?: store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))

    private suspend fun kept(count: Int) = repeat(count) {
        tablet.elapsed += 1_000
        store.add(enrolment(), entry(it).madeBy(ana, tablet), RecordState.Waiting)
    }

    private fun entry(number: Int) = Entry.StockMoved(StockEntryType.WriteOff, listOf(StockEntryLine("soap", number + 1L)))

    private fun TestScope.clock() = MadeClock(store, tablet, backgroundScope)

    private fun TestScope.cache() = ShopCache(store, clock())

    private fun TestScope.sender() = Sender(store, clock(), cache()) { enrolment, request ->
        assertEquals("phone-token", enrolment.token)
        asked += request
        askedAt += currentTime
        answer(request)
    }

    /** A sender at work, as while the app is on screen. */
    private fun TestScope.opened(): Sender = sender().also {
        backgroundScope.launch { it.keepSending() }
        runCurrent()
    }

    private companion object {
        val GONE = ApiResult.Unreachable(IOException())
    }
}
