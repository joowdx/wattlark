package app.wattlark.attendant

import android.content.Context
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.api.API_VERSION_HEADER
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.IconBackground
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.api.PinnedTls
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.ShopIcon
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.lock.KeystorePinKey
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.KeptIcon
import app.wattlark.attendant.records.ShopDb
import app.wattlark.attendant.records.SystemTabletClock
import app.wattlark.attendant.update.AppVersion
import app.wattlark.attendant.update.FakeInstaller
import app.wattlark.attendant.update.FakePackages
import app.wattlark.attendant.update.UpdateDownload
import app.wattlark.attendant.update.UpdateStore
import java.io.File
import java.net.InetAddress
import java.security.MessageDigest
import java.util.Base64
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import mockwebserver3.RecordedRequest
import mockwebserver3.SocketEffect
import okhttp3.Protocol
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import okio.Buffer

/**
 * A phone, [enrolled] with a signed-in attendant unless told otherwise, talking to a pinned HTTPS
 * MockWebServer on the device. It answers by path, so a repeated read takes no other call's answer. A
 * tablet record is a call by its kind, such as "POST records/sale": its body is the record's data and
 * its answer the record's own.
 */
class TestShop(context: Context, enrolled: Boolean = true) : AutoCloseable {
    private val certificate = HeldCertificate.Builder().commonName("wattlark shop").ecdsa256().build()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val answers = ConcurrentHashMap<String, MockResponse>()
    @Volatile private var cutOff = false
    private val requests = CopyOnWriteArrayList<Pair<String, String>>()
    val records = ShopDb(context, "test-shop-${UUID.randomUUID()}.db", PlainCipher)
    val servicePhotos = File(context.cacheDir, "service-photos-${UUID.randomUUID()}")
    val server = MockWebServer()

    val packages = FakePackages()
    val installer = FakeInstaller()
    val container: AppContainer

    init {
        server.useHttps(HandshakeCertificates.Builder().heldCertificate(certificate).build().sslSocketFactory())
        // Over HTTP/2 the mock server answers a dropped call all the same.
        server.protocols = listOf(Protocol.HTTP_1_1)
        server.dispatcher = ByPath()
        answer("GET me", ME)
        answer("GET catalogue", CATALOGUE)
        answer("GET payment-methods", METHODS)
        answer("GET machine-states", MACHINE_STATES)
        answer("GET shifts/current", SHIFT)
        answer("GET stock", STOCK)
        answer("GET queue", """{"revision":0,"orders":[]}""")
        answer("GET released-orders", """{"released_revision":0,"orders":[]}""")
        answer("POST order-numbers", """{"numbers":[27,28,29,30]}""")
        answer("GET app", """{"message":"Not found"}""", code = 404)
        answer("POST contact", standing(recording = true))
        server.start(InetAddress.getByName(HOST), 0)
        container = AppContainer(
            DeviceStore(preferences(context, "device"), PlainCipher),
            DisplayStore(preferences(context, "display")),
            records,
            records,
            PhotoFiles(File(context.cacheDir, "photos-${UUID.randomUUID()}"), PlainCipher),
            records,
            PhotoFiles(servicePhotos, PlainCipher),
            PhotoFiles(File(context.cacheDir, "small-photos-${UUID.randomUUID()}"), PlainCipher),
            SystemTabletClock(context),
            KeystorePinKey,
            UpdateStore(preferences(context, "update")),
            UpdateDownload(File(context.cacheDir, "update-${UUID.randomUUID()}")),
            packages,
            installer,
            appVersion = 1,
            scope = scope,
        )
        if (enrolled) enrol()
    }

    private fun enrol() {
        runBlocking {
            container.enrol(
                ServerAddress(HOST, server.port, PinnedTls.pinOf(certificate.keyPair.public)),
                Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")),
            )
        }
        container.session.start(sessionOf(Ref("u1", "Ana"), "session-token", "sign-in-1"))
        keep(Answer.OrderNumbers, OrderNumberList(listOf(27, 28, 29, 30)))
        hasInQueue()
    }

    /** What the server last told of the queue, and tells when it is asked. */
    fun hasInQueue(vararg orders: Order, queues: List<ShopQueue> = emptyList()) {
        val queue = Queue(revision = 0, orders = orders.toList(), queues = queues)
        answer("GET queue", ApiJson.encodeToString(queue))
        keep(Answer.InQueue, queue)
    }

    /** The price list that the tablet last got, and gets when it asks. */
    fun hasPrices(catalogue: String) {
        answer("GET catalogue", catalogue)
        keep(Answer.Prices, ApiJson.decodeFromString<Catalogue>(catalogue))
    }

    fun hasReleased(vararg orders: Order) {
        val released = ReleasedOrders(releasedRevision = 0, orders = orders.toList())
        answer("GET released-orders", ApiJson.encodeToString(released))
        keep(Answer.Released, released)
    }

