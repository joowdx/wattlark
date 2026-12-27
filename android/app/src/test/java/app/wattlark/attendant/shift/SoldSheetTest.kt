package app.wattlark.attendant.shift

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SalePart
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.sale.AddOnShop
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.SoldPlace
import app.wattlark.attendant.sale.ones
import app.wattlark.attendant.ui.shift.HowPaid
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import app.wattlark.attendant.ui.shift.SoldSale
import app.wattlark.attendant.ui.shift.words
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What a tapped row of the Shift tab says was sold, all of it without the server (018 US4). */
class SoldSheetTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val container get() = shop.container

    @Before
    fun setUp() = runTest {
        shop = TestShop(folder.root)
        container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        shop.server.close()
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f018_as4_1_a_row_counts_the_packages_of_one_name_together() {
        val full = SaleLine("full", "Full", ItemKind.Package, 1, 18_000, 18_000)

        assertEquals("Full ×2, Surf ×2", WASHED.copy(lines = listOf(full, WASHED.lines.last(), full)).words)
    }

    @Test
    fun f018_as4_1_a_line_for_each_item_and_the_total() = runTest(timeout = 20.seconds) {
        val sold = soldOf(WASHED)

        assertEquals(listOf(Triple("Hot wash", 1L, 9_000L), Triple("Surf", 2L, 2_400L)), sold.lines?.map { Triple(it.itemName, it.quantity, it.lineTotalMinor) })
        assertEquals(sold.totalMinor, sold.lines?.sumOf { it.lineTotalMinor })
    }

    @Test
    fun f018_as4_2_a_package_says_what_was_in_it_as_it_was_picked() = runTest(timeout = 20.seconds) {
        val parts = listOf(SalePart("wash", "Wash", ItemKind.Washer, 1), SalePart("surf", "Surf", ItemKind.Product, 2, choice = "Detergent"))
        val full = SaleLine("full", "Full", ItemKind.Package, 1, unitPriceMinor = 18_000, lineTotalMinor = 18_000, parts)

        val sold = soldOf(WASHED.copy(lines = listOf(full), totalMinor = 18_000))

        assertEquals(listOf("Wash" to 1L, "Surf" to 2L), sold.lines!!.single().parts.map { it.itemName to it.quantity })
        assertEquals("only the package has an amount", sold.totalMinor, sold.lines.sumOf { it.lineTotalMinor })
    }

    @Test
    fun f018_as4_3_when_how_it_was_paid_the_order_and_who_sold_it() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(order("o28", 28, "Ana"))
        shop.hasReleased(order("o27", 27, "Ben"))

        val inQueue = soldOf(WASHED)
        assertEquals(5_000L, inQueue.soldMs)
        assertEquals(HowPaid.By(GCASH, "1234567"), inQueue.paid)
        assertEquals(OrderRef("o28", 28) to "Ana", inQueue.order to inQueue.bagName)
        assertNull("only the owner's sales say who sold them", inQueue.owner)
        assertEquals("Ben", soldOf(WASHED.copy(order = OrderRef("o27", 27))).bagName)
        assertNull("neither list has it", soldOf(WASHED.copy(order = OrderRef("o9", 9))).bagName)

        val owners = soldOf(WASHED.copy(method = null, reference = null, order = null, recordedBy = "Rosa", byOwner = true, timeCertain = false))
        assertEquals(HowPaid.By(null, null) to "Rosa", owners.paid to owners.owner)
        assertNull(owners.order)
        assertEquals(false, owners.timeCertain)
    }

    @Test
    fun f021_as4_6_the_name_is_said_of_a_sale_without_an_order_too() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(order("o28", 28, "Ana Cruz"))

        assertEquals("Ben", soldOf(WASHED.copy(order = null, name = "Ben")).bagName)
        assertEquals("as it is on the order now", "Ana Cruz", soldOf(WASHED.copy(name = "Ana")).bagName)
    }

    @Test
    fun f018_as4_3_each_state_of_the_sale_and_of_its_payment() = runTest(timeout = 20.seconds) {
        SaleState.entries.forEach { assertEquals(it, soldOf(WASHED.copy(state = it)).state) }
        val unpaid = WASHED.copy(payment = Payment.Later, method = null, reference = null, paid = PaidWhen.NotPaid)
        assertEquals(HowPaid.NotPaid, soldOf(unpaid).paid)
        assertEquals(HowPaid.Later, soldOf(unpaid.copy(paid = PaidWhen.Later)).paid)

        val taken = soldOf(unpaid.copy(paid = PaidWhen.Later, taken = PAYMENT.copy(undo = UndoState.Requested)))
        assertEquals(HowPaid.By(MAYA, "77"), taken.paid)
        assertEquals(UndoState.Requested, taken.undo)
    }

    @Test
    fun f018_as4_4_the_prices_are_those_of_the_sale() = runTest(timeout = 20.seconds) {
        container.cache.keep(Answer.Prices, ApiResult.Ok(Catalogue(listOf(CatalogueItem("hot", "Extra hot wash", ItemKind.Washer, 12_000)), emptyList()), through = 0))

        val line = soldOf(WASHED).lines!!.first()

        assertEquals("Hot wash" to 9_000L, line.itemName to line.unitPriceMinor)
    }

    @Test
    fun f018_as4_5_a_sale_that_waits_to_be_sent_says_the_same() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()
        val lines = listOf(Entry.SaleMade.Line(Ref("hot", "Hot wash"), ItemKind.Washer, 1, 9_000), Entry.SaleMade.Line(Ref("surf", "Surf"), ItemKind.Product, 2, 1_200))
        container.record(Entry.SaleMade(Which(id = "shift1"), Paid.Later, lines, number = 28, name = "Ana"))
        val shift = ShiftViewModel(container)
        val shown = shift.shown { it.shift.sales.isNotEmpty() }

        val sold = shift.sold { showSold(shown.shift.sales.single()) }

        assertTrue(sold.waiting)
        assertEquals(WASHED.lines to 11_400L, sold.lines to sold.totalMinor)
        assertEquals(HowPaid.NotPaid to "Ana", sold.paid to sold.bagName)
    }

    @Test
    fun f018_as4_6_an_order_that_is_not_paid_opens_its_sale() = runTest(timeout = 20.seconds) {
        val own = WASHED.copy(payment = Payment.Later, method = null, reference = null, paid = PaidWhen.NotPaid)
        val owners = own.copy(id = "sale2", order = OrderRef("o29", 29), recordedBy = "Rosa", byOwner = true)
        val unpaid = listOf(UnpaidOrder(OrderRef("o28", 28), 11_400), UnpaidOrder(OrderRef("o29", 29), 11_400, sale = owners))
        val shift = opened(SHIFT.copy(sales = listOf(own), notPaid = unpaid))
        shift.shown()

        val (inShift, withoutShift) = unpaid.map { shift.sold { showSold(it) } }

        assertEquals(own.lines to HowPaid.NotPaid, inShift.lines to inShift.paid)
        assertEquals(owners.lines to "Rosa", withoutShift.lines to withoutShift.owner)
    }

    @Test
    fun f018_as4_6_an_order_of_an_earlier_shift_says_how_this_one_was_paid() = runTest(timeout = 20.seconds) {
        val sale = WASHED.copy(payment = Payment.Later, method = null, reference = null, paid = PaidWhen.Later)
        val payment = PAYMENT.copy(undo = UndoState.Rejected, sale = sale)
        val shift = opened(SHIFT.copy(earlier = listOf(payment)))
        shift.shown()

        val sold = shift.sold { showSold(payment) }

        assertEquals(sale.lines to 5_000L, sold.lines to sold.soldMs)
        assertEquals(HowPaid.By(MAYA, "77") to UndoState.Rejected, sold.paid to sold.undo)
    }

    @Test
    fun f018_as4_6_a_payment_taken_offline_has_no_lines_yet() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(order("o28", 28, "Ana"))
        val shift = opened(SHIFT)
        container.record(Entry.OrderPaid(Which(id = "o28"), 28, Which(id = "shift1"), Paid.Cash, 11_400))
        val shown = shift.shown { it.shift.earlier.isNotEmpty() }

        val sold = shift.sold { showSold(shown.shift.earlier.single()) }

        assertNull(sold.lines)
        assertEquals("the queue knows when it was sold", 5_000L to 11_400L, sold.soldMs to sold.totalMinor)
        assertTrue(sold.waiting)
        assertEquals(OrderRef("o28", 28) to "Ana", sold.order to sold.bagName)
    }

    @Test
    fun f018_as4_6_the_owners_order_keeps_its_lines_when_it_is_paid_offline() = runTest(timeout = 20.seconds) {
        val owners = WASHED.copy(payment = Payment.Later, method = null, reference = null, paid = PaidWhen.NotPaid, byOwner = true)
        val shift = opened(SHIFT.copy(notPaid = listOf(UnpaidOrder(OrderRef("o28", 28), 11_400, sale = owners))))
        container.record(Entry.OrderPaid(Which(id = "o28"), 28, Which(id = "shift1"), Paid.Cash, 11_400))
        val shown = shift.shown { it.shift.earlier.isNotEmpty() }

        assertEquals(emptyList<UnpaidOrder>(), shown.shift.notPaid)
        assertEquals(owners.lines, shift.sold { showSold(shown.shift.earlier.single()) }.lines)
    }

    @Test
    fun f024_as5_3_each_add_on_is_under_its_single_item_or_package() = runTest(timeout = 20.seconds) {
        val sole = SaleAddOn(2, "sole", "Sole Unyellowing", ItemKind.Service, 1, 15_000)
        val laces = SaleAddOn(3, "laces", "New laces", ItemKind.Product, 2, 8_000)
        val photo = ItemPhoto("p1", "first", PhotoState.Here, piece = 1)
        val deep = SaleLine("deep", "Deep Cleaning", ItemKind.Service, 4, 29_900, 119_600, photos = listOf(photo), addOns = listOf(sole, laces))
        val care = SaleLine(
            "care", "Shoe care", ItemKind.Package, 1, 40_000, 40_000,
            parts = listOf(SalePart("shine", "Shine", ItemKind.Service, 2)), addOns = listOf(sole.copy(piece = 1)),
        )

        val (line, packages) = soldOf(WASHED.copy(lines = listOf(deep, care))).lines!!

        assertEquals(
            "none for the fourth",
            listOf("Deep Cleaning 1" to emptyList(), "Deep Cleaning 2" to listOf(sole), "Deep Cleaning 3" to listOf(laces)),
            line.ones.map { it.label to it.addOns },
        )
        assertEquals(listOf("Shoe care" to listOf(sole.copy(piece = 1))), packages.ones.map { it.label to it.addOns })
        assertEquals("not of its items", emptyList<SoldOne>(), packages.parts.single().ones(packages.quantity))
    }

    @Test
    fun f024_as5_4_an_add_on_keeps_the_name_and_price_of_its_sale() = runTest(timeout = 20.seconds) {
        container.cache.keep(Answer.Prices, ApiResult.Ok(ApiJson.decodeFromString<Catalogue>(AddOnShop.CHANGED), through = 0))
        val was = SaleAddOn(1, "sole", "Sole Whitening", ItemKind.Service, 2, 12_000)
        val deep = SaleLine("deep", "Deep Cleaning", ItemKind.Service, 1, 29_900, 29_900, addOns = listOf(was))

        val sold = soldOf(WASHED.copy(lines = listOf(deep), totalMinor = 53_900)).lines!!.single().ones.single().addOns.single()

        assertEquals(Triple("Sole Whitening", 12_000L, 24_000L), Triple(sold.itemName, sold.unitPriceMinor, sold.totalMinor))
    }

    @Test
    fun f021_as5_1_each_single_item_has_its_own_photos_with_its_number() = runTest(timeout = 20.seconds) {
        val photos = listOf(ItemPhoto("p1", "first", PhotoState.Here, piece = 1), ItemPhoto("p2", "third", PhotoState.Here, piece = 3))
        val helmets = SaleLine("helmet", "Helmet cleaning", ItemKind.Service, 3, 100, 300, tracked = true, photos = photos, noPhoto = NoPhoto.Skipped)
        val inPackage = SalePart("shoes", "Shoe cleaning", ItemKind.Service, 1, photos = listOf(ItemPhoto("p3", "second", PhotoState.Here, piece = 2)))
        val care = SaleLine("care", "Full care", ItemKind.Package, 2, 100, 200, parts = listOf(inPackage))

        val (line, packages) = soldOf(WASHED.copy(lines = listOf(helmets, care))).lines!!

        assertEquals(listOf("Helmet cleaning 1", "Helmet cleaning 2", "Helmet cleaning 3"), line.ones.map { it.label })
        assertEquals(listOf(listOf("first"), emptyList(), listOf("third")), line.ones.map { one -> one.photos.map { it.sha256 } })
        assertEquals(listOf(null, NoPhoto.Skipped, null), line.ones.map { it.noPhoto })
        assertEquals("only those with something to see", listOf("Shoe cleaning 2"), packages.parts.single().ones(packages.quantity).map { it.label })
        assertTrue("nothing changes here", line.ones.all { it.place == null })
    }

    @Test
    fun f021_as5_1_the_photos_are_those_that_stand_after_a_change() = runTest(timeout = 20.seconds) {
        val cleaning = SalePart("shoes", "Shoe cleaning", ItemKind.Service, 1, photos = listOf(ItemPhoto("p1", "old", PhotoState.Here)))
        val shift = opened(SHIFT.copy(sales = listOf(WASHED.copy(lines = listOf(SaleLine("care", "Full care", ItemKind.Package, 1, 100, 100, parts = listOf(cleaning)))))))
        container.record(Entry.PhotoChanged(Which(id = "o28"), SoldPlace(1, part = 1), "old", Entry.PhotoChanged.AddedPhoto("new", 0)))

        val now = shift.shown { shown -> shown.shift.sales.single().lines.single().parts.single().photos.single().sha256 == "new" }

        assertEquals(PhotoState.Waiting, now.shift.sales.single().lines.single().parts.single().photos.single().state)
    }

    private suspend fun soldOf(sale: Sale): SoldSale {
        val shift = opened(SHIFT.copy(sales = listOf(sale)))
        shift.shown()
        return shift.sold { showSold(sale) }
    }

    private suspend fun opened(shift: Shift): ShiftViewModel {
        container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        return ShiftViewModel(container)
    }

    private suspend fun ShiftViewModel.shown(isThere: (ShownShift) -> Boolean = { true }) =
        state.mapNotNull { (it.view as? ShiftView.Open)?.shown }.first(isThere)

    @Test
    fun f018_as4_8_the_rows_know_the_customers_name_without_a_connection() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(order("o28", 28, "Mira"))
        shop.hasReleased(order("o27", 27, "Ben"))

        val names = ShiftViewModel(container).state.map { it.names }.first { it.isNotEmpty() }

        assertEquals(mapOf("o28" to "Mira", "o27" to "Ben"), names)
    }

    private suspend fun ShiftViewModel.sold(tap: ShiftViewModel.() -> Unit): SoldSale {
        dismissSheet()
        tap()
        return state.mapNotNull { (it.sheet as? ShiftSheet.Sold)?.sold }.first()
    }

    private fun order(id: String, number: Long, name: String): Order =
        ApiJson.decodeFromString("""{"id":"$id","number":$number,"name":"$name","sold_ms":5000,"items":[],"machines":[]}""")

    private companion object {
        val GCASH = Ref("gcash", "GCash")
        val MAYA = Ref("maya", "Maya")
        val SHIFT = Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)
        val WASHED = Sale(
            "sale1", 5_000, Payment.Method, GCASH, "1234567", totalMinor = 11_400, state = SaleState.Recorded, recordedBy = "Ana", order = OrderRef("o28", 28),
            lines = listOf(
                SaleLine("hot", "Hot wash", ItemKind.Washer, 1, 9_000, 9_000),
                SaleLine("surf", "Surf", ItemKind.Product, 2, 1_200, 2_400),
            ),
        )
        val PAYMENT = LaterPayment("p1", "k1", OrderRef("o28", 28), tsMs = 9_000, amountMinor = 11_400, method = MAYA, reference = "77")
    }
}
