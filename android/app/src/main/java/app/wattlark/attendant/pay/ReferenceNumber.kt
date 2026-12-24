package app.wattlark.attendant.pay

/** The form of a payment's reference number, as the server takes it. */
object ReferenceNumber {
    val LENGTHS = 6..32

    /** Receipts print long numbers in groups, so spaces do not count. */
    fun of(typed: String): String? = typed.filterNot { it.isWhitespace() }.takeIf(::isOne)

    private fun isOne(text: String) = text.length in LENGTHS && text.all { it in '0'..'9' || it in 'A'..'Z' || it in 'a'..'z' }
}