    /** The icon that the tablet last got, and that comes with the price list. */
    fun hasIcon(background: IconBackground, picture: ByteArray) {
        val icon = ShopIcon("v1", background)
        hasIconInPriceList(icon)
        keep(Answer.Icon, KeptIcon(icon.version, background, Base64.getEncoder().encodeToString(picture)))
    }

    fun hasIconInPriceList(icon: ShopIcon) =
        answer("GET catalogue", """${CATALOGUE.dropLast(1)},"shop_icon":${ApiJson.encodeToString(icon)}}""")

    private fun <T : Any> keep(answer: Answer<T>, value: T) = runBlocking { container.cache.keep(answer, ApiResult.Ok(value, through = 0)) }

    /** The answer to every [call], such as "GET catalogue", until it is set again. */
    fun answer(call: String, body: String, code: Int = 200) {
        answers[call] = json(body, code)
    }

    /**
     * What `GET app` says of an app [version] that the server hands out, if any, and of the [newest] release. The
     * installed app is 0.4.0. [slowly], the file never ends.
     */
    fun hasApp(version: String?, supported: Boolean = true, newest: String? = null, server: String = "0.4.1", slowly: Boolean = false) {
        fun named(name: String) = AppVersion.named(name)!!.run { """"version":"$name","code":$code""" }
        val sha256 = MessageDigest.getInstance("SHA-256").digest(APP).joinToString("") { "%02x".format(it) }
        val offer = version?.let {
            """{${named(it)},"supported":$supported,"size":${APP.size},"sha256":"$sha256","certificate":"${"a".repeat(64)}",
            "whats_new":["Update the app from Settings","Queues open faster"]}"""
        }
        answer("GET app", """{"server":{${named(server)}},"offer":$offer,"newest_release":${newest?.let { "{${named(it)}}" }}}""")
        version?.let {
            val file = answer().addHeader("Content-Type", "application/vnd.android.package-archive").body(Buffer().write(APP))
            if (slowly) file.throttleBody(APP.size * 5L / 8, 1, TimeUnit.HOURS)
            answers["GET app/$it"] = file.build()
        }
    }

    fun answerPicture(call: String, picture: ByteArray, type: String = "image/jpeg") {
        answers[call] = answer().addHeader("Content-Type", type).body(Buffer().write(picture)).build()
    }

    private fun answer(code: Int = 200) = MockResponse.Builder().code(code).addHeader(API_VERSION_HEADER, "1")

    private fun json(body: String, code: Int = 200) = answer(code)
        .addHeader("Content-Type", "application/json")
        .body(body)
        .build()

    /** Cuts [call] off without an answer, as when the Wi-Fi is gone. */
    fun drop(call: String) {
        answers[call] = GONE
    }

    /** The server is gone, for the app's own question too. */
    fun cutOff() {
        cutOff = true
        keepContact()
    }

    fun comeBack() {
        cutOff = false
    }

    /** What the app does while it is on screen. */
    fun keepContact() {
        scope.launch { container.keepContact() }
    }

    fun count(call: String) = requests.count { it.first == call }

    /** The body of the last [call]. */
    fun sent(call: String): JsonObject = ApiJson.parseToJsonElement(requests.last { it.first == call }.second).jsonObject

    fun signOut() = container.session.end(ErrorCode.SignedOut)

    val address get() = "$HOST:${server.port}"

    private inner class ByPath : Dispatcher() {
        override fun dispatch(request: RecordedRequest): MockResponse {
            val call = "${request.method} ${request.url.encodedPath.substringAfter("/v1/")}"
            val body = request.body?.utf8().orEmpty()
            if (cutOff) return GONE
            if (call == "POST records") return records(ApiJson.parseToJsonElement(body).jsonObject["records"]!!.jsonArray.map { it.jsonObject })
            requests += call to body
            return answers[call] ?: MockResponse.Builder().code(500).addHeader(API_VERSION_HEADER, "1").body("{}").build()
        }
    }

    private fun records(records: List<JsonObject>): MockResponse {
        val results = records.map { record ->
            val (seq, key, kind) = listOf("seq", "key", "kind").map { record[it]!!.jsonPrimitive.content }
            val call = "POST records/$kind"
            requests += call to record["data"].toString()
            val answer = checkNotNull(answers[call]) { "No answer for $call" }
            if (answer.code >= 500) return answer
            val body = answer.body!!.let { Buffer().also(it::writeTo).readUtf8() }
            val result = if (answer.code == 200) "stored" else "refused"
            """{"seq":$seq,"key":"$key","result":"$result","body":$body}"""
        }
        return json("""{"results":$results,"through":${records.last()["seq"]}}""")
    }

    private fun preferences(context: Context, name: String) = PreferenceDataStoreFactory.create(scope = scope) {
        File(context.cacheDir, "test-shop-$name-${UUID.randomUUID()}.preferences_pb")
    }

    override fun close() {
        server.close()
        scope.cancel()
    }

