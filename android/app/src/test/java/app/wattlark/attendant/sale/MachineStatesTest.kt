package app.wattlark.attendant.sale

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.MachineRunning
import app.wattlark.attendant.api.MachineStatesAnswer
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.ui.sale.MachineState
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.machineStates
import java.io.IOException
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

@OptIn(ExperimentalCoroutinesApi::class)
class MachineStatesTest {
    @get:Rule
    val folder = TemporaryFolder()

    private var running = false
    private var reachable = true
    private var reads = 0
    private val seen = mutableListOf<Pair<Long, MachineState>>()

    @Test
    fun sc010_a_change_on_the_server_is_seen_within_6_s() = runTest {
        val watching = watch()
        advanceTimeBy(7_000)
        val changedAt = currentTime
        running = true
        advanceTimeBy(6_000)

        assertEquals(MachineState.Running, seen.last().second)
        assertTrue(seen.last().first - changedAt <= 6_000)
        watching.cancel()
    }

    @Test
    fun as8_8_the_first_value_and_every_failed_read_are_not_known() = runTest {
        val watching = watch()
        advanceTimeBy(1_000)
        assertEquals(listOf(MachineState.NotKnown, MachineState.NoCycleSeen), seen.map { it.second })

        reachable = false
        advanceTimeBy(6_000)
        assertEquals(MachineState.NotKnown, seen.last().second)

        reachable = true
        advanceTimeBy(6_000)
        assertEquals(MachineState.NoCycleSeen, seen.last().second)
        watching.cancel()
    }

    @Test
    fun f013_as1_5_without_the_server_no_machine_runs_and_the_reason_is_known() = runTest {
        running = true
        var last = MachineStates.NotKnown
        val away = MutableStateFlow(false)
        val watching = launch { machineStates(away, ::read).collect { last = it } }
        advanceTimeBy(1_000)
        assertEquals(MachineState.Running to false, last.of("w1") to last.offline)

        away.value = true
        runCurrent()
        assertEquals(MachineState.NotKnown to true, last.of("w1") to last.offline)
        val before = reads
        advanceTimeBy(60_000)
        assertEquals("nobody is asked", before, reads)

        away.value = false
        advanceTimeBy(1_000)
        assertEquals(MachineState.Running to false, last.of("w1") to last.offline)
        watching.cancel()
    }

    @Test
    fun as8_8_a_machine_the_answer_leaves_out_is_not_known() {
        val states = MachineStates(mapOf("w1" to true))
        assertEquals(MachineState.Running, states.of("w1"))
        assertEquals(MachineState.NotKnown, states.of("w2"))
    }

    @Test
    fun as8_10_nothing_is_read_while_nobody_collects() = runTest {
        val states = machineStates(flowOf(false), ::read)
        advanceTimeBy(60_000)
        assertEquals(0, reads)

        val watching = launch { states.collect {} }
        advanceTimeBy(7_000)
        watching.cancel()
        val before = reads
        assertTrue(before > 0)
        advanceTimeBy(60_000)
        assertEquals(before, reads)
    }

    @Test
    fun as8_10_a_401_ends_the_session() = runTest(timeout = 20.seconds) {
        TestShop(folder.root).use { shop ->
            shop.server.enqueue(apiResponse(200, """{"machines":[{"id":"w1","running":true}]}"""))
            shop.server.enqueue(apiResponse(401, """{"message":"Signed out","code":"idle"}"""))

            val states = shop.container.machineStates().take(3).toList().map { it.of("w1") }

            assertEquals(listOf(MachineState.NotKnown, MachineState.Running, MachineState.NotKnown), states)
            assertEquals(SessionState.Ended(ErrorCode.Idle), shop.container.session.state.value)
            assertTrue(shop.server.takeRequest().url.encodedPath.endsWith("/api/attendant/v1/machine-states"))
        }
    }

    private fun TestScope.watch() = launch { machineStates(flowOf(false), ::read).collect { seen += currentTime to it.of("w1") } }

    /** The shop's Wi-Fi answers in half a second. */
    private suspend fun read(): ApiResult<MachineStatesAnswer> {
        reads++
        delay(500)
        return if (reachable) ApiResult.Ok(MachineStatesAnswer(listOf(MachineRunning("w1", running)))) else ApiResult.Unreachable(IOException())
    }
}
