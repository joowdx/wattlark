package app.wattlark.attendant.photos

import android.graphics.Bitmap
import app.wattlark.attendant.pay.TextLine
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.Text
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import kotlin.coroutines.resume
import kotlinx.coroutines.suspendCancellableCoroutine

/**
 * The lines of text in [picture], read with the model inside the app (works offline). None when it cannot be read:
 * the attendant then types the number.
 */
suspend fun textLines(picture: Bitmap): List<TextLine> = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS).use { reader ->
    suspendCancellableCoroutine { read ->
        reader.process(InputImage.fromBitmap(picture, 0)).addOnCompleteListener { task ->
            read.resume(if (task.isSuccessful) task.result.lines() else emptyList())
        }
    }
}

private fun Text.lines(): List<TextLine> = textBlocks.flatMap { it.lines }.mapNotNull { line ->
    line.boundingBox?.let { TextLine(line.text, it.left, it.top, it.right, it.bottom) }
}
