package app.wattlark.attendant.records

import java.text.NumberFormat
import java.util.Locale
import kotlinx.serialization.Serializable

/** What a product comes in, such as a jug of 4,000 ml. Packs are only typed and shown: units are what is sent (027 research R8). */
@Serializable
data class Pack(val name: String, val units: Long) {
    /** `jugs` or `boxes`. */
    val many: String get() = if (manyWithEs.containsMatchIn(name)) "${name}es" else "${name}s"

    /** The units that two typed fields make. Null when both are empty or one is not a whole number. */
    fun together(packs: String, single: String): Long? {
        val typed = listOf(packs.trim(), single.trim())
        if (typed.all { it.isEmpty() } || typed.any { text -> text.any { it !in '0'..'9' } }) return null
        val (whole, rest) = typed.map { if (it.isEmpty()) 0 else it.toLongOrNull() ?: return null }
        return runCatching { Math.addExact(Math.multiplyExact(whole, units), rest) }.getOrNull()
    }
}

private val manyWithEs = Regex("(s|x|z|ch|sh)$", RegexOption.IGNORE_CASE)

private fun grouped(units: Long): String = NumberFormat.getIntegerInstance(Locale.US).format(units)

/** `5,500 ml`, with a true minus sign below zero. */
fun amountText(units: Long, unit: String?): String =
    listOfNotNull((if (units < 0) "−" else "") + grouped(Math.abs(units)), unit).joinToString(" ")

/** `1 jug and 1,500 ml`. Null below one whole pack, where the units say it all. */
fun packsText(units: Long, unit: String?, pack: Pack?): String? {
    if (pack == null || units < pack.units) return null
    val packs = units / pack.units
    val rest = units % pack.units
    val whole = "${grouped(packs)} ${if (packs == 1L) pack.name else pack.many}"
    return if (rest == 0L) whole else "$whole and ${amountText(rest, unit)}"
}
