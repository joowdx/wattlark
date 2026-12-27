package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What a sale really sold, over the examples that the server's tests read too (018 research R1). */
class SoldItemsTest {
    @Serializable
    private data class Examples(val cases: List<Example>, @SerialName("with_add_ons") val withAddOns: List<ExampleWithAddOns>)

    @Serializable
    private data class Example(val name: String, val lines: List<Line>, val sold: List<SoldItem>, val washes: List<String>, val dries: List<String>)

    @Serializable
    private data class ExampleWithAddOns(val name: String, val lines: List<Line>, val sold: List<Sold>, val washes: List<String>, val dries: List<String>)

    /** An item, or what was taken [with] number [piece] of one. */
    @Serializable
    private data class Sold(
        val name: String,
        val kind: ItemKind,
        val quantity: Long,
        val tracked: Boolean = false,
        @SerialName("package") val inPackage: String? = null,
        val with: String? = null,
        val piece: Int? = null,
    )

    @Serializable
    private data class Line(
        val name: String,
        val kind: ItemKind,
        val quantity: Long,
        val parts: List<Part> = emptyList(),
        val tracked: Boolean = false,
        @SerialName("add_ons") val addOns: List<AddOn> = emptyList(),
    )

    @Serializable
    private data class AddOn(val piece: Int, val name: String, val kind: ItemKind, val quantity: Long, val tracked: Boolean = false)

    @Serializable
    private data class Part(val name: String, val kind: ItemKind, val quantity: Long, val choice: String? = null, val tracked: Boolean = false)

    private val read = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/sold_items.json").readText())
    private val examples = read.cases

    @Test
    fun f018_as7_5_the_lines_of_a_waiting_sale_are_what_was_sold() {
        assertTrue(examples.any { example -> example.lines.any { it.kind == ItemKind.Package } })
        examples.forEach { assertEquals(it.name, it.sold, sale(it.lines).soldItems.map { sold -> sold.copy(itemId = null, packageLine = null, line = null, part = null) }) }
    }

    /** The server's list has them after the line; here they are in it. */
    @Test
    fun f024_as6_1_a_waiting_sale_has_its_add_ons_with_what_they_were_taken_with() {
        assertTrue(read.withAddOns.isNotEmpty())
        for (example in read.withAddOns) {
            val items = sale(example.lines).soldItems
            val listed = items.groupBy { it.line }.values.flatMap { of ->
                val with = of.first().run { inPackage ?: name }
                of.map { Sold(it.name, it.kind, it.quantity, it.tracked, it.inPackage) } +
                    of.flatMap { it.addOns }.map { Sold(it.itemName, it.itemKind, it.quantity, it.tracked, with = with, piece = it.piece) }
            }
            assertEquals(example.name, example.sold, listed)
            assertEquals(example.name, example.washes, items.runNames(MachineKind.Washer))
            assertEquals(example.name, example.dries, items.runNames(MachineKind.Dryer))
        }
    }

    @Test
    fun f024_as6_1_a_waiting_sale_says_what_its_add_ons_asked_and_has_the_photos_of_a_package() {
        val rush = Entry.SaleMade.AddOn(1, Ref("rush", "Rush"), ItemKind.Service, 1, 5_000, asksPhoto = Asks.Required, noPhoto = NoPhoto.Camera)
        val parts = listOf("wash", "dry").map { Entry.SaleMade.Part(Ref(it, it), ItemKind.Service, 1) }
        val full = Entry.SaleMade.Line(
            Ref("full", "Full"), ItemKind.Package, 2, 20_000, parts,
            photos = listOf(SoldPhoto(piece = 2, "bag", 0)), addOns = listOf(rush, rush.copy(piece = 2, noPhoto = null)),
        )

        val items = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(full)).soldItems

