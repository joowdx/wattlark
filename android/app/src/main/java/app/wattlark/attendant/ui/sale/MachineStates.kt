package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.MachineStatesAnswer
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlin.time.Duration.Companion.seconds

/** A machine as the server counts it. An idle machine and one it cannot read are both [NoCycleSeen]. */
enum class MachineState { Running, NoCycleSeen, NotKnown }

/** The last answer, by machine id; null before the first one and after a failed read (AS8-8). */
data class MachineStates(private val running: Map<String, Boolean>?) {
    fun of(machineId: String): MachineState = when (running?.get(machineId)) {
        true -> MachineState.Running
        false -> MachineState.NoCycleSeen
        null -> MachineState.NotKnown
    }

    companion object {
        val NotKnown = MachineStates(null)
    }
}

fun AppContainer.machineStates(): Flow<MachineStates> = machineStates { call { machineStates() } }

/** Reads only while collected, and again [READ_AGAIN] after each answer (SC-010). */
internal fun machineStates(read: suspend () -> ApiResult<MachineStatesAnswer>): Flow<MachineStates> = flow {
    emit(MachineStates.NotKnown)
    while (true) {
        val answer = (read() as? ApiResult.Ok)?.value
        emit(MachineStates(answer?.machines?.associate { it.id to it.running }))
        delay(READ_AGAIN)
    }
}

private val READ_AGAIN = 5.seconds
