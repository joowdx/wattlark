package app.wattlark.attendant.lock

import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.records.TabletClock
import java.io.IOException
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.Serializable

/** An attendant who has signed in on this tablet with the server, and may do so without it. */
@Serializable
data class KnownAttendant(
    val username: String,
    val user: Ref,
    val signInId: String,
    val key: SealedKey,
    val wrongPasswords: Int = 0,
    val wait: Wait? = null,
)

/** No password is tried for [lengthMs] from [sinceMs] on the running clock of the tablet's start [boot]. */
@Serializable
data class Wait(val boot: Int, val sinceMs: Long, val lengthMs: Long)

sealed interface Tried {
    data class Right(val user: Ref, val signInId: String, val signInKey: String) : Tried
    data object Wrong : Tried
    data class Wait(val leftMs: Long) : Tried

    /** Never signed in on this tablet, or not since the password was reset. */
    data object Unknown : Tried

    /** No room to count the try, so none is allowed. */
    data object Full : Tried
}

/** Who may sign in without the server (013 US4, research R6). */
class OfflineSignIn(private val store: DeviceStore, private val tablet: TabletClock) {
    private val keys = SecretKeys()
    private val turn = Mutex()

    suspend fun knows(username: String): Boolean = find(username) != null

    /** After a sign-in with the server; its key takes the place of the attendant's last one. */
    suspend fun remember(username: String, password: String, signIn: SignIn) {
        val key = keys.seal(signIn.signInKey, password)
        turn.withLock {
            store.changeAttendants { known ->
                known.filter { it.user.id != signIn.user.id && it.username != username } +
                    KnownAttendant(username, signIn.user, signIn.signInId, key)
            }
        }
    }

    /** The server ended the sign-in, so its key opens nothing. */
    suspend fun forget(signInId: String) = turn.withLock {
        store.changeAttendants { known -> known.filter { it.signInId != signInId } }
    }

    suspend fun tryPassword(username: String, password: String): Tried = turn.withLock {
        val attendant = find(username) ?: return Tried.Unknown
        attendant.wait?.left()?.takeIf { it > 0 }?.let { return Tried.Wait(it) }
        val counted = attendant.withWrongPassword()
        // Counted before it is tried, so that closing the app in between gives no free try.
        if (!change(counted)) return Tried.Full
        val signInKey = keys.open(attendant.key, password)
            ?: return counted.wait?.let { Tried.Wait(it.lengthMs) } ?: Tried.Wrong
        change(attendant.copy(wrongPasswords = 0, wait = null))
        Tried.Right(attendant.user, attendant.signInId, signInKey)
    }

    private suspend fun find(username: String) = store.attendants().find { it.username == username }

    private suspend fun change(attendant: KnownAttendant): Boolean = try {
        store.changeAttendants { known -> known.map { if (it.user.id == attendant.user.id) attendant else it } }
        true
    } catch (_: IOException) {
        false
    }

    private fun KnownAttendant.withWrongPassword(): KnownAttendant {
        val wrong = wrongPasswords + 1
        val doublings = wrong - TRIES
        val lengthMs = if (doublings < 0) null else (FIRST_WAIT_MS shl doublings.coerceAtMost(4)).coerceAtMost(LONGEST_WAIT_MS)
        return copy(wrongPasswords = wrong, wait = lengthMs?.let { Wait(tablet.boot, tablet.elapsedMs(), it) })
    }

    /** A restart begins the wait again: the tablet cannot tell how long it was off. */
    private fun Wait.left(): Long = lengthMs - (tablet.elapsedMs() - if (boot == tablet.boot) sinceMs else 0)

    private companion object {
        const val TRIES = 5
        const val FIRST_WAIT_MS = 60_000L
        const val LONGEST_WAIT_MS = 900_000L
    }
}
