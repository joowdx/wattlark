package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemUse
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.LeftOut
import app.wattlark.attendant.api.MethodTotal
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.device.ServerAddress
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ShownFiguresTest {
    private val store = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
    private val cache = ShopCache(store, clock)
    private val figures = ShownFigures(cache, store, clock)
    private val ana = Ref("u1", "Ana")
    private lateinit var enrolment: TabletEnrolment

    private val sent = Sale("sale1", 1_000_000, Payment.Cash, totalMinor = 10_000, state = SaleState.Recorded, lines = emptyList())
    private val shift = Shift("shift1", openedMs = 900_000, openedBy = ana, floatMinor = 50_000, sales = listOf(sent))

    @Before
    fun setUp() = runTest {
        enrolment = store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        clock.heard(1_100_000)
    }

    @Test
    fun f013_as1_4_waiting_sales_are_in_the_shift_in_order_with_the_totals() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        val cash = made(sale(6_000))
        tablet.elapsed += 60_000
        val maya = made(sale(4_000, by(MAYA)))

        val shown = figures.openShift("u1").first()!!

        assertEquals("newest first, as the server lists them", listOf(maya, cash, "sale1"), shown.shift.sales.map { it.id })
        assertEquals(setOf(cash, maya), shown.waiting)
        assertEquals(1_160_000, shown.shift.sales.first().tsMs)
        assertEquals(16_000L to listOf(MethodTotal("maya", "Maya", 4_000)), shown.cashMinor to shown.methods)
        assertEquals(66_000, shown.expectedMinor)
    }

    @Test
    fun f015_each_method_used_has_its_total_under_the_name_of_its_newest_sale() = runTest {
        val renamed = sent.copy(id = "sale2", payment = Payment.Method, method = Ref("maya", "Maya Business"))
        val voided = sent.copy(id = "sale3", payment = Payment.Method, method = Ref("card", "Card"), state = SaleState.Voided)
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(sales = listOf(renamed, voided, sent)), through = 0))
        made(sale(4_000, by(MAYA)))
        made(sale(2_500, by(Ref("bpi", "bpi"))))

        val shown = figures.openShift("u1").first()!!

        assertEquals(listOf(MethodTotal("bpi", "bpi", 2_500), MethodTotal("maya", "Maya", 14_000)), shown.methods)
        assertEquals("only cash is in the drawer", 60_000, shown.expectedMinor)
    }

    @Test
    fun f013_a_sale_the_server_already_has_is_not_counted_twice() = runTest {
        val first = made(sale(6_000))
        val second = made(sale(4_000))
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(sales = listOf(sent.copy(id = "sale2", key = first), sent)), through = 1))

        val shown = figures.openShift("u1").first()!!

        assertEquals(listOf(second, "sale2", "sale1"), shown.shift.sales.map { it.id })
        assertEquals(setOf(second), shown.waiting)
    }

    @Test
    fun f013_a_shift_can_open_and_close_on_the_tablet_alone() = runTest {
        assertNull(figures.openShift("u1").first())

        val opening = made(Entry.ShiftOpened(floatMinor = 20_000))
        made(sale(6_000, shift = Which(key = opening)))

        val shown = figures.openShift("u1").first()!!
        assertEquals(Which(key = opening), shown.which)
        assertEquals(26_000, shown.expectedMinor)
        assertNull("another attendant has none", figures.openShift("u2").first())

        made(Entry.ShiftClosed(shown.which, countedMinor = 26_000))
        assertNull(figures.openShift("u1").first())
    }

    @Test
    fun f013_a_void_request_shows_at_once() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        val waiting = made(sale(6_000))
        made(Entry.VoidAsked(Which(id = "sale1"), "Wrong item"))
        made(Entry.VoidAsked(Which(key = waiting), "Wrong item"))

        val shown = figures.openShift("u1").first()!!

        assertTrue(shown.shift.sales.all { it.state == SaleState.VoidPending })
        assertEquals(setOf(waiting), shown.waiting)
        assertEquals("the owner has not decided", 66_000, shown.expectedMinor)
        assertEquals(2, shown.pendingVoids.size)
    }

    @Test
    fun f013_as1_6_two_of_ten_sold_offline_leave_eight_by_the_tablets_own_count() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(prices(onHand = 10), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 10), through = 0))
        assertFalse(figures.units.first()!!.own)

        made(sale(4_000, quantity = 2))

        assertEquals(8L, figures.prices.first()!!.value.items.single().onHand)
        assertEquals(8L, figures.units.first()!!.value.items.single().onHand)
        assertTrue(figures.prices.first()!!.own && figures.units.first()!!.own)
    }

    @Test
    fun f010_as2_4_a_product_becomes_low_by_the_tablets_own_count() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(prices(onHand = 7, lowStock = 5), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 7, lowStock = 5), through = 0))

        made(sale(4_000, quantity = 2))
        assertEquals(true to true, lowNow())

        made(Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", quantity = 1))))
        assertEquals("no longer at its level", false to false, lowNow())
    }

    @Test
    fun f010_as2_4_without_a_level_it_is_as_the_server_said() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(prices(onHand = 7), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 7), through = 0))

        made(sale(4_000, quantity = 2))

        assertEquals(false to false, lowNow())
    }

    @Test
    fun f018_as6_1_what_is_in_packages_sold_offline_leaves_the_stock() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(prices(onHand = 10), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 10), through = 0))
        val parts = listOf(
            Entry.SaleMade.Part(Ref("wash", "Wash"), ItemKind.Washer, 1),
            Entry.SaleMade.Part(Ref("soap", "Detergent"), ItemKind.Product, 2, choice = "Detergent"),
        )
        val packages = Entry.SaleMade.Line(Ref("full", "Full"), ItemKind.Package, quantity = 3, 18_000, parts)
        val beside = Entry.SaleMade.Line(Ref("soap", "Detergent"), ItemKind.Product, quantity = 1, 2_000)

        made(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(packages, beside), number = 27))

        assertEquals(3L, figures.prices.first()!!.value.items.single().onHand)
        assertEquals(3L, figures.units.first()!!.value.items.single().onHand)
        assertTrue(figures.prices.first()!!.own && figures.units.first()!!.own)
    }

    @Test
    fun f027_as7_1_what_sales_made_offline_use_leaves_the_stock_too() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(pricesWithUses(onHand = 10), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 10), through = 0))
        val parts = listOf(
            Entry.SaleMade.Part(Ref("wash", "Wash"), ItemKind.Washer, 2),
            Entry.SaleMade.Part(Ref("rinse", "Rinse"), ItemKind.Service, 1),
        )
        val packages = Entry.SaleMade.Line(Ref("full", "Full"), ItemKind.Package, quantity = 2, 18_000, parts)
        val wash = Entry.SaleMade.Line(Ref("wash", "Wash"), ItemKind.Washer, quantity = 1, 7_000)

        made(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(packages, wash), number = 27))

        assertEquals("the washes in the packages leave it out", 10L - 2 * 3 - 1, soapNow().first)
        assertEquals(soapNow().first, soapNow().second)
        assertTrue("this tablet's own count", figures.prices.first()!!.own && figures.units.first()!!.own)
    }

    @Test
    fun f027_as7_1_what_add_ons_use_leaves_the_stock_also_when_added_to_an_order() = runTest {
        cache.keep(Answer.Prices, ApiResult.Ok(pricesWithUses(onHand = 5), through = 0))
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 5), through = 0))
        val rinse = Entry.SaleMade.AddOn(piece = 1, Ref("rinse", "Rinse"), ItemKind.Service, quantity = 1, priceMinor = 1_000)

        made(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(Entry.SaleMade.Line(Ref("fold", "Folding"), ItemKind.Service, 1, 3_000, addOns = listOf(rinse)))))
        assertEquals(2L to 2L, soapNow())
        made(Entry.AddedToOrder(Which(id = "shift1"), Paid.Cash, Which(id = "o1"), 27, listOf(Entry.AddedToOrder.ToLine(1, "Folding", rinse))))

        assertEquals("below zero is shown as it is", -1L to -1L, soapNow())
        assertTrue(figures.units.first()!!.value.items.single().belowZero)
    }

    @Test
    fun f013_stock_entries_change_the_units_in_the_order_made() = runTest {
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 10), through = 0))
        made(Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", quantity = 5))))
        made(Entry.StockMoved(StockEntryType.Count, listOf(StockEntryLine("soap", counted = 1))))
        made(Entry.StockMoved(StockEntryType.WriteOff, listOf(StockEntryLine("soap", quantity = 3, reason = "damaged"))))

        val soap = figures.units.first()!!.value.items.single()

        assertEquals(-2L to true, soap.onHand to soap.belowZero)
    }

    @Test
    fun f013_a_count_made_here_is_the_last_count_at_once() = runTest {
        cache.keep(Answer.Units, ApiResult.Ok(units(onHand = 10), through = 0))
        made(Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", quantity = 5))))
        assertNull(figures.units.first()!!.value.items.single().lastCountMs)

        made(Entry.StockMoved(StockEntryType.Count, listOf(StockEntryLine("soap", counted = 1))))

        assertEquals(clock.now().ms, figures.units.first()!!.value.items.single().lastCountMs)
    }

    @Test
    fun f013_a_time_after_a_restart_is_not_certain_until_the_server_is_met() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        tablet.restart()
        made(sale(6_000))

        assertFalse(figures.openShift("u1").first()!!.shift.sales.first().timeCertain)
        clock.heard(1_500_000)
        assertTrue(figures.openShift("u1").first()!!.shift.sales.first().timeCertain)
    }

    @Test
    fun f014_as8_1_a_sale_to_be_paid_later_is_not_in_the_cash_and_is_on_the_list() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        val later = made(sale(14_000, Paid.Later).copy(number = 27))

        val shown = figures.openShift("u1").first()!!

        assertEquals(60_000, shown.expectedMinor)
        assertEquals(listOf(UnpaidOrder(OrderRef(later, 27), 14_000)), shown.shift.notPaid)
        assertEquals(PaidWhen.NotPaid, shown.shift.sales.first().paid)
    }

    @Test
    fun f014_as8_7_the_money_counts_in_the_shift_that_took_it() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        val later = made(sale(14_000, Paid.Later).copy(number = 27))
        val own = made(paid(Which(key = later), 27, 14_000))
        val earlier = made(paid(Which(id = "o9"), 9, 5_000, by(MAYA)))

        val shown = figures.openShift("u1").first()!!

        assertEquals(74_000L to listOf(MethodTotal("maya", "Maya", 5_000)), shown.expectedMinor to shown.methods)
        assertEquals(emptyList<UnpaidOrder>(), shown.shift.notPaid)
        assertEquals(own, shown.shift.sales.first().taken?.id)
        assertEquals(listOf(earlier), shown.shift.earlier.map { it.id })
        assertEquals(setOf(later, own, earlier), shown.waiting)
    }

    @Test
    fun f014_as8_13_a_payment_finds_its_sale_that_the_server_got_in_between() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        val later = made(sale(14_000, Paid.Later).copy(number = 27))
        made(paid(Which(key = later), 27, 14_000))
        val order = OrderRef("o1", 27)
        val stored = sent.copy(id = "sale2", key = later, payment = Payment.Later, totalMinor = 14_000, order = order, paid = PaidWhen.NotPaid)
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(sales = listOf(stored, sent), notPaid = listOf(UnpaidOrder(order, 14_000))), through = 1))

        val shown = figures.openShift("u1").first()!!

        assertEquals(74_000, shown.expectedMinor)
        assertEquals(emptyList<UnpaidOrder>() to emptyList<LaterPayment>(), shown.shift.notPaid to shown.shift.earlier)
    }

    @Test
    fun f014_as8_11_a_payment_counts_until_the_owner_agrees_to_take_it_back() = runTest {
        val taken = LaterPayment("p1", "k1", OrderRef("o9", 9), tsMs = 1_000_000, amountMinor = 5_000)
        val undone = taken.copy(id = "p2", key = "k2", undo = UndoState.Undone)
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(earlier = listOf(taken, undone)), through = 0))
        made(Entry.UndoAsked(Which(id = "p1"), "Wrong order"))

        val shown = figures.openShift("u1").first()!!

        assertEquals(65_000, shown.expectedMinor)
        assertEquals(listOf(UndoState.Requested, UndoState.Undone), shown.shift.earlier.map { it.undo })
    }

    @Test
    fun f014_as8_12_the_first_made_of_two_payments_pays_the_order() = runTest {
        val order = OrderRef("o1", 27)
        val first = LaterPayment("p1", "k1", order, tsMs = 1_000_000, amountMinor = 14_000)
        val sale = sent.copy(payment = Payment.Later, totalMinor = 14_000, order = order, paid = PaidWhen.Later, taken = first)
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(sales = listOf(sale)), through = 0))
        made(paid(Which(id = "o1"), 27, 14_000))

        val shown = figures.openShift("u1").first()!!

        assertEquals(64_000, shown.expectedMinor)
        assertEquals(first, shown.shift.sales.single().taken)
    }

    @Test
    fun f017_as3_3_the_shift_from_before_a_rebuild_is_gone_and_another_can_open() = runTest {
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 21))
        cache.keep(Answer.ShiftInShop, ApiResult.Ok(Holder(ana), through = 21))

        cache.drop(Answer.OpenShift("u1"), seen = cache.last(Answer.OpenShift("u1")))
        cache.keep(Answer.ShiftInShop, ApiResult.Ok(Holder(null), through = 21))

        assertNull(figures.openShift("u1").first())
        assertNull("nobody is in the way", figures.shiftHolder())
        val opening = made(Entry.ShiftOpened(floatMinor = 20_000))
        assertEquals(Which(key = opening), figures.openShift("u1").first()?.which)
    }

    private fun paid(order: Which, number: Long, minor: Long, paid: Paid = Paid.Cash) = Entry.OrderPaid(order, number, Which(id = "shift1"), paid, minor)

    private fun sale(minor: Long, paid: Paid = Paid.Cash, quantity: Long = 1, shift: Which = Which(id = "shift1")) =
        Entry.SaleMade(shift, paid, listOf(Entry.SaleMade.Line(Ref("soap", "Detergent"), ItemKind.Product, quantity, minor / quantity)))

    private fun by(method: Ref) = Paid.By(method, versionId = "${method.id}-1", PaymentReference("REF123", ReferenceSource.Typed))

    private suspend fun made(entry: Entry): String =
        store.add(enrolment, entry.madeBy(Seller("sign-in-1", ana), tablet), RecordState.Waiting).made.key

    private suspend fun soapNow() =
        figures.prices.first()!!.value.items.first { it.id == "soap" }.onHand to figures.units.first()!!.value.items.single().onHand

    private fun pricesWithUses(onHand: Long) = Catalogue(
        listOf(
            CatalogueItem("wash", "Wash", ItemKind.Washer, 7_000, uses = listOf(ItemUse("soap", 1))),
            CatalogueItem("rinse", "Rinse", ItemKind.Service, 1_000, uses = listOf(ItemUse("soap", 3))),
            CatalogueItem("fold", "Folding", ItemKind.Service, 3_000),
            CatalogueItem("full", "Full", ItemKind.Package, 18_000, leftOut = listOf(LeftOut("wash", "soap"))),
        ) + prices(onHand).items,
        emptyList(),
    )

    private suspend fun lowNow() = figures.prices.first()!!.value.items.single().low to figures.units.first()!!.value.items.single().low

    private fun prices(onHand: Long, lowStock: Long? = null) =
        Catalogue(listOf(CatalogueItem("soap", "Detergent", ItemKind.Product, 2_000, "sachet", onHand, low = false, lowStock = lowStock)), emptyList())

    private fun units(onHand: Long, lowStock: Long? = null) =
        Stock(listOf(StockItem("soap", "Detergent", "sachet", onHand, low = false, belowZero = false, lowStock = lowStock)))

    private companion object {
        val MAYA = Ref("maya", "Maya")
    }
}
