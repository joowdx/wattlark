package app.wattlark.attendant

import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.photos.KeptPhoto
import app.wattlark.attendant.photos.KeptServicePhoto
import app.wattlark.attendant.photos.PhotoList
import app.wattlark.attendant.photos.ServicePhotoList
import app.wattlark.attendant.records.BootClock
import app.wattlark.attendant.records.Cached
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.NewRecord
import app.wattlark.attendant.records.NotSaved
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.SoldPhotos
import app.wattlark.attendant.records.TabletEnrolment
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/** The rules of the tablet's own list (013 data-model.md "shop.db"), for the real one and the one in memory. */
abstract class RecordStoreRules {
    /** Opens the same data again, as after the app was stopped. */
    abstract fun open(): RecordStore

    /** Leaves no room for another record. */
    abstract fun fill()

    @Test
    fun f013_store_numbers_records_without_gaps() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        val elsewhere = store.enrolled("p2")

        assertEquals(listOf(1L, 2L, 3L), List(3) { store.wait(here, "a$it").seq })
        assertEquals("each enrolment has its own numbers", 1L, store.wait(elsewhere, "b").seq)
        assertEquals("the numbers go on", 4L, open().wait(here, "a4").seq)
    }

    @Test
    fun f013_store_keeps_records_in_the_order_made() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        val made = List(3) { store.wait(here, "a$it") }

        assertEquals(made, store.records.first())
        assertEquals(made, open().records.first())
        store.sent(made[0])
        assertEquals(made.drop(1), store.records.first())
        assertEquals(made.drop(1), open().records.first())
    }

    @Test
    fun f013_store_uses_a_refused_number_again() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        store.wait(here, "a1")
        val refused = store.ask(here, "a2")

        assertTrue(store.takeBack(refused))

        assertEquals(1, store.records.first().size)
        assertEquals(2L, store.wait(here, "a3").seq)
    }

    @Test
    fun f013_store_takes_back_only_the_last_record_that_was_asked_for() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        val waiting = store.wait(here, "a1")
        val asked = store.ask(here, "a2")
        store.wait(here, "a3")

        assertFalse("nobody can be asked about a waiting one", store.takeBack(waiting))
        assertFalse("a gap would be left", store.takeBack(asked))

        assertEquals(3, store.records.first().size)
        assertEquals(4L, store.wait(here, "a4").seq)
    }

    @Test
    fun f013_store_lets_a_record_wait_when_no_answer_came() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        val asked = store.ask(here, "a1")
        assertEquals(RecordState.Asking, store.records.first().single().state)

        store.letWait(asked)

        assertEquals(RecordState.Waiting, store.records.first().single().state)
        assertFalse(store.takeBack(asked))
    }

    @Test
    fun f013_store_waits_after_the_app_was_stopped_while_asking() = runTest {
        val store = open()
        store.ask(store.enrolled("p1"), "a1")

        assertEquals(RecordState.Waiting, open().records.first().single().state)
    }

    @Test
    fun f013_store_leaves_nothing_of_a_record_that_does_not_fit() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        store.wait(here, "a1")
        fill()

        assertThrows(NotSaved::class.java) {
            kotlinx.coroutines.runBlocking { store.wait(here, "a2", content = "x".repeat(200_000)) }
        }

        assertEquals(listOf("a1"), store.records.first().map { it.made.key })
        assertEquals(listOf("a1"), open().records.first().map { it.made.key })
        assertEquals(2L, open().wait(here, "a3").seq)
    }

    @Test
    fun f013_store_keeps_an_old_enrolment_until_its_records_are_sent() = runTest {
        val store = open()
        val old = store.enrolled("p1")
        val last = store.wait(old, "a1")
        val new = store.enrolled("p2")

        assertFalse(store.forget(old))
        assertEquals(listOf(old, new), open().enrolments())

        store.sent(last)
        assertTrue(store.forget(old))
        assertEquals(listOf(new), store.enrolments())
    }

    @Test
    fun f015_store_keeps_a_photo_with_its_record_and_after_it() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        store.wait(here, "a1")
        val sale = store.add(here, newRecord("a2", boot = 7, elapsedMs = 60), RecordState.Waiting, photo = "hash")
        val photo = KeptPhoto("a2", here.id, "hash", boot = 7, elapsedMs = 60)

        assertEquals(listOf(photo), store.photoList.photos.first())
        store.sent(sale)
        assertEquals("the server has only the sale", listOf(photo), store.photoList.photos.first())
        assertEquals(listOf(photo), open().photoList.photos.first())

        open().photoList.drop("a2")
        assertEquals(emptyList<KeptPhoto>(), open().photoList.photos.first())
    }

    @Test
    fun f015_store_keeps_no_photo_of_a_refused_record() = runTest {
        val store = open()
        val asked = store.add(store.enrolled("p1"), newRecord("a1"), RecordState.Asking, photo = "hash")

        assertTrue(store.takeBack(asked))

        assertEquals(emptyList<KeptPhoto>(), store.photoList.photos.first())
        assertEquals(emptyList<KeptPhoto>(), open().photoList.photos.first())
    }

    @Test
    fun f015_store_keeps_an_old_enrolment_until_its_photos_are_sent() = runTest {
        val store = open()
        val old = store.enrolled("p1")
        store.sent(store.add(old, newRecord("a1"), RecordState.Waiting, photo = "hash"))
        store.enrolled("p2")

        assertFalse(store.forget(old))

        store.photoList.drop("a1")
        assertTrue(store.forget(old))
    }

    @Test
    fun f021_as2_7_store_keeps_the_photos_of_a_sale_with_its_record_and_after_it() = runTest {
        val store = open()
        val here = store.enrolled("p1")
        val sold = SoldPhotos(setOf("left", "right"), ofOrder = true)
        val sale = store.add(here, newRecord("a1", boot = 7, elapsedMs = 60), RecordState.Waiting, photo = "receipt", servicePhotos = sold)
        val (left, right) = listOf("left", "right").map { KeptServicePhoto(KeptPhoto("a1", here.id, it, boot = 7, elapsedMs = 60), ofOrder = true) }

        assertEquals(listOf(left, right), store.servicePhotoList.servicePhotos.first())
        store.sent(sale)
        assertEquals(listOf(left, right), open().servicePhotoList.servicePhotos.first())

        open().servicePhotoList.dropServicePhoto(left.photo)
        assertEquals(listOf(right), open().servicePhotoList.servicePhotos.first())
        assertEquals("the receipt is another list", listOf("receipt"), open().photoList.photos.first().map { it.sha256 })
    }

    @Test
    fun f021_as2_7_store_keeps_no_photo_of_a_service_of_a_refused_sale() = runTest {
        val store = open()
        val asked = store.add(store.enrolled("p1"), newRecord("a1"), RecordState.Asking, servicePhotos = SoldPhotos(setOf("left"), ofOrder = false))

        assertTrue(store.takeBack(asked))

        assertEquals(emptyList<KeptServicePhoto>(), store.servicePhotoList.servicePhotos.first())
        assertEquals(emptyList<KeptServicePhoto>(), open().servicePhotoList.servicePhotos.first())
    }

    @Test
    fun f021_as2_7_store_keeps_an_old_enrolment_until_its_photos_of_services_are_sent() = runTest {
        val store = open()
        val old = store.enrolled("p1")
        store.sent(store.add(old, newRecord("a1"), RecordState.Waiting, servicePhotos = SoldPhotos(setOf("left"), ofOrder = false)))
        store.enrolled("p2")

        assertFalse(store.forget(old))

        store.servicePhotoList.dropServicePhoto(store.servicePhotoList.servicePhotos.first().single().photo)
        assertTrue(store.forget(old))
    }

    @Test
    fun f013_store_keeps_one_clock_for_each_start_of_the_tablet() = runTest {
        val store = open()
        store.keepClock(BootClock(boot = 7, serverMs = 1_000, elapsedMs = 10))
        store.keepClock(BootClock(boot = 7, serverMs = 2_000, elapsedMs = 1_010))
        store.keepClock(BootClock(boot = 8, serverMs = 9_000, elapsedMs = 5))

        val expected = listOf(BootClock(7, 2_000, 1_010), BootClock(8, 9_000, 5))
        assertEquals(expected, open().clocks())
    }

    @Test
    fun f013_store_keeps_the_last_answer_of_each_name() = runTest {
        val store = open()
        store.keep("stock", Cached("""{"items":[]}""", through = 3, receivedMs = 1_000))
        store.keep("stock", Cached("""{"items":[1]}""", through = 4, receivedMs = 2_000))

        assertEquals(Cached("""{"items":[1]}""", 4, 2_000), open().cached("stock"))
        assertNull(store.cached("catalogue"))
        store.keep("catalogue", Cached("{}", through = 4, receivedMs = 2_000))
        store.dropCached("catalogue")
        assertNull(store.cached("catalogue"))
        assertEquals(4L, store.cached("stock")?.through)
        store.clearCache()
        assertNull(store.cached("stock"))
    }
}

suspend fun RecordStore.enrolled(phoneId: String): TabletEnrolment =
    enrol(phoneId, "token of $phoneId", Ref("s1", "Main St"), ServerAddress("127.0.0.1", 8731, "pin"))

suspend fun RecordStore.wait(on: TabletEnrolment, key: String, content: String = "{}"): KeptRecord =
    add(on, newRecord(key, content), RecordState.Waiting)

suspend fun RecordStore.ask(on: TabletEnrolment, key: String): KeptRecord = add(on, newRecord(key), RecordState.Asking)

fun newRecord(key: String, content: String = "{}", boot: Int = 1, elapsedMs: Long = 0) =
    NewRecord(key, RecordKind.Sale, "sign-in-1", Ref("u1", "Ana"), boot, elapsedMs, content)

/** What keeps the records lists their photos too. */
val RecordStore.photoList get() = this as PhotoList
val RecordStore.servicePhotoList get() = this as ServicePhotoList
