package app.wattlark.attendant.pay

import java.math.BigDecimal

/** One line of text in a photo, and where it stands in it. */
data class TextLine(val text: String, val left: Int, val top: Int, val right: Int, val bottom: Int)

/** A number that may be the reference, with the [words] that stand beside or above it. */
data class FoundNumber(val number: String, val words: String)

/** What a receipt says. All of it is a suggestion that the attendant checks (015 FR-031). */
data class ReadReceipt(val numbers: List<FoundNumber>, val amountMinor: Long?)

/**
 * Finds the reference and the amount in the lines of any receipt by general words (015 research R11).
 * It knows no bank.
 */
object ReceiptReader {
    fun read(lines: List<TextLine>): ReadReceipt {
        val inOrder = lines.sortedWith(compareBy({ it.top }, { it.left }))
        return ReadReceipt(numbers(inOrder), amount(inOrder))
    }

    private fun numbers(lines: List<TextLine>): List<FoundNumber> = lines.flatMap { line ->
        NUMBER_WORDS.findAll(line.text).mapNotNull { words ->
            val number = line.valueAfter(words, lines, ::leadingNumber)
            number?.let { FoundNumber(it, line.text.take(words.range.last + 1).trim().trimEnd(':', '#').trim()) }
        }
    }.distinctBy { it.number }

    /** Null unless the receipt leaves no doubt. */
    private fun amount(lines: List<TextLine>): Long? {
        val named = lines.filterNot { OTHER_AMOUNTS.containsMatchIn(it.text) }.mapNotNull { line ->
            AMOUNT_WORD.find(line.text)?.let { line.valueAfter(it, lines, ::firstMoney) }
        }
        val inPesos = lines.flatMap { line -> PESOS.findAll(line.text).map { minor(it.groupValues[1]) } }
        return named.ifEmpty { inPesos }.distinct().singleOrNull()
    }

    /** What stands after [words]: in the same line, else to the right of it, else below it. */
    private fun <T : Any> TextLine.valueAfter(words: MatchResult, lines: List<TextLine>, valueIn: (String) -> T?): T? {
        val rest = text.drop(words.range.last + 1)
        if (rest.any(Char::isLetterOrDigit)) return valueIn(rest)
        val beside = lines.filter { it.isRightOf(this) }.minByOrNull { it.left }
        val below = lines.filter { it.isBelow(this) }.minByOrNull { it.top }
        return listOfNotNull(beside, below).firstNotNullOfOrNull { valueIn(it.text) }
    }

    private fun TextLine.isRightOf(words: TextLine) = left >= words.right && (top + bottom) / 2 in words.top..words.bottom

    private fun TextLine.isBelow(words: TextLine): Boolean {
        val gap = top - words.bottom
        return top > words.top && gap <= FARTHEST_BELOW * (words.bottom - words.top) && left < words.right && right > words.left
    }

    /** The number that [text] starts with; apps print long ones in groups. */
    private fun leadingNumber(text: String): String? {
        val parts = text.trim(' ', ':', '#', '.').split(' ').filter { it.isNotEmpty() }
        val first = parts.firstOrNull()?.takeIf { NUMBER_PART.matches(it) && !DATE.matches(it) } ?: return null
        val groups = parts.drop(1).takeWhile { part -> part.all { it in '0'..'9' } }
        return (first.replace("-", "") + groups.joinToString("")).takeIf { it.length in LENGTHS }
    }

    private fun firstMoney(text: String): Long? = MONEY.find(text)?.let { minor(it.value) }

    private fun minor(money: String): Long = BigDecimal(money.replace(",", "")).movePointRight(2).longValueExact()

    /** Those that a sale's reference may have. */
    private val LENGTHS = 6..32

    /** In line heights. */
    private const val FARTHEST_BELOW = 2

    /** The words other than `ref` say what else they may stand for, such as a date. */
    private val NUMBER_WORDS =
        Regex("""\b(?:ref(?:erence)?\b\.?(?:\s*(?:no|number|id|code)\b\.?)?|(?:trace|transaction|confirmation)\s*(?:no|number|id|code)\b\.?)""", RegexOption.IGNORE_CASE)
    private val NUMBER_PART = Regex("""(?=.*[0-9])[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*""")
    private val DATE = Regex("""\d{4}-\d{1,2}-\d{1,2}|\d{1,2}-\d{1,2}-\d{2,4}""")

    private val AMOUNT_WORD = Regex("""\bamount\b""", RegexOption.IGNORE_CASE)
    private val OTHER_AMOUNTS = Regex("""\b(?:total|fee)\b""", RegexOption.IGNORE_CASE)
    private const val FIGURES = """\d{1,3}(?:,\d{3}){1,2}\.\d{2}|\d{1,9}\.\d{2}"""
    private val MONEY = Regex("""(?<![\d.,])(?:$FIGURES)(?![\d.,]*\d)""")
    private val PESOS = Regex("""(?:₱|\bPHP|\bP)\s*($FIGURES)(?![\d.,]*\d)""", RegexOption.IGNORE_CASE)
}
