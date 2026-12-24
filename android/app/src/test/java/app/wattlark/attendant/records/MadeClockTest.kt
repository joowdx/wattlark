package app.wattlark.attendant.records

import app.wattlark.attendant.enrolled
import app.wattlark.attendant.newRecord
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** Research R10: the time of a record comes from the server's clock and the tablet's running clock. */
@OptIn(ExperimentalCoroutinesApi::class)
class MadeClockTest {
    private val disk = MemoryRecordStore.Disk()
    private var store = MemoryRecordStore(disk)
    private val tablet = FakeTablet(boot = 4)

    @Test
    fun f013_as5_4_times_do_not_follow_the_date_setting() = runTest {
        val clock = clock()
        clock.heard(NOON)
        tablet.elapsed += 2 * MINUTE

        record("a1")

        assertEquals(listOf(MadeTime(NOON + 2 * MINUTE, certain = true)), times(clock))
        assertEquals(MadeTime(NOON + 2 * MINUTE, certain = true), clock.now())
    }

    @Test
    fun f013_as5_4_the_same_time_is_given_after_the_app_was_stopped() = runTest {
        clock().heard(NOON)
        tablet.elapsed += 2 * MINUTE
        record("a1")
        store = MemoryRecordStore(disk)

        assertEquals(listOf(MadeTime(NOON + 2 * MINUTE, certain = true)), times(clock()))
    }

    @Test
    fun f013_as5_5_a_restart_followed_by_contact_gives_exact_times() = runTest {
        clock().heard(NOON)
        tablet.elapsed += MINUTE
        record("before")
        tablet.restart()
        val clock = clock()
        tablet.elapsed = 3 * MINUTE
        record("after")
        assertEquals(false, times(clock).last().certain)

        tablet.elapsed = 10 * MINUTE
        clock.heard(NOON + 60 * MINUTE)

        assertEquals(
            listOf(MadeTime(NOON + MINUTE, true), MadeTime(NOON + 53 * MINUTE, true)),
            times(clock),
        )
    }

    @Test
    fun f013_as5_5_a_start_that_never_met_the_server_gives_a_marked_time() = runTest {
        clock().heard(NOON)
        tablet.elapsed += 90 * MINUTE
        record("before")
        tablet.restart()
        tablet.elapsed = 5 * MINUTE
        record("unmet 1")
        tablet.elapsed = 6 * MINUTE
        record("unmet 2")
        tablet.restart()
        tablet.elapsed = MINUTE
        val clock = clock()
        clock.heard(NOON + 300 * MINUTE)
        record("after")

        assertEquals(
            listOf(
                MadeTime(NOON + 90 * MINUTE, true),
                MadeTime(NOON + 95 * MINUTE, false),
                MadeTime(NOON + 96 * MINUTE, false),
                MadeTime(NOON + 300 * MINUTE, true),
            ),
            times(clock),
        )
    }

    @Test
    fun f013_as5_5_no_time_is_earlier_than_the_record_before() = runTest {
        val clock = clock()
        clock.heard(NOON)
        tablet.elapsed += 10 * MINUTE
        record("a1")
        tablet.elapsed += 1
        clock.heard(NOON + 9 * MINUTE)
        tablet.restart()
        val restarted = clock()
        restarted.heard(NOON + 8 * MINUTE)
        record("a2")

        val (first, second) = times(restarted)
        assertEquals(first.ms, second.ms)
    }

    @Test
    fun f013_as5_4_the_clock_is_not_written_at_every_answer() = runTest {
        val clock = clock()
        repeat(100) {
            clock.heard(NOON + it * 300)
            tablet.elapsed += 300
        }

        assertEquals(1, disk.clockWrites)
        tablet.elapsed += MINUTE
        clock.heard(NOON + 30_000 + MINUTE)
        assertEquals(2, disk.clockWrites)
    }

    private fun clock() = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))

    private suspend fun times(clock: MadeClock) = clock.timesOf(store.records.first())

    private suspend fun record(key: String) {
        val here = store.enrolments().firstOrNull() ?: store.enrolled("p1")
        store.add(here, newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed), RecordState.Waiting)
    }

    private companion object {
        const val NOON = 1_798_084_800_000
        const val MINUTE = 60_000L
    }
}
