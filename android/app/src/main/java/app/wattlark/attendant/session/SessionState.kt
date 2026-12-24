package app.wattlark.attendant.session

import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import kotlin.time.Duration.Companion.minutes
import kotlinx.serialization.Serializable
import kotlinx.serialization.Transient

sealed interface SessionState {
    /** What the tablet kept from the last time is not read yet. */
    data object Unread : SessionState

    /**
     * An attendant is signed in; [gate] says whether the app is open to them. [signInId] is the sign-in
     * under which the tablet keeps their records. There is no [token] after a sign-in without the server,
     * or when the server gave the tablet's one session to someone else, until [signInKey] is exchanged
     * for one.
     */
    @Serializable
    data class Active(
        val token: String?,
        val user: Ref,
        val signInId: String,
        val signInKey: String,
        val username: String,
        /** Without a touch for this long, the app locks. */
        val idleLimitMs: Long = 15.minutes.inWholeMilliseconds,
        @Transient val gate: Gate = Gate.Open,
    ) : SessionState

    /** No session; [reason] is why the last one ended (null before the first sign-in). */
    data class Ended(val reason: ErrorCode?) : SessionState
}

/** What stands between the signed-in attendant and the shop (013 US7). */
enum class Gate {
    Open,
    Locked,

    /** Signed in with the password, with no PIN on this tablet that opens the lock. */
    ChoosingPin,

    /** From the account sheet; the current PIN is asked for first. */
    ChangingPin,
}
