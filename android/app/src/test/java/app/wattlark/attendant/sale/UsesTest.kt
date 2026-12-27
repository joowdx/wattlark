package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemUse
import app.wattlark.attendant.api.LeftOut
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What sales use and what they leave, over the examples that the server and the owner's Counter are tested with too. */
class UsesTest {
    @Serializable
    private data class Examples(val items: List<Item>, val sales: List<Example>)

    @Serializable
    private data class Item(val id: String, val uses: List<ItemUse> = emptyList(), @SerialName("left_out") val leftOut: List<LeftOut> = emptyList())

    @Serializable
    private data class Example(
        val what: String,
        @SerialName("on_hand") val onHand: Map<String, Long>,
        val lines: List<Line>,
        val used: List<UsedUnits>,
        @SerialName("left_to_sell") val leftToSell: Map<String, Long>,
        @SerialName("left_after_uses") val leftAfterUses: Map<String, Long>,
        val short: List<Left>,
        val refused: List<String>,
    )

    @Serializable
    private data class Line(
        @SerialName("item_id") val itemId: String,
        val quantity: Long,
        val parts: List<So> = emptyList(),
        @SerialName("add_ons") val addOns: List<So> = emptyList(),
    )

    @Serializable
    private data class So(@SerialName("item_id") val itemId: String, val quantity: Long)

    @Serializable
    private data class UsedUnits(val by: String, @SerialName("product_id") val productId: String, val units: Long)

    @Serializable
    private data class Left(@SerialName("product_id") val productId: String, val left: Long)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/uses.json").readText())
    private val items = examples.items.map { CatalogueItem(it.id, it.id, ItemKind.Service, priceMinor = 0, uses = it.uses, leftOut = it.leftOut) }

    @Test
    fun f027_what_a_sale_uses() = check { sale ->
        assertEquals(sale.what, sale.used.map { Used(it.by, it.productId, it.units) }, items.usedBy(sale.taking))
    }

    @Test
    fun f027_what_is_left_to_sell_and_after_uses() = check { sale ->
        val toSell = sale.onHand.leftToSell(sale.taking)

        assertEquals(sale.what, sale.leftToSell, toSell)
        assertEquals(sale.what, sale.leftAfterUses, toSell.leftAfterUses(items.usedBy(sale.taking)))
    }

    @Test
    fun f027_as2_7_what_there_is_too_little_of_is_named_once() = check { sale ->
        val short = sale.onHand.leftToSell(sale.taking).shortOf(items.usedBy(sale.taking))

        assertEquals(sale.what, sale.short.map { it.productId to it.left }, short.toList())
    }

    @Test
    fun f027_as2_9_only_what_is_sold_can_be_refused() = check { sale ->
        assertEquals(sale.what, sale.refused, sale.onHand.leftToSell(sale.taking).refused(sale.taking))
    }

    private fun check(example: (Example) -> Unit) {
        assertTrue(examples.sales.isNotEmpty())
        examples.sales.forEach(example)
    }

    private val Example.taking get() = lines.map { TakingLine(Taken(it.itemId, it.quantity), it.parts.all, it.addOns.all) }
    private val List<So>.all get() = map { Taken(it.itemId, it.quantity) }
}
