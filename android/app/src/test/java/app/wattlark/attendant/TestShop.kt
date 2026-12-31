package app.wattlark.attendant

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.api.httpsServer
import app.wattlark.attendant.api.pin
import app.wattlark.attendant.api.selfSigned
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.device.TokenCipher
import app.wattlark.attendant.lock.PinKey
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.update.FakeInstaller
import app.wattlark.attendant.update.FakePackages
import app.wattlark.attendant.update.UpdateDownload
import app.wattlark.attendant.update.UpdateStore
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import mockwebserver3.QueueDispatcher
import mockwebserver3.RecordedRequest

/** An enrolled phone with a signed-in attendant, talking to a pinned HTTPS MockWebServer. */
class TestShop(private val folder: File) : AutoCloseable {
    private val certificate = selfSigned()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    val server: MockWebServer = httpsServer(certificate)
    val records = MemoryRecordStore()
    val tablet = FakeTablet()
    private val device = PreferenceDataStoreFactory.create(scope = scope) { File(folder, "device.preferences_pb") }
    private val display = PreferenceDataStoreFactory.create(scope = scope) { File(folder, "display.preferences_pb") }
    private val update = PreferenceDataStoreFactory.create(scope = scope) { File(folder, "update.preferences_pb") }
    val container: AppContainer = started()

    init {
        runBlocking {
            container.enrol(
                ServerAddress(HOST, server.port, certificate.pin()),
                Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")),
            )
        }
        server.dispatcher = ByTurn()
        container.session.start(sessionOf(Ref("u1", "Ana"), "session-token", "sign-in-1"))
    }

    /** The app opened again: only what is stored on the tablet is there. */
    fun started(cipher: TokenCipher = PlainCipher, pinKey: PinKey = PlainPinKey()) = AppContainer(
        DeviceStore(device, cipher),
        DisplayStore(display),
        records,
        records,
        PhotoFiles(File(folder, "photos"), PlainCipher),
        records,
        PhotoFiles(File(folder, "service-photos"), PlainCipher),
        PhotoFiles(File(folder, "small-photos"), PlainCipher),
        tablet,
        pinKey,
        UpdateStore(update),
        UpdateDownload(File(folder, "update")),
        FakePackages(),
        FakeInstaller(),
        appVersion = 3,
        scope = scope,
    )

    /** The body of the answer to every `GET payment-methods`; the shop has only cash until it is set. */
    @Volatile var methods = """{"revision":0,"methods":[]}"""

    /** The answer to every `GET app`; as a server from before it (031) until it is set. */
    @Volatile var app = apiResponse(404, "{}")

    /** The next request to [path]; those to other paths before it are passed over. */
    fun taken(path: String): RecordedRequest = generateSequence { server.takeRequest() }.first { it.url.encodedPath.endsWith(path) }

    /** Every record after this gets [outcome] with [body]; calls other than for the methods take the queued answers in turn. */
    fun answerRecords(body: String, outcome: String = "stored") {
        recordAnswer = { key, seq -> apiResponse(200, """{"results":[{"seq":$seq,"key":"$key","result":"$outcome","body":$body}],"through":$seq}""") }
    }

    /** As [answerRecords], for the next records one after another. */
    fun answerInTurn(vararg answers: Pair<String, String>) {
        val left = ArrayDeque(answers.toList())
        recordAnswer = { key, seq ->
            val (outcome, body) = left.removeFirst()
            apiResponse(200, """{"results":[{"seq":$seq,"key":"$key","result":"$outcome","body":$body}],"through":$seq}""")
        }
    }

    /** The shift that Ana has open, as the server last told the tablet. */
    fun hasOpenShift() = runBlocking {
        container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000), through = 0))
    }

    /** The numbers that the server gave the tablet for its next orders. */
    fun hasNumbers(vararg numbers: Long) = runBlocking {
        container.cache.keep(Answer.OrderNumbers, ApiResult.Ok(OrderNumberList(numbers.toList()), through = 0))
    }

    /** The queue as the server last told it. */
    fun hasInQueue(vararg orders: Order, queues: List<ShopQueue> = emptyList()) = runBlocking {
        container.cache.keep(Answer.InQueue, ApiResult.Ok(Queue(1, orders.toList(), queues), through = 0))
    }

    fun hasReleased(vararg orders: Order) = runBlocking {
        container.cache.keep(Answer.Released, ApiResult.Ok(ReleasedOrders(1, orders.toList()), through = 0))
    }

    /** No room for the settings: DataStore writes a second file first, whose place a folder takes that it cannot delete. */
    fun fillSettings() = check(File(folder, "device.preferences_pb.tmp/full").mkdirs())

    @Volatile private var recordAnswer: ((String, String) -> MockResponse)? = null

    private inner class ByTurn : QueueDispatcher() {
        override fun dispatch(request: RecordedRequest): MockResponse {
            if (request.url.encodedPath.endsWith("/payment-methods")) return apiResponse(200, methods)
            if (request.url.encodedPath.endsWith("/v1/app")) return app
            val answer = recordAnswer?.takeIf { request.url.encodedPath.endsWith("/records") } ?: return super.dispatch(request)
            val record = request.record()
            return answer(record["key"]!!.jsonPrimitive.content, record["seq"]!!.jsonPrimitive.content)
        }
    }

    override fun close() {
        server.close()
        scope.cancel()
    }
}

/** The one record of an attended request. */
fun RecordedRequest.record(): JsonObject = json()["records"]!!.jsonArray.single().jsonObject

fun RecordedRequest.json(): JsonObject = ApiJson.parseToJsonElement(body!!.utf8()).jsonObject

/** What an order was sold with, when only how many matters. */
fun washAndDry(washes: Long, dries: Long) =
    listOf(SoldItem(ItemKind.Washer, "Wash", washes), SoldItem(ItemKind.Dryer, "Dry", dries)).filter { it.quantity > 0 }
