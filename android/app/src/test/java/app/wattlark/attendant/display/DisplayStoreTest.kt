package app.wattlark.attendant.display

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class DisplayStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun as8_2_a_missing_or_unknown_word_is_green() = onFile { data ->
        val store = DisplayStore(data)
        assertEquals(Highlight.Green, store.highlight.first())

        data.edit { it[stringPreferencesKey("highlight")] = "purple" }
        assertEquals(Highlight.Green, store.highlight.first())
    }

    @Test
    fun as8_4_the_highlight_is_kept_after_a_restart() {
        Highlight.entries.forEach { chosen ->
            onFile { DisplayStore(it).choose(chosen) }
            onFile { assertEquals(chosen, DisplayStore(it).highlight.first()) }
        }
    }

    @Test
    fun as8_4_the_highlight_is_kept_by_a_new_enrolment() = runBlocking {
        TestShop(folder.root).use { shop ->
            shop.container.displayStore.choose(Highlight.Amber)

            shop.container.forgetDevice(ErrorCode.Revoked)
            assertEquals(Highlight.Amber, shop.container.displayStore.highlight.first())

            shop.container.deviceStore.enrol(ServerAddress("10.0.0.2", 8721, "pin"), Enrolment("p2", "t2", "Counter 2", Ref("s1", "Main St")))
            assertEquals(Highlight.Amber, shop.container.displayStore.highlight.first())
        }
    }

    /** One run of the app: a store may hold the file only until its scope has ended. */
    private fun onFile(block: suspend (DataStore<Preferences>) -> Unit) = runBlocking {
        val job = Job()
        val data = PreferenceDataStoreFactory.create(scope = CoroutineScope(Dispatchers.IO + job)) {
            File(folder.root, "display.preferences_pb")
        }
        block(data)
        job.cancelAndJoin()
    }
}
