package app.wattlark.attendant

import android.Manifest
import android.os.Build.VERSION.SDK_INT
import android.view.WindowManager.LayoutParams
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.session.Gate
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

/** The app's own window over the app's own store, which it leaves as it was after an install. */
class MainActivityTest {
    private val container = ApplicationProvider.getApplicationContext<AttendantApplication>().container
    private val gate get() = container.session.active?.gate

    /** Else Android's question about the local network is in front of the app. */
    @Before
    fun allowLocalNetwork() {
        val device = InstrumentationRegistry.getInstrumentation()
        if (SDK_INT >= 37) device.uiAutomation.grantRuntimePermission(device.targetContext.packageName, Manifest.permission.ACCESS_LOCAL_NETWORK)
    }

    @Before
    fun signIn() {
        runBlocking { container.enrol(ServerAddress("127.0.0.1", 9, "ab".repeat(32)), Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St"))) }
        container.session.start(sessionOf(ANA))
    }

    @After
    fun forget() = runBlocking { container.forgetDevice(ErrorCode.NotEnrolled) }

    /** Android 8 to 11 close the app with Back and keep its process. */
    @Test
    fun f013_as7_7_an_app_that_was_closed_asks_for_the_pin_when_it_opens() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            assertEquals(Gate.Locked, gate)
            container.session.move(to = Gate.Open)

            app.recreate()
            assertEquals("a turned tablet is the same app", Gate.Open, gate)
        }

        ActivityScenario.launch(MainActivity::class.java).use { assertEquals(Gate.Locked, gate) }
    }

    /** Else Android moves the window up too, and the screens, which make room themselves, go too high. */
    @Test
    fun the_window_leaves_the_room_for_the_keyboard_to_the_screens() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            app.onActivity {
                assertEquals(LayoutParams.SOFT_INPUT_ADJUST_RESIZE, it.window.attributes.softInputMode and LayoutParams.SOFT_INPUT_MASK_ADJUST)
            }
        }
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
    }
}
