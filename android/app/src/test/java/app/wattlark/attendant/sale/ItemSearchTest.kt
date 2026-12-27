package app.wattlark.attendant.sale

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import java.io.File
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The examples that the owner's Counter is tested with too. */
class ItemSearchTest {
    @Serializable
    private data class Examples(val names: List<String>, val searches: List<Search>)

    @Serializable
    private data class Search(val what: String, val typed: String, val found: List<String>?)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/item_search.json").readText())

    @Test
    fun f025_as2_7_every_word_typed_starts_a_word_of_the_name() {
        assertTrue(examples.searches.isNotEmpty())
        examples.searches.forEach { search ->
            assertEquals(search.what, search.found, examples.names.map(::item).named(search.typed)?.map { it.name })
        }
    }

    @Test
    fun f025_as2_7_one_is_found_among_a_thousand_items() {
        val items = (1..200).flatMap { bottle -> SIZES.map { item("Bottle $bottle, $it") } }

        assertEquals(1_000, items.size)
        assertEquals(listOf("Bottle 137, 200 ml"), items.named("200 bottle 137")?.map { it.name })
        assertEquals(200, items.named("500 ml")?.size)
    }

    private fun item(name: String) = CatalogueItem(name, name, ItemKind.Product, 100)

    private companion object {
        val SIZES = listOf("100 ml", "200 ml", "500 ml", "1 L", "5 L")
    }
}
