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
import app.wattlark.attendant.records.KeptIcon
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.map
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
    /** The locked attendant whose unfinished sale goes when this sign-in goes on. */
    val clearsSaleOf: String? = null,
)

/** Where this tablet stands, and the shop's icon, if it has one. */
class SignInPlace(val phone: EnrolledPhone, val icon: KeptIcon?)

/** [attendant] is the username of the one whose password opens the lock; without it anyone may sign in. */
class SignInViewModel(private val container: AppContainer, private val attendant: String? = null) : ViewModel() {
    private val _state = MutableStateFlow(SignInState(username = attendant.orEmpty()))
    val state: StateFlow<SignInState> = _state.asStateFlow()

    /** The name and the icon come at once, so that nothing moves when the picture is read. */
    val place: StateFlow<SignInPlace?> =
        combine(container.deviceStore.phone, container.shopIcons.icon) { phone, icon -> phone?.let { SignInPlace(it, icon) } }
            .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), null)

    val stillKept: StateFlow<Int> =
        container.stillKept.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), 0)

    val version: String = container.update.version.name

    val updateReady: StateFlow<Boolean> =
        container.update.ready.map { it != null }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), false)

    private var countdown: Job? = null

    /** Accepted, and waiting for [clearSale] or [keepSale]. */
    private var accepted: SessionState.Active? = null

    fun startAgain() = changed { SignInState(username = attendant.orEmpty()) }

    fun openUpdate() = container.update.open()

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
            val result = container.signIn(phoneToken, SignInRequest(username, now.password))
            when {
                result is ApiResult.Ok -> {
                    val signIn = result.value
                    container.rememberSignIn(username, now.password, signIn)
                    accept(SessionState.Active(signIn.sessionToken, signIn.user, signIn.signInId, signIn.signInKey, username, signIn.idleLimitMs))
                }
                result is ApiResult.Unreachable || result is ApiResult.Refused && result.status >= 500 ->
                    signInOffline(username, now.password)
                else -> _state.update { it.copy(busy = false, problem = problemOf(result)) }
            }
        }
    }

    private suspend fun signInOffline(username: String, password: String) {
        when (val tried = container.offlineSignIn.tryPassword(username, password)) {
            is Tried.Right -> accept(SessionState.Active(token = null, tried.user, tried.signInId, tried.signInKey, username))
            is Tried.Wait -> countDown((tried.leftMs + 999) / 1_000)
            Tried.Wrong -> _state.update { it.copy(busy = false, problem = SignInProblem.WrongPassword) }
            Tried.Unknown -> _state.update { it.copy(busy = false, problem = SignInProblem.FirstNeedsServer) }
            Tried.Full -> _state.update { it.copy(busy = false, problem = SignInProblem.TabletFull) }
        }
    }

    private suspend fun accept(next: SessionState.Active) {
        val locked = container.session.active
        val clearsSale = locked != null && locked.user.id != next.user.id && container.hasUnfinished
        accepted = next.takeIf { clearsSale }
        _state.update { SignInState(username = it.username, clearsSaleOf = locked?.user?.name.takeIf { clearsSale }) }
        if (!clearsSale) start(next)
    }

    fun clearSale() {
        val next = accepted ?: return
        accepted = null
        _state.update { it.copy(clearsSaleOf = null, busy = true) }
        viewModelScope.launch { start(next) }
    }

    /** The one who is locked stays signed in, also on the server. */
    fun keepSale() {
        val refused = accepted ?: return
        accepted = null
        _state.update { it.copy(clearsSaleOf = null) }
        viewModelScope.launch { refused.token?.let { container.serverSession.endLater(it) } }
    }

    /** The password was typed because the PIN did not do, or there is none here: then a new one is chosen. */
    private suspend fun start(next: SessionState.Active) {
        val unlocks = container.session.active?.user?.id == next.user.id
        val hasPin = (container.pins.triesLeft(next.user.id) ?: 0) > 0
        container.lock.used()
        container.serverSession.start(next.copy(gate = if (hasPin && !unlocks) Gate.Open else Gate.ChoosingPin))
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
