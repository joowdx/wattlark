package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.NoPhoto
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The examples that the server is tested with too. */
class AsksTest {
    @Serializable
    private data class Examples(val sales: List<Example>)

    @Serializable
    private data class Example(val what: String, val sold: List<Sold>, val name: String?, @SerialName("asks_name") val asksName: Asks, val lacks: List<JsonElement>)

    @Serializable
    private data class Sold(
        @SerialName("asks_photo") val asksPhoto: Asks,
        @SerialName("asks_name") val asksName: Asks,
        val photos: List<Int>,
        @SerialName("no_photo") val noPhoto: NoPhoto?,
        @SerialName("add_ons") val addOns: List<AddOn> = emptyList(),
    )

    @Serializable
    private data class AddOn(
        val piece: Int,
        @SerialName("asks_photo") val asksPhoto: Asks,
        @SerialName("asks_name") val asksName: Asks,
        @SerialName("no_photo") val noPhoto: NoPhoto?,
    )

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/sale_asks.json").readText()).sales

    private val Example.asking get() = sold.map { it.asking }

    private val Sold.asking
        get() = Asking(
            photos.mapIndexed { at, taken ->
                val with = addOns.filter { it.piece == at + 1 }.map { Asked(it.asksPhoto, it.asksName, it.noPhoto) }
                askedOf(Asked(asksPhoto, asksName, noPhoto), with, taken)
            },
        )

    @Test
    fun f021_as3_1_a_sale_lacks_what_the_shared_examples_say() {
        assertTrue(examples.isNotEmpty())
        examples.forEach { assertEquals(it.what, it.lacks, it.asking.lacking(it.name).map { lack -> lack.written() }) }
    }

    @Test
    fun f021_as3_4_the_strictest_item_decides_about_the_name_as_the_shared_examples_say() {
        examples.forEach { assertEquals(it.what, it.asksName, it.asking.asksName) }
    }

    @Test
    fun f024_as2_10_the_shared_examples_have_add_ons_that_ask() {
        val addOns = examples.flatMap { it.sold }.flatMap { it.addOns }
        assertTrue(addOns.any { it.asksPhoto == Asks.Required } && addOns.any { it.asksName == Asks.Required } && addOns.any { it.noPhoto != null })
    }

    private fun Lack.written() = when (this) {
        is Lack.Photo -> JsonArray(listOf(JsonPrimitive(at), JsonPrimitive(piece)))
        Lack.Name -> JsonPrimitive("name")
    }
}
