package app.wattlark.attendant.device

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

private val Context.displayData: DataStore<Preferences> by preferencesDataStore(name = "display")

/** How this phone looks. Its own file, because enrolling and forgetting clear the device's (AS8-4). */
class DisplayStore(private val data: DataStore<Preferences>) {
    constructor(context: Context) : this(context.applicationContext.displayData)

    val highlight: Flow<Highlight> = data.data.map { Highlight.of(it[HIGHLIGHT]) }.distinctUntilChanged()

    suspend fun choose(highlight: Highlight) {
        data.edit { it[HIGHLIGHT] = highlight.word }
    }

    private companion object {
        val HIGHLIGHT = stringPreferencesKey("highlight")
    }
}
