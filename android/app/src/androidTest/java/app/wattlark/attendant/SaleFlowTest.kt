package app.wattlark.attendant

import androidx.compose.ui.test.SemanticsMatcher
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.serialization.json.jsonArray
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** SC-001: a mixed sale in at most 8 taps from the open sale screen. */
@RunWith(AndroidJUnit4::class)
class SaleFlowTest : ScreenTest() {
    private var taps = 0

    @Test
    fun sc001_sale_in_at_most_8_taps() {
        shop.answer("POST sales", TestShop.SALE, 201)
        showHome()

        count(spoken("Regular wash"))
        count(spoken("Washer 1"))
        count(spoken("Regular dry"))
        count(spoken("Dryer 2"))
        count(spoken("Detergent"))
        count(spoken("Softener"))
        count(button("Pay"))
        count(button("Confirm ₱ 147.00"))

        sent("POST sales")
        assertEquals(4, shop.sent("POST sales")["lines"]!!.jsonArray.size)
        assertTrue("took $taps taps", taps <= 8)
    }

    private fun count(control: SemanticsMatcher) {
        tap(control)
        taps++
    }
}
