package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.SoldVariant
import app.wattlark.attendant.api.VariantValue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Which variant was sold, as the server says it (025 US6). */
class VariantNamesTest {
    private val white = SoldVariant("Shoe Cleaning", listOf(VariantValue("Type", "Deep"), VariantValue("Colour", "White")))
    private val variant = """{"name":"Shoe Cleaning","values":[{"option":"Type","value":"Deep"},{"option":"Colour","value":"White"}]}"""

    @Test
    fun f025_as6_1_a_sale_has_the_full_name_and_the_values_of_each_line() {
        val line = """{"item_id":"i","item_name":"%s","item_kind":"service","quantity":1,"unit_price_minor":34900,"line_total_minor":34900,"parts":[],"variant":%s}"""
        val sold = ApiJson.decodeFromString<SaleLine>(line.format("Shoe Cleaning, Deep, White", variant))
        assertEquals("Shoe Cleaning, Deep, White", sold.itemName)
        assertEquals(white, sold.variant)
        val before = ApiJson.decodeFromString<SaleLine>(line.format("Shoe Cleaning", "null"))
        assertEquals("Shoe Cleaning", before.itemName)
        assertNull(before.variant)
    }

    @Test
    fun f025_as6_2_an_order_says_which_variant_to_work_on() {
        val item = ApiJson.decodeFromString<SoldItem>(
            """{"kind":"service","name":"Shoe Cleaning, Deep, White","quantity":2,"tracked":true,"line":1,"variant":$variant}""",
        )
        assertEquals("Shoe Cleaning, Deep, White", item.name)
        assertEquals(white, item.variant)
    }
}
