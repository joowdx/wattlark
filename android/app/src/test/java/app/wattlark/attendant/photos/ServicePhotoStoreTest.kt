package app.wattlark.attendant.photos

import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.enrolled
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.SoldPhotos
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.data
import app.wattlark.attendant.records.entry
import java.io.File
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The photos of what was sold, from Confirm until the server has them (021 research R10, R16). */
class ServicePhotoStoreTest {
    @get:Rule
    val root = TemporaryFolder()

    private val folder get() = File(root.root, "service-photos")
    private val records = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val left = ServicePhoto("left shoe".toByteArray(), takenMs = 0)
    private val right = ServicePhoto("right shoe".toByteArray(), takenMs = 0)
    private val shop by lazy { opened.value }
    private val opened = lazy { TestShop(root.root) }

    @After
    fun tearDown() {
        if (opened.isInitialized()) shop.close()
    }

    @Test
    fun f021_as2_7_files_without_a_row_are_removed_at_the_start() = runTest {
        val before = store()
        assertTrue(before.keep("kept", listOf(left, right)))
        recorded("kept", left, right)
        assertTrue(before.keep("left behind", listOf(left)))
        assertEquals(3, files().size)

        val after = store()

        val (first, second) = after.kept.first()
        assertArrayEquals(left.jpeg, after.read(first))
        assertArrayEquals(right.jpeg, after.read(second))
        assertEquals(2, files().size)
    }

    @Test
    fun f021_as2_7_an_erased_photo_leaves_the_others_of_its_sale() = runTest {
        val photos = store()
        photos.keep("a1", listOf(left, right))
        recorded("a1", left, right)

        photos.erase(photos.kept.first().first())

        assertEquals(listOf(right.sha256), photos.kept.first().map { it.sha256 })
        assertEquals(1, files().size)
    }

    @Test
    fun f021_as2_7_an_unsent_photo_goes_30_days_after_a_sale_without_an_order_and_90_after_any_other() = runTest {
        val clock = MadeClock(records, tablet, backgroundScope).also { it.heard(1_000_000) }
        runCurrent()
        val photos = store(clock)
        listOf("order" to true, "no order" to false).forEach { (key, ofOrder) ->
            photos.keep(key, listOf(left))
            recorded(key, left, ofOrder = ofOrder)
        }
        suspend fun leftAfter(ms: Long): List<String> {
            tablet.elapsed += ms
            photos.eraseOld()
            return photos.kept.first().map { it.key }
        }

        assertEquals(listOf("order", "no order"), leftAfter(30.days.inWholeMilliseconds))
        assertEquals(listOf("order"), leftAfter(1))
        assertEquals(1, files().size)
        assertEquals(listOf("order"), leftAfter(60.days.inWholeMilliseconds - 1))
        assertEquals(emptyList<String>(), leftAfter(1))
        assertEquals(emptyList<File>(), files())
    }

    @Test
    fun f021_as2_7_a_sale_without_the_server_is_kept_with_its_photos_and_both_go_later() = runTest(timeout = 20.seconds) {
        shop.server.enqueue(apiResponse(500))
        val result = shop.container.record(sale(photos = listOf(left, right)), null, listOf(left, right))

        assertEquals(RecordedWithPhoto(Recorded.Kept, photoLost = false), result)
        assertEquals(2, files().size)
        assertEquals(2, shop.container.photosWaiting.first())
        shop.taken("/records")

        shop.answerRecords("{}")
        repeat(2) { shop.server.enqueue(apiResponse(201)) }
        shop.container.forgetDevice(ErrorCode.Revoked)
        shop.container.sendInBackground()

        val sent = shop.taken("/records").record()
        val key = sent["key"].toString().trim('"')
        val bodies = List(2) { shop.taken("/service-photos") }.onEach { assertEquals("phone-token", it.headers["X-Wattlark-Phone"]) }.map { it.body!!.utf8() }
        assertTrue(bodies.all { "name=\"key\"\r\n\r\n$key\r\n" in it && "Content-Type: image/jpeg" in it })
        assertTrue("left shoe" in bodies[0] && "right shoe" in bodies[1])
        assertEquals(0, shop.container.photosWaiting.first())
        assertEquals(emptyList<File>(), files())
    }

