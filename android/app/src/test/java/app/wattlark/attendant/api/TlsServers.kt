package app.wattlark.attendant.api

import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import okhttp3.HttpUrl
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import java.net.InetAddress
import java.security.cert.X509Certificate

/** Servers listen on one loopback address, as the shop server is reached by one IP. */
const val HOST = "127.0.0.1"

/** A self-signed ECDSA P-256 certificate, like the shop server's (research R2). */
fun selfSigned(): HeldCertificate = HeldCertificate.Builder().commonName("wattlark shop").ecdsa256().build()

/** An HTTPS MockWebServer presenting [certificate] (and [chain] after it). */
fun httpsServer(certificate: HeldCertificate, vararg chain: X509Certificate): MockWebServer =
    MockWebServer().apply {
        useHttps(HandshakeCertificates.Builder().heldCertificate(certificate, *chain).build().sslSocketFactory())
        start(InetAddress.getByName(HOST), 0)
    }

fun MockWebServer.urlOf(path: String): HttpUrl = HttpUrl.Builder().scheme("https").host(HOST).port(port).encodedPath(path).build()

fun HeldCertificate.pin(): String = PinnedTls.pinOf(keyPair.public)

/** A response as the v1 server sends it. */
fun apiResponse(code: Int, body: String? = null, apiVersion: String? = "1"): MockResponse =
    MockResponse.Builder().code(code).apply {
        apiVersion?.let { addHeader(API_VERSION_HEADER, it) }
        body?.let { addHeader("Content-Type", "application/json").body(it) }
    }.build()
