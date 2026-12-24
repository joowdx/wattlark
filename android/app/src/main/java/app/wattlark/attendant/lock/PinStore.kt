package app.wattlark.attendant.lock

import app.wattlark.attendant.device.DeviceStore
import java.io.IOException
import java.security.GeneralSecurityException
import java.security.MessageDigest
import java.security.SecureRandom
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

/** Digits in a PIN. */
const val PIN_LENGTH = 4

/** What is kept of an attendant's PIN: nothing that it can be read from. [wrong] counts a row of tries. */
@Serializable
data class KeptPin(val userId: String, val salt: String, val check: String, val wrong: Int = 0)

sealed interface TriedPin {
    data object Right : TriedPin

    /** At 0 [left] no PIN opens the app any more, only the password. */
    data class Wrong(val left: Int) : TriedPin

    /** No room to count the try, so none is allowed. */
    data object Full : TriedPin

    /** The tablet's Keystore does not do its work, so no PIN can be checked. */
    data object NoKey : TriedPin
}

enum class ChosenPin { Kept, Full, NoKey }

/** The PIN of each attendant on this tablet (013 FR-024 to FR-027, research R7). */
class PinStore(private val store: DeviceStore, private val key: PinKey) {
    private val random = SecureRandom()
    private val turn = Mutex()

    /** Takes the place of the attendant's last PIN, unless the tablet cannot keep it. */
    suspend fun choose(userId: String, pin: String): ChosenPin = withKey(orElse = ChosenPin.NoKey) {
        val salt = random.salt()
        val chosen = KeptPin(userId, salt.toBase64(), check(pin, salt).toBase64())
        val kept = turn.withLock { change { pins -> pins.filter { it.userId != userId } + chosen } }
        if (kept) ChosenPin.Kept else ChosenPin.Full
    }

    suspend fun tryPin(userId: String, pin: String): TriedPin =
        withKey(orElse = TriedPin.NoKey) { turn.withLock { tried(userId, pin) } }

    private suspend fun tried(userId: String, pin: String): TriedPin {
        val kept = find(userId) ?: return TriedPin.Wrong(left = 0)
        if (kept.left() == 0) return TriedPin.Wrong(left = 0)
        val counted = kept.copy(wrong = kept.wrong + 1)
        // Counted before it is tried, so that closing the app in between gives no free try.
        if (!replace(counted)) return TriedPin.Full
        val right = MessageDigest.isEqual(check(pin, kept.salt.fromBase64()), kept.check.fromBase64())
        if (!right) return TriedPin.Wrong(counted.left())
        replace(kept.copy(wrong = 0))
        return TriedPin.Right
    }

    /** Null for an attendant without a PIN here. */
    suspend fun triesLeft(userId: String): Int? = find(userId)?.left()

    suspend fun forget(userId: String): Unit = turn.withLock {
        store.changePins { pins -> pins.filter { it.userId != userId } }
    }

    private fun KeptPin.left() = (TRIES - wrong).coerceAtLeast(0)

    private suspend fun check(pin: String, salt: ByteArray) = withContext(Dispatchers.Default) { key.mac(slowKey(pin, salt, ROUNDS)) }

    private suspend fun find(userId: String) = store.pins().find { it.userId == userId }

    private suspend fun replace(pin: KeptPin) = change { pins -> pins.map { if (it.userId == pin.userId) pin else it } }

    private suspend fun <T> withKey(orElse: T, work: suspend () -> T): T = try {
        work()
    } catch (_: GeneralSecurityException) {
        orElse
    }

    private suspend fun change(change: (List<KeptPin>) -> List<KeptPin>): Boolean = try {
        store.changePins(change)
        true
    } catch (_: IOException) {
        false
    }

    private companion object {
        const val TRIES = 5

        /**
         * Few, so that the app opens in half a second (013 research R7). There are only 10,000 PINs to
         * guess: the [PinKey] and the [TRIES] protect them, not the rounds.
         */
        const val ROUNDS = 20_000
    }
}
