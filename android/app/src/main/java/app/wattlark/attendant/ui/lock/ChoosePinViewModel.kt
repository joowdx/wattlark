package app.wattlark.attendant.ui.lock

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.lock.ChosenPin
import app.wattlark.attendant.lock.TriedPin
import app.wattlark.attendant.session.Gate
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

enum class PinStep { Current, Choose, Again }

data class ChoosePinState(
    val step: PinStep,
    val typed: Int = 0,
    val busy: Boolean = false,
    val problem: PinProblem? = null,
    /** Only a change can be left as it was; the first PIN must be chosen. */
    val canCancel: Boolean = false,
)

/** A new PIN for the attendant who is signed in, typed twice (013 AS7-1, AS7-5, AS7-10). */
class ChoosePinViewModel(private val container: AppContainer, private val attendantId: String) : ViewModel() {
    private val changes = container.session.active?.gate == Gate.ChangingPin

    private val _state = MutableStateFlow(at(if (changes) PinStep.Current else PinStep.Choose))
    val state: StateFlow<ChoosePinState> = _state.asStateFlow()

    private val typed = TypedPin()
    private var chosen: String? = null

    fun digit(digit: Int) {
        if (_state.value.busy) return
        val pin = typed.add(digit)
        _state.update { it.copy(typed = typed.count, problem = null) }
        when {
            pin == null -> Unit
            _state.value.step == PinStep.Current -> busily { tryCurrent(pin) }
            _state.value.step == PinStep.Choose -> {
                chosen = pin
                _state.value = at(PinStep.Again)
            }
            pin == chosen -> busily { keep(pin) }
            else -> _state.value = at(PinStep.Choose, PinProblem.NotTheSame)
        }
    }

    fun delete() {
        typed.delete()
        _state.update { it.copy(typed = typed.count) }
    }

    fun cancel() {
        if (changes) container.lock.open(attendantId)
    }

    private suspend fun tryCurrent(pin: String) {
        when (val tried = container.pins.tryPin(attendantId, pin)) {
            TriedPin.Right -> _state.value = at(PinStep.Choose)
            TriedPin.Wrong(left = 0), TriedPin.NoKey -> container.lock.now()
            is TriedPin.Wrong -> _state.value = at(PinStep.Current, PinProblem.Wrong(tried.left))
            TriedPin.Full -> _state.value = at(PinStep.Current, PinProblem.TabletFull)
        }
    }

    private suspend fun keep(pin: String) {
        when (container.pins.choose(attendantId, pin)) {
            // Without a key there is no PIN, and the lock asks for the password.
            ChosenPin.Kept, ChosenPin.NoKey -> container.lock.open(attendantId)
            ChosenPin.Full -> _state.value = at(PinStep.Choose, PinProblem.TabletFull)
        }
    }

    private fun busily(work: suspend () -> Unit) {
        _state.update { it.copy(busy = true) }
        viewModelScope.launch { work() }
    }

    private fun at(step: PinStep, problem: PinProblem? = null) = ChoosePinState(step, problem = problem, canCancel = changes)
}
