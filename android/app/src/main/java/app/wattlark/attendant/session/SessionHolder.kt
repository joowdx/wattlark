package app.wattlark.attendant.session

import app.wattlark.attendant.api.ErrorCode
import java.io.IOException
import java.security.GeneralSecurityException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** Where the session outlives the app. */
interface SessionStore {
    suspend fun session(): SessionState.Active?

    suspend fun keepSession(session: SessionState.Active?)
}

/** The attendant's session, kept across restarts, after which it is always locked (013 research R7). */
class SessionHolder(private val store: SessionStore, scope: CoroutineScope) {
    private val _state = MutableStateFlow<SessionState>(SessionState.Unread)
    val state: StateFlow<SessionState> = _state.asStateFlow()

    val active: SessionState.Active? get() = _state.value as? SessionState.Active

    val token: String? get() = active?.token

    init {
        scope.launch {
            val kept = store.session()?.copy(gate = Gate.Locked) ?: SessionState.Ended(reason = null)
            _state.compareAndSet(SessionState.Unread, kept)
            state.map { (it as? SessionState.Active)?.copy(gate = Gate.Open) }.distinctUntilChanged().collect(::keep)
        }
    }

    @Synchronized
    fun start(session: SessionState.Active) {
        _state.value = session
    }

    fun move(to: Gate) = change { it.copy(gate = to) }

    /** For [userId] only: someone else may have signed in since they typed their PIN. */
    fun open(userId: String) = change { if (it.user.id == userId) it.copy(gate = Gate.Open) else it }

    /** The server ended [of] for another sign-in on this tablet; [resume] brings the next token. */
    fun loseToken(of: SessionState.Active) = change { if (it.isSameAs(of)) it.copy(token = null) else it }

    /** The server's token for a session that has none, unless that one is over. */
    fun resume(signInId: String, token: String) = change {
        if (it.token == null && it.signInId == signInId) it.copy(token = token) else it
    }

    @Synchronized
    fun end(reason: ErrorCode) {
        _state.value = SessionState.Ended(reason)
    }

    /** Ends [of], unless another session has taken its place since. */
    @Synchronized
    fun end(reason: ErrorCode, of: SessionState.Active) {
        if (active?.isSameAs(of) == true) end(reason)
    }

    @Synchronized
    private fun change(change: (SessionState.Active) -> SessionState.Active) {
        active?.let { _state.value = change(it) }
    }

    private fun SessionState.Active.isSameAs(other: SessionState.Active) = signInId == other.signInId && token == other.token

    private suspend fun keep(session: SessionState.Active?) {
        try {
            store.keepSession(session)
        } catch (_: IOException) {
            // No room: it lasts until the app closes, and then the password is asked for.
        } catch (_: GeneralSecurityException) {
            // No Keystore: the same.
        }
    }
}
