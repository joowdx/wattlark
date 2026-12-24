package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.MachineStatesAnswer
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.transformLatest

/** A machine as the server counts it. An idle machine and one it cannot read are both [NoCycleSeen]. */
enum class MachineState { Running, NoCycleSeen, NotKnown }

/**
 * The last answer, by machine id; null before the first one and after a failed read (AS8-8).
 * [offline] when there is no server to ask, so the screens say why (013 AS1-5).
 */
data class MachineStates(private val running: Map<String, Boolean>?, val offline: Boolean = false) {
    fun of(machineId: String): MachineState = when (running?.get(machineId)) {
        true -> MachineState.Running
        false -> MachineState.NoCycleSeen
        null -> MachineState.NotKnown
    }

    companion object {
        val NotKnown = MachineStates(null)
    }
}

fun AppContainer.machineStates(): Flow<MachineStates> = machineStates(serverIsAway) { call { machineStates() } }

/** Reads only while collected and the server is there, and again [READ_AGAIN] after each answer (SC-010). */
@OptIn(ExperimentalCoroutinesApi::class)
internal fun machineStates(away: Flow<Boolean>, read: suspend () -> ApiResult<MachineStatesAnswer>): Flow<MachineStates> =
    away.transformLatest { isAway ->
        emit(MachineStates(null, offline = isAway))
        while (!isAway) {
            val result = read()
            val answer = (result as? ApiResult.Ok)?.value
            emit(MachineStates(answer?.machines?.associate { it.id to it.running }, offline = result is ApiResult.Unreachable))
            delay(READ_AGAIN)
        }
    }

private val READ_AGAIN = 5.seconds
