package app.wattlark.attendant.pay

import com.google.zxing.DecodeHintType
import com.google.zxing.common.BitMatrix
import com.google.zxing.qrcode.decoder.Decoder
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The amount in a payment code, and the pattern that is drawn from it (015 US2, research R8 and R9). */
class PaymentQrTest {
    @Test
    fun f015_as2_1_the_code_holds_exactly_the_total_as_on_the_server() {
        PaymentExamples.all.forEach { code ->
            code.withAmount.forEach { (minor, text) -> assertEquals(code.what, text, withAmount(code.content, minor)) }
        }
    }

    @Test
    fun f015_as2_2_a_changed_bank_account_or_name_gives_no_code() {
        val owner = PaymentExamples.personal
        val shown = owner.withAmount.getValue(14_000)
        assertTrue(onlyAmountDiffers(owner.content, shown))

        listOf("GXCHPHM2XXX" to "BOPIPHMMXXX", "217020000001234567" to "217020000001234568", "MA*** S." to "MA*** T.").forEach { (own, other) ->
            assertTrue(own in shown)
            assertFalse("$other for $own", onlyAmountDiffers(owner.content, shown.replace(own, other)))
        }
        assertFalse("a field less", onlyAmountDiffers(owner.content, shown.replace("5802PH", "")))
    }

    @Test
    fun f015_as2_2_what_is_no_code_or_no_amount_gives_no_code() {
        val code = PaymentExamples.personal.content
        listOf("", "https://example.com", code.dropLast(9), code.replaceFirst("0102", "01x2")).forEach { assertNull(it, withAmount(it, 14_000)) }
        assertNull(withAmount(code, 0))
        assertNull(withAmount(code, -100))
    }

    @Test
    fun f015_sc003_every_total_is_read_back_from_the_drawn_pattern() {
        val random = Random(15)
        repeat(1_000) { nth ->
            val minor = random.nextLong(1, 10_000_000)
            val code = PaymentExamples.all[nth % PaymentExamples.all.size].content
            val text = withAmount(code, minor)!!
            val amount = "${minor / 100}.${(minor % 100).toString().padStart(2, '0')}"

            assertEquals(text, QrPattern.of(text).readBack())
            assertTrue(amount, "54${amount.length.toString().padStart(2, '0')}$amount" in text)
        }
    }

    @Test
    fun f015_the_mark_hides_little_and_leaves_the_eyes_alone() {
        val pattern = QrPattern.of(PaymentExamples.personal.content)
        val modules = pattern.places().toList()
        val hidden = modules.filter { (row, col) -> pattern.isUnderMark(row, col) }

        assertTrue("${hidden.size} of ${modules.size}", hidden.size < modules.size * 0.08)
        assertTrue(hidden.none { (row, col) -> pattern.isInEye(row, col) })
        assertEquals(3 * 49, modules.count { (row, col) -> pattern.isInEye(row, col) })
    }

    /** What a scanner makes of the drawing: the eyes as they are, and nothing where the mark lies. */
    private fun QrPattern.readBack(): String {
        val seen = BitMatrix(size)
        places().filter { (row, col) -> if (isInEye(row, col)) isDark(row, col) else shows(row, col) }.forEach { (row, col) -> seen.set(col, row) }
        return Decoder().decode(seen, mapOf(DecodeHintType.CHARACTER_SET to "UTF-8")).text
    }
}
