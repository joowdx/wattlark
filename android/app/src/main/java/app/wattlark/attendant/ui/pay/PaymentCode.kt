package app.wattlark.attendant.ui.pay

import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.CacheDrawScope
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import app.wattlark.attendant.R
import app.wattlark.attendant.pay.QrPattern
import app.wattlark.attendant.pay.RoundCorners

const val PAYMENT_CODE = "payment code"

private val Dark = Color(0xFF04210F)
private val Eye = Color(0xFF16A34A)

/** White on every side, as a share of the picture: always more than the four modules a scanner needs. */
private const val EDGE = 0.1f

/** Added to a module, or a thin line shows between two of them. */
private const val OVERLAP = 0.3f

/** The launcher icon's picture beside the mark, so that the bird in it just fits in the mark's circle. */
private const val ICON_SCALE = 1.92f

/** [content] in the shop's look (015 research R9), as the server's `support/qr.rs` draws it; [modifier] gives a square. */
@Composable
fun PaymentCode(content: String, modifier: Modifier = Modifier) {
    val pattern = remember(content) { QrPattern.of(content) }
    val icon = painterResource(R.drawable.ic_launcher_foreground)
    Spacer(modifier = modifier.testTag(PAYMENT_CODE).drawWithCache { drawing(pattern, icon) })
}

private fun CacheDrawScope.drawing(pattern: QrPattern, icon: Painter) = Drawing(pattern, size.minDimension).run {
    val (modules, rings, centres) = Triple(modules(), eyeRings(), eyeCentres())
    val mark = pattern.markDiameter * module * ICON_SCALE
    onDrawBehind {
        drawRect(Color.White)
        drawPath(modules, Dark)
        drawPath(rings, Eye)
        drawPath(centres, Dark)
        translate((size.width - mark) / 2, (size.height - mark) / 2) { with(icon) { draw(Size(mark, mark)) } }
    }
}

/** The shapes of [pattern] in a picture with sides of [side] pixels. */
private class Drawing(private val pattern: QrPattern, private val side: Float) {
    val module = side * (1 - 2 * EDGE) / pattern.size

    fun modules() = Path().apply {
        pattern.places().filter { (row, col) -> pattern.shows(row, col) }.forEach { (row, col) ->
            val square = Rect(Offset(at(col), at(row)), Size(module + OVERLAP, module + OVERLAP))
            addRoundRect(pattern.roundCorners(row, col).of(square, CornerRadius(module / 2)))
        }
    }

    fun eyeRings() = eyes { place ->
        fillType = PathFillType.EvenOdd
        addRoundRect(square(place, inset = 0, radius = 1.8f))
        addRoundRect(square(place, inset = 1, radius = 0.8f))
    }

    fun eyeCentres() = eyes { place -> addRoundRect(square(place, inset = 2, radius = 0.6f)) }

    private fun eyes(add: Path.(Pair<Int, Int>) -> Unit) = Path().apply { pattern.eyes.forEach { add(it) } }

    /** The square of an eye, [inset] modules smaller on each side. */
    private fun square(eye: Pair<Int, Int>, inset: Int, radius: Float): RoundRect {
        val (row, col) = eye
        val length = (QrPattern.EYE_MODULES - 2 * inset) * module
        return RoundRect(Rect(Offset(at(col + inset), at(row + inset)), Size(length, length)), CornerRadius(radius * module))
    }

    /** Where a row or a column begins. */
    private fun at(place: Int) = side * EDGE + place * module
}

private fun RoundCorners.of(square: Rect, round: CornerRadius): RoundRect {
    val radius = { isRound: Boolean -> if (isRound) round else CornerRadius.Zero }
    return RoundRect(square, radius(topLeft), radius(topRight), radius(bottomRight), radius(bottomLeft))
}
