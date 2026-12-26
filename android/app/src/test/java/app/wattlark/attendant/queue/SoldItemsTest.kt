package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import java.io.File
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What a sale really sold, over the examples that the server's tests read too (018 research R1). */
class SoldItemsTest {
    @Serializable
    private data class Examples(val cases: List<Example>)

    @Serializable
    private data class Example(val name: String, val lines: List<Line>, val sold: List<SoldItem>, val washes: List<String>, val dries: List<String>)

    @Serializable
    private data class Line(val name: String, val kind: ItemKind, val quantity: Long, val parts: List<Part> = emptyList(), val tracked: Boolean = false)

    @Serializable
    private data class Part(val name: String, val kind: ItemKind, val quantity: Long, val choice: String? = null, val tracked: Boolean = false)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/sold_items.json").readText()).cases

    @Test
    fun f018_as7_5_the_lines_of_a_waiting_sale_are_what_was_sold() {
        assertTrue(examples.any { example -> example.lines.any { it.kind == ItemKind.Package } })
        examples.forEach { assertEquals(it.name, it.sold, sale(it.lines).soldItems.map { sold -> sold.copy(itemId = null, packageLine = null, line = null, part = null) }) }
    }

    @Test
    fun f018_as7_1_the_runs_have_the_names_they_were_sold_under_in_their_order() = examples.forEach {
        assertEquals(it.name, it.washes, it.sold.runNames(MachineKind.Washer))
        assertEquals(it.name, it.dries, it.sold.runNames(MachineKind.Dryer))
    }

    @Test
    fun f018_as7_1_runs_of_one_name_are_counted_together() {
        val order = Order(
            "o1", number = 27, soldMs = 1_000,
            items = listOf(
                SoldItem(ItemKind.Washer, "Wash", 1, inPackage = "Full"), SoldItem(ItemKind.Dryer, "Dry", 2),
                SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Washer, "Wash", 1),
            ),
        )

        val named = order.byName(order.now.runs.map { it.run })

