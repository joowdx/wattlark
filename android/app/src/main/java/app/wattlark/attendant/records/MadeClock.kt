package app.wattlark.attendant.records

import android.content.Context
import android.os.SystemClock
import android.provider.Settings
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlin.math.abs

/** The clock that runs since the tablet was started; no setting moves it. */
interface TabletClock {
    /** Which start of the tablet this is. */
    val boot: Int

    fun elapsedMs(): Long
}

class SystemTabletClock(context: Context) : TabletClock {
    override val boot = Settings.Global.getInt(context.contentResolver, Settings.Global.BOOT_COUNT, 0)

    override fun elapsedMs() = SystemClock.elapsedRealtime()
}

/** A time on the server's clock; not [certain] when the tablet restarted and has not met the server since. */
data class MadeTime(val ms: Long, val certain: Boolean)

/**
 * Works out when a record was made (research R10). It keeps the server's time against the tablet's
 * running clock, one pair for each start of the tablet, so a later contact also corrects earlier records.
 */
class MadeClock(
    private val store: RecordStore,
    private val tablet: TabletClock,
    private val scope: CoroutineScope,
) {
    @Volatile private var latest: BootClock? = null
    private var written: BootClock? = null

    /** Every answer of the server brings its time. */
    fun heard(serverMs: Long) {
        val pair = BootClock(tablet.boot, serverMs, tablet.elapsedMs())
        latest = pair
        val write = synchronized(this) { isDue(pair).also { if (it) written = pair } }
        if (!write) return
        scope.launch {
            try {
                store.keepClock(pair)
            } catch (_: NotSaved) {
                // Known in memory all the same, and tried again within the minute.
            }
        }
    }

    suspend fun now(): MadeTime = at(tablet.elapsedMs())

    /** The time at [elapsedMs] of the running clock, since the start [boot] of the tablet. */
    suspend fun at(elapsedMs: Long, boot: Int = tablet.boot): MadeTime = timeAt(boot, elapsedMs, clocks(), floorMs = 0)

    /** The times of [records], which are in the order made. */
    suspend fun timesOf(records: List<KeptRecord>): List<MadeTime> {
        val clocks = clocks()
        var boot: Int? = null
        var beforeBoot = 0L
        var before = 0L
        return records.map { (_, _, _, made) ->
            if (made.boot != boot) {
                boot = made.boot
                beforeBoot = before
            }
            val time = timeAt(made.boot, made.elapsedMs, clocks, beforeBoot)
            time.copy(ms = maxOf(time.ms, before)).also { before = it.ms }
        }
    }

    private fun timeAt(boot: Int, elapsedMs: Long, clocks: Map<Int, BootClock>, floorMs: Long): MadeTime {
        clocks[boot]?.let { return MadeTime(it.serverMs + elapsedMs - it.elapsedMs, certain = true) }
        val lastKnown = clocks.values.filter { it.boot < boot }.maxByOrNull { it.boot }?.serverMs ?: 0
        return MadeTime(maxOf(lastKnown, floorMs) + elapsedMs, certain = false)
    }

    private suspend fun clocks(): Map<Int, BootClock> =
        (store.clocks() + listOfNotNull(latest)).associateBy { it.boot }

    /** At the first answer, when the server's clock was moved, and once a minute. */
    private fun isDue(pair: BootClock): Boolean {
        val last = written ?: return true
        val moved = abs((pair.serverMs - pair.elapsedMs) - (last.serverMs - last.elapsedMs))
        return moved > MOVED_MS || pair.elapsedMs - last.elapsedMs >= REFRESH_MS
    }

    private companion object {
        const val MOVED_MS = 1_000
        const val REFRESH_MS = 60_000
    }
}
