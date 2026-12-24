package app.wattlark.attendant.lock

import java.security.SecureRandom
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

/** A sign-in key that only the attendant's password opens (Base64). */
@Serializable
data class SealedKey(val salt: String, val sealed: String)

/**
 * Seals a sign-in key with a key made from the attendant's password (research R6). The right password is
 * the one that opens it, so neither the password nor anything to compare it with is kept.
 */
class SecretKeys {
    private val random = SecureRandom()

    suspend fun seal(signInKey: String, password: String): SealedKey = withContext(Dispatchers.Default) {
        val salt = random.salt()
        val cipher = Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.ENCRYPT_MODE, keyFrom(password, salt)) }
        SealedKey(salt.toBase64(), (cipher.iv + cipher.doFinal(signInKey.toByteArray())).toBase64())
    }

    /** Null when [password] is not the one that [key] was sealed with. */
    suspend fun open(key: SealedKey, password: String): String? = withContext(Dispatchers.Default) {
        val bytes = key.sealed.fromBase64()
        val opening = GCMParameterSpec(TAG_BITS, bytes, 0, IV_BYTES)
        val cipher = Cipher.getInstance(TRANSFORMATION).apply {
            init(Cipher.DECRYPT_MODE, keyFrom(password, key.salt.fromBase64()), opening)
        }
        try {
            String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES))
        } catch (_: AEADBadTagException) {
            null
        }
    }

    private fun keyFrom(password: String, salt: ByteArray): SecretKey =
        SecretKeySpec(slowKey(password, salt, ROUNDS), "AES")

    private companion object {
        const val ROUNDS = 210_000
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val IV_BYTES = 12
        const val TAG_BITS = 128
    }
}
