package app.wattlark.attendant.pay

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Receipts here are made up; the measured ones are in RealReceiptsTest. */
class ReceiptReaderTest {
    @Test
    fun f015_as8_1_one_number_beside_its_words() {
        val receipt = read(
            line("Sent", y = 0),
            line("Ref No. 0012345678901", y = 60),
        )

        assertEquals(listOf(FoundNumber("0012345678901", "Ref No.")), receipt.numbers)
    }

    @Test
    fun f015_as8_1_a_number_split_by_spaces_is_one() {
        val receipt = read(line("Ref No. 0012 345 678901 Dec 24, 2026 2:05 PM", y = 0))

        assertEquals(listOf("0012 345 678901"), receipt.numbers.map { it.number })
    }

    @Test
    fun f015_as8_1_a_date_or_a_time_after_it_is_not_part_of_it() {
        assertEquals("00123456", read(line("Reference: 00123456 2026-12-24", y = 0)).numbers.single().number)
        assertEquals("00123456", read(line("Reference: 00123456 12/24/2026", y = 0)).numbers.single().number)
        assertEquals("00123456", read(line("Reference: 00123456 14:05", y = 0)).numbers.single().number)
    }

    @Test
    fun f015_as8_1_the_words_can_stand_above_the_number_or_left_of_it() {
        val above = read(
            line("Date", x = 0, y = 0),
            line("Transaction ID", x = 300, y = 0),
            line("20261224", x = 0, y = 40),
            line("AB12CD34EF", x = 300, y = 40),
        )
        val left = read(
            line("Trace number", x = 0, y = 0),
            line("Total", x = 0, y = 40),
            line("777123", x = 400, y = 4),
            line("999999", x = 400, y = 44),
        )

        assertEquals(listOf(FoundNumber("AB12CD34EF", "Transaction ID")), above.numbers)
        assertEquals(listOf(FoundNumber("777123", "Trace number")), left.numbers)
    }

    @Test
    fun f015_as8_2_several_numbers_come_with_their_words() {
        val receipt = read(
            line("Trace No. 654321", y = 0),
            line("Confirmation number", y = 60),
            line("BP-2026-000777", y = 100),
        )

        assertEquals(
            listOf(FoundNumber("654321", "Trace No."), FoundNumber("BP-2026-000777", "Confirmation number")),
            receipt.numbers,
        )
    }

    @Test
    fun f015_as8_2_the_same_number_twice_is_offered_once() {
        val receipt = read(line("Ref No. 654321", y = 0), line("Reference number 654 321", y = 60))

        assertEquals(listOf("654321"), receipt.numbers.map { it.number })
    }

    @Test
    fun f015_as8_3_numbers_without_the_words_are_none() {
        val receipt = read(
            line("Transaction successful", y = 0),
            line("09171234567", y = 40),
            line("Transaction date 2026-12-24", y = 80),
            line("Your refund and reference number will be sent", y = 120),
            line("123456789", y = 160),
        )

        assertEquals(emptyList<FoundNumber>(), receipt.numbers)
        assertNull(receipt.amountMinor)
    }

    @Test
    fun f015_as8_3_a_number_too_short_or_too_long_is_none() {
        assertEquals(emptyList<FoundNumber>(), read(line("Ref No. 12345", y = 0)).numbers)
        assertEquals(emptyList<FoundNumber>(), read(line("Ref No. ${"1".repeat(33)}", y = 0)).numbers)
    }

    @Test
    fun f015_as8_3_a_number_far_below_belongs_to_something_else() {
        val receipt = read(line("Reference number", y = 0), line("123456789", y = 400))

        assertEquals(emptyList<FoundNumber>(), receipt.numbers)
    }

    @Test
    fun f015_as8_5_the_amount_beside_or_below_its_word() {
        assertEquals(10_400L, read(line("Amount ₱104.00", y = 0)).amountMinor)
        assertEquals(1_234_550L, read(line("Amount", y = 0), line("PHP 12,345.50", y = 40)).amountMinor)
        assertEquals(10_400L, read(line("Amount", x = 0, y = 0), line("104.00", x = 400, y = 3)).amountMinor)
    }

