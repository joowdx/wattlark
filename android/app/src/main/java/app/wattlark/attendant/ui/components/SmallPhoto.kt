package app.wattlark.attendant.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.produceState
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.photos.ShownPhotos
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** A picture that is read from the tablet or comes from the server. */
sealed interface PhotoNow {
    val pictureOrNull: ImageBitmap? get() = (this as? Here)?.picture

    data object NotYet : PhotoNow

    data object NotHere : PhotoNow

    data class Here(val picture: ImageBitmap) : PhotoNow
}

/** Tried again when the server is back; both sides are at least [atLeast] long. */
@Composable
fun rememberSmallPhoto(photo: ItemPhoto, from: ShownPhotos, atLeast: Dp): PhotoNow {
    val connected by from.connected.collectAsStateWithLifecycle(null)
    val pixels = with(LocalDensity.current) { atLeast.roundToPx() }
    return key(photo.sha256) {
        produceState<PhotoNow>(PhotoNow.NotYet, photo, connected) {
            if (value is PhotoNow.Here) return@produceState
            val picture = from.small(photo)?.let { withContext(Dispatchers.Default) { pictureOf(it, pixels) } }
            value = picture?.let(PhotoNow::Here) ?: PhotoNow.NotHere
        }.value
    }
}
