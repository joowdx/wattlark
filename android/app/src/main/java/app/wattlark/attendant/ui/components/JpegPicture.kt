package app.wattlark.attendant.ui.components

import android.graphics.BitmapFactory
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.produceState
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** [PhotoNow.NotHere] when [jpeg] is no picture. */
@Composable
fun rememberPicture(jpeg: ByteArray): PhotoNow = key(jpeg) {
    rememberDecoded { BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size)?.asImageBitmap() }
}

/** The same, no larger than a small one needs: both sides are still [atLeast] that long. */
@Composable
fun rememberPicture(jpeg: ByteArray, atLeast: Dp): PhotoNow {
    val pixels = with(LocalDensity.current) { atLeast.roundToPx() }
    return key(jpeg, pixels) { rememberDecoded { pictureOf(jpeg, pixels) } }
}

/** Away from the main thread, which a large photo would hold up. */
@Composable
private fun rememberDecoded(decode: () -> ImageBitmap?): PhotoNow = produceState<PhotoNow>(PhotoNow.NotYet) {
    value = withContext(Dispatchers.Default) { decode() }?.let(PhotoNow::Here) ?: PhotoNow.NotHere
}.value

/** The same with [pixels], for where it is not drawn yet. */
fun pictureOf(jpeg: ByteArray, pixels: Int): ImageBitmap? {
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size, options)
    options.inSampleSize = (minOf(options.outWidth, options.outHeight) / pixels).coerceAtLeast(1).takeHighestOneBit()
    options.inJustDecodeBounds = false
    return BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size, options)?.asImageBitmap()
}
