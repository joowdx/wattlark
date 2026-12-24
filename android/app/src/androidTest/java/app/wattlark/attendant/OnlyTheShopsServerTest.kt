package app.wattlark.attendant

import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import androidx.test.core.app.ApplicationProvider
import com.google.android.gms.tasks.Tasks
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import com.google.zxing.BarcodeFormat
import com.google.zxing.qrcode.QRCodeWriter
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The app talks only to the shop's server (constitution I). ML Kit reads on the tablet but reports figures about its
 * use to Google, so the part that sends them is taken out in the manifest (015 research R11).
 */
class OnlyTheShopsServerTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()

    @Test
    fun f015_nothing_that_reports_to_google_is_in_the_app() {
        val installed = context.packageManager.getPackageInfo(
            context.packageName,
            PackageManager.GET_SERVICES or PackageManager.GET_RECEIVERS or PackageManager.GET_PROVIDERS or
                PackageManager.GET_ACTIVITIES or PackageManager.MATCH_DISABLED_COMPONENTS,
        )
        val components = listOf(installed.services, installed.receivers, installed.providers, installed.activities)
            .flatMap { it.orEmpty().toList() }
            .map { it.name }

        assertEquals(emptyList<String>(), components.filter { "datatransport" in it })
    }

    @Test
    fun f015_the_qr_scanner_reads_without_it() {
        BarcodeScanning.getClient().use { scanner ->
            val codes = Tasks.await(scanner.process(InputImage.fromBitmap(qrPicture(), 0)), 30, TimeUnit.SECONDS)
            assertEquals(listOf("made up"), codes.map { it.rawValue })
        }
    }

    @Test
    fun f015_the_text_reader_reads_without_it() {
        TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS).use { reader ->
            val text = Tasks.await(reader.process(InputImage.fromBitmap(textPicture(), 0)), 30, TimeUnit.SECONDS)
            assertEquals("Ref No. 1234567", text.text)
        }
    }

    private fun qrPicture(): Bitmap {
        val matrix = QRCodeWriter().encode("made up", BarcodeFormat.QR_CODE, SIDE, SIDE)
        val pixels = IntArray(SIDE * SIDE) { if (matrix[it % SIDE, it / SIDE]) Color.BLACK else Color.WHITE }
        return Bitmap.createBitmap(pixels, SIDE, SIDE, Bitmap.Config.ARGB_8888)
    }

    private fun textPicture() = Bitmap.createBitmap(SIDE * 2, SIDE, Bitmap.Config.ARGB_8888).also {
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 64f }
        Canvas(it).apply { drawColor(Color.WHITE) }.drawText("Ref No. 1234567", 60f, 200f, paint)
    }

    private companion object {
        const val SIDE = 400
    }
}
