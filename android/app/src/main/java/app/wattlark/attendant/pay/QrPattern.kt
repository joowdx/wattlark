package app.wattlark.attendant.pay

import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import kotlin.math.hypot

/** Which corners of a module are round. */
data class RoundCorners(val topLeft: Boolean, val topRight: Boolean, val bottomRight: Boolean, val bottomLeft: Boolean)

/**
 * The modules of a payment code in Wattlark's look (015 research R9), measured in modules from the
 * code's top left corner. The server's `payment_qr/drawing.rs` has the same. Error correction H makes
 * up for the modules under the mark in the middle.
 */
class QrPattern private constructor(val size: Int, private val dark: (row: Int, col: Int) -> Boolean) {
    val markDiameter: Float = size * MARK_WIDTH

    /** Where each of the three eyes begins, as row and column. */
    val eyes: List<Pair<Int, Int>> = (size - EYE_MODULES).let { far -> listOf(0 to 0, 0 to far, far to 0) }

    fun places(): Sequence<Pair<Int, Int>> = (0 until size).asSequence().flatMap { row -> (0 until size).asSequence().map { col -> row to col } }

    fun isDark(row: Int, col: Int): Boolean = row in 0 until size && col in 0 until size && dark(row, col)

    fun isInEye(row: Int, col: Int): Boolean =
        eyes.any { (top, left) -> row in top until top + EYE_MODULES && col in left until left + EYE_MODULES }

    fun isUnderMark(row: Int, col: Int): Boolean {
        val fromCentre = { place: Int -> place + 0.5f - size / 2f }
        return hypot(fromCentre(row), fromCentre(col)) < markDiameter / 2 + MARK_EDGE
    }

    /** Whether a dark module is drawn here; the eyes are drawn apart. */
    fun shows(row: Int, col: Int): Boolean = isDark(row, col) && !isInEye(row, col) && !isUnderMark(row, col)

    /** Round where no neighbour touches the corner, so that modules run into each other. */
    fun roundCorners(row: Int, col: Int): RoundCorners {
        val (up, down) = shows(row - 1, col) to shows(row + 1, col)
        val (left, right) = shows(row, col - 1) to shows(row, col + 1)
        return RoundCorners(
            topLeft = !up && !left,
            topRight = !up && !right,
            bottomRight = !down && !right,
            bottomLeft = !down && !left,
        )
    }

    companion object {
        const val EYE_MODULES = 7

        /** The mark's width as a share of the code: about a twentieth of its area. */
        private const val MARK_WIDTH = 0.24f

        /** Kept free around the mark, in modules. */
        private const val MARK_EDGE = 0.6f

        fun of(content: String): QrPattern {
            // One character for each byte: the encoder then writes UTF-8 without a mark that some readers refuse.
            val bytes = String(content.toByteArray(), Charsets.ISO_8859_1)
            val modules = Encoder.encode(bytes, ErrorCorrectionLevel.H).matrix
            return QrPattern(modules.width) { row, col -> modules.get(col, row).toInt() == 1 }
        }
    }
}
