package app.wattlark.attendant.photos

import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.enrolled
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.SoldPhotos
import app.wattlark.attendant.records.TabletEnrolment
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds

/** Photos go to the server after their sales (015 AS8-7, contracts/attendant-api.md `POST /receipt-photos`; 021 `POST /service-photos`). */
@OptIn(ExperimentalCoroutinesApi::class)
class PhotoSenderTest {
    @get:Rule
    val root = TemporaryFolder()

    private val records = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val sent = mutableListOf<Sent>()
    private var answer: suspend (String) -> ApiResult<Unit> = { STORED }
    private lateinit var photos: PhotoStore
    private lateinit var services: ServicePhotoStore

    private class Sent(val enrolment: TabletEnrolment, val key: String, val jpeg: ByteArray)

    @Test
    fun f015_as8_7_a_photo_is_sent_after_its_sale() = runTest {
        val sale = photographed("a1", RecordState.Waiting)
        opened()
        assertEquals("the sale goes first", emptyList<String>(), sentKeys())

        records.sent(sale)
        runCurrent()

        assertEquals(listOf("a1"), sentKeys())
        assertArrayEquals("photo of a1".toByteArray(), sent.single().jpeg)
        assertTrue("the server has it", photos.kept.first().isEmpty())
    }

    @Test
    fun f015_photos_wait_while_any_record_waits() = runTest {
        photographed("a1")
        val other = records.add(enrolment(), newRecord("a2"), RecordState.Waiting)
        opened()
        advanceTimeBy(60.seconds)
        assertEquals(emptyList<String>(), sentKeys())

        records.sent(other)
        runCurrent()

        assertEquals(listOf("a1"), sentKeys())
    }

    @Test
    fun f015_photos_go_one_at_a_time_and_stop_for_a_new_record() = runTest {
        repeat(3) { photographed("a$it") }
        val first = CompletableDeferred<Unit>()
        answer = {
            first.await()
            STORED
        }
        opened()
        assertEquals(listOf("a0"), sentKeys())

        val sale = records.add(enrolment(), newRecord("b1"), RecordState.Waiting)
        first.complete(Unit)
        runCurrent()
        assertEquals("the new sale goes before the other photos", listOf("a0"), sentKeys())

        records.sent(sale)
        runCurrent()
        assertEquals(listOf("a0", "a1", "a2"), sentKeys())
    }

    @Test
    fun f015_a_copy_is_erased_when_the_server_has_it_or_does_not_want_it() = runTest {
        val answers = mapOf(
            "stored" to STORED,
            "differs" to refused(409, ErrorCode.PhotoDiffers),
            "not needed" to refused(410, ErrorCode.NotNeeded),
        )
        answers.keys.forEach { photographed(it) }
        answer = answers::getValue
        opened()

        assertEquals(answers.keys.toList(), sentKeys())
        assertTrue(photos.kept.first().isEmpty())
        assertTrue(files().isEmpty())
    }

    @Test
    fun f015_a_photo_of_a_sale_the_server_does_not_know_yet_is_kept_and_the_next_one_goes() = runTest {
        photographed("held")
        photographed("a2")
        answer = { if (it == "held") refused(404, ErrorCode.SaleUnknown) else STORED }
        opened()
        assertEquals(listOf("held", "a2"), sentKeys())
        assertEquals(listOf("held"), photos.kept.first().map { it.key })

        answer = { STORED }
        advanceTimeBy(2.seconds)

        assertEquals(listOf("held", "a2", "held"), sentKeys())
        assertTrue(photos.kept.first().isEmpty())
    }

    @Test
    fun f015_without_an_answer_every_photo_stays_and_is_tried_less_and_less_often() = runTest {
        photographed("a1")
        photographed("a2")
        answer = { ApiResult.Unreachable(IOException()) }
        opened()
        assertEquals("the second would get no answer either", listOf("a1"), sentKeys())

        advanceTimeBy(30.minutes)

        assertEquals(2, photos.kept.first().size)
        assertTrue("tried ${sent.size} times", sent.size in 5..20)
    }

