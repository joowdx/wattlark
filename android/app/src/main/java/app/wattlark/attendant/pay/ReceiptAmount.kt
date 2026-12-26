package app.wattlark.attendant.pay

import java.math.BigDecimal

/** The money on a receipt. Null unless the receipt leaves no doubt. */
internal object ReceiptAmount {
    /** What was paid, without the fee (026 AS5-4). */
    fun paid(lines: List<TextLine>): Long? {
        val named = lines.filterNot { ReceiptLabels.OTHER_MONEY.containsMatchIn(it.text) }.mapNotNull { it.moneyAfter(ReceiptLabels.AMOUNT, lines) }
        if (named.isNotEmpty()) return named.single { it.value }
        val others = lines.mapNotNull { it.moneyAfter(ReceiptLabels.OTHER_MONEY, lines)?.line }
        val inPesos = (lines - others.toSet()).filterNot { ReceiptLabels.OTHER_MONEY.containsMatchIn(it.text) }
            .flatMap { line -> PESOS.findAll(line.text).map { minor(it.groupValues[1]) } }
        if (inPesos.isNotEmpty()) return inPesos.single { it }
        val totals = lines.filterNot { ReceiptLabels.FEE.containsMatchIn(it.text) }.mapNotNull { it.moneyAfter(ReceiptLabels.TOTAL, lines) }
        return totals.single { it.value }.takeIf { fees(lines).all { fee -> fee == 0L } }
    }

    fun fee(lines: List<TextLine>): Long? = fees(lines).single { it }

    private fun fees(lines: List<TextLine>) = lines.mapNotNull { it.moneyAfter(ReceiptLabels.FEE, lines)?.value }

    private fun TextLine.moneyAfter(label: Regex, lines: List<TextLine>) = label.find(text)?.let { valueAfter(it, lines, ::firstMoney) }

    /** That of another label is not taken for it. */
    private fun firstMoney(text: String): Long? =
        MONEY.find(text)?.takeUnless { ReceiptLabels.OTHER_MONEY.containsMatchIn(text.take(it.range.first)) }?.let { minor(it.value) }

    private fun <T> List<T>.single(value: (T) -> Long): Long? = map(value).distinct().singleOrNull()

    private fun minor(money: String): Long = BigDecimal(money.replace(",", "")).movePointRight(2).longValueExact()

    private const val FIGURES = """\d{1,3}(?:,\d{3}){1,2}\.\d{2}|\d{1,9}\.\d{2}"""
    /** Not the rest of a number whose first digit was read as a letter or stands apart. */
    private const val STARTS = """(?:(?<![\p{L}\d.,])|(?<=\bPHP)|(?<=\bP))(?<!\d\s)"""
    private const val ENDS = """(?![\p{L}\d.,]*[\p{L}\d])"""
    private val MONEY = Regex("""$STARTS(?:$FIGURES)$ENDS""", RegexOption.IGNORE_CASE)
    private val PESOS = Regex("""(?:₱|\bPHP|\bP)\s*($FIGURES)$ENDS""", RegexOption.IGNORE_CASE)
}
