package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ReceiptStanding
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime

/** What on a receipt does not fit its payment. The attendant decides; the server works it out again by the same rules. */
sealed interface ReceiptDoubt {
    data class State(val standing: ReceiptStanding) : ReceiptDoubt
    data class Amount(val readMinor: Long) : ReceiptDoubt
    data class Account(val account: String) : ReceiptDoubt
    data class SameInstaPay(val madeMs: Long) : ReceiptDoubt
    data class Date(val day: LocalDate, val time: LocalTime?) : ReceiptDoubt
}

/** The payment that a receipt is held against. */
data class CheckedPayment(
    val totalMinor: Long,
    /** That of the method. */
    val account: String?,
    /** In the shop's time zone; null while the tablet is not certain of it. */
    val at: LocalDateTime?,
    /** When the payment on this tablet was made that has the same InstaPay number. */
    val sameInstaPayMs: Long? = null,
)

/** Whether a receipt fits (026 research R7, R8). What cannot be said for sure is null, and nobody is told. */
object ReceiptCheck {
    /** The most important first. */
    fun doubts(read: ReadReceipt, payment: CheckedPayment): List<ReceiptDoubt> = with(read.details) {
        val day = day?.let(LocalDate::parse)
        val time = time?.let(LocalTime::parse)
        listOfNotNull(
            state?.takeIf(::isDoubtful)?.let(ReceiptDoubt::State),
            read.amountMinor?.takeIf { amountDiffers(it, feeMinor, payment.totalMinor) }?.let(ReceiptDoubt::Amount),
            account?.takeIf { accountFits(it, payment.account) == false }?.let(ReceiptDoubt::Account),
            payment.sameInstaPayMs?.let(ReceiptDoubt::SameInstaPay),
            day?.takeIf { dateFits(it, time, payment.at) == false }?.let { ReceiptDoubt.Date(it, time) },
        )
    }

    fun isDoubtful(state: ReceiptStanding?): Boolean = state == ReceiptStanding.Failed || state == ReceiptStanding.Processing

    /** The fee may be in the amount of the receipt. */
    fun amountDiffers(readMinor: Long?, feeMinor: Long?, paidMinor: Long): Boolean =
        readMinor != null && readMinor != paidMinor && readMinor != paidMinor + (feeMinor ?: 0)

    fun dateFits(day: LocalDate?, time: LocalTime?, paid: LocalDateTime?): Boolean? {
        if (day == null || paid == null) return null
        val earliest = paid.minusHours(MOST_HOURS_BEFORE)
        if (time == null) return day in earliest.toLocalDate()..paid.toLocalDate()
        return day.atTime(time) in earliest..paid.plusMinutes(MOST_MINUTES_AFTER)
    }

    /** Every digit that the receipt shows must be the method's, from the start and from the end. */
    fun accountFits(receipt: String?, method: String?): Boolean? {
        val shown = receipt?.let(::accountOf) ?: return null
        val full = method?.let(::accountOf)?.takeIf { '*' !in it.signs } ?: return null
        if (shown.isMobile != full.isMobile) return null
        val start = shown.signs.substringBefore('*')
        val end = shown.signs.substringAfterLast('*', missingDelimiterValue = "")
        if (start.length + end.length < FEWEST_SHOWN) return null
        // Banks print the same account with and without the zeros in front.
        val digits = full.signs.trimStart('0')
        if ('*' !in shown.signs) return digits.endsWith(start.trimStart('0'))
        return digits.startsWith(start.trimStart('0')) && digits.padStart(end.length, '0').endsWith(end)
    }

    private class Account(val signs: String, val isMobile: Boolean)

    /** Null when there is more in it than digits and hidden ones. */
    private fun accountOf(text: String): Account? {
        val signs = text.filterNot { it == ' ' || it == '-' }
        val mobile = MOBILE.matchEntire(signs)
        return when {
            mobile != null -> Account("0" + mobile.groupValues[1], isMobile = true)
            signs.isNotEmpty() && signs.all { it in '0'..'9' || it == '*' } -> Account(signs, isMobile = false)
            else -> null
        }
    }

    private const val MOST_HOURS_BEFORE = 24L
    private const val MOST_MINUTES_AFTER = 15L
    private const val FEWEST_SHOWN = 3

    /** With the country code or with a zero in its place. */
    private val MOBILE = Regex("""(?:0|\+?63)(9[0-9*]{9})""")
}
