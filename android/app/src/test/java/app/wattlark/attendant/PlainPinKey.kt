package app.wattlark.attendant

import app.wattlark.attendant.lock.PinKey
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

/** A tablet's PIN key where a test can see it. The Keystore is not on the JVM. */
class PlainPinKey(private val key: String = "this tablet") : PinKey {
    override fun mac(bytes: ByteArray): ByteArray =
        Mac.getInstance("HmacSHA256").apply { init(SecretKeySpec(key.toByteArray(), "HmacSHA256")) }.doFinal(bytes)
}
