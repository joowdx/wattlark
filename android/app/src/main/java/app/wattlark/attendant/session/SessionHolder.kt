package app.wattlark.attendant.session

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import kotlin.time.TimeSource
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

sealed interface SessionState {
    /**
     * [signInId] is the sign-in under which the tablet keeps this attendant's records. After a sign-in
     * without the server there is no [token] until [signInKey] is exchanged for one.
     */
    data class Active(val token: String?, val user: Ref, val signInId: String, val signInKey: String? = null) : SessionState

    /** No session; [reason] is why the last one ended (null before the first sign-in). */
    data class Ended(val reason: ErrorCode?) : SessionState
}

/**
 * The attendant's session token, in memory only. It ends on any 401 from the server, keeping the
 * server's reason, and after the server's idle limit without touch input (research R12).
 */
class SessionHolder(
    private val scope: CoroutineScope,
    private val timeSource: TimeSource = TimeSource.Monotonic,
) {
    private val _state = MutableStateFlow<SessionState>(SessionState.Ended(reason = null))
    val state: StateFlow<SessionState> = _state.asStateFlow()

    val active: SessionState.Active? get() = _state.value as? SessionState.Active

    val token: String? get() = active?.token

    @Volatile private var lastTouch = timeSource.markNow()
    private var idleLimit: Duration = DEFAULT_IDLE_LIMIT
    private var idleWatch: Job? = null

    fun start(token: String, user: Ref, signInId: String, idleLimitMs: Long) =
        start(SessionState.Active(token, user, signInId), idleLimitMs)

    /** A sign-in that the tablet checked by itself. */
    fun startOffline(user: Ref, signInId: String, signInKey: String) =
        start(SessionState.Active(token = null, user, signInId, signInKey), idleLimitMs = 0)

    /** The server's token for a session that began without it, unless that one is over. */
    @Synchronized
    fun resume(signInId: String, token: String) {
        active?.takeIf { it.token == null && it.signInId == signInId }?.let {
            _state.value = it.copy(token = token, signInKey = null)
        }
    }

    @Synchronized
    private fun start(session: SessionState.Active, idleLimitMs: Long) {
        idleLimit = idleLimitMs.takeIf { it > 0 }?.milliseconds ?: DEFAULT_IDLE_LIMIT
        lastTouch = timeSource.markNow()
        _state.value = session
        idleWatch?.cancel()
        idleWatch = scope.launch {
            while (true) {
                val left = idleLimit - lastTouch.elapsedNow()
                if (left <= Duration.ZERO) break
                delay(left)
            }
            synchronized(this@SessionHolder) {
                if (idleWatch === coroutineContext[Job]) end(ErrorCode.Idle)
            }
        }
    }

    /** Any touch on the screen restarts the idle clock. */
    fun touch() {
        lastTouch = timeSource.markNow()
    }

    @Synchronized
    fun end(reason: ErrorCode) {
        idleWatch?.cancel()
        idleWatch = null
        _state.value = SessionState.Ended(reason)
    }

    /** Ends the session on any 401, with the server's reason. A refused sign-in ends none. */
    @Synchronized
    fun observe(result: ApiResult<*>) {
        if (active != null && result is ApiResult.Refused && result.status == 401) end(result.code)
    }

    private companion object {
        val DEFAULT_IDLE_LIMIT = 15.minutes
    }
}
