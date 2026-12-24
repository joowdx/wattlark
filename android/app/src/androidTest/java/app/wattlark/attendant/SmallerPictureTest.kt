package app.wattlark.attendant

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import app.wattlark.attendant.photos.smallerPicture
import java.util.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The picture that is kept and sent (015 research R11). */
class SmallerPictureTest {
    @Test
    fun f015_a_picture_is_made_smaller_and_keeps_its_shape() {
        val photo = smallerPicture(picture(3000, 4000)).decoded()

        assertEquals(1200 to 1600, photo.width to photo.height)
    }

    @Test
    fun f015_a_small_picture_is_not_made_larger() {
        val photo = smallerPicture(picture(600, 800)).decoded()

        assertEquals(600 to 800, photo.width to photo.height)
    }

    @Test
    fun f015_even_a_busy_picture_has_at_most_300_kb() {
        val random = Random(1)
        val noise = Bitmap.createBitmap(IntArray(1600 * 1200) { random.nextInt() or (0xFF shl 24) }, 1600, 1200, Bitmap.Config.ARGB_8888)

        assertTrue(smallerPicture(noise).size <= 300 * 1024)
    }

    /** A JPEG keeps such data in the segments that begin with "Exif" and "http://ns.adobe.com". */
    @Test
    fun f015_a_picture_says_nothing_of_the_place_or_the_device() {
        val jpeg = smallerPicture(picture(600, 800))
        val text = jpeg.toString(Charsets.ISO_8859_1)

        assertEquals("FFD8", "%02X%02X".format(jpeg[0], jpeg[1]))
        assertTrue(listOf("Exif", "ns.adobe.com", android.os.Build.MODEL).none { it in text })
    }

    @Test
    fun f015_nothing_goes_to_the_gallery() {
        val gallery = ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver
        fun pictures() = gallery.query(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, null, null, null, null)!!.use { it.count }
        val before = pictures()

        smallerPicture(picture(600, 800))

        assertEquals(before, pictures())
    }

    private fun ByteArray.decoded() = BitmapFactory.decodeByteArray(this, 0, size)

    private fun picture(width: Int, height: Int) = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).also {
        val canvas = Canvas(it)
        canvas.drawColor(Color.WHITE)
        canvas.drawText("Ref No. 1234567890", 50f, 200f, Paint().apply { textSize = 60f })
    }
}
