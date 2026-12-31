package app.wattlark.attendant

import android.graphics.Rect
import android.os.SystemClock
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.lock.ChosenPin
import app.wattlark.attendant.session.Gate
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.TimeSource
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The PIN lock on the screen (013 US7). */
@RunWith(AndroidJUnit4::class)
class LockTest : ScreenTest() {
    private val device = InstrumentationRegistry.getInstrumentation()

    @Test
    fun f013_as7_1_the_first_sign_in_on_this_tablet_chooses_a_pin_typed_twice() {
        accept("u1", "Ana")
        shop.signOut()
        showApp()
        signIn("ana")

        see("Choose a PIN")
        see("It opens this tablet when it locks.")
        type("482")
        see(hasContentDescription("3 of 4 typed"))
        tap(hasContentDescription("Delete the last digit"))
        see(hasContentDescription("2 of 4 typed"))
        type("26")
        see("Type it again")
        type("4827")
        see("The two PINs are not the same.")
        type("4826")
        see("Type it again")
        type("4826")

        see(spoken("Detergent"))
        assertEquals(5, runBlocking { shop.container.pins.triesLeft("u1") })
    }

    @Test
    fun f013_as7_3_the_right_pin_brings_back_the_screen_and_what_was_typed() {
        choosePin("u1")
        showApp()
        tap(spoken("Detergent"))
        openTab("Stock")
        tap(button("Count the shelf"))
        type("Counted Detergent (sachet)", "20")

        shop.container.lock.now()
        see("Type your PIN")
        type("0000")
        see("Wrong PIN. 4 tries left.")
        type(PIN)

        see(field("Counted Detergent (sachet)")).assertTextContains("20")
        tap(spoken("Back to stock"))
        openTab("Sell")
        see(button("Pay"))
    }

    @Test
    fun f013_the_lock_screen_says_nothing_of_the_shops_sales_and_stock() {
        choosePin("u1")
        shop.keepContact()
        shop.answer("POST contact", TestShop.NOT_RECORDING)
        showApp()
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see(button("Confirm"))

        shop.container.lock.now()
        see("Type your PIN")
        see("Ana")
        val bar = see(hasText("The server is not recording")).fetchSemanticsNode()

        assertFalse("the bar opens nothing", bar.config.any { it.key.name == "OnClick" })
        gone(button("Confirm"))
        val words = everyWord()
        for (told in listOf("₱", "Detergent", "Total", "Cash", "sachet", "hift")) {
            assertTrue("\"$told\" in $words", words.none { told in it })
        }
    }

    @Test
    fun f013_as7_4_after_five_wrong_pins_only_the_password_is_asked_for() {
        choosePin("u1")
        showApp()
        shop.container.lock.now()
        for (left in 4 downTo 2) {
            type("0000")
            see("Wrong PIN. $left tries left.")
        }
        type("0000")
        see("Wrong PIN. 1 try left.")
        type("0000")

        see("Too many wrong PINs. Type your password.")
        gone(key(0))

        accept("u1", "Ana")
        tap(button("Use password"))
        type("Password", "a-test-password")
        tap(button("Unlock"))
        see("Choose a PIN")
    }

    @Test
    fun f013_as7_6_someone_else_signs_in() {
        choosePin("u1")
        choosePin("u2")
        accept("u2", "Ben")
        showApp()
        see(spoken("Account, Ana"))
        shop.container.lock.now()

        tap(button("Someone else"))
        see(field("Username"))
        tap(spoken("Back to the PIN"))
        see("Type your PIN")

        tap(button("Someone else"))
        signIn("ben")

        compose.waitUntil(WAIT_MS) { shop.container.session.active?.user == Ref("u2", "Ben") }
        see(spoken("Detergent"))
    }

    @Test
    fun f013_as7_6_an_unfinished_sale_is_cleared_after_a_yes() {
        choosePin("u1")
        choosePin("u2")
        accept("u2", "Ben")
        showApp()
        tap(spoken("Detergent"))
        see(button("Pay"))
        shop.container.lock.now()

        tap(button("Someone else"))
        signIn("ben")
        see("Ana's sale is not recorded. Clear it?")
        tap(sheetButton("Back"))
        assertEquals("Ana", shop.container.session.active?.user?.name)

        type("Password", "a-test-password")
        tap(button("Sign in"))
        tap(sheetButton("Clear and sign in"))

        compose.waitUntil(WAIT_MS) { shop.container.session.active?.user?.name == "Ben" }
        see(spoken("Detergent"))
        gone(button("Pay"))
    }

    @Test
    fun f013_as7_10_lock_is_in_the_account_sheet_and_change_pin_in_settings() {
        choosePin("u1")
        showApp()
        tap(spoken("Account, Ana"))
        tap(sheetButton("Lock"))
        see("Type your PIN")
        type(PIN)

        tap(spoken("Account, Ana"))
        tap(sheetButton("Settings"))
        tap(button("Change PIN"))
        see("Type your current PIN")
        tap(button("Cancel"))

        tap(button("Change PIN"))
        type(PIN)
        see("Choose a PIN")
        type("7391")
        see("Type it again")
        type("7391")
        tap(spoken("Back from Settings"))
        see(spoken("Detergent"))

        shop.container.lock.now()
        see("Type your PIN")
        type("7391")
        see(spoken("Detergent"))
    }

