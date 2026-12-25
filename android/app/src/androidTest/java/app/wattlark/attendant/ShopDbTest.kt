package app.wattlark.attendant

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import androidx.test.core.app.ApplicationProvider
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.device.KeystoreTokenCipher
import app.wattlark.attendant.device.seal
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Cached
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.ShopDb
import app.wattlark.attendant.records.SoldPhotos
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ShopDbTest : RecordStoreRules() {
    private val context: Context = ApplicationProvider.getApplicationContext()
    private val name = "shop-test-${System.nanoTime()}.db"
    private val open = mutableListOf<ShopDb>()

    override fun open(): RecordStore {
        open.forEach { it.close() }
        return ShopDb(context, name).also { open += it }
    }

    override fun fill() = open.last().allowNoMorePages()

    @After
    fun remove() {
        open.forEach { it.close() }
        context.deleteDatabase(name)
    }

    @Test
    fun f013_store_seals_what_was_recorded() = runTest {
        val store = open()
        store.wait(store.enrolled("p1"), "a1", content = """{"reference":"REF12345"}""")
        assertEquals("""{"reference":"REF12345"}""", open().records.first().single().made.content)
        open.forEach { it.close() }

        val file = context.getDatabasePath(name).readBytes().toString(Charsets.ISO_8859_1)
        assertTrue("the record is in the file", "a1" in file)
        assertFalse("REF12345" in file)
        assertFalse("token of p1" in file)
    }

    @Test
    fun f015_an_update_adds_the_photos_and_keeps_every_record() = runTest {
        SQLiteDatabase.openOrCreateDatabase(context.getDatabasePath(name).apply { parentFile!!.mkdirs() }, null).use { db ->
            ShopDb.SCHEMA.forEach(db::execSQL)
            db.version = 1
            db.execSQL("INSERT INTO enrolments VALUES (1, 'p1', ?, 's1', 'Main St', '127.0.0.1', 8731, 'pin', 3)", arrayOf(KeystoreTokenCipher.seal("token of p1")))
            listOf("a1", "a2").forEachIndexed { at, key ->
                db.execSQL(
                    "INSERT INTO records VALUES (1, ?, ?, 'Waiting', 'Sale', 'sign-in-1', 'u1', 'Ana', 1, 0, ?)",
                    arrayOf<Any>(at + 1, key, KeystoreTokenCipher.seal("""{"n":$at}""")),
                )
            }
        }

        val store = open()

        assertEquals(listOf("a1" to """{"n":0}""", "a2" to """{"n":1}"""), store.records.first().map { it.made.key to it.made.content })
        val here = store.enrolments().single()
        assertEquals(3L, store.add(here, newRecord("a3"), RecordState.Waiting, photo = "hash").seq)
        assertEquals("a3", store.photoList.photos.first().single().key)
    }

    /** 014 needs no step of its own: records and answers are kept by the name of their kind. */
    @Test
    fun f014_a_file_of_version_3_of_the_app_takes_the_queue_and_keeps_its_records() = runTest {
        SQLiteDatabase.openOrCreateDatabase(context.getDatabasePath(name).apply { parentFile!!.mkdirs() }, null).use { db ->
            ShopDb.SCHEMA.forEach(db::execSQL)
            ShopDb.UPGRADES.take(1).forEach { it(db) }
            db.version = 2
            db.execSQL("INSERT INTO enrolments VALUES (1, 'p1', ?, 's1', 'Main St', '127.0.0.1', 8731, 'pin', 2)", arrayOf(KeystoreTokenCipher.seal("token of p1")))
            db.execSQL("INSERT INTO records VALUES (1, 1, 'a1', 'Waiting', 'Sale', 'sign-in-1', 'u1', 'Ana', 1, 0, ?)", arrayOf(KeystoreTokenCipher.seal("{}")))
        }

        val store = open()
        val here = store.enrolments().single()
        val kinds = listOf(RecordKind.Queue, RecordKind.Payment, RecordKind.PaymentUndo)
        kinds.forEach { store.add(here, newRecord("$it").copy(kind = it), RecordState.Waiting) }
        store.keep(Answer.InQueue.name, Cached("""{"revision":1,"orders":[]}""", through = 1, receivedMs = 5))

        assertEquals(listOf(RecordKind.Sale) + kinds, open().records.first().map { it.made.kind })
        assertEquals(1L, open.last().cached(Answer.InQueue.name)?.through)
    }

    /** The shop's tablet has a file of version 7 of the app, with what it has not sent yet. */
    @Test
    fun f021_as2_7_a_file_of_version_7_of_the_app_takes_photos_of_services_and_keeps_the_rest() = runTest {
        SQLiteDatabase.openOrCreateDatabase(context.getDatabasePath(name).apply { parentFile!!.mkdirs() }, null).use { db ->
            ShopDb.SCHEMA.forEach(db::execSQL)
            ShopDb.UPGRADES.take(1).forEach { it(db) }
            db.version = 2
            db.execSQL("INSERT INTO enrolments VALUES (1, 'p1', ?, 's1', 'Main St', '127.0.0.1', 8731, 'pin', 2)", arrayOf(KeystoreTokenCipher.seal("token of p1")))
            db.execSQL("INSERT INTO records VALUES (1, 1, 'a1', 'Waiting', 'Sale', 'sign-in-1', 'u1', 'Ana', 1, 0, ?)", arrayOf(KeystoreTokenCipher.seal("""{"n":0}""")))
            db.execSQL("INSERT INTO photos VALUES ('a1', 1, 'receipt', 1, 0)")
        }

        val store = open()
        val here = store.enrolments().single()
        assertEquals(2L, store.add(here, newRecord("a2"), RecordState.Waiting, servicePhotos = SoldPhotos(setOf("left"), ofOrder = true)).seq)

        val after = open()
        assertEquals(listOf("a1" to """{"n":0}""", "a2" to "{}"), after.records.first().map { it.made.key to it.made.content })
        assertEquals(listOf("a1" to "receipt"), after.photoList.photos.first().map { it.key to it.sha256 })
        assertEquals(listOf("a2" to "left"), after.servicePhotoList.servicePhotos.first().map { it.photo.key to it.photo.sha256 })
    }

    @Test
    fun f014_the_released_orders_of_a_busy_month_are_read_back() = runTest {
        // Android reads no row over 2 MB at once.
        val month = Cached((1..400_000).joinToString(","), through = 7, receivedMs = 9)
        open().keep(Answer.Released.name, month)

        assertEquals(month, open().cached(Answer.Released.name))
        assertEquals(null, open().cached(Answer.InQueue.name))
    }

    @Test
    fun f013_store_is_on_the_disk_before_it_says_saved() = runTest {
        val store = open()
        store.enrolled("p1")

        assertEquals("2", open.last().setting("synchronous"))
        assertFalse(open.last().setting("journal_mode").equals("wal", ignoreCase = true))
    }
}
