package app.wattlark.attendant.device

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import java.security.GeneralSecurityException
import java.security.KeyStore
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** The enrolled shop server: where it is and the SPKI pin its certificate must match. */
data class ServerAddress(val host: String, val port: Int, val pin: String)

private val Context.deviceData: DataStore<Preferences> by preferencesDataStore(name = "device")

/**
 * The only things the phone keeps (FR-015): the server address, its pin, and the device token,
 * which is stored encrypted under a non-exportable Android Keystore key.
 */
class DeviceStore(context: Context) {
    private val data = context.applicationContext.deviceData

    val server: Flow<ServerAddress?> = data.data.map { prefs ->
        val host = prefs[HOST] ?: return@map null
        val port = prefs[PORT] ?: return@map null
        val pin = prefs[PIN] ?: return@map null
        ServerAddress(host, port, pin)
    }

    /** The device token, or null when not enrolled or when the Keystore key is gone. */
    suspend fun deviceToken(): String? {
        val sealed = data.data.first()[TOKEN] ?: return null
        return try {
            TokenCipher.open(sealed)
        } catch (_: GeneralSecurityException) {
            null
        } catch (_: IllegalArgumentException) {
            null
        }
    }

    suspend fun enrol(server: ServerAddress, deviceToken: String) {
        val sealed = TokenCipher.seal(deviceToken)
        data.edit {
            it[HOST] = server.host
            it[PORT] = server.port
            it[PIN] = server.pin
            it[TOKEN] = sealed
        }
    }

    suspend fun forget() {
        data.edit { it.clear() }
    }

    private companion object {
        val HOST = stringPreferencesKey("host")
        val PORT = intPreferencesKey("port")
        val PIN = stringPreferencesKey("pin")
        val TOKEN = stringPreferencesKey("device_token")
    }
}

/** AES-256-GCM with a key that lives in the Android Keystore and never leaves it. */
private object TokenCipher {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val ALIAS = "wattlark-device-token"
    private const val TRANSFORMATION = "AES/GCM/NoPadding"
    private const val IV_BYTES = 12
    private const val TAG_BITS = 128

    fun seal(plain: String): String {
        val cipher = Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.ENCRYPT_MODE, key()) }
        val iv = cipher.iv
        check(iv.size == IV_BYTES) { "Unexpected GCM IV length" }
        return Base64.getEncoder().encodeToString(iv + cipher.doFinal(plain.toByteArray(Charsets.UTF_8)))
    }

    fun open(sealed: String): String {
        val bytes = Base64.getDecoder().decode(sealed)
        if (bytes.size <= IV_BYTES) throw GeneralSecurityException("Sealed token is too short")
        val cipher = Cipher.getInstance(TRANSFORMATION).apply {
            init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, bytes, 0, IV_BYTES))
        }
        return String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES), Charsets.UTF_8)
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (store.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val spec = KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
            .apply { init(spec) }
            .generateKey()
    }
}