        assertEquals(listOf(Asks.Required to NoPhoto.Camera, Asks.Required to null), items.first().addOns.map { it.asksPhoto to it.noPhoto })
        assertEquals(listOf(listOf("bag" to 2), emptyList()), items.map { item -> item.packageLine!!.photos.map { it.sha256 to it.piece } })
        assertTrue("not of the parts", items.all { it.photos.isEmpty() && it.asksPhoto == Asks.No })
    }

    @Test
    fun f024_as5_2_the_answer_says_what_an_add_on_asked_and_the_photos_of_a_package() {
        val sold = ApiJson.decodeFromString<SoldItem>(
            """{"kind":"washer","name":"Wash","quantity":2,"line":1,"part":1,"package":"Full","asks_photo":"no",
                "package_line":{"line_no":1,"item_id":"full","quantity":2,"photos":[{"id":"p1","piece":2,"sha256":"a","state":"here"}]},
                "add_ons":[{"piece":2,"item_id":"rush","item_name":"Rush","item_kind":"service","quantity":1,"tracked":true,"asks_photo":"required","no_photo":"space"}]}""",
        )

        assertEquals(SoldAddOn(2, "rush", "Rush", ItemKind.Service, 1, tracked = true, asksPhoto = Asks.Required, noPhoto = NoPhoto.Space), sold.addOns.single())
        assertEquals(2, sold.packageLine!!.photos.single().piece)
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

        val named = order.byName(order.now(emptyList()).runs.map { it.run })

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
        assertEquals(Stage.ToDo, order.now(emptyList()).queues.single().stage)
    }

    /** The first item of each is another one, picked from a choice. */
    @Test
    fun f024_as5_1_what_was_taken_with_the_second_package_is_not_with_the_first_when_another_item_was_picked() {
        val bought = sale(listOf(care("Warm"), care("Cold", addOns = listOf(addOn)))).soldItems.boughtTogether.single()

        assertEquals(listOf(2 to "Rush"), bought.packageAddOns)
    }

    /** One item picked in two choices is no second package. */
    @Test
    fun f024_as5_1_what_was_taken_with_the_second_package_is_with_it_when_one_item_was_picked_twice() {
        val bought = sale(listOf(care("Deep", "Deep"), care("Deep", "Basic", addOns = listOf(addOn)))).soldItems.boughtTogether.single()

        assertEquals(listOf(2 to "Rush"), bought.packageAddOns)
    }

    @Test
    fun f024_as5_1_what_was_taken_with_an_item_is_with_its_number_through_all_lines() {
        val deep = { addOns: List<AddOn> -> Line("Deep", ItemKind.Service, 2, addOns = addOns) }

        val bought = sale(listOf(deep(listOf(addOn)), deep(listOf(addOn.copy(piece = 2))))).soldItems.boughtTogether.single()

        assertEquals(listOf(1 to "Rush", 4 to "Rush"), bought.items.single().ownAddOns.map { it.piece to it.itemName })
    }

    @Test
    fun f024_as5_2_an_order_names_two_of_its_add_ons_each_once_and_how_many_more_there_are() {
        val taken = { names: List<String> -> names.map { AddOn(piece = 1, it, ItemKind.Service, quantity = 1) } }
        val named = { lines: List<Line> -> Order("o1", number = 27, soldMs = 1_000, items = sale(lines).soldItems).addOnNames }
        val deep = Line("Deep", ItemKind.Service, 1, addOns = taken(listOf("Rush", "Sole")))

        val four = named(listOf(deep, care("Warm", addOns = taken(listOf("Rush", "Laces", "Water")))))

        assertEquals(listOf("Rush", "Sole") to 2, four.shown to four.more)
        assertEquals("all are read", listOf("Rush", "Sole", "Laces", "Water"), four.all)
        assertEquals(listOf("Rush", "Sole") to 0, named(listOf(deep)).run { shown to more })
        assertEquals(emptyList<String>(), named(listOf(care("Warm"))).shown)
    }

    @Test
    fun f024_as5_1_each_single_package_has_its_own_photos_and_reason() {
        val inCare = { line: Int, photo: ItemPhoto?, addOns: List<SoldAddOn> ->
            SoldItem(ItemKind.Service, "Deep", 2, "Care", packageLine = PackageLine(line, "care", 2, listOfNotNull(photo)), line = line, part = 1, addOns = addOns)
        }
        val rush = SoldAddOn(1, "rush", "Rush", ItemKind.Service, 1, asksPhoto = Asks.Required, noPhoto = NoPhoto.Camera)
        val photo = ItemPhoto(sha256 = "bag", state = PhotoState.Here, piece = 2)

        val ones = listOf(inCare(1, photo, emptyList()), inCare(2, photo, listOf(rush))).boughtTogether.single().inPackage!!.ones

        assertEquals(listOf("Care 1", "Care 2", "Care 3", "Care 4"), ones.map { it.label })
        assertEquals(listOf(0, 1, 0, 1), ones.map { it.photos.size })
        assertEquals(listOf(null, null, NoPhoto.Camera, null), ones.map { it.noPhoto })
        assertTrue("they do not change here", ones.all { it.place == null })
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

    private val addOn = AddOn(piece = 1, "Rush", ItemKind.Service, quantity = 1)

    private fun care(vararg picked: String, addOns: List<AddOn> = emptyList()) =
        Line("Care", ItemKind.Package, 1, picked.map { Part(it, ItemKind.Service, 1, "Choice") }, addOns = addOns)

    private val Bought.packageAddOns get() = inPackage!!.addOns.map { it.piece to it.itemName }

    private fun sale(lines: List<Line>) = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.Cash,
        lines.map { line ->
            val parts = line.parts.map { Entry.SaleMade.Part(Ref("i-${it.name}", it.name), it.kind, it.quantity, it.choice, tracked = it.tracked) }
            Entry.SaleMade.Line(Ref("i-${line.name}", line.name), line.kind, line.quantity, priceMinor = 100, parts, line.tracked, addOns = line.addOns.map { it.sold() })
        },
        number = 27,
        name = null,
    )

    private fun AddOn.sold() = Entry.SaleMade.AddOn(piece, Ref("i-$name", name), kind, quantity, priceMinor = 100, tracked = tracked)

    private fun wash(no: Int) = Run(MachineKind.Washer, no)

    private fun dry(no: Int) = Run(MachineKind.Dryer, no)
}
