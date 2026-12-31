package app.wattlark.attendant

import android.content.Context
import androidx.core.content.pm.PackageInfoCompat
import androidx.test.core.app.ApplicationProvider
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.lock.ChosenPin
import app.wattlark.attendant.lock.TriedPin
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test

/**
 * The installed app with its own data, before and after an update: `android/scripts/update-check.sh`
 * updates it with its button and runs these with the version it should be. Without it they are passed over.
 */
class UpdateCheck {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val app get() = (context as AttendantApplication).container
    private val given = InstrumentationRegistry.getArguments()

    /** The script's own server, as the emulator reaches the computer. */
    private val server get() = ServerAddress("10.0.2.2", given.getString("port")!!.toInt(), given.getString("pin")!!)

    @Before
    fun isTheVersionInstalled() {
        val version = given.getString("version")
        assumeTrue("Only update-check.sh runs this", version != null)
        assertEquals(version!!.toLong(), PackageInfoCompat.getLongVersionCode(context.packageManager.getPackageInfo(context.packageName, 0)))
    }

    @Test
    fun fill(): Unit = runBlocking {
        app.enrol(server, Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")))
        app.session.start(sessionOf(ANA))
        app.deviceStore.keepSession(app.session.active)
        assertEquals(ChosenPin.Kept, app.pins.choose(ANA.id, PIN))
        val here = app.records.enrolments().single()
        WAITING.forEach { app.records.wait(here, it) }
    }

    @Test
    fun f031_as1_2_the_device_is_enrolled_and_signed_in_with_its_pin(): Unit = runBlocking {
        assertEquals("not at enrolment", Screen.Locked(ANA), app.screen.first { it != Screen.Loading })
        assertEquals(server, app.deviceStore.server.first())
        assertEquals("phone-token", app.deviceStore.deviceToken())
        assertEquals("session-token", app.session.token)
        assertEquals(TriedPin.Right, app.pins.tryPin(ANA.id, PIN))
    }

    @Test
    fun f031_sc003_every_waiting_record_is_there(): Unit = runBlocking {
        assertEquals(WAITING, app.records.records.first().map { it.made.key })
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
        const val PIN = "2580"
        val WAITING = List(10) { "waiting-$it" }
    }
}
