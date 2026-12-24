package app.wattlark.attendant.session

import app.wattlark.attendant.Screen
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.lock.AppLock
import app.wattlark.attendant.records.TabletClock
import app.wattlark.attendant.screenOf
import app.wattlark.attendant.sessionOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds

@OptIn(ExperimentalCoroutinesApi::class)
class SessionHolderTest {
    private val server = ServerAddress(HOST, 8721, "pin")
    private val ana = Ref("u1", "Ana")
    private val anas = sessionOf(ana, "token", "sign-in-1")
    private val store = MemorySessionStore()

    /** 013 made this a lock: an idle attendant stays signed in. */
    @Test
    fun as1_9_idle_locks_the_app_and_signs_nobody_out() = runTest {
        val session = holder()
        val lock = AppLock(session, clock = ticking(), scope = backgroundScope)
        session.start(anas.copy(idleLimitMs = 15.minutes.inWholeMilliseconds))

        advanceTimeBy(10.minutes)
        lock.touched()
        advanceTimeBy(14.minutes)
        runCurrent()
        assertEquals(Screen.Home(ana), screenOf(server, session.state.value))

        advanceTimeBy(1.minutes + 1.seconds)
        runCurrent()
        assertEquals("token", session.token)
        assertEquals(Screen.Locked(ana), screenOf(server, session.state.value))
    }

    @Test
    fun f013_nothing_is_shown_until_what_the_tablet_kept_is_read() = runTest {
        store.kept = anas
        val session = SessionHolder(store, backgroundScope)
        assertEquals(Screen.Loading, screenOf(server, session.state.value))
        assertEquals(Screen.Loading, screenOf(server = null, session.state.value))

        runCurrent()

        assertEquals(Screen.Locked(ana), screenOf(server, session.state.value))
    }

    @Test
    fun f013_a_session_is_kept_until_it_ends() = runTest {
        val session = holder()
        session.start(anas)
        runCurrent()
        assertEquals(anas, store.kept)

        session.end(ErrorCode.SignedOut)
        runCurrent()
        assertEquals(null, store.kept)
    }

    @Test
    fun f013_an_answer_for_an_earlier_session_does_not_end_this_one() = runTest {
        val session = holder()
        session.start(anas)
        val bens = sessionOf(Ref("u2", "Ben"), "ben-token", "sign-in-2")
        session.start(bens)

        session.end(ErrorCode.Disabled, of = anas)
        assertEquals(bens, session.state.value)

        session.end(ErrorCode.Disabled, of = bens)
        assertEquals(SessionState.Ended(ErrorCode.Disabled), session.state.value)
    }

    private fun TestScope.holder() = SessionHolder(store, backgroundScope).also { runCurrent() }

    private fun TestScope.ticking() = object : TabletClock {
        override val boot = 1
        override fun elapsedMs() = testScheduler.currentTime
    }
}