    /** The limit runs from the last use, and a sheet is a window of its own. */
    @Test
    fun f013_a_screen_reader_a_keyboard_and_a_sheet_are_use_too() {
        choosePin("u1")
        shop.container.session.start(sessionOf(Ref("u1", "Ana")).copy(idleLimitMs = IDLE_MS))
        showApp()
        see(spoken("Detergent"))
        staysOpenWhile("a screen reader presses") { pressAsScreenReader(listOf("Stock", "Sell")[it % 2]) }
        staysOpenWhile("keys are pressed") { device.sendKeyDownUpSync(KeyEvent.KEYCODE_SHIFT_LEFT) }

        pressAsScreenReader("Account, Ana")
        see("Counter 1")
        staysOpenWhile("a sheet is touched") { touch("Ana") }
        pressAsScreenReader("Settings")
        see("Server version")
        pressAsScreenReader("Highlight")
        staysOpenWhile("a screen reader presses in a sheet") { pressAsScreenReader(listOf("Amber", "Green")[it % 2]) }
        staysOpenWhile("keys are pressed over a sheet") { device.sendKeyDownUpSync(KeyEvent.KEYCODE_SHIFT_LEFT) }

        see("Type your PIN")
    }

    @Test
    fun f013_sc009_the_pin_opens_the_app_in_half_a_second() {
        choosePin("u1")
        showApp()
        val longest = (1..10).maxOf {
            shop.container.lock.now()
            see("Type your PIN")
            type(PIN.dropLast(1))
            val last = see(key(PIN.last().digitToInt()))
            val start = TimeSource.Monotonic.markNow()
            last.performClick()
            while (shop.container.session.active?.gate != Gate.Open) Thread.sleep(1)
            start.elapsedNow().also { see(spoken("Detergent")) }
        }
        println("Longest of 10 unlocks: $longest")
        assertTrue("took $longest", longest < 500.milliseconds)
    }

    /** Longer than the limit, so that only what [act] does keeps the app open. */
    private fun staysOpenWhile(what: String, act: (turn: Int) -> Unit) {
        var turn = 0
        val start = TimeSource.Monotonic.markNow()
        while (start.elapsedNow() < (IDLE_MS * 3 / 2).milliseconds) {
            act(turn++)
            Thread.sleep(300)
            assertEquals("while $what", Gate.Open, shop.container.session.active?.gate)
        }
    }

    /** What TalkBack and Switch Access do: an action on the element, with no touch and no key. */
    private fun pressAsScreenReader(label: String) {
        // Compose reports a press only to a service that is on, and a test's is not listed as one.
        compose.onAllNodes(isRoot()).fetchSemanticsNodes().forEach { it.root?.forceAccessibilityForTesting(true) }
        val pressed = inFront(label) { named -> generateSequence(named) { it.parent }.find { it.isClickable } }
        assertTrue(label, pressed.performAction(AccessibilityNodeInfo.ACTION_CLICK))
    }

    private fun touch(label: String) {
        val place = Rect().also(inFront(label) { it }::getBoundsInScreen)
        val now = SystemClock.uptimeMillis()
        for (action in listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP)) {
            val event = MotionEvent.obtain(now, now, action, place.exactCenterX(), place.exactCenterY(), 0)
            device.sendPointerSync(event)
            event.recycle()
        }
    }

    /** The first [choose] finds of [label] in the window in front, as an accessibility service sees it. */
    private fun inFront(label: String, choose: (AccessibilityNodeInfo) -> AccessibilityNodeInfo?): AccessibilityNodeInfo {
        var found: AccessibilityNodeInfo? = null
        compose.waitUntil(WAIT_MS) {
            found = device.uiAutomation.rootInActiveWindow?.all()
                ?.filter { label == "${it.text ?: it.contentDescription}" }
                ?.firstNotNullOfOrNull(choose)
            found != null
        }
        return found!!
    }

    private fun AccessibilityNodeInfo.all(): Sequence<AccessibilityNodeInfo> =
        sequenceOf(this) + (0 until childCount).asSequence().mapNotNull(::getChild).flatMap { it.all() }

    private fun showApp() = show { AttendantApp(shop.container) }

    private fun choosePin(userId: String) = runBlocking { assertEquals(ChosenPin.Kept, shop.container.pins.choose(userId, PIN)) }

    private fun accept(id: String, name: String) = shop.answer(
        "POST sessions",
        """{"session_token":"$id-token","user":{"id":"$id","name":"$name"},"idle_limit_ms":900000,"sign_in_id":"$id-sign-in","sign_in_key":"$id-key"}""",
        201,
    )

    private fun signIn(username: String) {
        type("Username", username)
        type("Password", "a-test-password")
        tap(button("Sign in"))
    }

    private fun type(pin: String) = pin.forEach { tap(key(it.digitToInt())) }

    private fun key(digit: Int) = hasClickAction() and hasText("$digit")

    private fun everyWord(): List<String> =
        compose.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = true).fetchSemanticsNodes().flatMap { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text } +
                node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
                listOfNotNull(node.config.getOrNull(SemanticsProperties.StateDescription))
        }

    private companion object {
        const val PIN = "4826"
        const val IDLE_MS = 3_000L
    }
}
