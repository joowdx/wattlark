package app.wattlark.attendant.device

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.MainRule
import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.PlainPinKey
import app.wattlark.attendant.Screen
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.NOW_HEADER
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.api.httpsServer
import app.wattlark.attendant.api.pin
import app.wattlark.attendant.api.selfSigned
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.sessionOf
import app.wattlark.attendant.ui.enrol.EnrolLink
import app.wattlark.attendant.ui.enrol.EnrolMode
import app.wattlark.attendant.ui.enrol.EnrolProblem
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.signin.SignInProblem
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.update.FakeInstaller
import app.wattlark.attendant.update.FakePackages
import app.wattlark.attendant.update.UpdateDownload
import app.wattlark.attendant.update.UpdateStore
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import mockwebserver3.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import kotlin.time.Duration.Companion.seconds

class EnrolmentTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private val certificate = selfSigned()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val disk = MemoryRecordStore.Disk()
    private val tablet = FakeTablet()
    private lateinit var server: MockWebServer
    private lateinit var address: ServerAddress
    private lateinit var container: AppContainer

    @Before
    fun setUp() {
        server = httpsServer(certificate)
        address = ServerAddress(HOST, server.port, certificate.pin())
        val data = PreferenceDataStoreFactory.create(scope = scope) { File(folder.root, "device.preferences_pb") }
        val display = PreferenceDataStoreFactory.create(scope = scope) { File(folder.root, "display.preferences_pb") }
        val update = PreferenceDataStoreFactory.create(scope = scope) { File(folder.root, "update.preferences_pb") }
        val records = MemoryRecordStore(disk)
        container = AppContainer(
            DeviceStore(data, PlainCipher),
            DisplayStore(display),
            records,
            records,
            PhotoFiles(File(folder.root, "photos"), PlainCipher),
            records,
            PhotoFiles(File(folder.root, "service-photos"), PlainCipher),
            PhotoFiles(File(folder.root, "small-photos"), PlainCipher),
            tablet,
            PlainPinKey(),
            UpdateStore(update),
            UpdateDownload(File(folder.root, "update")),
            FakePackages(),
            FakeInstaller(),
            appVersion = 3,
            scope = scope,
        )
    }

    @After
    fun tearDown() {
        server.close()
        scope.cancel()
    }

    private suspend fun shown() = container.screen.first { it != Screen.Loading }

    @Test
    fun as7_2_unenrolled_app_shows_enrolment() = runTest(timeout = 20.seconds) {
        assertEquals(Screen.Enrol(reason = null), shown())

        enrolled()
        server.enqueue(apiResponse(401, error("not_enrolled")))
        signIn().state.first { !it.busy }

        assertEquals(Screen.Enrol(ErrorCode.NotEnrolled), shown())
        assertEquals("phone-token", server.takeRequest().headers[AttendantApi.PHONE_HEADER])
        assertNull(container.deviceStore.server.first())
        assertNull(container.deviceStore.deviceToken())
    }

    @Test
    fun revoked_phone_returns_to_enrolment() = runTest(timeout = 20.seconds) {
        enrolled()
        container.session.start(sessionOf(ANA, "session-token", "sign-in-1"))
        assertEquals(Screen.Home(ANA), shown())
        server.enqueue(apiResponse(401, error("revoked")))

        val result = container.call { me() }

        assertEquals(ErrorCode.Revoked, (result as ApiResult.Refused).code)
        assertEquals(Screen.Enrol(ErrorCode.Revoked), shown())
        assertEquals(SessionState.Ended(ErrorCode.Revoked), container.session.state.value)
        assertNull(container.deviceStore.server.first())
    }

    @Test
    fun scanned_code_enrols_the_phone() = runTest(timeout = 20.seconds) {
        server.enqueue(apiResponse(201, ENROLMENT))

        EnrolViewModel(container).scanned("wattlark://enrol?h=$HOST:${server.port}&c=ABCD-EFGH&p=${certificate.pin()}")

        assertEquals(Screen.SignIn(reason = null), container.screen.first { it is Screen.SignIn })
        assertEquals(address, container.deviceStore.server.first())
        assertEquals(EnrolledPhone("p1", "Counter 1", Ref("s1", "Main St")), container.deviceStore.phone.first())
        assertEquals("phone-token", container.deviceStore.deviceToken())
        val body = server.takeRequest().json()
        assertEquals("ABCD-EFGH", body["code"]!!.jsonPrimitive.content)
        assertEquals(3, body["app_version"]!!.jsonPrimitive.int)
    }

    @Test
    fun typed_address_shows_the_fingerprint_before_redeeming() = runTest(timeout = 20.seconds) {
        val enrol = EnrolViewModel(container)
        enrol.typeInstead()
        enrol.addressChanged("$HOST:${server.port}")
        enrol.codeChanged("abcd efgh")

        enrol.checkServer()

        val confirm = enrol.state.first { it.mode == EnrolMode.Confirm }
        assertEquals(certificate.pin().chunked(4), confirm.fingerprint)
        assertEquals(0, server.requestCount)

        server.enqueue(apiResponse(201, ENROLMENT))
        enrol.fingerprintMatches()

        container.screen.first { it is Screen.SignIn }
        assertEquals("ABCD-EFGH", server.takeRequest().json()["code"]!!.jsonPrimitive.content)
        assertEquals(address, container.deviceStore.server.first())
    }

    @Test
    fun used_code_is_refused_and_the_phone_stays_unenrolled() = runTest(timeout = 20.seconds) {
        server.enqueue(apiResponse(409, error("code_used")))
        val enrol = EnrolViewModel(container)

        enrol.scanned("wattlark://enrol?h=$HOST:${server.port}&c=ABCD-EFGH&p=${certificate.pin()}")

        assertEquals(EnrolProblem.CodeUsed, enrol.state.first { it.problem != null }.problem)
        assertEquals(Screen.Enrol(reason = null), shown())
    }

    @Test
    fun owner_login_is_refused_and_the_phone_stays_enrolled() = runTest(timeout = 20.seconds) {
        enrolled()
        server.enqueue(apiResponse(403, error("owner_account")))

        val signIn = signIn()

        assertEquals(SignInProblem.OwnerAccount, signIn.state.first { it.problem != null }.problem)
        assertEquals(Screen.SignIn(reason = null), shown())
    }

    @Test
    fun a_wrong_password_ends_no_session() = runTest(timeout = 20.seconds) {
        enrolled()
        server.enqueue(apiResponse(401, error("bad_credentials")))

        val signIn = signIn()

        assertTrue(signIn.state.first { it.problem != null }.problem is SignInProblem.Refused)
        assertEquals(Screen.SignIn(reason = null), shown())
    }

    @Test
    fun signed_in_attendant_reaches_home() = runTest(timeout = 20.seconds) {
        enrolled()
        container.pins.choose("u1", "4826")
        server.enqueue(apiResponse(201, """{"session_token":"s1","user":{"id":"u1","name":"Ana"},"idle_limit_ms":900000,
            "sign_in_id":"si1","sign_in_key":"k1"}"""))

        signIn()

        assertEquals(Screen.Home(ANA), container.screen.first { it is Screen.Home })
        assertEquals("s1", container.session.token)
    }

    @Test
    fun f013_records_of_an_earlier_enrolment_keep_their_own_token() = runTest(timeout = 20.seconds) {
        enrolled()
        val first = container.records.enrolments().single()
        container.records.add(first, newRecord("a1"), RecordState.Waiting)

        container.enrol(address, Enrolment("p2", "new-token", "Counter 1", Ref("s1", "Main St")))
        assertEquals(listOf("phone-token", "new-token"), container.records.enrolments().map { it.token })

        container.records.sent(container.records.records.first().single())
        container.enrol(address, Enrolment("p3", "newest-token", "Counter 1", Ref("s1", "Main St")))
        assertEquals(listOf("newest-token"), container.records.enrolments().map { it.token })
        assertEquals("p3", container.deviceStore.phone.first()?.id)
    }

    @Test
    fun f013_as5_3_records_outlive_sign_out_a_revoke_and_a_new_enrolment() = runTest(timeout = 20.seconds) {
        enrolled()
        container.session.start(sessionOf(ANA, "session-token", "sign-in-1"))
        waits("a1")
        val sent = CopyOnWriteArrayList<Pair<String?, List<String>>>()
        answering { request ->
            if (request.url.encodedPath.endsWith("/records")) {
                sent += request.headers[AttendantApi.PHONE_HEADER] to request.keys()
                apiResponse(200, storedAll(request))
            } else {
                apiResponse(401, error("revoked"))
            }
        }
        container.signOut()
        assertEquals(1, container.records.records.first().size)

        container.session.start(sessionOf(ANA, "session-token", "sign-in-1"))
        container.call { me() }
        assertEquals(Screen.Enrol(ErrorCode.Revoked), shown())
        assertEquals(1, container.records.records.first().size)

        container.enrol(address, Enrolment("p2", "new-token", "Counter 1", Ref("s1", "Main St")))
        waits("a2")
        container.sendInBackground()

        assertEquals(0, container.records.records.first().size)
        assertEquals(listOf("phone-token" to listOf("a1"), "new-token" to listOf("a2")), sent.toList())
        assertEquals("the old one is empty", listOf("new-token"), container.records.enrolments().map { it.token })
    }

    @Test
    fun f013_as5_3_what_an_earlier_server_does_not_take_does_not_keep_the_bar_up() = runTest(timeout = 20.seconds) {
        enrolled()
        waits("a1")
        container.enrol(address, Enrolment("p2", "new-token", "Counter 1", Ref("s1", "Main St")))
        answering { if (it.headers[AttendantApi.PHONE_HEADER] == "phone-token") apiResponse(503, "{}") else apiResponse(200, storedAll(it)) }

        val contact = launch { container.keepContact() }
        val asked = withContext(Dispatchers.IO) { generateSequence { server.takeRequest() }.first { it.url.encodedPath.endsWith("/contact") } }
        assertEquals("only its own records", 0, asked.json()["waiting"]!!.jsonPrimitive.int)
        withContext(Dispatchers.IO) { Thread.sleep(300) }

        assertEquals(ServerState.Here, container.contact.state.value)
        assertEquals("still kept", 1, container.records.records.first().size)
        assertEquals(listOf("phone-token", "new-token"), container.records.enrolments().map { it.token })
        contact.cancel()
    }

    @Test
    fun f013_a_full_tablet_is_not_enrolled() = runTest(timeout = 20.seconds) {
        disk.full = true
        server.enqueue(apiResponse(201, ENROLMENT))
        val enrol = EnrolViewModel(container)

        enrol.scanned("wattlark://enrol?h=$HOST:${server.port}&c=ABCD-EFGH&p=${certificate.pin()}")

        assertEquals(EnrolProblem.TabletFull, enrol.state.first { it.problem != null }.problem)
        assertEquals(Screen.Enrol(reason = null), shown())
    }

    @Test
    fun f013_an_enrolled_tablet_makes_contact_and_learns_the_time() = runTest(timeout = 20.seconds) {
        enrolled()
        container.records.add(container.records.enrolments().single(), newRecord("a1"), RecordState.Waiting)
        // What waits is sent at the same time, and may come first.
        server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest) = if (request.url.encodedPath.endsWith("/contact")) {
                apiResponse(200, """{"through":0,"revoked":false,"sign_in":"none","session":"none","recording":true,"methods_revision":0}""")
                    .newBuilder().addHeader(NOW_HEADER, "1798084800000").build()
            } else {
                apiResponse(503, "{}")
            }
        }

        val contact = launch { container.keepContact() }
        val request = withContext(Dispatchers.IO) { generateSequence { server.takeRequest() }.first { it.url.encodedPath.endsWith("/contact") } }
        assertEquals(ServerState.Sending, container.contact.state.first { it != ServerState.Here })
        contact.cancel()

        assertEquals("/api/attendant/v1/contact", request.url.encodedPath)
        assertEquals("phone-token", request.headers[AttendantApi.PHONE_HEADER])
        assertEquals(1, request.json()["waiting"]!!.jsonPrimitive.int)
        assertEquals(MadeTime(1_798_084_800_000, certain = true), container.clock.now())
    }

    @Test
    fun only_a_full_enrolment_link_is_accepted() {
        val pin = certificate.pin()

        assertEquals(
            EnrolLink(ServerAddress("192.168.1.10", 8721, pin), "ABCD-EFGH"),
            EnrolLink.parse("wattlark://enrol?h=192.168.1.10:8721&c=abcdefgh&p=${pin.uppercase()}"),
        )
        assertNull(EnrolLink.parse("https://enrol?h=192.168.1.10:8721&c=ABCD-EFGH&p=$pin"))
        assertNull(EnrolLink.parse("wattlark://enrol?h=192.168.1.10:8721&c=ABCD-EFGH"))
        assertNull(EnrolLink.parse("wattlark://enrol?h=192.168.1.10:8721&c=ABCD-EFGH&p=${pin.drop(2)}"))
        assertNull(EnrolLink.parse("wattlark://enrol?c=ABCD-EFGH&p=$pin"))
    }

    private suspend fun enrolled() {
        container.enrol(address, Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")))
        assertEquals(Screen.SignIn(reason = null), shown())
    }

    private suspend fun waits(key: String) = container.records.add(container.records.enrolments().last(), newRecord(key), RecordState.Waiting)

    /** Contact is always answered; [records] answers what is sent. */
    private fun answering(records: (RecordedRequest) -> MockResponse) {
        server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest) = if (request.url.encodedPath.endsWith("/contact")) {
                apiResponse(200, """{"through":0,"revoked":false,"sign_in":"none","session":"none","recording":true,"methods_revision":0}""")
            } else {
                records(request)
            }
        }
    }

    private fun RecordedRequest.sent() = json()["records"]!!.jsonArray.map { it.jsonObject }

    private fun RecordedRequest.keys() = sent().map { it["key"]!!.jsonPrimitive.content }

    private fun storedAll(request: RecordedRequest): String {
        val results = request.sent().map { """{"seq":${it["seq"]},"key":${it["key"]},"result":"held","body":{}}""" }
        return """{"results":$results,"through":${request.sent().last()["seq"]}}"""
    }

    private fun signIn() = SignInViewModel(container).apply {
        usernameChanged("ana")
        passwordChanged("secret")
        signIn()
    }

    private fun error(code: String) = """{"message":"Refused: $code","code":"$code"}"""

    private fun RecordedRequest.json() = ApiJson.parseToJsonElement(body!!.utf8()).jsonObject

    private companion object {
        val ANA = Ref("u1", "Ana")
        const val ENROLMENT = """{"phone_id":"p1","phone_token":"phone-token","phone_name":"Counter 1","shop":{"id":"s1","name":"Main St"}}"""
    }
}
