package app.wattlark.attendant.pay

import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin

data class Corner(val x: Int, val y: Int)

/** One line of text as it lies in a photo, with its [corners] clockwise from where the text starts. */
data class PhotoLine(val text: String, val corners: List<Corner>)

/** The lines as if the photo had been held straight: all of them turned by how most of the text leans, also when it lies on its side. */
fun List<PhotoLine>.upright(): List<TextLine> {
    val lean = lean()
    if (lean == 0.0) return map { it.turned(1.0, 0.0) }
    return map { it.turned(cos(-lean), sin(-lean)) }
}

/** Long lines count for more. */
private fun List<PhotoLine>.lean(): Double =
    atan2(sumOf { (it.corners[1].y - it.corners[0].y).toDouble() }, sumOf { (it.corners[1].x - it.corners[0].x).toDouble() })

private fun PhotoLine.turned(cos: Double, sin: Double): TextLine {
    val turned = corners.map { (x, y) -> x * cos - y * sin to x * sin + y * cos }
    val left = (turned[0].first + turned[3].first) / 2
    val middle = turned.sumOf { it.second } / turned.size
    val width = hypot((corners[1].x - corners[0].x).toDouble(), (corners[1].y - corners[0].y).toDouble())
    val height = hypot((corners[3].x - corners[0].x).toDouble(), (corners[3].y - corners[0].y).toDouble())
    return TextLine(text, left.roundToInt(), (middle - height / 2).roundToInt(), (left + width).roundToInt(), (middle + height / 2).roundToInt())
}
