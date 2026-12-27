package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.sale.SaleViewModel
import java.io.File
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What is kept and sent of a sale with add-ons (024 contracts/attendant-api.md). */
class SaleWithAddOnsTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f024_as2_9_the_record_names_each_add_on_with_its_single_item_and_price() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(2) { sale.tap("deep") }
        sale.openAddOns(piece = 1)
        repeat(2) { sale.addOns.tap("laces") }
        sale.addOns.more("laces")
        sale.openAddOns(piece = 2)
        sale.addOns.tap("sole")
        sale.addOns.tap("rush")
        sale.addOns.close()
        sale.nameChanged("Ana")

        assertSends(
            sale,
            """[{"item_id":"deep","quantity":2,"shown_minor":29900,"add_ons":[
                {"piece":1,"item_id":"laces","quantity":2,"shown_minor":8000},
                {"piece":2,"item_id":"sole","quantity":1,"shown_minor":15000},
                {"piece":2,"item_id":"rush","quantity":1,"shown_minor":5000,"tracked":true,"asks_name":"required"}]}]""",
        )
    }

    @Test
    fun f024_as2_10_the_photo_is_on_the_line_and_the_reason_on_the_add_on_that_asks() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(2) { sale.tap("deep") }
        listOf(1, 2).forEach { piece ->
            sale.openAddOns(piece)
            sale.addOns.tap("water")
        }
        sale.addOns.close()
        sale.photograph(piece = 1)
        val photo = sale.state.value.servicePhotos.single().sha256
        sale.photos.open(PhotoPlace(sale.state.value.lines.single().id, piece = 2))
        sale.photos.cameraDoesNotWork()

        assertSends(
            sale,
            """[{"item_id":"deep","quantity":2,"shown_minor":29900,"photos":[{"piece":1,"sha256":"$photo","before_ms":0}],"add_ons":[
                {"piece":1,"item_id":"water","quantity":1,"shown_minor":9900,"asks_photo":"required"},
                {"piece":2,"item_id":"water","quantity":1,"shown_minor":9900,"asks_photo":"required","no_photo":"camera"}]}]""",
        )
    }

    @Test
    fun f024_as2_10_the_reason_is_on_the_line_when_that_needs_the_photo_itself() {
        val shoes = item("shoes", Asks.Required).with(item("water", Asks.Required))

        val sold = shoes.photographing(PhotoPlace(0)) { withoutCamera() }.sold(nowMs = 0)

        assertEquals(NoPhoto.Camera, sold.noPhoto)
        assertNull(sold.addOns.single().noPhoto)
    }

    @Test
    fun f024_as2_10_an_item_that_only_offers_a_photo_leaves_the_reason_to_the_add_on() {
        val shoes = item("shoes", Asks.Optional).with(item("water", Asks.Required))

        val sold = shoes.photographing(PhotoPlace(0)) { withoutCamera() }.sold(nowMs = 0)

        assertNull(sold.noPhoto)
        assertEquals(NoPhoto.Camera, sold.addOns.single().noPhoto)
    }

    @Test
    fun f024_as2_10_a_full_tablet_says_space_where_the_photo_was_asked() = runTest(timeout = 20.seconds) {
        val taken = ServicePhoto("shoe".toByteArray(), takenMs = 0)
        val photo = SoldPhoto(piece = 1, taken.sha256, beforeMs = 0)
        fun line(asks: Asks) = Entry.SaleMade.Line(
            Ref("deep", "Deep Cleaning"), ItemKind.Service, 2, 29_900, asksPhoto = asks, photos = listOf(photo),
            addOns = listOf(1, 2).map { Entry.SaleMade.AddOn(it, Ref("water", "Water Repellent"), ItemKind.Service, 1, 9_900, asksPhoto = Asks.Required) },
        )

        shop.server.close()
        File(folder.root, "service-photos").writeText("in the way")

        shop.container.record(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(line(Asks.No), line(Asks.Required))), null, listOf(taken))

        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        val (offers, needs) = kept.lines
        assertNull(offers.noPhoto)
        assertEquals("only the one that lost its photo", listOf(NoPhoto.Space, null), offers.addOns.map { it.noPhoto })
        assertEquals(NoPhoto.Space, needs.noPhoto)
        assertTrue(needs.addOns.all { it.noPhoto == null })
        assertTrue(kept.lines.all { it.photos.isEmpty() })
    }

    @Test
    fun f024_as2_9_what_is_kept_has_the_names_and_the_whole_total() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        shop.server.close()
        sale.tap("care")
        sale.openAddOns(piece = null)
        sale.addOns.tap("sole")
        sale.addOns.close()
        sale.photos.open(PhotoPlace(sale.state.value.lines.single().id, part = 1))
        sale.photos.cameraDoesNotWork()
        sale.nameChanged("Ana")

        sale.confirm()
        sale.state.first { it.recorded != null }

        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        assertEquals(55_000, kept.totalMinor)
        assertEquals(listOf(Entry.SaleMade.AddOn(1, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, 15_000)), kept.lines.single().addOns)
    }

    /** What an app of 021 kept has no add-ons, and is still a sale. */
    @Test
    fun f024_record_of_a_sale_made_before_the_update_is_still_read() {
        val kept = """{"type":"sale_made","shift":{"id":"shift1"},"paid":{"type":"cash"},"number":27,
            "lines":[{"item":{"id":"wash","name":"Wash"},"kind":"washer","quantity":2,"priceMinor":7000}]}"""

        val entry = ApiJson.decodeFromString(Entry.serializer(), kept) as Entry.SaleMade

        assertEquals(emptyList<Entry.SaleMade.AddOn>(), entry.lines.single().addOns)
        assertEquals(14_000, entry.totalMinor)
    }

    @Test
    fun f024_answers_of_a_server_with_and_without_add_ons_are_read() {
        val line = """"item_id":"deep","item_name":"Deep Cleaning","item_kind":"service","quantity":1,"unit_price_minor":29900,"line_total_minor":29900"""
        val sole = """"piece":1,"item_id":"sole","item_name":"Sole Unyellowing","item_kind":"service","quantity":1"""
        fun sale(line: String) = ApiJson.decodeFromString<Sale>(
            """{"id":"s1","ts_ms":1,"payment":"cash","total_minor":44900,"state":"recorded","lines":[{$line}]}""",
        ).lines.single().addOns
        fun order(more: String) = ApiJson.decodeFromString<Order>(
            """{"id":"o1","number":33,"sold_ms":1,"items":[{"kind":"service","name":"Deep Cleaning","quantity":1$more}]}""",
        ).items.single().addOns

        assertEquals(emptyList<SaleAddOn>(), sale(line))
        assertEquals(
            listOf(SaleAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1, 15_000)),
            sale("""$line,"add_ons":[{$sole,"unit_price_minor":15000}]"""),
        )
        assertEquals(emptyList<SoldAddOn>(), order(""))
        assertEquals(
            listOf(SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1), SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1, "s2")),
            order(""","add_ons":[{$sole},{$sole,"sale_id":"s2"}]"""),
        )
    }

    private fun item(id: String, asks: Asks) = CatalogueItem(id, id, ItemKind.Service, 1_000, asksPhoto = asks)

    private fun CatalogueItem.with(addOn: CatalogueItem) = DraftLine(this, 1, addOns = LineAddOns(listOf(addOn))).taking(addOn.id, EachHas(listOf(1)))

    private suspend fun assertSends(sale: SaleViewModel, lines: String) {
        shop.answerRecords("""{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":1,"state":"recorded","lines":[],"on_hand":{}}""")
        sale.confirm()
        sale.state.first { it.recorded != null }
        assertEquals(ApiJson.decodeFromString<JsonElement>(lines), shop.taken("/records").record()["data"]!!.jsonObject["lines"])
    }
}
