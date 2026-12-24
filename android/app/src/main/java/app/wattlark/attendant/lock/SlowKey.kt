package app.wattlark.attendant.lock

import java.security.SecureRandom
import java.util.Base64
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

private const val KEY_BITS = 256
private const val SALT_BYTES = 16

/** A key from what an attendant types, slower with more [rounds], on purpose against guessing (013 research R6). */
internal fun slowKey(typed: String, salt: ByteArray, rounds: Int): ByteArray {
    val spec = PBEKeySpec(typed.toCharArray(), salt, rounds, KEY_BITS)
    try {
        return SecretKeyFactory.getInstance("PBKDF2WithHmacSHA512").generateSecret(spec).encoded
    } finally {
        spec.clearPassword()
    }
}

internal fun SecureRandom.salt(): ByteArray = ByteArray(SALT_BYTES).also(::nextBytes)

internal fun ByteArray.toBase64(): String = Base64.getEncoder().encodeToString(this)

internal fun String.fromBase64(): ByteArray = Base64.getDecoder().decode(this)
