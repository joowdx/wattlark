package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReceiptStanding
import java.io.File
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Test

/** By the examples that the server's tests use too (026 research R7, R8). */
class ReceiptCheckTest {
    @Serializable
    private data class Account(val why: String, val receipt: String? = null, val method: String? = null, val fits: Boolean? = null)

    @Serializable
    private data class Date(val why: String, val day: String? = null, val time: String? = null, val paid: String, val certain: Boolean, val fits: Boolean? = null)

    @Serializable
    private data class Amount(
        val why: String,
        @SerialName("read_minor") val readMinor: Long? = null,
        @SerialName("fee_minor") val feeMinor: Long? = null,
        @SerialName("paid_minor") val paidMinor: Long,
        val differs: Boolean,
    )

    @Serializable
    private data class State(val state: ReceiptStanding? = null, val doubt: Boolean)

    @Serializable
    private data class Examples(val accounts: List<Account>, val dates: List<Date>, val amounts: List<Amount>, val states: List<State>)

    private val examples = ApiJson.decodeFromString(Examples.serializer(), File("../../tests/fixtures/receipt_checks.json").readText())

    @Test
    fun f026_as6_1_the_amount_may_differ_only_by_the_fee() = examples.amounts.forEach {
        assertEquals(it.why, it.differs, ReceiptCheck.amountDiffers(it.readMinor, it.feeMinor, it.paidMinor))
    }

    @Test
    fun f026_as6_2_a_receipt_is_a_day_older_or_a_quarter_of_an_hour_later_at_most() = examples.dates.forEach {
        val paid = LocalDateTime.parse(it.paid).takeIf { _ -> it.certain }
        assertEquals(it.why, it.fits, ReceiptCheck.dateFits(it.day?.let(LocalDate::parse), it.time?.let(LocalTime::parse), paid))
    }

    @Test
    fun f026_as6_3_an_account_is_compared_by_what_is_shown() = examples.accounts.forEach {
        assertEquals(it.why, it.fits, ReceiptCheck.accountFits(it.receipt, it.method))
    }

    @Test
    fun f026_as6_4_failed_and_processing_are_told() = examples.states.forEach {
        assertEquals("${it.state}", it.doubt, ReceiptCheck.isDoubtful(it.state))
    }

    @Test
    fun f026_as6_6_all_that_does_not_fit_is_told_the_most_important_first() {
        val payment = CheckedPayment(14_000, "0917 555 0142", LocalDateTime.parse("2026-12-27T10:32:00"), sameInstaPayMs = 1_000)
        val details = ReceiptDetails(instapay = "305917", day = "2026-12-20", time = "16:15", account = "0917 *** 7719", state = ReceiptStanding.Failed)

        assertEquals(
            listOf(
                ReceiptDoubt.State(ReceiptStanding.Failed),
                ReceiptDoubt.Amount(40_000),
                ReceiptDoubt.Account("0917 *** 7719"),
                ReceiptDoubt.SameInstaPay(1_000),
                ReceiptDoubt.Date(LocalDate.of(2026, 12, 20), LocalTime.of(16, 15)),
            ),
            ReceiptCheck.doubts(ReadReceipt(emptyList(), 40_000, details), payment),
        )
        assertEquals(emptyList<ReceiptDoubt>(), ReceiptCheck.doubts(ReadReceipt(emptyList(), null), payment.copy(sameInstaPayMs = null)))
    }
}