    @Test
    fun f021_as2_7_the_same_picture_on_two_lines_is_kept_once() = runTest(timeout = 20.seconds) {
        shop.server.close()
        val sale = sale(photos = listOf(left)).run { copy(lines = lines + lines) }

        shop.container.record(sale, null, listOf(left, left))

        assertEquals(1, shop.records.servicePhotos.first().size)
        assertEquals(1, files().size)
    }

    @Test
    fun f021_as2_7_a_refused_sale_leaves_no_photo() = runTest(timeout = 20.seconds) {
        shop.answerRecords("""{"message":"No open shift.","code":"no_open_shift"}""", outcome = "refused")

        val result = shop.container.record(sale(photos = listOf(left)), null, listOf(left))

        assertTrue(result.result is Recorded.Refused)
        assertEquals(emptyList<File>(), files())
        assertEquals(emptyList<KeptServicePhoto>(), shop.records.servicePhotos.first())
    }

    @Test
    fun f021_as2_7_a_full_tablet_records_the_sale_without_the_photos_and_says_space() = runTest(timeout = 20.seconds) {
        shop.server.close()
        folder.writeText("in the way")

        val result = shop.container.record(sale(photos = listOf(left)), null, listOf(left))

        assertEquals(RecordedWithPhoto(Recorded.Kept, photoLost = false, servicePhotosLost = true), result)
        assertSaysSpace(shop.records.records.first().single().entry()!!.data())
        assertEquals(emptyList<KeptServicePhoto>(), shop.records.servicePhotos.first())
    }

    @Test
    fun f021_as2_7_photos_that_take_the_room_of_the_sale_itself_give_way_to_it() = runTest {
        val tried = mutableListOf<Entry.SaleMade>()

        val result = ServicePhotoRecorder(store(), backgroundScope).record(sale(photos = listOf(left)), listOf(left)) { sale, _ ->
            tried += sale
            RecordedWithPhoto(if (files().isEmpty()) Recorded.Kept else Recorded.Full, photoLost = false)
        }

        assertEquals(RecordedWithPhoto(Recorded.Kept, photoLost = false, servicePhotosLost = true), result)
        assertEquals(2, tried.size)
        assertSaysSpace(tried.last().data())
    }

    /** Only what needs a photo says why it has none (contracts/attendant-api.md). */
    private fun assertSaysSpace(data: JsonObject) {
        val (shoes, bag, pack) = data["lines"]!!.jsonArray.map { it.jsonObject }
        assertEquals("\"space\"", shoes["no_photo"].toString())
        assertNull(bag["no_photo"])
        assertNull("a package leaves it to its parts", pack["no_photo"])
        val part = pack["parts"]!!.jsonArray.single().jsonObject
        assertEquals("\"space\"", part["no_photo"].toString())
        assertTrue(listOf(shoes, bag, pack, part).none { "photos" in it })
    }

    private fun sale(photos: List<ServicePhoto>): Entry.SaleMade {
        val sold = photos.map { SoldPhoto(1, it.sha256, beforeMs = 5_000) }
        return Entry.SaleMade(
            Which(id = "shift1"),
            Paid.Cash,
            listOf(
                Entry.SaleMade.Line(Ref("shoes", "Shoe cleaning"), ItemKind.Service, 1, 25_000, asksPhoto = Asks.Required, photos = sold),
                Entry.SaleMade.Line(Ref("bag", "Bag"), ItemKind.Service, 1, 5_000, asksPhoto = Asks.Optional, photos = sold),
                Entry.SaleMade.Line(
                    Ref("standard", "Standard"),
                    ItemKind.Package,
                    1,
                    9_000,
                    parts = listOf(Entry.SaleMade.Part(Ref("shoes", "Shoe cleaning"), ItemKind.Service, 1, asksPhoto = Asks.Required, photos = sold)),
                ),
            ),
        )
    }

    private fun TestScope.store(clock: MadeClock = MadeClock(records, tablet, backgroundScope)) =
        ServicePhotoStore(PhotoFiles(folder, PlainCipher), records, clock)

    private suspend fun recorded(key: String, vararg photos: ServicePhoto, ofOrder: Boolean = true) {
        val here = records.enrolments().lastOrNull() ?: records.enrolled("p1")
        val sold = SoldPhotos(photos.map { it.sha256 }.toSet(), ofOrder)
        records.add(here, newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed), RecordState.Waiting, servicePhotos = sold)
    }

    private fun files() = folder.listFiles().orEmpty().toList()
}
