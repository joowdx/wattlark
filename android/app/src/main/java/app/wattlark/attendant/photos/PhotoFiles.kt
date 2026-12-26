package app.wattlark.attendant.photos

import android.content.Context
import app.wattlark.attendant.device.KeystoreTokenCipher
import app.wattlark.attendant.device.TokenCipher
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.security.GeneralSecurityException

/** One sealed file for each photo, in the app's private storage. */
class PhotoFiles(private val folder: File, private val cipher: TokenCipher) {
    /** Sealed with the key of the shop's records. */
    constructor(context: Context, folder: String) : this(File(context.filesDir, folder), KeystoreTokenCipher)

    val keys: List<String> get() = folder.list().orEmpty().toList()

    /** False, and nothing is left, when it could not be written. */
    fun write(key: String, bytes: ByteArray): Boolean = try {
        folder.mkdirs()
        FileOutputStream(file(key)).use {
            it.write(cipher.seal(bytes))
            it.fd.sync()
        }
        true
    } catch (_: IOException) {
        erase(key)
        false
    } catch (_: GeneralSecurityException) {
        erase(key)
        false
    }

    /** Null when it is not there, or can no longer be opened; an [IOException] when it cannot be read now. */
    @Throws(IOException::class)
    fun read(key: String): ByteArray? {
        val file = file(key)
        if (!file.exists()) return null
        return try {
            cipher.open(file.readBytes())
        } catch (_: GeneralSecurityException) {
            null
        }
    }

    fun erase(key: String) {
        file(key).delete()
    }

    private fun file(key: String) = File(folder, key)
}
