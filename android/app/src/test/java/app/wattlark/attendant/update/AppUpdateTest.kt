package app.wattlark.attendant.update

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.AppAnswer
import app.wattlark.attendant.api.AppOffer
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.NamedVersion
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.api.httpsServer
import app.wattlark.attendant.api.pin
import app.wattlark.attendant.api.selfSigned
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.waitUntil
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private val DAY = 24.hours.inWholeMilliseconds

/** Each arrow of 031 data-model "Installing", and when the app checks by itself. */
class AppUpdateTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val certificate = selfSigned()
    private val server = httpsServer(certificate)
    private val address = ServerAddress(HOST, server.port, certificate.pin())
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val data = PreferenceDataStoreFactory.create(scope = scope) { File(folder.root, "update.preferences_pb") }
    private val file = ByteArray(300_000) { (it % 251).toByte() }
    private val offer = offerOf(file)
    private val installer = FakeInstaller()
    private val packages = FakePackages()
    private val saleIsOpen = MutableStateFlow(false)
    private val asked = CopyOnWriteArrayList<String>()
    private var now = 1_800_000_000_000
    private var room = Long.MAX_VALUE
    private var enrolled: ServerAddress? = address

    /** Until it is opened, a file is not sent. */
    private var gate = CountDownLatch(0)
    @Volatile private var answer: MockResponse = says(offer)
    private lateinit var update: AppUpdate

    @Before
    fun setUp() {
        server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse {
                val path = request.url.encodedPath.substringAfter("/v1/")
                asked += path
                if (path == "app") return answer
                gate.await()
                return whole(file)
            }
        }
        start()
    }

    @After
    fun tearDown() {
        gate.countDown()
        server.close()
        scope.cancel()
    }

    @Test
    fun f031_as1_1_opening_the_page_asks_the_server_and_offers_the_app() = test {
        assertEquals(UpdateState.Checked(Verdict.Ready(offer, newer = null), now), opened())
        assertEquals(offer, update.ready.first())
        assertEquals("0.4.1", update.serverVersion.first())
        assertEquals(listOf("app"), asked)
    }

    @Test
    fun f031_a_good_file_is_handed_to_android_after_asking_twice() = test {
        opened()
        update.install()
        untilHanded()

        assertEquals(listOf("app", "app", "app/0.4.1", "app"), asked)
        assertTrue(file.contentEquals(installer.handed.single().readBytes()))
    }

    @Test
    fun f031_as1_5_with_a_sale_open_nothing_is_downloaded() = test {
        opened()
        saleIsOpen.value = true
        update.install()
        until<UpdateState.SaleOpen>()
        assertEquals(listOf("app"), asked)

        update.close()
        saleIsOpen.value = false
        opened()
        update.install()
        untilHanded()
    }

    @Test
    fun f031_as1_5_a_sale_that_begins_during_the_download_is_not_lost() = test {
        gate = CountDownLatch(1)
        opened()
        update.install()
        until<UpdateState.Downloading>()
        saleIsOpen.value = true
        gate.countDown()

        until<UpdateState.SaleOpen>()
        assertTrue(installer.handed.isEmpty())
    }

    @Test
    fun f031_as1_5_at_the_very_end_android_asks_only_on_the_page_and_without_a_sale() = test {
        val changes = listOf({ update.close() }, { update.leftApp() }, { saleIsOpen.value = true })
        for (change in changes) for (isDownloaded in listOf(false, true)) {
            apk.delete()
            if (isDownloaded) apk.apply { parentFile!!.mkdirs() }.writeBytes(file)
            update.open()
            update.check()
            checked()
            packages.whileReading = change
            update.install()
            withTimeout(5.seconds) { update.state.first { it is UpdateState.Downloaded || it is UpdateState.SaleOpen } }
            assertTrue(installer.handed.isEmpty())

            packages.whileReading = {}
            saleIsOpen.value = false
            update.cameBack()
        }
    }

    @Test
    fun f031_cancel_at_the_very_end_still_stops_it() = test {
        opened()
        packages.whileReading = { update.cancel() }
        update.install()

        checked()
        assertFalse(apk.exists())
        assertTrue(installer.handed.isEmpty())
    }

    @Test
    fun f031_as1_1_only_the_version_that_the_page_shows_is_installed() = test {
        opened()
        answer = says(offerOf(file, "0.4.2"))
        update.install()

        assertEquals("0.4.2", (checked().verdict as Verdict.Ready).offer.version.name)
        assertFalse("downloaded", asked.any { it.startsWith("app/") })
    }

    @Test
    fun f031_as1_6_android_is_asked_to_allow_installs_before_the_download() = test {
        installer.may = false
        opened()
        update.install()
        until<UpdateState.AllowInstalls>()
        assertEquals(listOf("app"), asked)
        update.openSetting()
        assertEquals(1, installer.settings)

        update.leftApp()
        update.cameBack()
        assertTrue("not allowed", update.state.value is UpdateState.AllowInstalls)

        update.leftApp()
        installer.may = true
        update.cameBack()
        untilHanded()
    }

    @Test
    fun f031_as1_6_it_goes_on_when_android_closed_the_app_for_it() = test {
        installer.may = false
        opened()
        update.install()
        until<UpdateState.AllowInstalls>()

        installer.may = true
        start()
        assertTrue("the page is open again", update.isOpen.first { it })
        untilHanded()
    }

    @Test
    fun f031_as1_6_it_goes_on_at_the_scanned_server_before_enrolment() = test {
        enrolled = null
        installer.may = false
        update.open(address)
        checked()
        update.install()
        until<UpdateState.AllowInstalls>()

        installer.may = true
        start()
        untilHanded()
        assertTrue(update.isOpen.value)
    }

    @Test
    fun f031_as1_6_not_now_is_not_gone_on_with() = test {
        for (leave in listOf({ update.notNow() }, { update.close() })) {
            installer.may = false
            opened()
            update.install()
            until<UpdateState.AllowInstalls>()
            leave()
            kept { it.wanted == null }

            installer.may = true
            start()
            asked.clear()
            update.checkWhenDue()
            assertFalse(update.isOpen.value)
            assertTrue(installer.handed.isEmpty())
        }
    }

    @Test
    fun f031_as2_3_a_server_that_changes_before_the_download_stops_it() = test {
        opened()
        answer = says(offer, supported = false)
        update.install()

        assertTrue(checked().verdict is Verdict.ServerFirst)
        assertFalse("downloaded", "app/0.4.1" in asked)
        assertNull(update.ready.first())
    }

    @Test
    fun f031_as2_3_a_server_that_changes_during_the_download_stops_it() = test {
        for (changed in listOf(says(offer, supported = false), says(offerOf(file, "0.4.2")), apiResponse(404, "{}"))) {
            answer = says(offer)
            gate = CountDownLatch(1)
            opened()
            update.install()
            until<UpdateState.Downloading>()
            answer = changed
            gate.countDown()

            checked()
            assertTrue(installer.handed.isEmpty())
            assertFalse(apk.exists())
            update.close()
        }
    }

    @Test
    fun f031_a_download_goes_on_without_the_page_and_waits_for_install() = test {
        for (leave in listOf({ update.close() }, { update.leftApp() })) {
            asked.clear()
            installer.handed.clear()
            gate = CountDownLatch(1)
            opened()
            update.install()
            until<UpdateState.Downloading>()
            leave()
            gate.countDown()
            until<UpdateState.Downloaded>()
            assertTrue(installer.handed.isEmpty())

            update.cameBack()
            update.open()
            assertTrue("still ready to install", update.state.value is UpdateState.Downloaded)
            update.install()
            untilHanded()
            assertEquals("downloaded once", 1, asked.count { it == "app/0.4.1" })
            update.cameBack()
            update.close()
            apk.delete()
        }
    }

    @Test
    fun f031_a_waiting_file_that_was_changed_is_downloaded_again() = test {
        gate = CountDownLatch(1)
        opened()
        update.install()
        until<UpdateState.Downloading>()
        update.leftApp()
        gate.countDown()
        until<UpdateState.Downloaded>()
        apk.appendBytes(byteArrayOf(1))

        update.cameBack()
        update.install()
        untilHanded()
        assertTrue(file.contentEquals(installer.handed.single().readBytes()))
    }

    @Test
    fun f031_cancel_stops_the_download_and_offers_it_again() = test {
        gate = CountDownLatch(1)
        opened()
        update.install()
        until<UpdateState.Downloading>()
        update.cancel()

        assertTrue(checked().verdict is Verdict.Ready)
        assertFalse(apk.exists())
    }

    @Test
    fun f031_a_file_that_is_not_good_is_deleted_with_its_reason() = test {
        packages.read = packages.read?.copy(name = "app.other")
        opened()
        update.install()

        assertEquals(Fault.NotWattlark, until<UpdateState.Failed>().fault)
        assertFalse(apk.exists())
        assertTrue(installer.handed.isEmpty())
    }

    @Test
    fun f031_without_room_it_says_how_much_is_needed() = test {
        room = 10
        opened()
        update.install()
        assertEquals(Fault.TooLittleRoom(offer.size * 3), until<UpdateState.Failed>().fault)

        room = Long.MAX_VALUE
        update.install()
        untilHanded()
    }

    @Test
    fun f031_an_app_that_is_still_the_old_one_was_not_updated() = test {
        opened()
        update.install()
        untilHanded()
        update.leftApp()
        update.cameBack()
        until<UpdateState.NotUpdated>()

        installer.works = false
        update.install()
        until<UpdateState.NotUpdated>()
        assertEquals("downloaded once", 1, asked.count { it == "app/0.4.1" })
    }

    @Test
    fun f031_it_checks_by_itself_once_in_24_hours() = test {
        update.checkWhenDue()
        update.checkWhenDue()
        assertEquals(1, asked.size)
        assertEquals("the page stays as it was", UpdateState.Idle, update.state.value)
        assertEquals(offer, update.ready.first())

        now += DAY
        update.checkWhenDue()
        assertEquals(1, asked.size)
        now += 1
        update.checkWhenDue()
        assertEquals(2, asked.size)
    }

    @Test
    fun f031_a_clock_that_was_set_back_delays_nothing() = test {
        update.checkWhenDue()
        now -= 300 * DAY
        update.checkWhenDue()
        assertEquals(2, asked.size)

        update.later()
        kept { it.laterUntil != null }
        assertNull(update.banner.first())
        now -= 300 * DAY
        assertEquals(offer, update.banner.first())
    }

    @Test
    fun f031_a_check_by_itself_that_fails_says_nothing_and_keeps_the_offer() = test {
        update.checkWhenDue()
        now += DAY + 1
        server.close()
        update.checkWhenDue()

        assertEquals(offer, update.ready.first())
        assertEquals(UpdateState.Idle, update.state.value)
    }

    @Test
    fun f031_a_server_in_trouble_takes_the_offer_not_back() = test {
        opened()
        update.later()
        kept { it.laterUntil != null }
        answer = apiResponse(500, "{}")
        update.checkNow()

        assertEquals(offer, update.ready.first())
        assertEquals(now + DAY, kept { true }.laterUntil)
    }

    @Test
    fun f031_as1_7_the_banner_shows_without_a_sale_and_not_within_24_hours_of_later() = test {
        assertNull(update.banner.first())
        update.checkWhenDue()
        assertEquals(offer, update.banner.first())
        saleIsOpen.value = true
        assertNull(update.banner.first())
        saleIsOpen.value = false

        update.later()
        kept { it.laterUntil != null }
        assertNull(update.banner.first())
        assertEquals("the dot stays", offer, update.ready.first())
        now += DAY
        assertEquals(offer, update.banner.first())
    }

    @Test
    fun f031_another_version_after_later_shows_the_banner() = test {
        update.checkWhenDue()
        update.later()
        kept { it.laterUntil != null }
        update.checkNow()
        assertNull("the same version", update.banner.first())

        val next = offerOf(file, "0.4.2")
        answer = says(next)
        update.checkNow()
        assertEquals(next, update.banner.first())
    }

    @Test
    fun f031_an_offer_ends_when_the_server_no_longer_has_it() = test {
        update.checkWhenDue()
        answer = apiResponse(404, "{}")
        update.checkNow()

        assertNull(update.ready.first())
    }

    @Test
    fun f031_the_first_start_of_the_new_version_clears_what_was_kept() = test {
        opened()
        update.install()
        untilHanded()
        assertTrue(apk.exists())

        packages.installed = packages.installed.copy(code = 401)
        start()
        kept { it == KeptUpdate() }
        assertNull(update.ready.first())
        withTimeout(5.seconds) { while (apk.exists()) kotlinx.coroutines.delay(10) }
    }

    @Test
    fun f031_the_offer_is_still_known_after_a_restart() = test {
        update.checkWhenDue()
        start()
        assertEquals(offer, update.banner.first())
    }

    @Test
    fun f031_another_server_clears_what_was_kept() = test {
        opened()
        update.later()
        kept { it.laterUntil != null }
        update.forget()

        assertEquals(KeptUpdate(), kept { it == KeptUpdate() })
        assertEquals(UpdateState.Idle, update.state.value)
    }

    @Test
    fun f031_at_enrolment_the_scanned_server_is_asked() = test {
        enrolled = null
        assertEquals(Verdict.CannotCheck(Why.NoConnection), (opened() as UpdateState.Checked).verdict)
        update.close()

        update.open(address)
        assertTrue(checked().verdict is Verdict.Ready)
        update.install()
        untilHanded()
    }

    /** The app started again: only what is stored is there. */
    private fun start() {
        val api = AttendantApi.create(HOST, server.port, certificate.pin(), appVersion = 400, sessionToken = { null })
        update = AppUpdate(
            packages,
            installer,
            UpdateStore(data),
            UpdateDownload(File(folder.root, "update")) { room },
            saleIsOpen,
            enrolled = { enrolled },
            api = { assertEquals(address, it); api },
            scope,
            now = { now },
        )
        update.cameBack()
    }

    private val apk get() = File(folder.root, "update/wattlark.apk")

    private suspend fun opened(): UpdateState {
        update.open()
        return checked()
    }

    private suspend fun checked() = until<UpdateState.Checked>()

    private suspend inline fun <reified T : UpdateState> until(): T = withTimeout(5.seconds) { update.state.first { it is T } as T }

    /** The state comes first and the file right after it. */
    private suspend fun untilHanded() {
        until<UpdateState.Handed>()
        waitUntil { installer.handed.isNotEmpty() }
    }

    private suspend fun kept(what: (KeptUpdate) -> Boolean) = withTimeout(5.seconds) { UpdateStore(data).kept.first(what) }

    private fun says(offer: Offer, supported: Boolean = true): MockResponse {
        val version = NamedVersion(offer.version.name, offer.version.code)
        val app = AppOffer(version.version, version.code, supported, offer.size, offer.sha256, offer.certificate, offer.whatsNew)
        return apiResponse(200, ApiJson.encodeToString(AppAnswer(version, app)))
    }

    private fun test(body: suspend () -> Unit) = runBlocking { withTimeout(20.seconds) { body() } }
}
