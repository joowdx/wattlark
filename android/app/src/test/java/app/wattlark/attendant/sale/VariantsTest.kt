package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.FamilyOption
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Ref
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The examples that the owner's Counter is tested with too. A value has its name as its id here. */
class VariantsTest {
    @Serializable
    private data class Examples(val items: Map<String, Item>, val picks: List<Pick>)

    @Serializable
    private data class Item(val options: List<Option>, val variants: List<Variant>)

    @Serializable
    private data class Option(val name: String, val values: List<String>)

    @Serializable
    private data class Variant(
        val id: String,
        val values: List<String>,
        @SerialName("price_minor") val priceMinor: Long,
        @SerialName("on_hand") val onHand: Long? = null,
    )

    @Serializable
    private data class Pick(val what: String, val item: String, val picked: List<String?>, val tiles: List<List<Shown>>, val variant: String?)

    @Serializable
    private data class Shown(
        val value: String,
        @SerialName("price_minor") val priceMinor: Long?,
        val exact: Boolean,
        @SerialName("on_hand") val onHand: Long?,
        val why: String?,
        @SerialName("not_with") val notWith: List<String> = emptyList(),
    )

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/variants.json").readText())

    @Test
    fun f025_as2_3_each_value_says_what_it_costs_and_why_it_cannot_be_picked() {
        assertTrue(examples.picks.isNotEmpty())
        examples.picks.forEach { pick ->
            val item = examples.items.getValue(pick.item)
            assertEquals(pick.what, pick.tiles, valueTiles(item.familyOptions(), item.catalogueItems(), pick.picked).map { tiles -> tiles.map { it.shown() } })
        }
    }

    @Test
    fun f025_as2_3_the_variant_is_known_once_every_option_has_a_value() = examples.picks.forEach { pick ->
        assertEquals(pick.what, pick.variant, examples.items.getValue(pick.item).catalogueItems().pickedVariant(pick.picked)?.id)
    }

    private fun Item.familyOptions() = options.map { FamilyOption(it.name, it.name, it.values.map { value -> Ref(value, value) }) }

    private fun Item.catalogueItems() =
        variants.map { CatalogueItem(it.id, it.id, ItemKind.Product, it.priceMinor, onHand = it.onHand, values = it.values) }

    private fun ValueTile.shown() = Shown(value.name, priceMinor, exact, onHand, why?.word, (why as? WhyNot.NotWith)?.values.orEmpty())

    private val WhyNot.word
        get() = when (this) {
            WhyNot.NotSold -> "not_sold"
            is WhyNot.NotWith -> "not_with"
            WhyNot.NoneOnHand -> "none_on_hand"
        }
}
