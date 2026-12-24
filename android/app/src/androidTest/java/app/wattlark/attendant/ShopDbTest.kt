package app.wattlark.attendant

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.ShopDb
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
    fun f013_store_is_on_the_disk_before_it_says_saved() = runTest {
        val store = open()
        store.enrolled("p1")

        assertEquals("2", open.last().setting("synchronous"))
        assertFalse(open.last().setting("journal_mode").equals("wal", ignoreCase = true))
    }
}
