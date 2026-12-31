package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReceiptStanding
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What a receipt says beside its reference and amount (026 US5). Receipts here are made up. */
class ReceiptDetailsTest {
    @Test
    fun f026_as5_1_each_detail_of_every_example_is_read_or_none() =
        ReceiptExamples.all.forEach { assertEquals(it.what, it.expected.details, it.read.details) }

    @Test
    fun f026_as5_2_a_date_is_taken_only_when_it_can_be_read_in_one_way() {
        val sure = listOf(
            "Dec 27, 2026", "December 27 2026", "27 Dec 2026", "27-Dec-2026", "2026-12-27", "2026/12/27", "12/27/2026", "27/12/2026", "12-27-26", "DEC 27,2026",
        )
        sure.forEach { assertEquals(it, "2026-12-27", details(it).day) }
        listOf("05/12/2026", "26-12-27", "Dec 27", "Feb 30, 2026", "Dec 2ó, 2026", "2026-12-271").forEach { assertNull(it, details(it).day) }
        assertEquals("one way with the other date", "2026-12-05", details("Dec 5, 2026", "12/05/2026").day)
        assertNull("two dates", details("Dec 27, 2026", "Dec 28, 2026").day)
    }

    @Test
    fun f026_as5_2_a_time_goes_with_its_date_and_is_none_when_it_may_be_another() {
        assertEquals("22:32", details("Dec 27, 2026 10:32 PM").time)
        assertEquals("00:05", details("Dec 27, 2026 12:05 a.m.").time)
        assertEquals("22:32", details("2026-12-27 22:32:40").time)
        assertEquals("10:32", details("10:32 AM, Dec 27, 2026").time)
        assertEquals("10:32", details("Date Dec 27, 2026", "Time 10:32 AM").time)
        assertNull("morning or evening", details("Dec 27, 2026 10:32").time)
        assertNull("the clock of the screen", details("22:33", "", "", "", "Dec 27, 2026").time)
        assertNull("a time without a day", details("Time 10:32 AM").time)
    }

    @Test
    fun f026_as5_2_two_answers_that_differ_are_none() {
        assertNull(details("Transfer fee 15.00", "Service fee 10.00").feeMinor)
        assertNull(details("Transaction successful", "Transfer pending").state)
        assertNull(details("Paid to", "0011 2233 4471", "0011 2233 4472").account)
        assertNull(details("InstaPay Ref. No. 305917", "InstaPay Ref. No. 305918").instapay)
    }

    @Test
    fun f026_as5_3_the_instapay_number_stands_beside_the_reference_or_alone() {
        val both = ReceiptExamples.named("Maya, letters").read
        assertEquals(listOf("7AD1 40EC B92F"), both.numbers.map { it.number })
        assertEquals("305917", both.details.instapay)

        val alone = ReceiptExamples.named("LandBank").read
        assertEquals(listOf("0004051305917"), alone.numbers.map { it.number })
        assertEquals("0004051305917", alone.details.instapay)
    }

    @Test
    fun f026_as5_4_the_fee_is_kept_beside_the_amount() {
        val read = ReceiptExamples.named("GCash, to a bank").read

        assertEquals(14_000L, read.amountMinor)
        assertEquals(1_500L, read.details.feeMinor)
    }

    @Test
    fun f026_as5_5_the_account_of_the_sender_is_not_the_one_paid() {
        val received = ReceiptExamples.named("Maya, money received").read.details
        assertNull(received.account)
        assertNull(received.accountName)

        assertNull(details("From", "J*** D.", "********1234").account)
        assertEquals("********4471", details("From", "********1234", "To", "********4471").account)
        assertNull("whose account it is", details("From", "J*** D.", "Amount 140.00", "Account number 001122334455").account)
    }

    @Test
    fun f026_as5_1_hidden_signs_of_any_app_are_stars() {
        listOf("******4471", "••••••4471", "XXXXXX4471", "......4471").forEach { assertEquals(it, "******4471", details("Paid to", it).account) }
        assertEquals("0917 *** 4567", details("Paid to: GCash 0917 ••• 4567").account)
        assertEquals("a star read as a letter", "0917 *** 7719", details("Paid to", "0917 *k* 7719").account)
        assertEquals("a letter of a name", "J*a*n D.", details("Paid to", "J*a*n D.", "0917 *** 7719").accountName)
        assertEquals("a sentence is no label", ReceiptDetails(), details("To view this receipt", "open 001122334455 Again"))
    }

    @Test
    fun f026_as5_1_the_state_is_said_in_a_short_line() {
        assertEquals(ReceiptStanding.Failed, details("Transaction not successful").state)
        assertEquals(ReceiptStanding.Processing, details("Your payment is being processed").state)
        assertNull(details("If your transfer failed please call the bank of the shop").state)
        assertNull(details("Processing fee 10.00").state)
    }

    /** Letters 10 wide, lines 24 high, 40 apart. */
    private fun details(vararg texts: String) =
        ReceiptReader.read(texts.mapIndexed { i, text -> TextLine(text, 0, i * 40, text.length * 10, i * 40 + 24) }.filter { it.text.isNotEmpty() }).details
}
