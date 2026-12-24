package app.wattlark.attendant.lock

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.KeyGenerator
import javax.crypto.Mac
import javax.crypto.SecretKey

/** Ties a PIN to this tablet: 10,000 guesses are few, and without this key none can be checked. */
fun interface PinKey {
    fun mac(bytes: ByteArray): ByteArray
}

/** HMAC-SHA-256 with a key that lives in the Android Keystore and never leaves it. */
object KeystorePinKey : PinKey {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val ALIAS = "wattlark-pin"

    override fun mac(bytes: ByteArray): ByteArray =
        Mac.getInstance(KeyProperties.KEY_ALGORITHM_HMAC_SHA256).apply { init(key()) }.doFinal(bytes)

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (store.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_HMAC_SHA256, KEYSTORE)
            .apply { init(KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_SIGN).build()) }
            .generateKey()
    }
}
