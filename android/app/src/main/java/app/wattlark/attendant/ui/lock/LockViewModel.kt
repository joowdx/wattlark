package app.wattlark.attendant.ui.lock

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.lock.TriedPin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class LockState(val typed: Int = 0, val busy: Boolean = false, val problem: PinProblem? = null) {
    val takesPin: Boolean get() = problem != PinProblem.NoPin && problem != PinProblem.Wrong(left = 0)
}

/** Opens the app again for the attendant who is signed in (013 AS7-3, AS7-4). */
class LockViewModel(private val container: AppContainer, private val attendantId: String) : ViewModel() {
    private val _state = MutableStateFlow(LockState())
    val state: StateFlow<LockState> = _state.asStateFlow()

    private val typed = TypedPin()

    init {
        viewModelScope.launch {
            when (container.pins.triesLeft(attendantId)) {
                null -> _state.update { it.copy(problem = PinProblem.NoPin) }
                0 -> _state.update { it.copy(problem = PinProblem.Wrong(left = 0)) }
            }
        }
    }

    fun digit(digit: Int) {
        if (_state.value.busy || !_state.value.takesPin) return
        val pin = typed.add(digit)
        _state.value = LockState(typed.count, busy = pin != null)
        if (pin != null) viewModelScope.launch { tryPin(pin) }
    }

    fun delete() {
        typed.delete()
        _state.update { it.copy(typed = typed.count) }
    }

    private suspend fun tryPin(pin: String) {
        when (val tried = container.pins.tryPin(attendantId, pin)) {
            TriedPin.Right -> {
                _state.value = LockState()
                container.lock.open(attendantId)
            }
            is TriedPin.Wrong -> _state.value = LockState(problem = PinProblem.Wrong(tried.left))
            TriedPin.NoKey -> _state.value = LockState(problem = PinProblem.NoPin)
            TriedPin.Full -> _state.value = LockState(problem = PinProblem.TabletFull)
        }
    }
}
