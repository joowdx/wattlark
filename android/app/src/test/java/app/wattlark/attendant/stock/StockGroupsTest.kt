package app.wattlark.attendant.stock

import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.stock.StockGroup
import app.wattlark.attendant.ui.stock.grouped
import app.wattlark.attendant.ui.stock.label
import org.junit.Assert.assertEquals
import org.junit.Test

/** Variants on Stock (025 US3). */
class StockGroupsTest {
    private val spray = Ref("spray", "Linen Spray")
    private val small = item("s100", "Linen Spray, 100 ml", onHand = 8, family = spray, values = listOf("100 ml"))
    private val large = item("s200", "Linen Spray, 200 ml", onHand = 3, low = true, family = spray, values = listOf("200 ml"))
    private val soap = item("soap", "Detergent", onHand = 22)
    private val wire = item("wire", "Wire, Red, 5 m", onHand = 6, family = Ref("wire", "Wire"), values = listOf("Red", "5 m"))

    @Test
    fun f025_as3_1_variants_are_together_under_the_name_of_their_item() {
        val groups = listOf(soap, small, large, wire).grouped()

        assertEquals(listOf(StockGroup(null, listOf(soap)), StockGroup(spray, listOf(small, large)), StockGroup(wire.family, listOf(wire))), groups)
        assertEquals("each with its own units", listOf(8L, 3L), groups[1].items.map { it.onHand })
    }

    @Test
    fun f025_as3_1_a_row_under_the_name_has_only_its_values() =
        assertEquals(listOf("Detergent", "100 ml", "Red, 5 m"), listOf(soap, small, wire).map { it.label })

    @Test
    fun f025_as3_3_the_one_that_is_low_is_that_variant_alone() =
        assertEquals(listOf(false, true), listOf(small, large).grouped().single().items.map { it.low })

    @Test
    fun f025_as3_2_the_variant_that_is_counted_is_first_with_its_item() {
        val groups = listOf(soap, small, large).grouped(first = "s200")

        assertEquals(listOf("s200", "s100", "soap"), groups.flatMap { it.items }.map { it.id })
        assertEquals(listOf(spray, null), groups.map { it.family })
    }

    private fun item(id: String, name: String, onHand: Long, low: Boolean = false, family: Ref? = null, values: List<String> = emptyList()) =
        StockItem(id, name, "bottle", onHand, low, belowZero = false, family = family, values = values)
}
