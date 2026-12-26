package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.longOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The examples that the owner's Counter is tested with too. */
class AddOnsTest {
    @Serializable
    private data class Examples(val cases: List<Case>, val tiles: List<Shown>, val costs: List<Cost>)

    @Serializable
    private data class Case(
        val name: String,
        @SerialName("one_only") val oneOnly: Boolean,
        @SerialName("on_hand") val onHand: Long?,
        val elsewhere: Long,
        @SerialName("rows_elsewhere") val rowsElsewhere: Int,
        val has: List<Long>,
        val `do`: Map<String, JsonPrimitive>,
        val after: List<Long>,
        val says: String?,
    )

    @Serializable
    private data class Shown(val name: String, val has: List<Long>, val at: JsonPrimitive, val on: Boolean, val have: Long)

    @Serializable
    private data class Cost(val name: String, val taken: List<Taken>, @SerialName("total_minor") val totalMinor: Long)

    @Serializable
    private data class Taken(val quantity: Long, @SerialName("price_minor") val priceMinor: Long)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/add_ons.json").readText())

    @Test
    fun f024_as2_14_all_gives_to_each_and_takes_from_all_when_all_have_it() =
        examples.cases.filter { it.isForAll && it.says == null }.check()

    @Test
    fun f024_as2_15_a_tile_says_how_many_have_it() {
        assertTrue(examples.tiles.isNotEmpty())
        examples.tiles.forEach {
            val each = EachHas(it.has)
            val piece = it.at.piece
            assertEquals(it.name, it.on to it.have, each.isOn(piece) to each.have(piece))
        }
    }

    @Test
    fun f024_as2_16_too_few_units_or_too_many_add_ons_give_none() = examples.cases.filter { it.says != null }.check()

    @Test
    fun f024_as2_17_a_number_changes_that_single_item_alone() =
        examples.cases.filter { !it.isForAll && it.says == null }.check()

    @Test
    fun f024_what_add_ons_cost_together() {
        assertTrue(examples.costs.isNotEmpty())
        examples.costs.forEach { cost -> assertEquals(cost.name, cost.totalMinor, cost.taken.sumOf { it.draft.totalMinor }) }
    }

    private val Taken.draft get() = DraftAddOn(CatalogueItem("sole", "Sole Unyellowing", ItemKind.Service, priceMinor), EachHas(listOf(quantity)))

    private fun List<Case>.check() {
        assertTrue(isNotEmpty())
        forEach { assertEquals(it.name, it.after to it.says, it.outcome()) }
    }

    private fun Case.outcome(): Pair<List<Long>, String?> {
        val now = EachHas(has)
        val room = AddOnRoom(units = onHand?.let { it - elsewhere - now.total }, rows = MOST_ADD_ONS - rowsElsewhere - now.rows)
        val wanted = wanted(now)
        return when (now.noRoomFor(wanted, room)) {
            null -> wanted.counts to null
            NoRoom.OnHand -> has to "on_hand"
            NoRoom.Limit -> has to "limit"
        }
    }

    private fun Case.wanted(now: EachHas): EachHas {
        val (what, at) = `do`.entries.single()
        return when (what) {
            "tap" -> now.tapped(at.piece, oneOnly)
            "more" -> now.more(at.piece!!, oneOnly)
            else -> now.less(at.piece!!)
        }
    }

    private val Case.isForAll get() = `do`["tap"]?.content == "all"

    /** Null for All. */
    private val JsonPrimitive.piece: Int? get() = longOrNull?.toInt()
}
