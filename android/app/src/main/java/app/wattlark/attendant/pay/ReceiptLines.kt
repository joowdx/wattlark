package app.wattlark.attendant.pay

/** One line of text in a photo, and where it stands in it. */
data class TextLine(val text: String, val left: Int, val top: Int, val right: Int, val bottom: Int) {
    internal val height: Int get() = bottom - top
}

/** What was found for a label, and the line that says it. */
internal data class Beside<T>(val value: T, val line: TextLine)

/** Row by row; what stands in one row need not start at the same height. */
internal fun List<TextLine>.inReadingOrder(): List<TextLine> {
    val rows = mutableListOf<MutableList<TextLine>>()
    sortedWith(compareBy({ it.top }, { it.left })).forEach { line ->
        val row = rows.lastOrNull()?.takeIf { line.isInRowOf(it.first()) }
        if (row == null) rows += mutableListOf(line) else row += line
    }
    return rows.flatMap { row -> row.sortedBy { it.left } }
}

/** What stands after [words]: in the same line, else to the right of it, else below it. */
internal fun <T : Any> TextLine.valueAfter(words: MatchResult, lines: List<TextLine>, valueIn: (String) -> T?): Beside<T>? {
    val rest = text.drop(words.range.last + 1)
    if (rest.any(Char::isLetterOrDigit)) return valueIn(rest)?.let { Beside(it, this) }
    val beside = lines.filter { it.isRightOf(this) }.minByOrNull { it.left }
    val below = lines.filter { it.isBelow(this) }.minByOrNull { it.top }
    return listOfNotNull(beside, below).firstNotNullOfOrNull { line -> valueIn(line.text)?.let { Beside(it, line) } }
}

/** A digit that was read as another sign, such as `ó`: what is around it is not sure. */
internal fun String.hasBrokenDigit(): Boolean = split(' ').any { word -> word.any(Char::isDigit) && word.any { it.isLetter() && it !in 'a'..'z' && it !in 'A'..'Z' } }

private fun TextLine.isInRowOf(other: TextLine) = (top + bottom) / 2 in other.top..other.bottom

private fun TextLine.isRightOf(words: TextLine) = left >= words.right && isInRowOf(words)

private fun TextLine.isBelow(words: TextLine): Boolean {
    val gap = top - words.bottom
    return top > words.top && gap <= FARTHEST_BELOW * words.height && left < words.right && right > words.left
}

/** In line heights. */
internal const val FARTHEST_BELOW = 2
