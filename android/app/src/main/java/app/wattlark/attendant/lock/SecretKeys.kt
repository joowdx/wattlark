package app.wattlark.attendant.lock

import java.security.SecureRandom
import java.util.Base64
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.PBEKeySpec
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
        val salt = ByteArray(SALT_BYTES).also(random::nextBytes)
        val cipher = Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.ENCRYPT_MODE, keyFrom(password, salt)) }
        SealedKey(salt.toBase64(), (cipher.iv + cipher.doFinal(signInKey.toByteArray())).toBase64())
    }

    /** Null when [password] is not the one that [key] was sealed with. */
    suspend fun open(key: SealedKey, password: String): String? = withContext(Dispatchers.Default) {
        val bytes = Base64.getDecoder().decode(key.sealed)
        val opening = GCMParameterSpec(TAG_BITS, bytes, 0, IV_BYTES)
        val cipher = Cipher.getInstance(TRANSFORMATION).apply {
            init(Cipher.DECRYPT_MODE, keyFrom(password, Base64.getDecoder().decode(key.salt)), opening)
        }
        try {
            String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES))
        } catch (_: AEADBadTagException) {
            null
        }
    }

    /** Slow on purpose. */
    private fun keyFrom(password: String, salt: ByteArray): SecretKey {
        val spec = PBEKeySpec(password.toCharArray(), salt, ROUNDS, KEY_BITS)
        try {
            return SecretKeySpec(SecretKeyFactory.getInstance("PBKDF2WithHmacSHA512").generateSecret(spec).encoded, "AES")
        } finally {
            spec.clearPassword()
        }
    }

    private fun ByteArray.toBase64() = Base64.getEncoder().encodeToString(this)

    private companion object {
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val ROUNDS = 210_000
        const val KEY_BITS = 256
        const val SALT_BYTES = 16
        const val IV_BYTES = 12
        const val TAG_BITS = 128
    }
}
