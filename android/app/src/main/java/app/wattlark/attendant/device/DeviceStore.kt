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
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.lock.KnownAttendant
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

/** What the owner named this phone and the shop it was enrolled for, shown at sign-in. */
data class EnrolledPhone(val id: String, val name: String, val shop: Ref)

private val Context.deviceData: DataStore<Preferences> by preferencesDataStore(name = "device")

/**
 * The enrolment in use: the server address, its pin, the device token, and who may sign in without the
 * server. The last two are stored encrypted under a non-exportable Android Keystore key.
 */
class DeviceStore(
    private val data: DataStore<Preferences>,
    private val cipher: TokenCipher = KeystoreTokenCipher,
) {
    constructor(context: Context) : this(context.applicationContext.deviceData)

    val server: Flow<ServerAddress?> = data.data.map { prefs ->
        val host = prefs[HOST] ?: return@map null
        val port = prefs[PORT] ?: return@map null
        val pin = prefs[PIN] ?: return@map null
        ServerAddress(host, port, pin)
    }

    val phone: Flow<EnrolledPhone?> = data.data.map { prefs ->
        val id = prefs[PHONE_ID] ?: return@map null
        val name = prefs[PHONE_NAME] ?: return@map null
        val shopId = prefs[SHOP_ID] ?: return@map null
        val shopName = prefs[SHOP_NAME] ?: return@map null
        EnrolledPhone(id, name, Ref(shopId, shopName))
    }

    /** The device token, or null when not enrolled or when the Keystore key is gone. */
    suspend fun deviceToken(): String? = data.data.first()[TOKEN]?.let(::opened)

    /** None when the Keystore key is gone: each then signs in with the server once more. */
    suspend fun attendants(): List<KnownAttendant> = data.data.first().attendants()

    suspend fun changeAttendants(change: (List<KnownAttendant>) -> List<KnownAttendant>) {
        data.edit { it[ATTENDANTS] = cipher.seal(ApiJson.encodeToString(change(it.attendants()))) }
    }

    private fun Preferences.attendants(): List<KnownAttendant> =
        this[ATTENDANTS]?.let(::opened)?.let { ApiJson.decodeFromString<List<KnownAttendant>>(it) }.orEmpty()

    private fun opened(sealed: String): String? = try {
        cipher.open(sealed)
    } catch (_: GeneralSecurityException) {
        null
    } catch (_: IllegalArgumentException) {
        null
    }

    suspend fun enrol(server: ServerAddress, enrolment: Enrolment) {
        val sealed = cipher.seal(enrolment.phoneToken)
        data.edit {
            it.clear()
            it[HOST] = server.host
            it[PORT] = server.port
            it[PIN] = server.pin
            it[TOKEN] = sealed
            it[PHONE_ID] = enrolment.phoneId
            it[PHONE_NAME] = enrolment.phoneName
            it[SHOP_ID] = enrolment.shop.id
            it[SHOP_NAME] = enrolment.shop.name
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
        val ATTENDANTS = stringPreferencesKey("attendants")
        val PHONE_ID = stringPreferencesKey("phone_id")
        val PHONE_NAME = stringPreferencesKey("phone_name")
        val SHOP_ID = stringPreferencesKey("shop_id")
        val SHOP_NAME = stringPreferencesKey("shop_name")
    }
}

/** Seals what is stored; [GeneralSecurityException] when it cannot be opened. */
interface TokenCipher {
    fun seal(plain: ByteArray): ByteArray

    fun open(sealed: ByteArray): ByteArray
}

fun TokenCipher.seal(plain: String): String = Base64.getEncoder().encodeToString(seal(plain.toByteArray()))

fun TokenCipher.open(sealed: String): String = String(open(Base64.getDecoder().decode(sealed)))

/** AES-256-GCM with a key that lives in the Android Keystore and never leaves it. */
object KeystoreTokenCipher : TokenCipher {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val ALIAS = "wattlark-device-token"
    private const val TRANSFORMATION = "AES/GCM/NoPadding"
    private const val IV_BYTES = 12
    private const val TAG_BITS = 128

    override fun seal(plain: ByteArray): ByteArray {
        val cipher = Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.ENCRYPT_MODE, key()) }
        val iv = cipher.iv
        check(iv.size == IV_BYTES) { "Unexpected GCM IV length" }
        return iv + cipher.doFinal(plain)
    }

    override fun open(sealed: ByteArray): ByteArray {
        if (sealed.size <= IV_BYTES) throw GeneralSecurityException("Too short to be sealed")
        val cipher = Cipher.getInstance(TRANSFORMATION).apply {
            init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES))
        }
        return cipher.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES)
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