    @Test
    fun f015_the_pause_ends_when_the_server_is_found_again() = runTest {
        photographed("a1")
        answer = { ApiResult.Unreachable(IOException()) }
        val sender = opened()
        advanceTimeBy(10.minutes)
        answer = { STORED }

        sender.tryNow()
        runCurrent()

        assertTrue(photos.kept.first().isEmpty())
    }

    @Test
    fun f015_photos_of_an_earlier_enrolment_go_with_its_own_token() = runTest {
        photographed("old")
        records.enrolled("p2")
        photographed("new")
        answer = { if (it == "old") ApiResult.Unreachable(IOException()) else STORED }
        opened()

        assertEquals("the old server may be gone for good", listOf("old", "new"), sentKeys())
        assertEquals(listOf("p1", "p2"), sent.map { it.enrolment.phoneId })
    }

    @Test
    fun f015_a_photo_that_cannot_be_opened_is_dropped() = runTest {
        photographed("a1")
        files().single().delete()
        opened()

        assertTrue(sent.isEmpty())
        assertTrue(photos.kept.first().isEmpty())
    }

    @Test
    fun f015_a_photo_that_cannot_be_read_now_is_kept_and_sent_later() = runTest {
        photographed("a1")
        photographed("a2")
        val picture = File(root.root, "photos/a1")
        val bytes = picture.readBytes()
        // Something at its place that is there but gives no bytes.
        picture.delete()
        picture.mkdir()
        val sender = sender()

        sender.sendWaiting()
        assertEquals(listOf("a2"), sentKeys())
        assertEquals(listOf("a1"), photos.kept.first().map { it.key })

        picture.delete()
        picture.writeBytes(bytes)
        sender.sendWaiting()
        assertEquals(listOf("a2", "a1"), sentKeys())
    }

    @Test
    fun f015_sc009_an_old_photo_is_erased_and_not_sent_also_while_records_wait() = runTest {
        MadeClock(records, tablet, backgroundScope).heard(1_000_000)
        runCurrent()
        photographed("a1")
        records.add(enrolment(), newRecord("a2"), RecordState.Waiting)
        tablet.elapsed += 91.days.inWholeMilliseconds

        sender().sendWaiting()

        assertTrue(sent.isEmpty())
        assertTrue(photos.kept.first().isEmpty())
    }

    @Test
    fun f026_as5_7_the_text_of_a_photo_waits_with_it_and_goes_away_with_it() = runTest {
        photographed("a1", text = "Ref No. 111222")
        photographed("a2")
        assertEquals(3, files().size)
        answer = { ApiResult.Unreachable(IOException()) }
        val sender = sender()
        sender.sendWaiting()
        assertEquals("Ref No. 111222", store().text("a1")?.decodeToString())
        assertNull(store().text("a2"))

        answer = { STORED }
        sender.sendWaiting()

        assertEquals(listOf("a1", "a1", "a2"), sentKeys())
        assertTrue(files().isEmpty())
    }

    @Test
    fun f021_as2_7_photos_of_services_go_after_the_records_one_at_a_time_and_together_with_receipts() = runTest {
        val sale = serviced("s1", RecordState.Waiting, "left shoe", "right shoe")
        photographed("r1")
        val first = CompletableDeferred<Unit>()
        answer = {
            first.await()
            STORED
        }
        opened()
        assertEquals("the sale goes first", emptyList<String>(), sentKeys())

        records.sent(sale)
        runCurrent()
        assertEquals("one at a time", listOf("r1"), sentKeys())
        first.complete(Unit)
        runCurrent()

        assertEquals(listOf("photo of r1", "left shoe", "right shoe"), sent.map { it.jpeg.decodeToString() })
        assertEquals("both of the sale's record", listOf("r1", "s1", "s1"), sentKeys())
        assertTrue("the server has them", services.kept.first().isEmpty())
        assertTrue(files("service-photos").isEmpty())
    }

