package app.wattlark.attendant.update

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.MutablePreferences
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.device.ServerAddress
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

private val Context.updateData: DataStore<Preferences> by preferencesDataStore(name = "update")

/** What is known of updates between two starts (031 data-model "On the device"). */
data class KeptUpdate(
    /** When the app last checked by itself. */
    val checkedAt: Long? = null,
    /** The last offer that had Install. */
    val offer: Offer? = null,
    val laterUntil: Long? = null,
    /** The version for which the person went to allow installs. */
    val wanted: AppVersion? = null,
    /** The server that was scanned for it, when the device was not enrolled yet. */
    val wantedAt: ServerAddress? = null,
    /** The server's, as last heard. */
    val server: String? = null,
)

/** Its own file, so that forgetting a server does not clear how the device looks, and the reverse. */
class UpdateStore(private val data: DataStore<Preferences>) {
    constructor(context: Context) : this(context.applicationContext.updateData)

    val kept: Flow<KeptUpdate> = data.data.map { prefs ->
        KeptUpdate(
            checkedAt = prefs[CHECKED_AT],
            offer = prefs[OFFER]?.let { ApiJson.decodeFromString<Offer>(it) },
            laterUntil = prefs[LATER_UNTIL],
            wanted = prefs[WANTED]?.let(AppVersion::of),
            wantedAt = prefs[WANTED_AT]?.let { ApiJson.decodeFromString<ServerAddress>(it) },
            server = prefs[SERVER],
        )
    }.distinctUntilChanged()

    suspend fun checked(at: Long) = change { it[CHECKED_AT] = at }

    suspend fun heard(server: AppVersion) = change { it[SERVER] = server.name }

    /** Null when nothing can be installed. Later is over with another offer. */
    suspend fun keep(offer: Offer?) = change {
        val now = offer?.let { of -> ApiJson.encodeToString(of) }
        if (now != it[OFFER]) it -= LATER_UNTIL
        if (now == null) it -= OFFER else it[OFFER] = now
    }

    suspend fun later(until: Long) = change { it[LATER_UNTIL] = until }

    suspend fun want(version: AppVersion?, at: ServerAddress? = null) = change {
        if (version == null) it -= WANTED else it[WANTED] = version.code
        if (at == null) it -= WANTED_AT else it[WANTED_AT] = ApiJson.encodeToString(at)
    }

    suspend fun clear() = change { it.clear() }

    private suspend fun change(change: (MutablePreferences) -> Unit) {
        try {
            data.edit { change(it) }
        } catch (_: IOException) {
            // No room: the next check says it again.
        }
    }

    private companion object {
        val CHECKED_AT = longPreferencesKey("checked_at")
        val OFFER = stringPreferencesKey("offer")
        val LATER_UNTIL = longPreferencesKey("later_until")
        val WANTED = intPreferencesKey("wanted")
        val WANTED_AT = stringPreferencesKey("wanted_at")
        val SERVER = stringPreferencesKey("server")
    }
}
