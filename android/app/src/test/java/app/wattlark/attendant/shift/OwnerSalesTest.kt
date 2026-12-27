package app.wattlark.attendant.shift

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.ui.shift.canAskVoid
import app.wattlark.attendant.ui.shift.canUndoPayment
import app.wattlark.attendant.ui.shift.ownerName
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The owner's sales in the attendant's shift (011 US1). */
class OwnerSalesTest {
    @Test
    fun f011_as1_6_an_owner_sale_names_the_owner_and_an_own_sale_does_not() {
        assertEquals("jude", sale(""","recorded_by":"jude","by_owner":true""").ownerName)
        assertNull(sale(""","recorded_by":"Ana","by_owner":false""").ownerName)
        assertNull("a server that does not say", sale("").ownerName)
    }

    @Test
    fun f011_as1_7_only_an_own_sale_can_be_asked_to_be_voided() {
        assertTrue(sale(""","recorded_by":"Ana","by_owner":false""").canAskVoid)
        assertFalse(sale(""","recorded_by":"jude","by_owner":true""").canAskVoid)
        assertFalse(sale(""","recorded_by":"jude","by_owner":true""", state = "void_rejected").canAskVoid)
    }

    @Test
    fun f014_fr035_a_voided_sales_payment_is_not_offered_to_be_undone() {
        val taken = ""","taken":{"id":"p1","key":"k1","order":{"id":"o9","number":9},"ts_ms":5000,"amount_minor":7500}"""
        assertTrue(sale(taken).canUndoPayment)
        assertFalse(sale(taken, state = "voided").canUndoPayment)
        assertFalse("paid at once", sale("").canUndoPayment)
    }

    private fun sale(more: String, state: String = "recorded"): Sale = ApiJson.decodeFromString(
        """{"id":"s1","ts_ms":1765803000000,"payment":"cash","total_minor":7500,"state":"$state","lines":[]$more}""",
    )
}
