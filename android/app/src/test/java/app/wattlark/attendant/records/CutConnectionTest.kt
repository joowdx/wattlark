package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordRequest
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.device.ServerAddress
import java.io.IOException
import kotlin.random.Random
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** SC-005: whatever the connection, the server and the app do, each record is on the server exactly once. */
class CutConnectionTest {
    @Test
    fun f013_sc005_every_record_is_on_the_server_once_however_the_connection_is_cut() {
        var cuts = 0
        var kills = 0
        for (seed in 1..RUNS) runTest {
            val day = Day(this, Random(seed))
            day.sell()
            day.checkAllArrived("run $seed")
            cuts += day.cuts
            kills += day.kills
        }
        assertTrue("$cuts cuts and $kills kills over $RUNS runs", cuts > RUNS * 5 && kills > RUNS)
    }

    /** One tablet's day; what goes wrong, and when, comes from [random]. */
    private class Day(private val test: TestScope, private val random: Random) {
        var cuts = 0
        var kills = 0
        private var bad = true
        private val disk = MemoryRecordStore.Disk()
        private val tablet = FakeTablet()
        private val server = RecordingServer { it.outcome() }
        private val told = mutableMapOf<Long, Recorded?>()

        suspend fun sell() {
            var app = App()
            app.store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
            for (number in 1L..ENTRIES) {
                tablet.elapsed += 1_000
                told[number] = null
                val recording = app.scope.launch { told[number] = app.recorder.record(ANA, entry(number)) }
                if (random.nextInt(12) == 0) {
                    delay(random.nextInt(4_000).milliseconds)
                    kills++
                    app.scope.cancel()
                    app = App()
                } else {
                    recording.join()
                    delay(random.nextInt(3_000).milliseconds)
                }
            }
            bad = false
            withTimeout(10.minutes) { app.store.records.first { it.isEmpty() } }
            app.scope.cancel()
        }

        fun checkAllArrived(run: String) {
            val arrived = server.records.groupingBy { it.number() }.eachCount()
            for ((number, answer) in told) {
                val times = arrived[number] ?: 0
                when (answer) {
                    is Recorded.Stored, Recorded.Kept -> assertEquals("$run: record $number, told $answer", 1, times)
                    is Recorded.Refused, Recorded.Full -> assertEquals("$run: record $number, told $answer", 0, times)
                    // The app was killed before it could tell; it may have been killed before it saved.
                    null -> assertTrue("$run: record $number arrived $times times", times <= 1)
                }
            }
            assertEquals("$run: numbered without gaps, received in order", (1L..server.records.size).toList(), server.records.map { it.seq })
        }

        /** The app from one start to the next. */
        private inner class App {
            val scope = CoroutineScope(test.backgroundScope.coroutineContext + Job())
            val store = MemoryRecordStore(disk)
            private val clock = MadeClock(store, tablet, scope)
            private val cache = ShopCache(store, clock)
            val recorder = Recorder(store, tablet, clock, cache, scope, { false }, ::connection)
            private val sender = Sender(store, clock, cache) { _, request -> connection(request) }

            init {
                scope.launch { sender.keepSending() }
            }
        }

        /** A request on its way arrives even when the app has given up on it or was killed. */
        private suspend fun connection(request: RecordsRequest): ApiResult<RecordsAnswer> {
            if (!bad) return server.answer(request)
            when (random.nextInt(8)) {
                0 -> return gone()
                1 -> {
                    arrivesAfter(random.nextInt(6_000), request)
                    delay(random.nextInt(200).milliseconds)
                    return gone()
                }
                2 -> {
                    val answer = arrivesAfter(random.nextInt(300), request, failsAt = random.nextInt(3)).await()
                    cuts++
                    return answer
                }
                3 -> return arrivesAfter(random.nextInt(6_000), request).await()
                else -> return arrivesAfter(random.nextInt(300), request).await()
            }
        }

        private fun gone(): ApiResult<RecordsAnswer> {
            cuts++
            return ApiResult.Unreachable(IOException())
        }

        private fun arrivesAfter(ms: Int, request: RecordsRequest, failsAt: Int = Int.MAX_VALUE) = test.backgroundScope.async {
            delay(ms.milliseconds)
            server.answer(request, failsAt)
        }
    }

    private companion object {
        const val RUNS = 50
        const val ENTRIES = 30L
        val ANA = Seller("sign-in-1", Ref("u1", "Ana"))

        fun entry(number: Long) = Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", number)))

        fun RecordRequest.number() = data["lines"]!!.jsonArray.single().jsonObject["quantity"]!!.jsonPrimitive.long

        fun RecordRequest.outcome() = when {
            number() % 7 == 0L -> RecordOutcome.Refused
            number() % 5 == 0L -> RecordOutcome.Held
            else -> RecordOutcome.Stored
        }
    }
}
