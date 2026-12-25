package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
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
    private data class Line(val name: String, val kind: ItemKind, val quantity: Long, val parts: List<Part> = emptyList())

    @Serializable
    private data class Part(val name: String, val kind: ItemKind, val quantity: Long, val choice: String? = null)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/sold_items.json").readText()).cases

    @Test
    fun f018_as7_5_the_lines_of_a_waiting_sale_are_what_was_sold() {
        assertTrue(examples.any { example -> example.lines.any { it.kind == ItemKind.Package } })
        examples.forEach { assertEquals(it.name, it.sold, sale(it.lines).soldItems.map { sold -> sold.copy(itemId = null, packageLine = null) }) }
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
    fun f018_as7_2_a_package_says_how_many_of_it_were_bought() {
        val full = { quantity: Long, picked: String ->
            Line("Full", ItemKind.Package, quantity, listOf(Part("Wash", ItemKind.Washer, 1), Part(picked, ItemKind.Product, 2, "Detergent")))
        }

        val items = sale(listOf(full(2, "Surf"), Line("Wash", ItemKind.Washer, 1), full(1, "Ariel"))).soldItems

        assertEquals(listOf(PackageLine(1, "i-Full", 2), null, PackageLine(3, "i-Full", 1)), items.map { it.packageLine }.distinct())
        assertEquals(listOf(BoughtPackage("Full", "i-Full", 3), null), items.boughtTogether.map { it.inPackage })
        assertEquals(listOf("i-Wash" to 3L, "i-Surf" to 4L, "i-Ariel" to 2L), items.boughtTogether.first().items.map { it.itemId to it.quantity })
    }

    private fun sale(lines: List<Line>) = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.Cash,
        lines.map { line ->
            val parts = line.parts.map { Entry.SaleMade.Part(Ref("i-${it.name}", it.name), it.kind, it.quantity, it.choice) }
            Entry.SaleMade.Line(Ref("i-${line.name}", line.name), line.kind, line.quantity, priceMinor = 100, parts)
        },
        number = 27,
        name = null,
    )

    private fun wash(no: Int) = Run(MachineKind.Washer, no)

    private fun dry(no: Int) = Run(MachineKind.Dryer, no)
}
