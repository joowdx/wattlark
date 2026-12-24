package app.wattlark.attendant.session

import app.wattlark.attendant.Screen
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.screenOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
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

    @Test
    fun as1_9_idle_returns_to_sign_in() = runTest {
        val session = SessionHolder(backgroundScope, testScheduler.timeSource)
        session.start("token", ana, "sign-in-1", idleLimitMs = 15.minutes.inWholeMilliseconds)

        advanceTimeBy(10.minutes)
        session.touch()
        advanceTimeBy(14.minutes)
        runCurrent()
        assertEquals(Screen.Home(ana), screenOf(server, session.state.value))

        advanceTimeBy(1.minutes + 1.seconds)
        runCurrent()
        assertEquals(SessionState.Ended(ErrorCode.Idle), session.state.value)
        assertEquals(Screen.SignIn(ErrorCode.Idle), screenOf(server, session.state.value))
    }
}
