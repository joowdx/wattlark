package app.wattlark.attendant.ui.components

import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

class MoneyTest {
    @Test
    fun `the sign stays on the same line as its amount`() {
        assertEquals("₱\u00A01,109.00", formatMoney(110_900, "PHP", Locale.forLanguageTag("en-PH")))
    }
}
