package app.wattlark.attendant

import android.content.Context
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.api.API_VERSION_HEADER
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.PinnedTls
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.device.TokenCipher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import java.io.File
import java.net.InetAddress
import java.util.UUID

/** An enrolled phone with a signed-in attendant, talking to a pinned HTTPS MockWebServer on the device. */
class TestShop(context: Context) : AutoCloseable {
    private val certificate = HeldCertificate.Builder().commonName("wattlark shop").ecdsa256().build()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    val server = MockWebServer()
    val container: AppContainer

    init {
        server.useHttps(HandshakeCertificates.Builder().heldCertificate(certificate).build().sslSocketFactory())
        server.start(InetAddress.getByName(HOST), 0)
        container = AppContainer(DeviceStore(preferences(context, "device"), PlainCipher), DisplayStore(preferences(context, "display")), appVersion = 1, scope = scope)
        runBlocking {
            container.deviceStore.enrol(
                ServerAddress(HOST, server.port, PinnedTls.pinOf(certificate.keyPair.public)),
                Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")),
            )
        }
        container.session.start("session-token", Ref("u1", "Ana"), idleLimitMs = 900_000)
    }

    fun respond(code: Int, body: String) = server.enqueue(
        MockResponse.Builder()
            .code(code)
            .addHeader(API_VERSION_HEADER, "1")
            .addHeader("Content-Type", "application/json")
            .body(body)
            .build(),
    )

    private fun preferences(context: Context, name: String) = PreferenceDataStoreFactory.create(scope = scope) {
        File(context.cacheDir, "test-shop-$name-${UUID.randomUUID()}.preferences_pb")
    }

    override fun close() {
        server.close()
        scope.cancel()
    }

    private object PlainCipher : TokenCipher {
        override fun seal(plain: String) = plain

        override fun open(sealed: String) = sealed
    }

    companion object {
        const val HOST = "127.0.0.1"
        const val CATALOGUE = """{"items":[
            {"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000},
            {"id":"dry","name":"Regular dry","kind":"dryer","price_minor":6000},
            {"id":"soap","name":"Detergent","kind":"product","price_minor":1500,"unit":"sachet","on_hand":22,"low":true,"below_zero":false},
            {"id":"soft","name":"Softener","kind":"product","price_minor":1200,"unit":"sachet","on_hand":9,"low":false,"below_zero":false}
        ],"machines":[
            {"id":"w1","name":"Washer 1","kind":"washer"},
            {"id":"d2","name":"Dryer 2","kind":"dryer"}
        ]}"""
    }
}
