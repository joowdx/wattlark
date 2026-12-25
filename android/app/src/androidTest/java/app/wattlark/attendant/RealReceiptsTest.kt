package app.wattlark.attendant

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.util.Log
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.pay.ReceiptReader
import app.wattlark.attendant.photos.textLines
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test

/**
 * Measures the reader with photos of real receipts (015 quickstart M3). They are personal data, so they are never in
 * git: without them this is skipped. To run it, put the photos and `numbers.txt`, with a line `photo.jpg 1234567890`
 * for each, on the device:
 *
 *     adb push data/receipts/. /data/local/tmp/receipts/
 *
 * It says how many, how fast and beside which words, never a number.
 */
class RealReceiptsTest {
    @Test
    fun f015_sc008_the_right_number_is_filled_in_or_offered_for_nine_in_ten() {
        val list = File(FOLDER, "numbers.txt")
        assumeTrue("no real receipts on this device", list.canRead())
        val photos = list.readLines().filter { it.isNotBlank() }.map { it.trim().split(Regex("\\s+"), limit = 2) }
        val measured = photos.map { (file, number) -> measure(File(FOLDER, file), number.filterNot(Char::isWhitespace)) }

        measured.forEach { Log.i(TAG, "${it.file}: ${it.found}, ${it.tookMs} ms, words ${it.words}") }
        val counts = Found.entries.joinToString { found -> "$found ${measured.count { it.found == found }}" }
        val slowest = measured.maxOf { it.tookMs }
        Log.i(TAG, "$counts of ${measured.size}, slowest $slowest ms")

        assertTrue("$counts of ${measured.size}", measured.count { it.found != Found.Missed } >= measured.size * 0.9)
        assertTrue("the slowest took $slowest ms", slowest < 3_000)
    }

    private enum class Found { FilledIn, Offered, Missed }

    private class Measured(val file: String, val found: Found, val words: List<String>, val tookMs: Long)

    private fun measure(file: File, right: String): Measured {
        val picture = upright(file)
        val start = System.nanoTime()
        val read = runBlocking { ReceiptReader.read(textLines(picture)) }
        return Measured(file.name, found(read, right), read.numbers.map { it.words.replace(DIGIT, "#") }, (System.nanoTime() - start) / 1_000_000)
    }

    private fun found(read: ReadReceipt, right: String) = when {
        read.numbers.none { it.number == right } -> Found.Missed
        read.numbers.size == 1 -> Found.FilledIn
        else -> Found.Offered
    }

    /** A camera app notes in the file how it was held; the app's own camera turns the picture itself. */
    private fun upright(file: File): Bitmap {
        val picture = checkNotNull(BitmapFactory.decodeFile(file.path)) { "${file.name} is no picture" }
        val turn = when (ExifInterface(file.path).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)) {
            ExifInterface.ORIENTATION_ROTATE_90 -> 90f
            ExifInterface.ORIENTATION_ROTATE_180 -> 180f
            ExifInterface.ORIENTATION_ROTATE_270 -> 270f
            else -> return picture
        }
        return Bitmap.createBitmap(picture, 0, 0, picture.width, picture.height, Matrix().apply { postRotate(turn) }, true)
    }

    private companion object {
        const val FOLDER = "/data/local/tmp/receipts"
        const val TAG = "RealReceipts"
        val DIGIT = Regex("\\d")
    }
}
