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
 * Locks the app when nobody has used it for the session's idle limit, on a clock that settings cannot
 * change (013 research R7). What the app reads and sends by itself is not use.
 */
class AppLock(private val session: SessionHolder, private val clock: TabletClock, scope: CoroutineScope) {
    @Volatile private var lastUseMs = clock.elapsedMs()

    init {
        scope.launch {
            session.state.map { it.unlocked()?.idleLimitMs }.distinctUntilChanged().collectLatest { limitMs ->
                while (limitMs != null && !whenDue()) delay(limitMs - idleMs())
            }
        }
    }

    fun now() = session.move(to = Gate.Locked)

    /** For the attendant [userId] only, when it is still their session. */
    fun open(userId: String) {
        used()
        session.open(userId)
    }

    /** Somebody is there. False when that comes too late: it locks, and is not for the screen behind. */
    fun used(): Boolean {
        val late = whenDue()
        lastUseMs = clock.elapsedMs()
        return !late
    }

    /** Locks when the limit has passed, and says whether it did. */
    fun whenDue(): Boolean {
        val open = session.state.value.unlocked() ?: return false
        if (idleMs() < open.idleLimitMs) return false
        now()
        return true
    }

    private fun idleMs() = clock.elapsedMs() - lastUseMs

    private fun SessionState.unlocked() = (this as? SessionState.Active)?.takeIf { it.gate != Gate.Locked }
}
