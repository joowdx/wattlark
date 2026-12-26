package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.KindFilter
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Selling a package as one thing at one price (018 US2). */
class PackageSaleTest {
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
    fun f018_as2_1_the_packages_have_a_chip_after_wash_and_dry_only_when_there_are_some() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        assertEquals(listOf(KindFilter.All, KindFilter.Wash, KindFilter.Dry, KindFilter.Packages), sale.state.value.filters.take(4))

        sale.filter(KindFilter.Packages)
        assertEquals(listOf("Full", "Standard"), sale.state.value.items.map { it.name })

        shop.pricesAre(PackageShop.WITHOUT_PACKAGES)
        val without = sale.state.first { KindFilter.Packages !in it.filters }
        assertEquals("nothing is hidden behind a chip that is gone", KindFilter.All, without.filter)
    }

    @Test
    fun f018_as2_2_a_tapped_package_is_one_line_at_its_price_with_what_is_in_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()

        sale.tap("standard")

        val line = sale.state.value.lines.single()
        assertEquals("Standard" to 13_000L, line.item.name to line.totalMinor)
        assertEquals(listOf("Wash", "Dry"), line.contents)
        assertEquals(emptyList<PackageChange>(), line.changes)
    }

    @Test
    fun f018_as2_3_nothing_that_is_fixed_in_it_can_be_picked() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        val line = sale.state.value.lines.single()

        assertEquals(listOf(null, null, "Detergent", "Fabcon"), line.parts.map { it.choice })
        sale.pick(line, "Wash", "dry")
        sale.pick(line, "Detergent", "fold")

        assertEquals("only what the choice offers", listOf(line), sale.state.value.lines)
    }

    @Test
    fun f018_as2_4_an_item_beside_a_package_is_a_line_of_its_own() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()

        listOf("standard", "wash", "standard").forEach(sale::tap)

        assertEquals(listOf("Standard" to 2L, "Wash" to 1L), sale.state.value.lines.map { it.item.name to it.quantity })
        assertEquals(33_000, sale.state.value.totalMinor)
    }

    @Test
    fun f018_as2_6_the_only_wash_in_a_package_makes_an_order() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        shop.server.close()
        sale.tap("standard")

        assertTrue(sale.state.value.makesOrder)
        sale.nameChanged("Ana")
        sale.payLater()
        assertTrue(sale.state.value.payment.isLater)
        sale.confirm()
        sale.state.first { it.recorded != null }

        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        assertEquals(Triple(27L, "Ana", Paid.Later), Triple(kept.number, kept.name, kept.paid))
    }

    @Test
    fun f018_as2_6_without_a_number_left_no_package_with_a_wash_is_sold() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()
        shop.server.enqueue(apiResponse(200, PackageShop.CATALOGUE))
        val sale = SaleViewModel(shop.container)
        sale.state.first { it.catalogue != null }

        sale.tap("standard")

        assertEquals(Status.NoNumbers, sale.state.value.banner)
        assertTrue(sale.state.value.lines.isEmpty())
    }

    @Test
    fun f018_as2_7_a_package_without_a_wash_or_dry_makes_no_order() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(PackageShop.WITHOUT_MACHINES)

        sale.tap("standard")

        assertFalse(sale.state.value.makesOrder)
    }

    @Test
    fun f018_as2_10_a_change_is_shown_and_sent_only_after_confirm() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")

        shop.pricesAre(PackageShop.CHANGED)
        val state = sale.state.first { it.banner == Status.PricesChanged }

        assertEquals(CHANGES, state.lines.single().changes)
        assertEquals(19_000, state.totalMinor)
        assertSendsWhatChanged(sale)
    }

    @Test
    fun f018_as2_10_a_refused_package_shows_what_changed_also_when_it_is_paid_by_a_method() = runTest(timeout = 20.seconds) {
        shop.methods = """{"revision":2,"methods":[{"id":"card","version_id":"v2","name":"Card","asks_reference":false}]}"""
        val sale = shop.selling()
        sale.tap("full")
        sale.state.first { it.payment.hasChoice }
        sale.payBy("card")
        shop.answerRecords("""{"message":"Prices changed.","code":"price_changed"}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, PackageShop.CHANGED))

        sale.confirm()
        val state = sale.state.first { !it.busy && it.banner == Status.PricesChanged }

        assertNull(state.recorded)
        assertEquals("card" to CHANGES, state.payment.method?.id to state.lines.single().changes)
        shop.taken("/records")
        assertSendsWhatChanged(sale)
    }

    @Test
    fun f018_as2_10_a_change_that_is_taken_back_is_no_longer_said() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        shop.pricesAre(PackageShop.CHANGED)
        sale.state.first { it.banner == Status.PricesChanged }

        shop.pricesAre(PackageShop.CATALOGUE)
        val state = sale.state.first { it.totalMinor == 18_000L }

        assertEquals(emptyList<PackageChange>() to null, state.lines.single().changes to state.banner)
    }

    @Test
    fun f018_as2_10_the_next_sale_begins_without_the_changes_of_the_last() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("full")
        shop.pricesAre(PackageShop.CHANGED)
        val changed = sale.state.first { it.banner == Status.PricesChanged }

        sale.remove(changed.lines.single())
        assertNull(sale.state.value.banner)
        sale.tap("full")

        assertEquals(emptyList<PackageChange>() to null, sale.state.value.lines.single().changes to sale.state.value.banner)
    }

    @Test
    fun f018_as2_10_without_its_wash_a_package_is_no_longer_paid_later() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("standard")
        sale.payLater()

        shop.pricesAre(PackageShop.WITHOUT_MACHINES)
        val state = sale.state.first { it.banner == Status.PricesChanged }

        assertFalse(state.makesOrder)
        assertFalse(state.payment.isLater)
    }

    @Test
    fun f018_as6_1_a_package_with_a_pick_is_sold_without_the_server() = runTest(timeout = 20.seconds) {
        shop.container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        val sale = shop.selling()
        shop.server.close()
        sale.tap("full")
        sale.pick(sale.state.value.lines.single(), "Detergent", "surf")

        sale.confirm()
        assertTrue(sale.state.first { it.recorded != null }.recorded!!.kept)

        assertEquals(4L, sale.state.first { it.item("surf").onHand != 5L }.item("surf").onHand)
        val order = shop.container.queue.orders.first { it.queue.isNotEmpty() }.queue.single().order
        assertEquals(27L, order.number)
        assertEquals(listOf("Wash", "Dry", "Surf", "Downy").map { it to "Full" }, order.items.map { it.name to it.inPackage })
        val shift = ShiftViewModel(shop.container)
        val made = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown?.shift?.sales?.singleOrNull() }.first()
        shift.showSold(made)
        val sold = shift.state.mapNotNull { (it.sheet as? ShiftSheet.Sold)?.sold }.first()
        assertEquals(listOf("Wash", "Dry", "Surf", "Downy"), sold.lines!!.single().parts.map { it.itemName })
    }

    @Test
    fun f018_sc002_one_tap_adds_a_package_as_it_comes() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()

        sale.tap("full")

        assertEquals(listOf("Wash", "Dry", "Ariel", "Downy"), sale.state.value.lines.single().contents)
        assertTrue("nothing has to be picked", sale.state.value.canConfirm)
    }

    @Test
    fun f021_as3_4_a_package_asks_for_what_its_parts_asked_when_it_was_added() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(PackageShop.FOLDING_ASKS)
        sale.tap("standard")
        sale.photos.cameraDoesNotWork()

        shop.pricesAre(PackageShop.WITHOUT_MACHINES.replace("13000", "14000"))
        sale.state.first { it.banner == Status.PricesChanged }

        assertEquals(Asks.Required, sale.state.value.asksName)
        sale.nameChanged("Ana")
        shop.answerRecords(RECORDED)
        sale.confirm()
        sale.state.first { it.recorded != null }
        val sent = shop.taken("/records").record()["data"]!!.jsonObject["lines"]
        assertEquals(ApiJson.decodeFromString<JsonElement>(ASKED), sent)
    }

    private suspend fun assertSendsWhatChanged(sale: SaleViewModel) {
        shop.answerRecords(RECORDED)
        sale.confirm()
        val state = sale.state.first { it.recorded != null }

        val sent = shop.taken("/records").record()["data"]!!.jsonObject["lines"]
        assertEquals(ApiJson.decodeFromString<JsonElement>(SENT), sent)
        assertNull(state.banner)
    }

    private companion object {
        val CHANGES = listOf(
            PackageChange.Price(nowMinor = 19_000, wasMinor = 18_000),
            PackageChange.NowWith(1, "Folding"),
            PackageChange.NoLongerWith("Dry"),
            PackageChange.NowSoMany(2, "Wash"),
        )
        const val SENT = """[{"item_id":"full","quantity":1,"shown_minor":19000,"parts":[
            {"item_id":"wash","quantity":2,"asks_name":"optional"},{"item_id":"fold","quantity":1},{"item_id":"ariel","quantity":1},{"item_id":"downy","quantity":1}]}]"""
        const val ASKED = """[{"item_id":"standard","quantity":1,"shown_minor":14000,"parts":[
            {"item_id":"fold","quantity":1,"asks_photo":"required","asks_name":"required","tracked":true,"no_photo":"camera"},{"item_id":"ariel","quantity":1}]}]"""
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":19000,"state":"recorded","lines":[],"on_hand":{}}"""
    }
}
