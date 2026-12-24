package app.wattlark.attendant.ui.signin

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.DEVICE_ENDED
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.SignInRequest
import app.wattlark.attendant.device.EnrolledPhone
import app.wattlark.attendant.lock.Tried
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

sealed interface SignInProblem {
    data object OwnerAccount : SignInProblem
    data object WrongShop : SignInProblem
    data class Throttled(val retryAfterSeconds: Long?) : SignInProblem

    /** Wrong username or password, or another refusal: the server's own words. */
    data class Refused(val message: String?) : SignInProblem

    /** The tablet's own answer, without the server. */
    data object WrongPassword : SignInProblem
    data object FirstNeedsServer : SignInProblem

    /** Seconds [left] of a wait of [of] after too many wrong passwords. */
    data class Wait(val left: Long, val of: Long) : SignInProblem
    data object TabletFull : SignInProblem
    data object Untrusted : SignInProblem
    data object Unreachable : SignInProblem
    data object Outdated : SignInProblem
}

data class SignInState(
    val username: String = "",
    val password: String = "",
    val busy: Boolean = false,
    val problem: SignInProblem? = null,
)

class SignInViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(SignInState())
    val state: StateFlow<SignInState> = _state.asStateFlow()

    val phone: StateFlow<EnrolledPhone?> =
        container.deviceStore.phone.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), null)

    val stillKept: StateFlow<Int> =
        container.stillKept.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), 0)

    private var countdown: Job? = null

    fun usernameChanged(text: String) = changed { it.copy(username = text, problem = null) }

    fun passwordChanged(text: String) = changed { it.copy(password = text, problem = null) }

    private fun changed(change: (SignInState) -> SignInState) {
        countdown?.cancel()
        _state.update(change)
    }

    /**
     * POST /sessions with the phone's token, or without the server for an attendant whom this tablet
     * knows. `not_enrolled` sends the app back to enrolment.
     */
    fun signIn() {
        val now = _state.value
        if (now.busy) return
        changed { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val phoneToken = container.deviceStore.deviceToken()
                ?: return@launch container.forgetDevice(ErrorCode.NotEnrolled)
            val username = now.username.trim()
            if (container.isAway() && container.offlineSignIn.knows(username)) return@launch signInOffline(username, now.password)
            val result = container.call { signIn(phoneToken, SignInRequest(username, now.password)) }
            when {
                result is ApiResult.Ok -> {
                    _state.update { SignInState(username = it.username) }
                    val signIn = result.value
                    container.rememberSignIn(username, now.password, signIn)
                    container.session.start(signIn.sessionToken, signIn.user, signIn.signInId, signIn.idleLimitMs)
                }
                result is ApiResult.Unreachable || result is ApiResult.Refused && result.status >= 500 ->
                    signInOffline(username, now.password)
                else -> _state.update { it.copy(busy = false, problem = problemOf(result)) }
            }
        }
    }

    private suspend fun signInOffline(username: String, password: String) {
        when (val tried = container.offlineSignIn.tryPassword(username, password)) {
            is Tried.Right -> {
                _state.update { SignInState(username = it.username) }
                container.session.startOffline(tried.user, tried.signInId, tried.signInKey)
            }
            is Tried.Wait -> countDown((tried.leftMs + 999) / 1_000)
            Tried.Wrong -> _state.update { it.copy(busy = false, problem = SignInProblem.WrongPassword) }
            Tried.Unknown -> _state.update { it.copy(busy = false, problem = SignInProblem.FirstNeedsServer) }
            Tried.Full -> _state.update { it.copy(busy = false, problem = SignInProblem.TabletFull) }
        }
    }

    private fun countDown(seconds: Long) {
        countdown = viewModelScope.launch {
            for (left in seconds downTo 1) {
                _state.update { it.copy(busy = false, problem = SignInProblem.Wait(left, seconds)) }
                delay(1.seconds)
            }
            _state.update { it.copy(problem = null) }
        }
    }

    private fun problemOf(result: ApiResult<*>): SignInProblem? = when (result) {
        is ApiResult.Ok -> null
        is ApiResult.Refused -> when (result.code) {
            ErrorCode.OwnerAccount -> SignInProblem.OwnerAccount
            ErrorCode.WrongShop -> SignInProblem.WrongShop
            ErrorCode.Throttled -> SignInProblem.Throttled(result.retryAfterSeconds)
            ErrorCode.AppOutdated -> SignInProblem.Outdated
            in DEVICE_ENDED -> null
            else -> SignInProblem.Refused(result.errors.values.flatten().firstOrNull() ?: result.message)
        }
        ApiResult.AppOutdated, is ApiResult.UnsupportedApi -> SignInProblem.Outdated
        is ApiResult.Unreachable -> SignInProblem.Unreachable
        is ApiResult.Untrusted -> SignInProblem.Untrusted
    }
}
