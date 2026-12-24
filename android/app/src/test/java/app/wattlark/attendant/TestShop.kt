package app.wattlark.attendant

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.httpsServer
import app.wattlark.attendant.api.pin
import app.wattlark.attendant.api.selfSigned
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.device.TokenCipher
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MemoryRecordStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import mockwebserver3.MockWebServer
import mockwebserver3.RecordedRequest
import java.io.File

/** An enrolled phone with a signed-in attendant, talking to a pinned HTTPS MockWebServer. */
class TestShop(folder: File) : AutoCloseable {
    private val certificate = selfSigned()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    val server: MockWebServer = httpsServer(certificate)
    val container: AppContainer

    init {
        val data = PreferenceDataStoreFactory.create(scope = scope) { File(folder, "device.preferences_pb") }
        val display = PreferenceDataStoreFactory.create(scope = scope) { File(folder, "display.preferences_pb") }
        container = AppContainer(DeviceStore(data, PlainCipher), DisplayStore(display), MemoryRecordStore(), FakeTablet(), appVersion = 3, scope = scope)
        runBlocking {
            container.enrol(
                ServerAddress(HOST, server.port, certificate.pin()),
                Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")),
            )
        }
        container.session.start("session-token", Ref("u1", "Ana"), idleLimitMs = 900_000)
    }

    override fun close() {
        server.close()
        scope.cancel()
    }

    private object PlainCipher : TokenCipher {
        override fun seal(plain: String) = plain

        override fun open(sealed: String) = sealed
    }
}

fun RecordedRequest.json(): JsonObject = ApiJson.parseToJsonElement(body!!.utf8()).jsonObject
