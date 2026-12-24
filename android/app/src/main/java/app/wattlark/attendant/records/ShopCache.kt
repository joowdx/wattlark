package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Stock
import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerializationException

/** The answers that the tablet still needs while the server is away. */
sealed class Answer<T : Any>(val name: String, val shape: KSerializer<T>) {
    /** The price list with the machines. */
    data object Prices : Answer<Catalogue>("prices", Catalogue.serializer())

    data object Units : Answer<Stock>("units", Stock.serializer())

    /** The open shift of one attendant, with its sales. */
    data class OpenShift(val userId: String) : Answer<Shift>("open_shift:$userId", Shift.serializer())
}

/** [through] is the last record of this tablet that [value] includes; [receivedMs] is the server's time. */
data class LastAnswer<T>(val value: T, val through: Long, val receivedMs: Long)

/** Keeps the last answer of each kind on the tablet. */
class ShopCache(private val store: RecordStore, private val clock: MadeClock) {
    suspend fun <T : Any> keep(answer: Answer<T>, result: ApiResult.Ok<T>) {
        val json = ApiJson.encodeToString(answer.shape, result.value)
        ifThereIsRoom { store.keep(answer.name, Cached(json, result.through ?: 0, clock.now().ms)) }
    }

    /** Null when it was never received, or by an app whose shapes were different. */
    suspend fun <T : Any> last(answer: Answer<T>): LastAnswer<T>? {
        val kept = store.cached(answer.name) ?: return null
        val value = try {
            ApiJson.decodeFromString(answer.shape, kept.json)
        } catch (_: SerializationException) {
            return null
        }
        return LastAnswer(value, kept.through, kept.receivedMs)
    }

    /** The server said that there is none any more. */
    suspend fun drop(answer: Answer<*>) = ifThereIsRoom { store.dropCached(answer.name) }

    /** The server has these answers; losing one must not stop a screen that just received it. */
    private inline fun ifThereIsRoom(write: () -> Unit) = try {
        write()
    } catch (_: NotSaved) {
    }
}
