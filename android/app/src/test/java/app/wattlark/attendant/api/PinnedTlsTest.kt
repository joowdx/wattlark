package app.wattlark.attendant.api

import mockwebserver3.MockWebServer
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.tls.HeldCertificate
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import java.net.InetAddress
import java.net.UnknownServiceException
import java.security.cert.CertificateException
import javax.net.ssl.SSLHandshakeException
import javax.net.ssl.SSLPeerUnverifiedException

class PinnedTlsTest {
    private val servers = mutableListOf<MockWebServer>()

    @After
    fun closeServers() = servers.forEach { it.close() }

    @Test
    fun rightPinIsAccepted() {
        val certificate = selfSigned()
        val server = serve(certificate)

        val status = client(certificate.pin()).get(server)

        assertEquals(200, status)
    }

    @Test
    fun wrongPinIsRefused() {
        val server = serve(selfSigned())

        val error = assertThrows(SSLHandshakeException::class.java) {
            client(selfSigned().pin()).get(server)
        }

        assertTrue(generateSequence<Throwable>(error) { it.cause }.any { it is CertificateException })
        assertEquals(0, server.requestCount)
    }

    @Test
    fun pinningTheIssuingCaDoesNotAdmitItsLeaf() {
        val root = HeldCertificate.Builder().certificateAuthority(0).ecdsa256().build()
        val leaf = HeldCertificate.Builder().commonName("wattlark shop").signedBy(root).ecdsa256().build()
        val server = serve(leaf, root)

        assertThrows(SSLHandshakeException::class.java) {
            client(root.pin()).get(server)
        }
    }

    @Test
    fun certificateVouchedForByCaIsRefusedWithoutThePin() {
        val root = HeldCertificate.Builder().certificateAuthority(0).ecdsa256().build()
        val leaf = HeldCertificate.Builder().commonName("wattlark shop").signedBy(root).ecdsa256().build()
        val trustManager = PinnedTrustManager(PinnedTls.parsePin(selfSigned().pin()))

        assertThrows(CertificateException::class.java) {
            trustManager.checkServerTrusted(arrayOf(leaf.certificate, root.certificate), "ECDHE_ECDSA")
        }
        assertEquals(0, trustManager.acceptedIssuers.size)
    }

    @Test
    fun plainHttpIsNeverSpoken() {
        val certificate = selfSigned()
        val plain = MockWebServer().also { servers += it; it.start(InetAddress.getByName(HOST), 0) }
        val client = PinnedTls.pin(OkHttpClient.Builder(), HOST, certificate.pin()).build()

        assertThrows(UnknownServiceException::class.java) {
            client.newCall(Request.Builder().url(plain.url("/")).build()).execute().close()
        }
    }

    @Test
    fun otherHostIsRefusedEvenWithTheRightPin() {
        val certificate = selfSigned()
        val server = serve(certificate)
        val client = PinnedTls.pin(OkHttpClient.Builder(), "shop.invalid", certificate.pin()).build()

        assertThrows(SSLPeerUnverifiedException::class.java) {
            client.newCall(Request.Builder().url(server.urlOf("/")).build()).execute().close()
        }
    }

    @Test
    fun pinAsShownOnScreenParses() {
        val pin = selfSigned().pin()
        val grouped = pin.uppercase().chunked(4).joinToString(" ")

        assertArrayEquals(PinnedTls.parsePin(pin), PinnedTls.parsePin(grouped))
        assertThrows(IllegalArgumentException::class.java) { PinnedTls.parsePin(pin.drop(2)) }
    }

    private fun serve(certificate: HeldCertificate, vararg chain: HeldCertificate): MockWebServer =
        httpsServer(certificate, *chain.map { it.certificate }.toTypedArray()).also {
            servers += it
            it.enqueue(apiResponse(200, "{}"))
        }

    private fun client(pin: String): OkHttpClient =
        PinnedTls.pin(OkHttpClient.Builder(), HOST, pin).build()

    private fun OkHttpClient.get(server: MockWebServer): Int =
        newCall(Request.Builder().url(server.urlOf("/")).build()).execute().use { it.code }
}