    @Test
    fun f015_as8_5_the_amount_counts_and_not_the_fee_or_the_total_with_it() {
        val receipt = read(
            line("Amount 104.00", y = 0),
            line("Transfer fee 15.00", y = 40),
            line("Total 119.00", y = 80),
        )

        assertEquals(10_400L, receipt.amountMinor)
    }

    @Test
    fun f015_as8_5_without_the_word_a_single_amount_in_pesos_counts() {
        assertEquals(10_400L, read(line("You paid Shop", y = 0), line("- ₱ 104.00", y = 40)).amountMinor)
        assertNull(read(line("₱104.00", y = 0), line("₱15.00", y = 40)).amountMinor)
        assertNull("without a currency it may be anything", read(line("104.00", y = 0)).amountMinor)
    }

    @Test
    fun f015_as8_5_two_different_amounts_are_none() {
        assertNull(read(line("Amount 104.00", y = 0), line("Amount 95.00", y = 40)).amountMinor)
    }

    @Test
    fun f026_as5_1_number_and_amount_of_every_example() = ReceiptExamples.all.forEach {
        assertEquals(it.what, it.expected.numbers, it.read.numbers.map { found -> found.number })
        assertEquals(it.what, it.expected.amountMinor, it.read.amountMinor)
    }

    @Test
    fun f026_as5_1_a_number_is_whole_or_none() {
        val whole = listOf("7AD1 40EC B92F", "7AD1 FACE B92F", "7AD1-40EC-B92F")
        whole.forEach { assertEquals(it, read(line("Ref No. $it", y = 0)).numbers.single().number) }
        listOf("10:32 AM", "27Dec2026", "1032AM", "Completed").forEach {
            assertEquals(it, "7AD1 40EC", read(line("Ref No. 7AD1 40EC $it", y = 0)).numbers.single().number)
        }
        listOf("7AD1 40EC FACE", "5012 34ó 678901", "7AD1 40ÉC B92F").forEach {
            assertEquals(it, emptyList<FoundNumber>(), read(line("Ref No. $it", y = 0)).numbers)
        }
    }

    @Test
    fun f026_as5_1_a_zero_read_as_the_letter_o_is_a_zero() {
        mapOf("7AD1 DBOA 2040" to "7AD1 DB0A 2040", "7AD1-4OEC-B92O" to "7AD1-40EC-B920", "5O12 3456 7890" to "5012 3456 7890")
            .forEach { (seen, printed) -> assertEquals(printed, read(line("Reference ID $seen", y = 0)).numbers.single().number) }
        // Other apps print letters of the whole alphabet, or a bank's name in front.
        listOf("7AD1 GBOA 2040", "BDO123456789", "BO12 345678").forEach {
            assertEquals(it, read(line("Ref No. $it", y = 0)).numbers.single().number)
        }
    }

    @Test
    fun f026_as5_4_the_fee_and_the_total_are_not_the_amount_without_its_word() {
        assertEquals(14_000L, read(line("₱140.00", y = 0), line("Transfer fee ₱15.00", y = 40), line("Total ₱155.00", y = 80)).amountMinor)
        assertEquals("nothing else can be it", 14_000L, read(line("Total ₱140.00", y = 0)).amountMinor)
        assertNull("the fee is in it", read(line("Fee ₱15.00", y = 0), line("Total ₱155.00", y = 40)).amountMinor)
        assertNull("the value of the amount was not read", read(line("Amount", y = 0), line("Fee 15.00", y = 40)).amountMinor)
    }

    @Test
    fun f026_as5_1_an_amount_with_a_digit_read_as_a_letter_is_none() {
        listOf("₱1ó0.00", "₱1O4.00", "PHP 1 40.00", "140.0ó").forEach { assertNull(it, read(line("Amount $it", y = 0)).amountMinor) }
    }

    private fun read(vararg lines: TextLine) = ReceiptReader.read(lines.toList())

    /** Letters 10 wide, lines 24 high. */
    private fun line(text: String, x: Int = 0, y: Int) = TextLine(text, x, y, x + text.length * 10, y + 24)
}
