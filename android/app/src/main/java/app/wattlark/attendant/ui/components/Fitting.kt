package app.wattlark.attendant.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.sp

private const val SMALLEST_FIGURE = 28

/** [largest], or the next smaller size down to 28 sp in which [text] stays on one line of [width] px. */
@Composable
fun fitting(text: String, largest: TextStyle, width: Int): TextStyle {
    val measurer = rememberTextMeasurer()
    val sizes = generateSequence(largest.fontSize.value) { it - 4 }.takeWhile { it >= SMALLEST_FIGURE }.map { largest.copy(fontSize = it.sp) }
    // A little room is kept for the cursor.
    return sizes.firstOrNull { measurer.measure(text, it, maxLines = 1, softWrap = false).size.width < width * 0.97f }
        ?: largest.copy(fontSize = SMALLEST_FIGURE.sp)
}
