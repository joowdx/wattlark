package app.wattlark.attendant.lock

import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.MainRule
import app.wattlark.attendant.Screen
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.Unfinished
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.sessionOf
import app.wattlark.attendant.ui.lock.LockViewModel
import app.wattlark.attendant.ui.signin.SignInViewModel
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class AppLockTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private val server = AttendantsServer()
    private lateinit var shop: TestShop
    private val container get() = shop.container

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        shop.server.dispatcher = server
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f013_as7_2_the_app_locks_after_the_idle_limit_without_a_touch() = runTest(timeout = 20.seconds) {
        shop.tablet.elapsed += LIMIT_MS - 1
        assertTrue(container.lock.used())
        shop.tablet.elapsed += LIMIT_MS - 1
        container.lock.whenDue()
        assertEquals(Screen.Home(ANA), container.shown())

        // What the app reads and sends by itself is not use.
        container.call { me() }
        container.contactUntil { server.count("POST contact") > 0 }
        shop.tablet.elapsed += 1
        container.lock.whenDue()

        assertEquals(Screen.Locked(ANA), container.shown())
    }

    @Test
    fun f013_a_touch_after_the_limit_locks_and_does_nothing_else() = runTest(timeout = 20.seconds) {
        shop.tablet.elapsed += LIMIT_MS

        assertFalse("the screen behind does not get the touch", container.lock.used())
        assertEquals(Screen.Locked(ANA), container.shown())
    }

    /** A screen reader's double tap is no touch, and neither is a keyboard. */
    @Test
    fun f013_opening_the_app_is_use_even_without_a_touch() = runTest(timeout = 60.seconds) {
        container.pins.choose("u1", "4826")
        server.accepts("u1", "Ana")
        shop.tablet.elapsed += LIMIT_MS
        container.lock.whenDue()

        LockViewModel(container, "u1").apply { "4826".forEach { digit(it.digitToInt()) } }
        container.screen.first { it is Screen.Home }
        container.lock.whenDue()
        assertEquals("after the PIN", Screen.Home(ANA), container.shown())

        shop.tablet.elapsed += LIMIT_MS
        container.lock.whenDue()
        SignInViewModel(container, attendant = "ana").apply { passwordChanged("secret") }.signIn()
        container.screen.first { it is Screen.ChoosePin }
        container.lock.whenDue()
        assertEquals("after the password", Screen.ChoosePin(ANA), container.shown())
    }

    @Test
    fun f013_a_pin_opens_only_the_session_of_its_attendant() = runTest(timeout = 20.seconds) {
        container.pins.choose("u1", "4826")
        val anas = LockViewModel(container, "u1")
        container.session.start(sessionOf(BEN, "ben-token", "sign-in-2").copy(gate = Gate.Locked))

        "4826".forEach { anas.digit(it.digitToInt()) }
        anas.state.first { !it.busy }

        assertEquals(Screen.Locked(BEN), container.shown())
    }

    @Test
    fun f013_as4_7_the_pin_opens_the_app_without_the_server() = runTest(timeout = 20.seconds) {
        container.pins.choose("u1", "4826")
        server.away = true
        shop.tablet.elapsed += LIMIT_MS
        container.lock.whenDue()

        LockViewModel(container, "u1").apply { "4826".forEach { digit(it.digitToInt()) } }

        assertEquals(Screen.Home(ANA), container.screen.first { it is Screen.Home })
        assertEquals("session-token", container.session.token)
    }

    /** The server is away while the shop's data is rebuilt, and then knows the tablet and the sign-in as before. */
    @Test
    fun f017_as3_3_after_a_rebuild_the_same_attendant_goes_on_with_the_same_pin() = runTest(timeout = 20.seconds) {
        container.pins.choose("u1", "4826")
        server.away = true
        shop.tablet.elapsed += LIMIT_MS
        container.lock.whenDue()
        server.away = false
        container.contactUntil { server.count("POST contact") > 0 }

        assertEquals(Screen.Locked(ANA), container.shown())
        LockViewModel(container, "u1").apply { "4826".forEach { digit(it.digitToInt()) } }

        assertEquals(Screen.Home(ANA), container.screen.first { it is Screen.Home })
        assertEquals("session-token", container.session.token)
        assertEquals("nobody signed in again", 0, server.count("POST sessions"))
    }

    @Test
    fun f013_as7_7_days_later_ana_is_still_signed_in_and_types_her_pin() = runTest(timeout = 20.seconds) {
        container.pins.choose("u1", "4826")
        container.waitUntil { container.deviceStore.session() != null }
        shop.tablet.restart()

        val opened = shop.started()

        assertEquals(Screen.Locked(ANA), opened.shown())
        assertEquals(sessionOf(ANA, "session-token", "sign-in-1").copy(gate = Gate.Locked), opened.session.active)
        assertEquals(5, opened.pins.triesLeft("u1"))
    }

    @Test
    fun f013_as7_8_the_owner_ends_the_session_while_the_app_is_locked() = runTest(timeout = 60.seconds) {
        val reasons = listOf("disabled" to ErrorCode.Disabled, "password_reset" to ErrorCode.PasswordReset)
        for ((told, reason) in reasons) {
            container.session.start(sessionOf(ANA, "session-token", "sign-in-1"))
            container.offlineSignIn.remember("ana", "secret", SignIn("s1", ANA, LIMIT_MS, "sign-in-1", "k1"))
            container.pins.choose("u1", "4826")
            container.lock.now()
            server.session = told

            container.contactUntil { container.session.state.value == SessionState.Ended(reason) }

            assertEquals(Screen.SignIn(reason), container.shown())
            container.waitUntil { !container.offlineSignIn.knows("ana") }
            container.waitUntil { container.pins.triesLeft("u1") == null }
        }
    }

    @Test
    fun f013_as7_8_a_revoked_tablet_goes_back_to_its_enrolment() = runTest(timeout = 20.seconds) {
        container.lock.now()
        server.revoked = true

        container.contactUntil { container.session.active == null }

        assertEquals(Screen.Enrol(ErrorCode.Revoked), container.screen.first { it is Screen.Enrol })
    }

    @Test
    fun f013_a_shift_closed_here_keeps_its_summary_on_the_screen() = runTest(timeout = 20.seconds) {
        server.session = "shift_closed"

        container.contactUntil { server.count("POST contact") > 1 }

        assertEquals(Screen.Home(ANA), container.shown())
    }

    @Test
    fun f013_as7_9_what_waits_is_sent_while_the_app_is_locked() = runTest(timeout = 20.seconds) {
        server.away = true
        shop.hasOpenShift()
        assertTrue(container.record(Entry.ShiftOpened(floatMinor = 0)) is Recorded)
        val waiting = container.records.records.first().size
        container.lock.now()
        server.away = false

        container.contactUntil { server.count("POST records") > 0 }

        assertEquals(1, waiting)
        assertEquals(Screen.Locked(ANA), container.shown())
    }

    @Test
    fun f013_a_session_signed_out_without_the_server_is_ended_there_later() = runTest(timeout = 20.seconds) {
        server.away = true
        container.contactUntil { container.isAway() }
        container.signOut()
        assertEquals(Screen.SignIn(ErrorCode.SignedOut), container.shown())
        server.away = false

        container.contactUntil { server.count("DELETE sessions/current") > 0 }

        val request = server.asked.single { it.method == "DELETE" }
        assertEquals("Bearer session-token", request.headers["Authorization"])
        container.waitUntil { container.deviceStore.sessionsToEnd().isEmpty() }
    }

    @Test
    fun f013_as7_6_someone_else_signs_in_and_the_first_one_is_signed_out() = runTest(timeout = 20.seconds) {
        container.pins.choose("u2", "1357")
        container.lock.now()
        server.accepts("u2", "Ben")

        signIn("ben").signIn()

        assertEquals(Screen.Home(BEN), container.screen.first { it is Screen.Home })
        assertEquals("u2-token", container.session.token)
    }

    @Test
    fun f013_as7_6_an_unfinished_sale_is_cleared_only_after_a_yes() = runTest(timeout = 20.seconds) {
        container.pins.choose("u2", "1357")
        container.mark(Unfinished.Sale, isThere = true)
        container.lock.now()
        server.accepts("u2", "Ben")

        val bens = signIn("ben")
        bens.signIn()
        assertEquals("Ana", bens.state.mapNotNull { it.clearsSaleOf }.first())
        assertEquals(Screen.Locked(ANA), container.shown())

        bens.keepSale()
        assertNull(bens.state.value.clearsSaleOf)
        assertEquals(Screen.Locked(ANA), container.shown())

        bens.passwordChanged("secret")
        bens.signIn()
        bens.state.first { it.clearsSaleOf != null }
        bens.clearSale()
        assertEquals(Screen.Home(BEN), container.screen.first { it is Screen.Home })
    }

    /** The server ends it as soon as it accepts the other's password. */
    @Test
    fun f013_a_session_that_the_server_replaced_gets_another_token() = runTest(timeout = 20.seconds) {
        container.lock.now()
        server.session = "replaced"

        container.contactUntil { container.session.token == "resumed-token" }

        assertEquals(Screen.Locked(ANA), container.shown())
    }

    @Test
    fun f013_a_wrong_password_of_someone_else_leaves_the_first_one_signed_in() = runTest(timeout = 20.seconds) {
        container.lock.now()

        val bens = signIn("ben")
        bens.signIn()
        bens.state.mapNotNull { it.problem }.first()

        assertEquals("session-token", container.session.token)
        assertEquals(Screen.Locked(ANA), container.shown())
    }

    private fun signIn(username: String) = SignInViewModel(container).apply {
        usernameChanged(username)
        passwordChanged("secret")
    }

    private suspend fun AppContainer.shown() = screen.first { it != Screen.Loading }

    private suspend fun AppContainer.contactUntil(done: suspend () -> Boolean) {
        val contact = CoroutineScope(Dispatchers.IO).launch { keepContact() }
        waitUntil(done)
        contact.cancel()
    }

    private suspend fun AppContainer.waitUntil(done: suspend () -> Boolean) {
        while (!done()) {
            currentCoroutineContext().ensureActive()
            Thread.sleep(20)
        }
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
        val BEN = Ref("u2", "Ben")
        val LIMIT_MS = 15.minutes.inWholeMilliseconds
    }
}
