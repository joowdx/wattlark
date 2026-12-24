package app.wattlark.attendant.session

import app.wattlark.attendant.DEVICE_ENDED
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ResumeRequest
import app.wattlark.attendant.api.Standing
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.api.apiCallNoContent
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.lock.OfflineSignIn
import app.wattlark.attendant.lock.PinStore
import java.io.IOException
import java.security.GeneralSecurityException
import kotlinx.coroutines.sync.Mutex

/** Keeps the session here in step with the one on the server (013 US7, FR-028). */
class ServerSession(
    private val session: SessionHolder,
    private val store: DeviceStore,
    private val offlineSignIn: OfflineSignIn,
    private val pins: PinStore,
    private val forgetDevice: suspend (ErrorCode) -> Unit,
) {
    private val resuming = Mutex()

    /** [next] takes the place of the session before it, here at once and on the server when it is there. */
    suspend fun start(next: SessionState.Active) {
        val before = session.active?.token
        session.start(next)
        if (next.token == null && before != null) endLater(before)
    }

    /** Any 401 is about [asked], the session it was asked with; a refused sign-in is about none. */
    suspend fun observe(result: ApiResult<*>, asked: SessionState.Active?) {
        if (result !is ApiResult.Refused || result.status != 401) return
        when {
            result.code in DEVICE_ENDED -> forgetDevice(result.code)
            asked == null -> Unit
            result.code == ErrorCode.Replaced -> session.loseToken(of = asked)
            else -> end(asked, result.code)
        }
    }

    /** The server's news of the tablet and of [asked]. A closed shift stays on screen until it is read. */
    suspend fun follow(standing: Standing, asked: SessionState.Active?, api: AttendantApi, phoneToken: String) {
        if (standing.revoked) return forgetDevice(ErrorCode.Revoked)
        if (asked != null) {
            val news = listOf(standing.signIn, standing.session).map(ErrorCode::of)
            news.find { it in SIGN_IN_ENDED }?.let { return end(asked, it) }
            if (ErrorCode.of(standing.session) == ErrorCode.Replaced) session.loseToken(of = asked)
        }
        resume(api, phoneToken)
    }

    /** Exchanges the sign-in's key for a session where there is none; tried again at the next contact. */
    private suspend fun resume(api: AttendantApi, phoneToken: String) {
        val waiting = session.active?.takeIf { it.token == null } ?: return
        if (!resuming.tryLock()) return
        try {
            val result = apiCall { api.resumeSession(phoneToken, ResumeRequest(waiting.signInId, waiting.signInKey)) }
            if (result is ApiResult.Ok) return session.resume(waiting.signInId, result.value.sessionToken)
            if (result is ApiResult.Refused && result.status == 401) ifItCan { offlineSignIn.forget(waiting.signInId) }
            observe(result, waiting)
        } finally {
            resuming.unlock()
        }
    }

    /** The server ends the session of [token] at a later contact. */
    suspend fun endLater(token: String) = ifItCan { store.changeSessionsToEnd { it + token } }

    /** Ends on the server what ended here while it was away. */
    suspend fun endOld(apiWith: (token: String) -> AttendantApi) = store.sessionsToEnd().forEach { token ->
        val result = apiCallNoContent { apiWith(token).signOut() }
        val over = result is ApiResult.Ok || result is ApiResult.Refused && result.status == 401
        if (over) ifItCan { store.changeSessionsToEnd { it - token } }
    }

    private suspend fun end(ended: SessionState.Active, reason: ErrorCode) {
        session.end(reason, of = ended)
        if (reason in SIGN_IN_ENDED) ifItCan {
            offlineSignIn.forget(ended.signInId)
            pins.forget(ended.user.id)
        }
    }

    /** What could not be written opens nothing on the server anyway. */
    private suspend fun ifItCan(write: suspend () -> Unit) = try {
        write()
    } catch (_: IOException) {
        // No room.
    } catch (_: GeneralSecurityException) {
        // No Keystore.
    }

    private companion object {
        /** After these neither the attendant's old password nor their PIN opens anything here. */
        val SIGN_IN_ENDED = setOf(ErrorCode.PasswordReset, ErrorCode.Disabled)
    }
}
