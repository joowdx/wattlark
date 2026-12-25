package app.wattlark.attendant.ui.components

import android.graphics.BitmapFactory
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp

/** Null when [jpeg] is no picture. */
@Composable
fun rememberPicture(jpeg: ByteArray): ImageBitmap? =
    remember(jpeg) { BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size)?.asImageBitmap() }

/** The same, no larger than a small one needs: both sides are still [atLeast] that long. */
@Composable
fun rememberPicture(jpeg: ByteArray, atLeast: Dp): ImageBitmap? {
    val pixels = with(LocalDensity.current) { atLeast.roundToPx() }
    return remember(jpeg, pixels) { pictureOf(jpeg, pixels) }
}

/** The same with [pixels], for where it is not drawn yet. */
fun pictureOf(jpeg: ByteArray, pixels: Int): ImageBitmap? {
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size, options)
    options.inSampleSize = (minOf(options.outWidth, options.outHeight) / pixels).coerceAtLeast(1).takeHighestOneBit()
    options.inJustDecodeBounds = false
    return BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size, options)?.asImageBitmap()
}
