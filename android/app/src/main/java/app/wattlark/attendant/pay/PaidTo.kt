package app.wattlark.attendant.pay

/** Whom a receipt was paid to, as printed, with `*` for each hidden sign. */
internal data class Payee(val account: String? = null, val name: String? = null)

/** Finds the account and the name on the side that got the money. It never answers with the sender's. */
internal object PaidTo {
    fun read(lines: List<TextLine>): Payee {
        if (lines.any { ReceiptLabels.MONEY_RECEIVED.containsMatchIn(it.text) }) return Payee()
        val sides = Sides()
        lines.forEach(sides::hear)
        val said = sides.paidTo.ifEmpty { if (sides.hasAny) emptyList() else aboveTheWay(lines) }
        return Payee(
            account = said.mapNotNull { accountIn(it.text) }.distinctBy { it.filterNot(Char::isWhitespace) }.singleOrNull(),
            name = nameOf(said),
        )
    }

    /** One line of what is said of the receiver; [isName] when its label says that it is the name. */
    private class Said(val text: String, val isName: Boolean = false)

    /** The two sides of a payment, as their labels come one after another. */
    private class Sides {
        private class Side(val label: TextLine, val isPaidTo: Boolean) {
            var last = label
            var isOpen = true
        }

        private val sides = mutableListOf<Side>()
        private var nameLabel: TextLine? = null
        val paidTo = mutableListOf<Said>()
        val hasAny get() = sides.isNotEmpty()

        fun hear(line: TextLine) {
            val to = ReceiptLabels.PAID_TO.find(line.text)
            val label = to ?: ReceiptLabels.PAID_FROM.find(line.text)
            if (label != null) {
                sides += Side(line, isPaidTo = to != null)
                val isName = label.value.endsWith("name", ignoreCase = true)
                return said(line, label, isName, isPaidTo = to != null)
            }
            val name = ReceiptLabels.ACCOUNT_NAME.find(line.text)
            val detail = name ?: ReceiptLabels.ACCOUNT.find(line.text)
            val side = sides.lastOrNull { line.isUnder(it.label) }
            if (detail != null) {
                side?.last = line
                return said(line, detail, name != null, isPaidTo = side?.isPaidTo ?: sides.isEmpty())
            }
            if (line.isOtherLabel()) return sides.forEach { it.isOpen = false }
            val ofName = nameLabel?.takeIf { line.top - it.bottom <= FARTHEST_BELOW * it.height }
            val follows = side != null && side.isOpen && line.top - side.last.bottom <= FARTHEST_BELOW * side.last.height
            if (follows) side.last = line
            if (ofName != null || (follows && side.isPaidTo)) paidTo += Said(line.text, isName = ofName != null)
            nameLabel = null
        }

        private fun said(line: TextLine, label: MatchResult, isName: Boolean, isPaidTo: Boolean) {
            nameLabel = null
            val rest = line.text.drop(label.range.last + 1).trim(' ', ':')
            when {
                !isPaidTo -> Unit
                rest.isNotEmpty() -> paidTo += Said(rest, isName)
                isName -> nameLabel = line
            }
        }

        /** Two sides can stand beside each other. */
        private fun TextLine.isUnder(label: TextLine) = left >= label.left - label.height || (left < label.right && right > label.left)
    }

    /** Some receipts name the receiver on top without a word for it, and below it the way that the money went. */
    private fun aboveTheWay(lines: List<TextLine>): List<Said> {
        val at = lines.indexOfFirst { ReceiptLabels.SENT_BY_WAY_OF.containsMatchIn(it.text) }
        val above = lines.take(maxOf(at, 0)).takeLast(2)
        return above.takeIf { it.any { line -> accountIn(line.text) != null } }.orEmpty().map { Said(it.text) }
    }

    private fun TextLine.isOtherLabel() = OTHER_LABELS.any { it.containsMatchIn(text) }

    /** Null when it is no account, or has a digit that was read as something else. */
    private fun accountIn(text: String): String? {
        val hidden = text.withStars().replace(MISREAD_STAR, "*")
        if (text.hasBrokenDigit()) return null
        val found = ACCOUNT.findAll(hidden).map { it.value.trim() }.filter { it.isAccount() }.toList()
        return found.singleOrNull()?.takeIf { it.length <= LONGEST_ACCOUNT }
    }

    private fun String.isAccount(): Boolean {
        val signs = count { it.isDigit() || it == '*' }
        return !DATE.containsMatchIn(this) && count(Char::isDigit) >= FEWEST_SHOWN && (signs >= SHORTEST_ACCOUNT || '*' in this)
    }

    /** A labelled name counts first, then one with hidden letters, then the only line that looks like one. */
    private fun nameOf(said: List<Said>): String? {
        val names = said.map { Said(it.text.withStars().trim(), it.isName) }.filter { NAME.matches(it.text) && it.text.length <= LONGEST_NAME }
        val labelled = names.filter { it.isName }
        val likely = names.filterNot { ReceiptLabels.NOT_A_NAME.containsMatchIn(it.text) }
        val partlyHidden = likely.filter { '*' in it.text }
        return labelled.ifEmpty { partlyHidden }.ifEmpty { likely.filter { ' ' in it.text } }.map { it.text }.distinct().singleOrNull()
    }

    private fun String.withStars() = replace(HIDDEN) { "*".repeat(it.value.length) }

    private const val SHORTEST_ACCOUNT = 10
    private const val FEWEST_SHOWN = 3
    private const val LONGEST_ACCOUNT = 64
    private const val LONGEST_NAME = 100

    /** Apps hide with stars, dots of any height, or a row of X. */
    private val HIDDEN = Regex("""[•●∙·○◦]|(?<![\p{L}\d])[xX]{2,}(?=[\s-]?[xX\d])|\.{3,}(?=\s?\d)""")

    /** A small star is easily read as a letter, as in "0917 *k* 7719". In a name such a letter can be real. */
    private val MISREAD_STAR = Regex("""(?<=\*)\p{L}(?=\*)""")
    private val ACCOUNT = Regex("""(?<![\p{L}\d.,₱])\+?[\d*](?:[ -]?[\d*])+(?![\p{L}\d*:]|[.,]\d)""")
    private val DATE = Regex("""\b\d{4}-\d{1,2}-\d{1,2}\b""")

    /** Each word starts with a capital letter; hidden letters are stars. */
    private val NAME = Regex("""(?=.*\p{Lu})[\p{Lu}*][\p{L}*.'’-]*(?:,?\s+[\p{Lu}*][\p{L}*.'’-]*)*""")
    private val OTHER_LABELS = listOf(ReceiptLabels.AMOUNT, ReceiptLabels.OTHER_MONEY, ReceiptLabels.REFERENCE_NUMBER, ReceiptLabels.INSTAPAY_NUMBER, ReceiptLabels.SENT_BY_WAY_OF)
}
