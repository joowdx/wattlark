package app.wattlark.attendant.pay

/** A number that may be the reference, with the [words] that stand beside or above it. */
data class FoundNumber(val number: String, val words: String, val isInstaPay: Boolean = false)

/** The numbers beside the words for one, as printed. */
internal object ReceiptNumbers {
    /** Those that can be the reference: the InstaPay numbers only when there is no other (026 AS5-3). */
    fun references(lines: List<TextLine>): List<FoundNumber> {
        val (instaPay, main) = all(lines).partition { it.isInstaPay }
        return main.ifEmpty { instaPay }.distinctBy { ReferenceNumber.key(it.number) }
    }

    fun instaPay(lines: List<TextLine>): String? =
        all(lines).filter { it.isInstaPay }.distinctBy { ReferenceNumber.key(it.number) }.singleOrNull()?.number

    private fun all(lines: List<TextLine>): List<FoundNumber> = lines.flatMap { line ->
        val instaPay = ReceiptLabels.INSTAPAY_NUMBER.findAll(line.text).toList()
        val main = ReceiptLabels.REFERENCE_NUMBER.findAll(line.text).filter { words -> instaPay.none { words.range.first in it.range } }
        (instaPay + main).mapNotNull { words ->
            line.valueAfter(words, lines, ::leadingNumber)
                ?.let { FoundNumber(it.value, line.text.take(words.range.last + 1).trim().trimEnd(':', '#').trim(), words in instaPay) }
        }
    }

    /** The number that [text] starts with; apps print long ones in groups. Null when it is not sure where it ends. */
    private fun leadingNumber(text: String): String? {
        val parts = text.trim(' ', ':', '#', '.').split(' ').filter { it.isNotEmpty() }
        val first = parts.firstOrNull()?.takeIf { PART.matches(it) && !DATE.matches(it) } ?: return null
        val groups = mutableListOf(first)
        for (part in parts.drop(1)) {
            when {
                part.hasBrokenDigit() -> return null
                part.all { it in '0'..'9' } || part.isMixedGroup() -> groups += part
                part.isGroupOfLettersAfter(groups) -> groups += part
                else -> break
            }
        }
        // A group of letters in the end may as well be the next word.
        if (groups.last().none(Char::isDigit)) return null
        return ReferenceNumber.of(groups.joinToString(" ").withZeros())
    }

    /** Maya prints three groups of digits and A to F, so an O in such a number is a zero that was misread. */
    private fun String.withZeros() = if (HEXADECIMAL.matches(this)) replace('O', '0') else this

    private fun String.isMixedGroup() = PART.matches(this) && !DATE.matches(this) && !TIME.matches(this) && !ReceiptDate.MONTH.containsMatchIn(this)

    private fun String.isGroupOfLettersAfter(groups: List<String>) =
        length == groups.first().length && all { it in 'A'..'Z' } && groups.any { group -> group.any(Char::isLetter) }

    private val PART = Regex("""(?=.*[0-9])[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*""")
    private val HEXADECIMAL = Regex("""[0-9A-FO]{4}(?:[ -][0-9A-FO]{4}){2}""")
    private val DATE = Regex("""\d{4}-\d{1,2}-\d{1,2}|\d{1,2}-\d{1,2}-\d{2,4}""")
    private val TIME = Regex("""\d{1,4}[AP]M""", RegexOption.IGNORE_CASE)
}