        assertEquals(listOf(NamedRuns("Wash", listOf(wash(1), wash(3))), NamedRuns("Hot wash", listOf(wash(2))), NamedRuns("Dry", listOf(dry(1), dry(2)))), named)
        assertEquals("Wash 3", order.nameApart(wash(3)))
        assertEquals("Hot wash", order.nameApart(wash(2)))
    }

    @Test
    fun f018_as7_2_the_things_of_two_of_one_package_are_added_up() {
        val full = { picked: String -> listOf(SoldItem(ItemKind.Washer, "Wash", 1, "Full"), SoldItem(ItemKind.Product, picked, 1, "Full")) }

        val bought = (full("Surf") + SoldItem(ItemKind.Washer, "Wash", 1) + full("Ariel")).boughtTogether

        assertEquals(
            listOf("Full" to listOf("Wash" to 2L, "Surf" to 1L, "Ariel" to 1L), null to listOf("Wash" to 1L)),
            bought.map { (inPackage, items) -> inPackage?.name to items.map { it.name to it.quantity } },
        )
        assertEquals("an order kept before it had them", BoughtPackage("Full", itemId = null, quantity = null), bought.first().inPackage)
    }

    @Test
    fun f024_as6_1_what_was_taken_with_a_package_is_once_in_a_waiting_order() {
        val rush = Entry.SaleMade.AddOn(piece = 2, Ref("rush", "Rush Service"), ItemKind.Service, 1, 5_000, tracked = true)
        val parts = listOf("wash" to ItemKind.Washer, "dry" to ItemKind.Dryer).map { (id, kind) -> Entry.SaleMade.Part(Ref(id, id), kind, 1, priceMinor = 6_000) }
        val full = Entry.SaleMade.Line(Ref("full", "Full"), ItemKind.Package, 2, 20_000, parts, addOns = listOf(rush))

        val order = Order("o1", number = 27, soldMs = 1_000, items = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(full)).soldItems)

        assertEquals(listOf(listOf(SoldAddOn(2, "rush", "Rush Service", ItemKind.Service, 1, tracked = true)), emptyList()), order.items.map { it.addOns })
        assertEquals(Stage.ToDo, order.now.services?.stage)
    }

    @Test
    fun f018_as7_2_a_package_says_how_many_of_it_were_bought() {
        val full = { quantity: Long, picked: String ->
            Line("Full", ItemKind.Package, quantity, listOf(Part("Wash", ItemKind.Washer, 1), Part(picked, ItemKind.Product, 2, "Detergent")))
        }

        val items = sale(listOf(full(2, "Surf"), Line("Wash", ItemKind.Washer, 1), full(1, "Ariel"))).soldItems

        assertEquals(listOf(PackageLine(1, "i-Full", 2), null, PackageLine(3, "i-Full", 1)), items.map { it.packageLine }.distinct())
        assertEquals(listOf(BoughtPackage("Full", "i-Full", 3), null), items.boughtTogether.map { it.inPackage })
        assertEquals(listOf("i-Wash" to 3L, "i-Surf" to 4L, "i-Ariel" to 2L), items.boughtTogether.first().items.map { it.itemId to it.quantity })
    }

    @Test
    fun f021_as2_8_what_was_sold_says_why_a_required_photo_is_missing() {
        val cleaning = Ref("i1", "Shoe cleaning")
        val lines = listOf(
            Entry.SaleMade.Line(cleaning, ItemKind.Service, 1, priceMinor = 100, noPhoto = NoPhoto.Space),
            Entry.SaleMade.Line(
                Ref("i2", "Full care"), ItemKind.Package, 1, priceMinor = 100,
                parts = listOf(Entry.SaleMade.Part(cleaning, ItemKind.Service, 1, noPhoto = NoPhoto.Camera)),
            ),
        )
        val sold = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, lines, number = 27, name = null).soldItems

        assertEquals(listOf(NoPhoto.Space, NoPhoto.Camera), sold.map { it.noPhoto })
        val photographed = SoldItem(ItemKind.Service, "Shoe cleaning", 1)
        assertEquals("one of two has none", NoPhoto.Space, (listOf(photographed) + sold.take(1)).boughtTogether.single().items.single().noPhoto)
    }

    @Test
    fun f021_as2_11_what_was_sold_says_its_place_in_the_sale_and_what_it_asked() {
        val cleaning = Ref("i1", "Shoe cleaning")
        val lines = listOf(
            Entry.SaleMade.Line(cleaning, ItemKind.Service, 1, priceMinor = 100, asksPhoto = Asks.Optional),
            Entry.SaleMade.Line(
                Ref("i2", "Full care"), ItemKind.Package, 1, priceMinor = 100,
                parts = listOf(
                    Entry.SaleMade.Part(Ref("i3", "Ironing"), ItemKind.Service, 1),
                    Entry.SaleMade.Part(cleaning, ItemKind.Service, 1, asksPhoto = Asks.Required),
                ),
            ),
        )

        val sold = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, lines, number = 27, name = null).soldItems

        assertEquals(
            listOf(Triple(1, null, Asks.Optional), Triple(2, 1, Asks.No), Triple(2, 2, Asks.Required)),
            sold.map { Triple(it.line, it.part, it.asksPhoto) },
        )
    }

    @Test
    fun f021_as2_11_the_answer_says_the_place_and_the_single_item_of_each_photo() {
        val sold = ApiJson.decodeFromString<SoldItem>(
            """{"kind":"service","name":"Helmet cleaning","quantity":4,"line":2,"part":1,"asks_photo":"required",
                "photos":[{"id":"p1","piece":3,"sha256":"a","state":"here"}]}""",
        )

        assertEquals(Triple(2, 1, Asks.Required), Triple(sold.line, sold.part, sold.asksPhoto))
        assertEquals(3, sold.photos.single().piece)
    }

    @Test
    fun f021_as2_8_every_reason_of_the_server_is_understood() {
        val reasons = listOf("camera" to NoPhoto.Camera, "space" to NoPhoto.Space, "skipped" to NoPhoto.Skipped)
        reasons.forEach { (sent, reason) ->
            val sold = ApiJson.decodeFromString<SoldItem>("""{"kind":"service","name":"Shoe cleaning","quantity":1,"no_photo":"$sent"}""")
            assertEquals(reason, sold.noPhoto)
        }
    }

    private fun sale(lines: List<Line>) = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.Cash,
        lines.map { line ->
            val parts = line.parts.map { Entry.SaleMade.Part(Ref("i-${it.name}", it.name), it.kind, it.quantity, it.choice, tracked = it.tracked) }
            Entry.SaleMade.Line(Ref("i-${line.name}", line.name), line.kind, line.quantity, priceMinor = 100, parts, line.tracked)
        },
        number = 27,
        name = null,
    )

    private fun wash(no: Int) = Run(MachineKind.Washer, no)

    private fun dry(no: Int) = Run(MachineKind.Dryer, no)
}
