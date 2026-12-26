package app.wattlark.attendant.photos

import app.wattlark.attendant.device.TokenCipher
import app.wattlark.attendant.enrolled
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.RecordState
import java.io.File
import java.security.GeneralSecurityException
import java.security.MessageDigest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import kotlin.time.Duration.Companion.days

/** The tablet's copy of a receipt's photo, until the server has it (015 research R12). */
class PhotoStoreTest {
    @get:Rule
    val root = TemporaryFolder()

    private val folder get() = File(root.root, "photos")
    private val records = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val photo = ReceiptPhoto("a receipt".toByteArray())

    @Test
    fun f015_a_photo_is_sealed_in_a_file_of_its_own() = runTest {
        val photos = opened()

        assertTrue(photos.keep("a1", photo))

        val file = folder.listFiles()!!.single()
        assertFalse("a receipt" in file.readText(Charsets.ISO_8859_1))
        assertArrayEquals(photo.jpeg, photos.read("a1"))
        assertArrayEquals("also after a restart", photo.jpeg, opened().also { recorded("a1") }.read("a1"))
    }

    @Test
    fun f015_the_hash_is_that_of_the_picture_that_is_sent() {
        val expected = MessageDigest.getInstance("SHA-256").digest("a receipt".toByteArray()).joinToString("") { "%02x".format(it) }

        assertEquals(expected, photo.sha256)
    }

    @Test
    fun f015_without_room_there_is_no_photo_and_nothing_is_left_of_it() = runTest {
        folder.writeText("a file where the photos should be")

        assertFalse(opened().keep("a1", photo))
        assertNull(opened().read("a1"))
    }

    @Test
    fun f015_a_photo_without_a_sale_is_erased_at_the_next_start() = runTest {
        val before = opened()
        before.keep("kept", photo)
        recorded("kept")
        before.keep("left", photo)

        val after = opened()

        assertNull(after.read("left"))
        assertArrayEquals(photo.jpeg, after.read("kept"))
        assertEquals(1, folder.listFiles()!!.size)
    }

    @Test
    fun f015_an_erased_photo_is_gone_from_the_disk_and_the_list() = runTest {
        val photos = opened()
        photos.keep("a1", photo)
        recorded("a1")

        photos.erase("a1")

        assertNull(photos.read("a1"))
        assertEquals(emptyList<File>(), folder.listFiles()!!.toList())
        assertEquals(emptyList<KeptPhoto>(), photos.kept.first())
    }

    @Test
    fun f015_a_photo_that_cannot_be_opened_is_no_photo() = runTest {
        val photos = opened()
        photos.keep("a1", photo)
        folder.listFiles()!!.single().writeText("damaged")

        assertNull(photos.read("a1"))
    }

    @Test
    fun f015_sc009_a_photo_older_than_90_days_is_erased_from_the_tablet() = runTest {
        val clock = clock().also { it.heard(1_000_000) }
        runCurrent()
        val photos = opened(clock)
        photos.keep("old", photo)
        recorded("old")
        tablet.elapsed += 1.days.inWholeMilliseconds
        photos.keep("newer", photo)
        recorded("newer")

        tablet.elapsed += 89.days.inWholeMilliseconds
        photos.eraseOld()
        assertEquals("on day 90 both are there", listOf("old", "newer"), photos.kept.first().map { it.key })

        tablet.elapsed += 1
        photos.eraseOld()

        assertEquals(listOf("newer"), photos.kept.first().map { it.key })
        assertNull(photos.read("old"))
        assertArrayEquals(photo.jpeg, photos.read("newer"))
    }

    @Test
    fun f026_as5_7_the_text_is_sealed_beside_its_photo_also_after_a_restart() = runTest {
        opened().keep("a1", ReceiptPhoto(photo.jpeg, "Ref No. 111222"))
        recorded("a1")

        val after = opened()

        assertArrayEquals(photo.jpeg, after.read("a1"))
        assertEquals("Ref No. 111222", after.text("a1")?.decodeToString())
        assertFalse(folder.listFiles()!!.any { "111222" in it.readText(Charsets.ISO_8859_1) })
    }

    @Test
    fun f026_as5_7_a_text_that_is_too_long_is_cut_between_two_letters() = runTest {
        val photos = opened()
        photos.keep("a1", ReceiptPhoto(photo.jpeg, "a" + "₱".repeat(10_000)))

        val text = photos.text("a1")!!

        assertEquals("a" + "₱".repeat((20 * 1024 - 1) / 3), text.decodeToString())
    }

    private fun TestScope.opened(clock: MadeClock = clock()) = PhotoStore(PhotoFiles(folder, TurnedCipher), records, clock)

    private fun TestScope.clock() = MadeClock(records, tablet, backgroundScope)

    private suspend fun recorded(key: String) {
        val here = records.enrolments().lastOrNull() ?: records.enrolled("p1")
        records.add(here, newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed), RecordState.Waiting, photo.sha256)
    }

    /** Turns every bit, so that a test sees whether something is sealed. */
    private object TurnedCipher : TokenCipher {
        override fun seal(plain: ByteArray) = MARK + plain.map { (it.toInt() xor 0xFF).toByte() }

        override fun open(sealed: ByteArray): ByteArray {
            if (!sealed.take(MARK.size).toByteArray().contentEquals(MARK)) throw GeneralSecurityException("Not sealed here")
            return sealed.drop(MARK.size).map { (it.toInt() xor 0xFF).toByte() }.toByteArray()
        }

        private val MARK = byteArrayOf(1, 2, 3)
    }
}
