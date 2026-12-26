package app.wattlark.attendant.pay

/** The form of a payment's reference number, as the server takes and compares it (026 research R5). */
object ReferenceNumber {
    private val LENGTHS = 6..32
    private const val LONGEST_TEXT = 64

    /** [typed] without the spaces at its ends, once it has the form of a reference. */
    fun of(typed: String): String? = typed.trim(' ').takeIf { key(it) != null }

    /** Two references with the same key are the same: spaces, hyphens and capitals do not count. Null when [text] is none. */
    fun key(text: String): String? {
        if (text.trim(' ').length > LONGEST_TEXT) return null
        return text.filterNot { it == ' ' || it == '-' }.takeIf(::isOne)?.uppercase()
    }

    fun isSame(one: String, other: String): Boolean = key(one).let { it != null && it == key(other) }

    private fun isOne(text: String) = text.length in LENGTHS && text.all { it in '0'..'9' || it in 'A'..'Z' || it in 'a'..'z' }
}
