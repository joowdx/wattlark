package app.wattlark.attendant.api

import okhttp3.ConnectionSpec
import okhttp3.OkHttpClient
import java.security.MessageDigest
import java.security.PublicKey
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSession
import javax.net.ssl.X509TrustManager

/**
 * TLS to the shop server's self-signed certificate (research R2): the only trust is the SPKI pin
 * carried by the enrolment QR code. No system CA is ever consulted and plain HTTP is never spoken.
 */
object PinnedTls {

    /** SHA-256 of the key's SubjectPublicKeyInfo, as lowercase hex. */
    fun pinOf(key: PublicKey): String = sha256(key.encoded).toHex()

    /** Parses a pin written as hex, ignoring case, spaces and colons (the screen shows groups). */
    fun parsePin(text: String): ByteArray {
        val hex = text.filterNot { it == ' ' || it == ':' || it == '-' }.lowercase()
        require(hex.length == 64 && hex.all { it in '0'..'9' || it in 'a'..'f' }) {
            "A pin is 64 hex characters"
        }
        return ByteArray(32) { hex.substring(it * 2, it * 2 + 2).toInt(16).toByte() }
    }

    /** Applies the pin and the enrolled host to [builder]; only TLS connections remain possible. */
    fun pin(builder: OkHttpClient.Builder, host: String, pin: String): OkHttpClient.Builder {
        val trustManager = PinnedTrustManager(parsePin(pin))
        val context = SSLContext.getInstance("TLS").apply { init(null, arrayOf(trustManager), null) }
        return builder
            .sslSocketFactory(context.socketFactory, trustManager)
            .hostnameVerifier(EnrolledHostVerifier(host))
            .connectionSpecs(listOf(ConnectionSpec.MODERN_TLS))
    }

    internal fun sha256(bytes: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256").digest(bytes)

    private fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }
}

/** Accepts a server only when its own certificate's SPKI hash equals the pin; issuers never count. */
class PinnedTrustManager(pin: ByteArray) : X509TrustManager {
    private val pin = pin.copyOf()

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        val leaf = chain?.firstOrNull() ?: throw CertificateException("The server sent no certificate")
        if (!MessageDigest.isEqual(PinnedTls.sha256(leaf.publicKey.encoded), pin)) {
            throw CertificateException("The server's key does not match the enrolled pin")
        }
    }

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        throw CertificateException("The app does not accept client certificates")
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

/** Accepts only the host the phone was enrolled against. */
class EnrolledHostVerifier(private val host: String) : HostnameVerifier {
    override fun verify(hostname: String?, session: SSLSession?): Boolean =
        hostname != null && hostname.equals(host, ignoreCase = true)
}