    @Test
    fun f021_as2_7_each_answer_of_the_server_erases_the_copy_or_keeps_it_for_later() = runTest {
        val answers = mapOf(
            "stored" to STORED,
            "differs" to refused(409, ErrorCode.PhotoDiffers),
            "not needed" to refused(410, ErrorCode.NotNeeded),
            "held" to refused(404, ErrorCode.SaleUnknown),
            "after it" to STORED,
        )
        answers.keys.forEach { serviced(it, null, "photo of $it") }
        answer = answers::getValue
        opened()

        assertEquals(answers.keys.toList(), sentKeys())
        assertEquals(listOf("held"), services.kept.first().map { it.key })
        assertEquals(1, files("service-photos").size)

        answer = { STORED }
        advanceTimeBy(2.seconds)
        assertTrue(services.kept.first().isEmpty())
    }

    @Test
    fun f021_as2_7_without_an_answer_photos_of_services_stay() = runTest {
        serviced("s1", null, "left shoe", "right shoe")
        answer = { ApiResult.Unreachable(IOException()) }
        opened()

        assertEquals("the second would get no answer either", 1, sent.size)
        assertEquals(2, services.kept.first().size)
    }

    @Test
    fun f021_as4_16_the_photo_of_a_change_goes_after_the_records_before_it() = runTest {
        val sale = serviced("s1", RecordState.Waiting, "left shoe")
        val change = serviced("c1", RecordState.Waiting, "new left shoe")
        opened()
        records.sent(sale)
        runCurrent()
        assertEquals("the change waits to be sent", emptyList<String>(), sentKeys())

        records.sent(change)
        runCurrent()

        assertEquals(listOf("s1", "c1"), sentKeys())
        assertTrue(services.kept.first().isEmpty())
    }

    /** As [photographed], for a sale with [pictures] of what was sold. */
    private suspend fun TestScope.serviced(key: String, state: RecordState?, vararg pictures: String): KeptRecord {
        val taken = pictures.map { ServicePhoto(it.toByteArray(), takenMs = 0) }
        serviceStore().keep(key, taken)
        val sold = SoldPhotos(taken.map { it.sha256 }.toSet(), ofOrder = false)
        val made = newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed)
        return records.add(enrolment(), made, RecordState.Waiting, servicePhotos = sold).also { if (state == null) records.sent(it) }
    }

    /** The photo of a sale that the server has, unless [state] says that its record is still here. */
    private suspend fun TestScope.photographed(key: String, state: RecordState? = null, text: String? = null): KeptRecord {
        val photo = ReceiptPhoto("photo of $key".toByteArray(), text)
        store().keep(key, photo)
        val made = newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed)
        return records.add(enrolment(), made, state ?: RecordState.Waiting, photo.sha256).also { if (state == null) records.sent(it) }
    }

    private suspend fun enrolment() = records.enrolments().lastOrNull() ?: records.enrolled("p1")

    private fun TestScope.store(): PhotoStore {
        if (!::photos.isInitialized) {
            val clock = MadeClock(records, tablet, backgroundScope)
            photos = PhotoStore(PhotoFiles(File(root.root, "photos"), PlainCipher), records, clock, StandardTestDispatcher(testScheduler))
        }
        return photos
    }

    private fun TestScope.serviceStore(): ServicePhotoStore {
        if (!::services.isInitialized) {
            val clock = MadeClock(records, tablet, backgroundScope)
            services = ServicePhotoStore(PhotoFiles(File(root.root, "service-photos"), PlainCipher), records, clock, StandardTestDispatcher(testScheduler))
        }
        return services
    }

    private fun TestScope.sender() = PhotoSender(records, listOf(SentPhotos(store(), ::send), SentPhotos(serviceStore(), ::send)))

    private suspend fun send(enrolment: TabletEnrolment, key: String, jpeg: ByteArray): ApiResult<Unit> {
        sent += Sent(enrolment, key, jpeg)
        return answer(key)
    }

    /** Sends as long as the test runs. */
    private fun TestScope.opened() = sender().also {
        backgroundScope.launch { it.keepSending() }
        runCurrent()
    }

    private fun sentKeys() = sent.map { it.key }

    private fun files(folder: String = "photos") = File(root.root, folder).listFiles().orEmpty().toList()

    private companion object {
        val STORED = ApiResult.Ok(Unit)

        fun refused(status: Int, code: ErrorCode) = ApiResult.Refused(status, code, null)
    }
}
