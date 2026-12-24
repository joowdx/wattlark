package app.wattlark.attendant.photos

import android.graphics.Bitmap
import androidx.core.graphics.scale
import java.io.ByteArrayOutputStream

private const val LONG_SIDE = 1600
private const val MOST_BYTES = 300 * 1024
private val QUALITIES = listOf(85, 70, 55, 40)

/** A new JPEG of at most 300 KB. Drawn anew, it carries nothing about the place or the device (015 research R11). */
fun smallerPicture(picture: Bitmap): ByteArray {
    var smaller = picture.within(LONG_SIDE)
    while (true) {
        QUALITIES.forEach { quality -> smaller.jpeg(quality).let { if (it.size <= MOST_BYTES) return it } }
        smaller = smaller.within(maxOf(smaller.width, smaller.height) * 3 / 4)
    }
}

private fun Bitmap.within(side: Int): Bitmap {
    val longest = maxOf(width, height)
    if (longest <= side) return this
    return scale(maxOf(1, width * side / longest), maxOf(1, height * side / longest))
}

private fun Bitmap.jpeg(quality: Int): ByteArray =
    ByteArrayOutputStream().also { compress(Bitmap.CompressFormat.JPEG, quality, it) }.toByteArray()
