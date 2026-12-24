package app.wattlark.attendant.lock

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.PlainPinKey
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.device.TokenCipher
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.ui.lock.ChoosePinViewModel
import app.wattlark.attendant.ui.lock.LockViewModel
import app.wattlark.attendant.ui.lock.PinProblem
import app.wattlark.attendant.ui.lock.PinStep
import app.wattlark.attendant.ui.signin.SignInProblem
import app.wattlark.attendant.ui.signin.SignInViewModel
import java.security.GeneralSecurityException
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class PinTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private val server = AttendantsServer()
    private lateinit var shop: TestShop
    private val container get() = shop.container
    private val pins get() = container.pins

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        shop.server.dispatcher = server
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f013_as7_4_five_wrong_pins_in_a_row_leave_only_the_password() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        assertEquals(TriedPin.Wrong(left = 4), pins.tryPin("u1", "0000"))
        assertEquals(TriedPin.Wrong(left = 3), pins.tryPin("u1", "0001"))
        assertEquals(TriedPin.Wrong(left = 2), pins.tryPin("u1", "0002"))

        val restarted = shop.started().pins
        assertEquals(2, restarted.triesLeft("u1"))
        assertEquals(TriedPin.Wrong(left = 1), restarted.tryPin("u1", "0003"))
        assertEquals(TriedPin.Wrong(left = 0), restarted.tryPin("u1", "0004"))

        assertEquals("the right one comes too late", TriedPin.Wrong(left = 0), restarted.tryPin("u1", "4826"))
        assertEquals(0, shop.started().pins.triesLeft("u1"))
    }

    @Test
    fun f013_the_right_pin_ends_the_row_of_wrong_ones() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        repeat(4) { pins.tryPin("u1", "0000") }

        assertEquals(TriedPin.Right, pins.tryPin("u1", "4826"))
        assertEquals(TriedPin.Wrong(left = 4), pins.tryPin("u1", "0000"))
    }

    @Test
    fun f013_a_full_tablet_tries_no_pin() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        shop.fillSettings()

        assertEquals(TriedPin.Full, pins.tryPin("u1", "4826"))
        assertEquals(ChosenPin.Full, pins.choose("u1", "1111"))
    }

    /** Then the PIN is no use, and the password is: nobody is kept out of the shop by it. */
    @Test
    fun f013_a_tablet_whose_key_is_broken_opens_with_the_password() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        val broken = shop.started(pinKey = { throw GeneralSecurityException("no Keystore") })
        broken.session.state.first { it is SessionState.Active }

        val lock = LockViewModel(broken, "u1")
        lock.type("4826")
        assertEquals(PinProblem.NoPin, lock.state.mapNotNull { it.problem }.first())

        broken.session.move(to = Gate.ChoosingPin)
        val choosing = ChoosePinViewModel(broken, "u1")
        repeat(2) { choosing.type("7391") }
        broken.session.state.first { (it as? SessionState.Active)?.gate == Gate.Open }
    }

    @Test
    fun f013_a_tablet_that_can_seal_nothing_opens_with_the_password() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        val broken = shop.started(cipher = SealsNothing)

        assertEquals(TriedPin.NoKey, broken.pins.tryPin("u1", "4826"))
        assertEquals(ChosenPin.NoKey, broken.pins.choose("u1", "7391"))
        broken.serverSession.endLater("a token")
    }

    @Test
    fun f013_as7_5_after_the_password_ana_chooses_a_new_pin() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        container.lock.now()
        server.accepts("u1", "Ana")

        SignInViewModel(container, attendant = "ana").apply { passwordChanged("secret") }.signIn()
        assertEquals("u1-token", sessionWith(Gate.ChoosingPin).token)

        val choosing = ChoosePinViewModel(container, "u1")
        assertEquals(PinStep.Choose, choosing.state.value.step)
        choosing.type("7391")
        assertEquals(PinStep.Again, choosing.state.value.step)
        choosing.type("7391")
        sessionWith(Gate.Open)

        assertEquals(TriedPin.Right, pins.tryPin("u1", "7391"))
        assertEquals("the old one is gone", TriedPin.Wrong(left = 4), pins.tryPin("u1", "4826"))
    }

    @Test
    fun f013_as7_5_the_password_opens_without_the_server_too() = runTest(timeout = 60.seconds) {
        remember("ana", "secret")
        pins.choose("u1", "4826")
        container.lock.now()
        server.away = true

        SignInViewModel(container, attendant = "ana").apply { passwordChanged("secret") }.signIn()

        assertNull(sessionWith(Gate.ChoosingPin).token)
    }

    @Test
    fun f013_two_different_pins_begin_the_choice_again() = runTest(timeout = 60.seconds) {
        container.session.move(to = Gate.ChoosingPin)
        val choosing = ChoosePinViewModel(container, "u1")
        choosing.type("7391")
        choosing.type("7392")

        assertEquals(PinStep.Choose, choosing.state.value.step)
        assertEquals(PinProblem.NotTheSame, choosing.state.value.problem)
        assertNull(pins.triesLeft("u1"))
        choosing.digit(1)
        assertNull("the next digit clears the message", choosing.state.value.problem)
    }

    @Test
    fun f013_as7_10_lock_locks_at_once_and_change_pin_asks_the_current_one_first() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        container.lock.now()
        sessionWith(Gate.Locked)
        LockViewModel(container, "u1").type("4826")
        sessionWith(Gate.Open)

        container.session.move(to = Gate.ChangingPin)
        val changing = ChoosePinViewModel(container, "u1")
        assertEquals(PinStep.Current, changing.state.value.step)
        changing.type("0000")
        assertEquals(PinProblem.Wrong(left = 4), changing.state.mapNotNull { it.problem }.first())
        assertEquals(PinStep.Current, changing.state.value.step)

        changing.type("4826")
        changing.state.first { it.step == PinStep.Choose }
        changing.type("7391")
        changing.type("7391")
        sessionWith(Gate.Open)
        assertEquals(TriedPin.Right, pins.tryPin("u1", "7391"))
    }

    @Test
    fun f013_five_wrong_pins_while_changing_it_lock_the_app() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        repeat(4) { pins.tryPin("u1", "0000") }
        container.session.move(to = Gate.ChangingPin)

        ChoosePinViewModel(container, "u1").type("0000")

        sessionWith(Gate.Locked)
        assertEquals(0, pins.triesLeft("u1"))
    }

    @Test
    fun f013_sc010_only_the_pin_or_the_password_of_its_attendant_opens_the_app() = runTest(timeout = 60.seconds) {
        remember("ana", "secret")
        pins.choose("u1", "4826")
        pins.choose("u2", "1357")
        container.lock.now()

        for (away in listOf(false, true)) {
            server.away = away
            val lock = LockViewModel(container, "u1")
            lock.type("1357")
            assertTrue(lock.state.mapNotNull { it.problem }.first() is PinProblem.Wrong)
            val password = SignInViewModel(container, attendant = "ana").apply { passwordChanged("guess") }
            password.signIn()
            val problem = password.state.mapNotNull { it.problem }.first()
            assertTrue(problem is SignInProblem.Refused || problem is SignInProblem.WrongPassword)
            assertEquals("away = $away", Gate.Locked, container.session.active?.gate)
        }

        LockViewModel(container, "u1").type("4826")
        sessionWith(Gate.Open)
    }

    @Test
    fun f013_no_pin_can_be_read_in_what_is_stored_or_sent() = runTest(timeout = 60.seconds) {
        pins.choose("u1", "4826")
        container.lock.now()
        LockViewModel(container, "u1").type("4826")
        sessionWith(Gate.Open)

        val kept = container.deviceStore.pins().single()
        assertFalse(ApiJson.encodeToString(kept).contains("4826"))
        assertTrue(server.asked.none { it.body?.utf8().orEmpty().contains("4826") })

        val elsewhere = PinStore(container.deviceStore, PlainPinKey("another tablet"))
        assertNotEquals("ten thousand guesses need this tablet's own key", TriedPin.Right, elsewhere.tryPin("u1", "4826"))
    }

    @Test
    fun f013_two_attendants_may_have_the_same_pin() = runTest(timeout = 60.seconds) {
        assertEquals(ChosenPin.Kept, pins.choose("u1", "4826"))
        assertEquals(ChosenPin.Kept, pins.choose("u2", "4826"))

        val (anas, bens) = container.deviceStore.pins()
        assertNotEquals("nor does the tablet show it", anas.check, bens.check)
        assertEquals(TriedPin.Right, pins.tryPin("u2", "4826"))
    }

    private suspend fun remember(username: String, password: String) =
        container.offlineSignIn.remember(username, password, SignIn("s1", Ref("u1", "Ana"), 900_000, "si1", "k1"))

    private suspend fun sessionWith(gate: Gate) =
        container.session.state.mapNotNull { it as? SessionState.Active }.first { it.gate == gate }

    private fun LockViewModel.type(pin: String) = pin.forEach { digit(it.digitToInt()) }

    private fun ChoosePinViewModel.type(pin: String) = pin.forEach { digit(it.digitToInt()) }

    /** What an earlier key sealed is still read. */
    private object SealsNothing : TokenCipher by PlainCipher {
        override fun seal(plain: ByteArray): ByteArray = throw GeneralSecurityException("no Keystore")
    }
}
