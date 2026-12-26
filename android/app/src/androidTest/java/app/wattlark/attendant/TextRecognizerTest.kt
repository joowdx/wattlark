package app.wattlark.attendant

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import app.wattlark.attendant.pay.FoundNumber
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.pay.ReceiptReader
import app.wattlark.attendant.photos.textLines
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** From the picture of a receipt to its lines, on the tablet itself (015 research R11). */
class TextRecognizerTest {
    @Test
    fun f015_as8_1_the_number_and_the_amount_of_a_picture_are_read() {
        val read = read(madeUpReceipt("Payment sent", "Amount", "PHP 15.00", "Ref No. 7012345678901"))

        assertEquals(listOf(FoundNumber("7012345678901", "Ref No.")), read.numbers)
        assertEquals(1_500L, read.amountMinor)
    }

    @Test
    fun f015_each_line_says_where_it_stands() {
        val (above, below) = runBlocking { textLines(madeUpReceipt("Amount", "PHP 15.00")) }

        assertTrue("$above is above $below", above.bottom <= below.top)
        assertTrue("$above is as wide as its text", above.left in 40..100 && above.right in 250..400)
    }

    @Test
    fun f015_as8_3_a_picture_without_text_has_no_lines() {
        assertEquals(ReadReceipt(emptyList(), amountMinor = null), read(madeUpReceipt()))
    }

    @Test
    fun f026_as5_1_a_photo_that_leans_or_lies_on_its_side_is_read_the_same() {
        val straight = madeUpReceipt("Paid to", "LIZA MADEUP", "Amount", "PHP 15.00", "Ref No. 7012345678901", "Dec 27, 2026 10:32 AM")
        val expected = read(straight)
        assertEquals("2026-12-27", expected.details.day)

        listOf(5f, -5f, 90f, 270f).forEach { assertEquals("turned by $it", expected, read(turned(straight, it))) }
    }

    private fun turned(picture: Bitmap, degrees: Float) =
        Bitmap.createBitmap(picture, 0, 0, picture.width, picture.height, Matrix().apply { postRotate(degrees) }, true)

    private fun read(picture: Bitmap) = runBlocking { ReceiptReader.read(textLines(picture)) }
}

/** A white picture as tall as a phone's screen, with [lines] under each other and nothing real on it. */
fun madeUpReceipt(vararg lines: String): Bitmap = Bitmap.createBitmap(900, 1600, Bitmap.Config.ARGB_8888).also {
    val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 64f }
    val canvas = Canvas(it).apply { drawColor(Color.WHITE) }
    lines.forEachIndexed { i, line -> canvas.drawText(line, 60f, 200f + 140f * i, paint) }
}
