package app.wattlark.attendant.update

import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.httpsServer
import app.wattlark.attendant.api.pin
import app.wattlark.attendant.api.selfSigned
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.MockResponse
import mockwebserver3.SocketEffect
import okio.Buffer
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The file of the app, from the shop's server into the app's own folder (031 R6). */
class UpdateDownloadTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val certificate = selfSigned()
    private val server = httpsServer(certificate)
    private val api = AttendantApi.create(HOST, server.port, certificate.pin(), appVersion = 300, sessionToken = { null })
    private val app = ByteArray(300_000) { (it % 251).toByte() }
    private val offer = offerOf(app)
    private var room = offer.size * 3
    private val download by lazy { UpdateDownload(File(folder.root, "update")) { room } }
    private val seen = CopyOnWriteArrayList<Long>()

    @After
    fun tearDown() = server.close()

    @Test
    fun f031_a_whole_file_is_kept_and_how_far_it_is_is_told() {
        answer(app)

        assertNull(fetch())
        assertArrayEquals(app, download.file.readBytes())
        assertTrue(runBlocking { download.has(offer) })
        assertEquals(seen.sorted(), seen)
        assertEquals(offer.size, seen.last())
        assertTrue("told ${seen.size} times", seen.size > 2)
        assertEquals("/api/attendant/v1/app/0.4.1", server.takeRequest().url.encodedPath)
    }

    @Test
    fun f031_a_download_that_breaks_off_leaves_nothing() {
        server.enqueue(whole(app).newBuilder().onResponseBody(SocketEffect.CloseSocket()).build())
        assertFailed(Fault.NoConnection)
    }

    @Test
    fun f031_another_file_leaves_nothing() {
        answer(app.copyOf().also { it[1000] = 0 })
        assertFailed(Fault.Damaged)
    }

    @Test
    fun f031_a_file_that_is_longer_or_shorter_than_said_leaves_nothing() {
        answer(app + 0)
        assertFailed(Fault.Damaged)
        answer(app.copyOf(app.size - 1))
        assertFailed(Fault.Damaged)
    }

    @Test
    fun f031_a_version_that_the_server_no_longer_has_leaves_nothing() {
        server.enqueue(MockResponse.Builder().code(404).addHeader("X-Wattlark-Api", "1").build())
        assertFailed(Fault.NoConnection)
    }

    @Test
    fun f031_without_room_for_three_of_them_nothing_is_asked_for() {
        room--
        assertFailed(Fault.TooLittleRoom(offer.size * 3))
        assertEquals(0, server.requestCount)
    }

    @Test
    fun f031_a_cancelled_download_stops_at_once_and_leaves_nothing() = runBlocking {
        server.enqueue(whole(app).newBuilder().throttleBody(8_192, 1, java.util.concurrent.TimeUnit.SECONDS).build())
        val fetching = launch(Dispatchers.Default) { download.fetch(api, offer) { seen += it } }
        withTimeout(5_000) { while (seen.isEmpty()) delay(10) }

        withTimeout(2_000) { fetching.cancelAndJoin() }

        assertFalse(download.file.exists())
    }

    @Test
    fun f031_a_waiting_file_that_was_changed_is_not_used() {
        answer(app)
        fetch()
        download.file.appendBytes(byteArrayOf(1))

        assertFalse(runBlocking { download.has(offer) })
        download.erase()
        assertFalse(runBlocking { download.has(offer) })
    }

    private fun fetch() = runBlocking { download.fetch(api, offer) { seen += it } }

    private fun assertFailed(fault: Fault) {
        assertEquals(fault, fetch())
        assertFalse(download.file.exists())
    }

    private fun answer(file: ByteArray) = server.enqueue(whole(file))
}

internal fun whole(file: ByteArray): MockResponse =
    MockResponse.Builder().addHeader("X-Wattlark-Api", "1").body(Buffer().write(file)).build()
