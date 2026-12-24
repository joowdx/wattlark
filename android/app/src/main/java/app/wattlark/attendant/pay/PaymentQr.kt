package app.wattlark.attendant.pay

import app.wattlark.attendant.api.PaymentCode

/** What the customer scans, or that it cannot be shown. */
sealed interface ShownCode {
    /** [customerTypes] when the total is not in [content]. */
    data class Ready(val content: String, val customerTypes: Boolean) : ShownCode

    /** With the amount in it, the code was no longer the shop's (FR-018). */
    data object Broken : ShownCode
}

/** The code for a payment of [amountMinor]; as it is when it takes no amount, or [customerTypes] one. */
fun PaymentCode.shownFor(amountMinor: Long, customerTypes: Boolean): ShownCode = when {
    customerTypes || !takesAmount -> ShownCode.Ready(content, customerTypes = true)
    else -> withAmount(content, amountMinor)?.let { ShownCode.Ready(it, customerTypes = false) } ?: ShownCode.Broken
}

/** The text of [content] for one payment, made as the server makes it (015 research R8); null when more than the amount would change. */
internal fun withAmount(content: String, amountMinor: Long): String? {
    if (amountMinor <= 0) return null
    val fields = splitFields(content) ?: return null
    val currency = fields.indexOfFirst { it.id == CURRENCY }
    if (currency < 0 || fields.none { it.id == USE }) return null
    val changed = fields.map { if (it.id == USE) it.copy(value = ONE_PAYMENT) else it }.toMutableList()
    changed.add(currency + 1, Field(AMOUNT, decimal(amountMinor)))
    return joinFields(changed).takeIf { onlyAmountDiffers(content, it) }
}

/** Whether [shown] pays the same account as the shop's [content]: every field but the amount's is the same. */
internal fun onlyAmountDiffers(content: String, shown: String): Boolean {
    val rest = { text: String -> splitFields(text)?.filterNot { it.id in CHANGED } }
    return rest(content)?.let { it == rest(shown) } ?: false
}

private data class Field(val id: String, val value: String)

/** Fields of a two-digit number, a two-digit length in characters and a value; null when they do not add up or one comes twice. */
private fun splitFields(text: String): List<Field>? {
    val characters = text.codePoints().toArray()
    val part = { from: Int, count: Int -> String(characters, from, count) }
    val fields = mutableListOf<Field>()
    var at = 0
    while (at < characters.size) {
        val head = if (at + HEAD <= characters.size) part(at, HEAD) else return null
        if (!head.all { it in '0'..'9' }) return null
        val (id, length) = head.take(2) to head.drop(2).toInt()
        at += HEAD
        if (at + length > characters.size || fields.any { it.id == id }) return null
        fields += Field(id, part(at, length))
        at += length
    }
    return fields
}

/** The text of [fields] with its check digits computed again. */
private fun joinFields(fields: List<Field>): String {
    val body = fields.filter { it.id != CHECK }.joinToString("") { (id, value) -> id + twoDigits(value.codePointCount(0, value.length).toLong()) + value }
    val checked = "$body${CHECK}04"
    return checked + checkDigits(checked)
}

/** CRC-16/CCITT-FALSE, in four digits. */
private fun checkDigits(text: String): String {
    val crc = text.toByteArray().fold(0xFFFF) { crc, byte ->
        (0 until 8).fold(crc xor ((byte.toInt() and 0xFF) shl 8)) { value, _ ->
            (if (value and 0x8000 == 0) value shl 1 else (value shl 1) xor 0x1021) and 0xFFFF
        }
    }
    return crc.toString(16).uppercase().padStart(4, '0')
}

private fun decimal(minor: Long) = "${minor / 100}.${twoDigits(minor % 100)}"

private fun twoDigits(number: Long) = number.toString().padStart(2, '0')

/** Number and length of a field. */
private const val HEAD = 4

/** For one payment or for many. */
private const val USE = "01"
private const val ONE_PAYMENT = "12"
private const val CURRENCY = "53"
private const val AMOUNT = "54"
private const val CHECK = "63"

/** What an amount may change. */
private val CHANGED = setOf(USE, AMOUNT, CHECK)
