package app.wattlark.attendant.photos

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemPhoto
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import okhttp3.ResponseBody

/** The pictures of what was sold, for the screens: those of this tablet at once, the others from the server (021 research R18). */
class ShownPhotos(
    private val own: UnsentPhotos,
    private val smallOnes: SmallPhotos,
    /** While it is false the server is not asked, so that nobody waits for it. */
    val connected: Flow<Boolean>,
    private val ask: suspend (id: String) -> ApiResult<ResponseBody>,
) {
    /** Null when it is not on this tablet and does not come. */
    suspend fun small(photo: ItemPhoto): ByteArray? = ownOf(photo) ?: smallOnes.picture(photo)

    /** The same; a large one is never kept. */
    suspend fun large(photo: ItemPhoto): ByteArray? = ownOf(photo) ?: if (connected.first()) photo.askedFrom(ask) else null

    private suspend fun ownOf(photo: ItemPhoto): ByteArray? = own.kept.first().find { it.sha256 == photo.sha256 }?.let {
        try {
            own.read(it)
        } catch (_: IOException) {
            null
        }
    }
}
