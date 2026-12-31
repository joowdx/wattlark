package app.wattlark.attendant.lock

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.device.open
import app.wattlark.attendant.json
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.sessionOf
import app.wattlark.attendant.ui.signin.SignInProblem
import app.wattlark.attendant.ui.signin.SignInViewModel
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.filterIsInstance
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.time.Duration.Companion.seconds

class OfflineSignInTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val offline get() = shop.container.offlineSignIn

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        shop.container.session.end(ErrorCode.SignedOut)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f013_as4_1_a_known_attendant_signs_in_without_the_server() = runTest(timeout = 20.seconds) {
        shop.server.enqueue(apiResponse(201, SIGNED_IN))
        signIn("secret")
        assertEquals("s1", shop.container.session.state.filterIsInstance<SessionState.Active>().first().token)
        while (!offline.knows("ana")) Thread.sleep(20)
        shop.container.session.end(ErrorCode.SignedOut)
        shop.server.close()

        val wrong = signIn("Secret")
        assertEquals(SignInProblem.WrongPassword, wrong.state.mapNotNull { it.problem }.first())
        assertFalse(shop.container.session.state.value is SessionState.Active)

        signIn("secret")
        val session = shop.container.session.state.filterIsInstance<SessionState.Active>().first()
        assertEquals(sessionOf(ANA, token = null, "si1", "k1").copy(gate = Gate.ChoosingPin), session)
    }

    @Test
    fun f013_as4_2_the_first_sign_in_on_a_tablet_needs_the_server() = runTest(timeout = 20.seconds) {
        offline.remember("ben", "secret", KEPT)
        shop.server.close()

        val signIn = signIn("secret")

        assertEquals(SignInProblem.FirstNeedsServer, signIn.state.mapNotNull { it.problem }.first())
        assertFalse(shop.container.session.state.value is SessionState.Active)
    }

    @Test
    fun f013_a_server_that_cannot_answer_does_not_stop_a_known_attendant() = runTest(timeout = 20.seconds) {
        offline.remember("ana", "secret", KEPT)
        shop.server.enqueue(apiResponse(503, """{"message":"Stopped","code":"audit_broken"}"""))

        signIn("secret")

        assertEquals("si1", shop.container.session.state.filterIsInstance<SessionState.Active>().first().signInId)
    }

    @Test
    fun f013_a_server_that_refuses_the_password_is_not_overruled() = runTest(timeout = 20.seconds) {
        offline.remember("ana", "secret", KEPT)
        shop.server.enqueue(apiResponse(401, """{"message":"wrong username or password","code":"bad_credentials"}"""))

        val signIn = signIn("secret")

        assertEquals(SignInProblem.Refused("wrong username or password"), signIn.state.mapNotNull { it.problem }.first())
        assertFalse(shop.container.session.state.value is SessionState.Active)
    }

    @Test
    fun f013_five_wrong_passwords_make_the_tablet_wait_longer_each_time() = runTest(timeout = 60.seconds) {
        offline.remember("ana", "secret", KEPT)

        repeat(4) { assertEquals(Tried.Wrong, offline.tryPassword("ana", "guess")) }
        listOf(60, 120, 240, 480, 900, 900).forEach { seconds ->
            assertEquals(Tried.Wait(seconds * 1_000L), offline.tryPassword("ana", "guess"))
            shop.tablet.elapsed += seconds * 1_000L - 1
            assertEquals("no password is tried during the wait", Tried.Wait(1), offline.tryPassword("ana", "secret"))
            shop.tablet.elapsed += 1
        }

        assertEquals(Tried.Right(ANA, "si1", "k1"), offline.tryPassword("ana", "secret"))
        assertEquals("the right password ends the count", Tried.Wrong, offline.tryPassword("ana", "guess"))
    }

    @Test
    fun f013_a_restart_begins_the_wait_again() = runTest(timeout = 60.seconds) {
        offline.remember("ana", "secret", KEPT)
        repeat(5) { offline.tryPassword("ana", "guess") }
        shop.tablet.elapsed += 59_000

        shop.tablet.restart()
        shop.tablet.elapsed = 10_000

        assertEquals(Tried.Wait(50_000), offline.tryPassword("ana", "secret"))
    }

    @Test
    fun f013_the_wait_is_counted_down_on_the_screen() = runTest(timeout = 20.seconds) {
        offline.remember("ana", "secret", KEPT)
        shop.server.close()
        repeat(5) { offline.tryPassword("ana", "guess") }

        assertEquals(SignInProblem.Wait(left = 60, of = 60), signIn("secret").state.mapNotNull { it.problem }.first())

        shop.tablet.elapsed += 58_000
        val signIn = signIn("secret")
        assertEquals(SignInProblem.Wait(left = 2, of = 2), signIn.state.mapNotNull { it.problem }.first())
        assertEquals(SignInProblem.Wait(left = 1, of = 2), signIn.state.first { (it.problem as? SignInProblem.Wait)?.left == 1L }.problem)
        signIn.state.first { it.problem == null }
    }

    @Test
    fun f013_neither_the_password_nor_a_hash_of_it_is_stored() = runTest(timeout = 20.seconds) {
        // Long enough not to turn up in the sealed text by chance.
        val signIn = KEPT.copy(signInKey = "a sign-in key")
        offline.remember("ana", "correct horse", signIn)

        // The test's tablet key changes nothing, so this is what is left without the Keystore.
        val stored = File(folder.root, "device.preferences_pb").readText().unsealed()

        val attendant = shop.container.deviceStore.attendants().single()
        assertTrue("the test looks where the attendant is kept", stored.contains(attendant.key.salt))
        assertFalse(stored.contains("correct horse"))
        assertFalse("the sign-in key is sealed", stored.contains(signIn.signInKey))
        // A right password shows only by opening the key; nothing here can be compared with it.
        assertEquals(KnownAttendant("ana", ANA, "si1", attendant.key), attendant)
        assertFalse(attendant.key == SecretKeys().seal(signIn.signInKey, "correct horse"))
    }

    @Test
    fun f013_a_full_tablet_tries_no_password() = runTest(timeout = 20.seconds) {
        assertEquals(Tried.Unknown, offline.tryPassword("ana", "secret"))
        offline.remember("ana", "secret", KEPT)
        shop.fillSettings()

        assertEquals(Tried.Full, offline.tryPassword("ana", "secret"))
    }

    @Test
    fun f013_the_sign_in_gets_its_session_when_the_server_is_back() = runTest(timeout = 20.seconds) {
        val asked = answering { apiResponse(201, """{"session_token":"s2","user":{"id":"u1","name":"Ana"},"idle_limit_ms":900000,"sign_in_id":"si1","sign_in_key":"k1"}""") }
        shop.container.session.start(sessionOf(ANA, token = null, "si1", "k1"))

        assertTrue("nothing is asked without a session", shop.container.call { me() } is ApiResult.Unreachable)
        assertTrue(shop.container.serverIsAway.first())
        assertTrue(asked.isEmpty())

        val contact = launch(Dispatchers.IO) { shop.container.keepContact() }
        val session = shop.container.session.state.filterIsInstance<SessionState.Active>().first { it.token != null }
        assertFalse(shop.container.serverIsAway.first())
        contact.cancel()

        assertEquals(sessionOf(ANA, "s2", "si1", "k1"), session)
        val request = asked.single { it.url.encodedPath.endsWith("/sessions/resumed") }
        assertEquals("phone-token", request.headers[AttendantApi.PHONE_HEADER])
        assertEquals("si1" to "k1", request.json()["sign_in_id"]!!.jsonPrimitive.content to request.json()["sign_in_key"]!!.jsonPrimitive.content)
    }

    @Test
    fun f013_a_sign_in_that_ended_meanwhile_signs_out_and_opens_no_more() = runTest(timeout = 20.seconds) {
        offline.remember("ana", "secret", KEPT)
        answering { apiResponse(401, """{"message":"Your password was reset.","code":"password_reset"}""") }
        shop.container.session.start(sessionOf(ANA, token = null, "si1", "k1"))

        val contact = launch(Dispatchers.IO) { shop.container.keepContact() }
        val ended = shop.container.session.state.filterIsInstance<SessionState.Ended>().first()
        contact.cancel()

        assertEquals(ErrorCode.PasswordReset, ended.reason)
        assertEquals(Tried.Unknown, offline.tryPassword("ana", "secret"))
    }

    @Test
    fun f013_a_reset_password_heard_from_the_server_opens_nothing_offline() = runTest(timeout = 20.seconds) {
        offline.remember("ana", "secret", KEPT)
        shop.container.session.start(sessionOf(ANA, "s1", "si1"))
        shop.server.enqueue(apiResponse(401, """{"message":"Your password was reset.","code":"password_reset"}"""))

        shop.container.call { me() }

        assertEquals(SessionState.Ended(ErrorCode.PasswordReset), shop.container.session.state.value)
        assertEquals(Tried.Unknown, offline.tryPassword("ana", "secret"))
    }

    /** The server answers contacts, and [resumed] to an offline sign-in. */
    /** The text with what is sealed in it as the test's tablet key opens it. */
    private fun String.unsealed() = this + Regex("[A-Za-z0-9+/]{40,}=*").findAll(this).joinToString("") { PlainCipher.open(it.value) }

    private fun answering(resumed: () -> MockResponse): List<RecordedRequest> {
        val asked = CopyOnWriteArrayList<RecordedRequest>()
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse {
                asked += request
                return when {
                    request.url.encodedPath.endsWith("/contact") ->
                        apiResponse(200, """{"through":0,"revoked":false,"sign_in":"live","session":"none","recording":true,"methods_revision":0}""")
                    request.url.encodedPath.endsWith("/sessions/resumed") -> resumed()
                    else -> apiResponse(500, "{}")
                }
            }
        }
        return asked
    }

    private fun signIn(password: String) = SignInViewModel(shop.container).apply {
        usernameChanged(" ana ")
        passwordChanged(password)
        signIn()
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
        val KEPT = SignIn("s1", ANA, idleLimitMs = 900_000, signInId = "si1", signInKey = "k1")
        const val SIGNED_IN = """{"session_token":"s1","user":{"id":"u1","name":"Ana"},"idle_limit_ms":900000,"sign_in_id":"si1","sign_in_key":"k1"}"""
    }
}