    companion object {
        private val GONE = MockResponse.Builder().onResponseStart(SocketEffect.CloseSocket()).build()
        private val APP = ByteArray(2_400_000) { it.toByte() }
        val NOT_RECORDING = standing(recording = false)

        private fun standing(recording: Boolean) = """{"through":0,"revoked":false,"sign_in":"live","session":"live","recording":$recording,"methods_revision":2}"""

        const val HOST = "127.0.0.1"
        const val ME = """{"user":{"id":"u1","name":"Ana"},"phone":{"id":"p1","name":"Counter 1"},
            "shop":{"id":"s1","name":"Main St","currency":"PHP","time_zone":"Asia/Manila"}}"""
        const val CATALOGUE = """{"items":[
            {"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000,"asks_name":"optional"},
            {"id":"dry","name":"Regular dry","kind":"dryer","price_minor":6000,"asks_name":"optional"},
            {"id":"soap","name":"Detergent","kind":"product","price_minor":1500,"unit":"sachet","on_hand":22,"low":true,"below_zero":false},
            {"id":"soft","name":"Softener","kind":"product","price_minor":1200,"unit":"sachet","on_hand":9,"low":false,"below_zero":false},
            {"id":"shoe","name":"Shoe cleaning","kind":"service","price_minor":25000}
        ],"machines":[
            {"id":"w1","name":"Washer 1","kind":"washer"},
            {"id":"w2","name":"Washer 2","kind":"washer"},
            {"id":"d2","name":"Dryer 2","kind":"dryer"}
        ]}"""
        const val METHODS = """{"revision":2,"methods":[
            {"id":"card","version_id":"card-1","name":"Card","asks_reference":false},
            {"id":"gcash","version_id":"gcash-1","name":"GCash","asks_reference":true}]}"""

        /** The first made-up code of tests/fixtures/payment_qr.json. */
        const val CODE = "00020101021127800012com.p2pqrpay0111GXCHPHM2XXX02089996440303182170200000012345670411091700043215204601653036085802PH5908MA*** S.6010Davao City63049628"
        const val NUMBER = "0917 555 0123"
        const val CODED_METHODS = """{"revision":2,"methods":[
            {"id":"bpi","version_id":"bpi-1","name":"BPI","asks_reference":true,
             "code":{"content":"$CODE","kind":"personal","account_name":"MA*** S.","full_name":"MARIA SANTOS MADEUP","takes_amount":true}},
            {"id":"card","version_id":"card-1","name":"Card","asks_reference":false,"number":"$NUMBER"}]}"""
        const val MACHINE_STATES = """{"machines":[{"id":"w1","running":false},{"id":"w2","running":true},{"id":"d2","running":false}]}"""
        const val SHIFT = """{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"sales":[
            {"id":"sale3","ts_ms":1765803000000,"payment":"method","method":{"id":"gcash","name":"GCash"},"reference":"G1","total_minor":7500,"state":"recorded","lines":[
                {"item_id":"wash","item_name":"Regular wash","item_kind":"washer","quantity":1,"unit_price_minor":6000,"line_total_minor":6000},
                {"item_id":"soap","item_name":"Detergent","item_kind":"product","quantity":2,"unit_price_minor":750,"line_total_minor":1500}]},
            {"id":"sale2","ts_ms":1765802000000,"payment":"cash","total_minor":25000,"state":"void_pending","lines":[
                {"item_id":"shoe","item_name":"Shoe cleaning","item_kind":"service","quantity":1,"unit_price_minor":25000,"line_total_minor":25000}]},
            {"id":"sale1","ts_ms":1765801000000,"payment":"cash","total_minor":1200,"state":"void_rejected","lines":[
                {"item_id":"soft","item_name":"Softener","item_kind":"product","quantity":1,"unit_price_minor":1200,"line_total_minor":1200}]}
        ]}"""
        const val STOCK = """{"items":[
            {"id":"soap","name":"Detergent","unit":"sachet","on_hand":22,"low":true,"below_zero":false,"last_count_ms":1765800000000},
            {"id":"bleach","name":"Bleach","unit":"bottle","on_hand":-2,"low":true,"below_zero":true}
        ]}"""
        const val SALE = """{"id":"sale9","ts_ms":1765804000000,"payment":"cash","total_minor":7500,"state":"recorded","lines":[],"on_hand":{"soap":21},"order":{"id":"o9","number":27}}"""
        const val CLOSING = """{"shift":{"id":"shift1","opened_ms":1765800000000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"counted_minor":65500},
            "summary":{"expected_minor":66500,"difference_minor":-1000,"methods":[{"id":"gcash","name":"GCash","total_minor":7600}],"pending_voids":["sale2"]}}"""
        const val STOCKED = """{"entries":[],"on_hand":{"soap":26}}"""
        const val VOID = """{"id":"void1","sale_id":"sale3","reason":"Wrong item","ts_ms":1765804000000}"""

        fun refusal(code: String, message: String = "Refused") = """{"message":"$message","code":"$code"}"""
    }
}

/** What an order was sold with, when only how many matters. */
fun washAndDry(washes: Long, dries: Long) =
    listOf(SoldItem(ItemKind.Washer, "Wash", washes), SoldItem(ItemKind.Dryer, "Dry", dries)).filter { it.quantity > 0 }
