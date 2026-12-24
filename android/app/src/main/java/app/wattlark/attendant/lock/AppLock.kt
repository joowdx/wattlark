package app.wattlark.attendant.lock

import app.wattlark.attendant.records.TabletClock
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionHolder
import app.wattlark.attendant.session.SessionState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/**
 * Locks the app when nobody has touched it for the session's idle limit, on a clock that settings cannot
 * change (013 research R7). Only a touch is use: what the app reads and sends by itself is not.
 */
class AppLock(private val session: SessionHolder, private val clock: TabletClock, scope: CoroutineScope) {
    @Volatile private var lastTouchMs = clock.elapsedMs()

    init {
        scope.launch {
            session.state.map { it.unlocked()?.idleLimitMs }.distinctUntilChanged().collectLatest { limitMs ->
                while (limitMs != null && !whenDue()) delay(limitMs - idleMs())
            }
        }
    }

    fun now() = session.move(to = Gate.Locked)

    /** False when the touch came too late: it locks, and is not for the screen behind. */
    fun touched(): Boolean {
        val late = whenDue()
        lastTouchMs = clock.elapsedMs()
        return !late
    }

    /** Locks when the limit has passed, and says whether it did. */
    fun whenDue(): Boolean {
        val open = session.state.value.unlocked() ?: return false
        if (idleMs() < open.idleLimitMs) return false
        now()
        return true
    }

    private fun idleMs() = clock.elapsedMs() - lastTouchMs

    private fun SessionState.unlocked() = (this as? SessionState.Active)?.takeIf { it.gate != Gate.Locked }
}
