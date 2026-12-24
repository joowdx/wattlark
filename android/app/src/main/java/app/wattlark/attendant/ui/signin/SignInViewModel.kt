package app.wattlark.attendant.ui.signin

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.DEVICE_ENDED
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.SignInRequest
import app.wattlark.attendant.device.EnrolledPhone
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

    fun usernameChanged(text: String) = _state.update { it.copy(username = text, problem = null) }

    fun passwordChanged(text: String) = _state.update { it.copy(password = text, problem = null) }

    /** POST /sessions with the phone's token. `not_enrolled` sends the app back to enrolment. */
    fun signIn() {
        val now = _state.value
        if (now.busy) return
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val phoneToken = container.deviceStore.deviceToken()
                ?: return@launch container.forgetDevice(ErrorCode.NotEnrolled)
            val result = container.call { signIn(phoneToken, SignInRequest(now.username.trim(), now.password)) }
            if (result is ApiResult.Ok) {
                _state.update { SignInState(username = it.username) }
                container.session.start(result.value.sessionToken, result.value.user, result.value.signInId, result.value.idleLimitMs)
            } else {
                _state.update { it.copy(busy = false, problem = problemOf(result)) }
            }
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
