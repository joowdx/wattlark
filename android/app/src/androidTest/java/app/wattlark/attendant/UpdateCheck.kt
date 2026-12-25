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
 * installs each version and runs these with the version it installed. Without it they are passed over.
 */
class UpdateCheck {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val app get() = (context as AttendantApplication).container

    @Before
    fun isTheVersionInstalled() {
        val version = InstrumentationRegistry.getArguments().getString("version")
        assumeTrue("Only update-check.sh runs this", version != null)
        assertEquals(version!!.toLong(), PackageInfoCompat.getLongVersionCode(context.packageManager.getPackageInfo(context.packageName, 0)))
    }

    @Test
    fun fill(): Unit = runBlocking {
        app.enrol(SERVER, Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St")))
        app.session.start(sessionOf(ANA))
        app.deviceStore.keepSession(app.session.active)
        assertEquals(ChosenPin.Kept, app.pins.choose(ANA.id, PIN))
        val here = app.records.enrolments().single()
        WAITING.forEach { app.records.wait(here, it) }
    }

    @Test
    fun isAllThere(): Unit = runBlocking {
        assertEquals("not at enrolment", Screen.Locked(ANA), app.screen.first { it != Screen.Loading })
        assertEquals(SERVER, app.deviceStore.server.first())
        assertEquals("phone-token", app.deviceStore.deviceToken())
        assertEquals("session-token", app.session.token)
        assertEquals(TriedPin.Right, app.pins.tryPin(ANA.id, PIN))
        assertEquals(WAITING, app.records.records.first().map { it.made.key })
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
        const val PIN = "2580"
        val WAITING = List(10) { "waiting-$it" }

        /** Nobody answers there. */
        val SERVER = ServerAddress("127.0.0.1", 9, "ab".repeat(32))
    }
}
