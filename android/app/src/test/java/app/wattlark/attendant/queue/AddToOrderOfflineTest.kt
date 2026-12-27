package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderSale
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.AddedToOrder.ToLine
import app.wattlark.attendant.records.Entry.SaleMade.AddOn
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.records.Which
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private const val DEEP = 29_900L
private const val SOLE = 15_000L
private const val LACES = 8_000L
private const val FLOAT = 50_000L

/** Adding to an order while the server is away (024 US8). */
class AddToOrderOfflineTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    private val sole = AddOn(piece = 2, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, SOLE, asksPhoto = Asks.Required)
    private val laces = AddOn(piece = 1, Ref("laces", "New laces"), ItemKind.Product, 2, LACES)
    private val rush = AddOn(piece = 1, Ref("rush", "Rush Service"), ItemKind.Service, 1, 5_000, tracked = true)

    private val ready = Order(
        id = "o33", saleId = "s33", number = 33, soldMs = 1_000, machines = emptyList(),
        items = listOf(SoldItem(ItemKind.Service, "Deep Cleaning", 2, itemId = "deep", tracked = true, line = 1)),
        entries = listOf(OrderEntry("e1", "k1", QueueStep.Started, tsMs = 2_000), OrderEntry("e2", "k2", QueueStep.Finished, tsMs = 3_000)),
    )

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        // After every step of the order.
        shop.tablet.elapsed = 5_000
        shop.hasOpenShift()
        shop.hasReleased()
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f024_as8_7_a_ready_service_is_in_progress_again() = offline(ready) {
        add(ready.which(), sole)

        val order = order()

        assertEquals(Stage.InProgress, order.now.queues.single().stage)
        assertEquals("nothing was taken back", listOf("e1", "e2"), order.order.entries.map { it.id })
        assertEquals("e2", order.now.queues.single().things.first().undoesNext?.id)
    }

    @Test
    fun f024_as8_7_an_add_on_that_is_not_followed_with_an_item_that_is_not_leaves_it_ready() = offline(
        ready.copy(items = ready.items + SoldItem(ItemKind.Service, "Spray", 1, itemId = "spray", line = 2)),
    ) {
        shop.container.record(Entry.AddedToOrder(SHIFT, Paid.Cash, ready.which(), 33, listOf(ToLine(2, "Spray", sole.copy(piece = 1)))))

        assertEquals(Stage.Ready, order().now.queues.single().stage)
    }

    @Test
    fun f024_as8_7_a_followed_add_on_starts_the_services_of_an_order_without_any() = offline(
        ready.copy(items = ready.items.map { it.copy(tracked = false) }, entries = emptyList()),
    ) {
        assertTrue(order().now.queues.isEmpty())

        add(ready.which(), rush)

        assertEquals(Stage.ToDo, order().now.queues.single().stage)
    }

    @Test
    fun f024_as8_5_it_is_under_its_single_item_and_asks_for_no_photo() = offline(ready) {
        add(ready.which(), sole, laces)

        val order = order()

        assertEquals(listOf(1 to "New laces", 2 to "Sole Unyellowing"), order.order.items.single().addOns.map { it.piece to it.itemName })
        assertEquals(listOf(Asks.No, Asks.No), order.order.items.single().addOns.map { it.asksPhoto })
        assertEquals("still one order", 33L, order.order.number)
    }

    @Test
    fun f024_as8_4_it_is_a_sale_of_its_own_in_the_shift() = offline(ready) {
        add(ready.which(), sole, laces)

        val shown = shift()

        val sale = shown.shift.sales.single()
        assertEquals(33L, sale.addsTo?.number)
        assertEquals("o33", sale.ofOrder?.id)
        assertEquals(listOf("Deep Cleaning", "Deep Cleaning"), sale.addOns.map { it.with })
        assertEquals(SOLE + 2 * LACES, sale.totalMinor)
        assertEquals(FLOAT + SOLE + 2 * LACES, shown.expectedMinor)
    }

    @Test
    fun f024_as8_6_one_payment_pays_all_that_the_order_owes() = offline(ready.copy(owedMinor = 2 * DEEP)) {
        add(ready.which(), sole, paid = Paid.Later)
        val owing = order().order
        assertEquals(2 * DEEP + SOLE, owing.owedMinor)
        assertEquals("only what this shift sold", listOf(SOLE), shift().shift.notPaid.map { it.totalMinor })
        val extra = shift().shift.sales.single().id
        assertEquals(listOf(Which(id = "s33"), Which(key = extra)), owing.salesToPay)

        shop.container.record(Entry.OrderPaid(ready.which(), 33, SHIFT, Paid.Cash, owing.owedMinor!!, owing.salesToPay))

        assertNull(order().order.owedMinor)
        val shown = shift()
        assertEquals("no money twice", FLOAT + 2 * DEEP + SOLE, shown.expectedMinor)
        assertEquals(PaidWhen.Later to SOLE, shown.shift.sales.single().let { it.paid to it.taken?.amountMinor })
        assertEquals(listOf(2 * DEEP), shown.shift.earlier.map { it.amountMinor })
        assertEquals(0, shown.shift.notPaid.size)
    }

    @Test
    fun f024_as8_6_what_was_paid_before_is_not_owed_again() = offline(ready) {
        add(ready.which(), sole, paid = Paid.Later)

        val order = order().order

        assertEquals(SOLE, order.owedMinor)
        assertEquals(1, order.salesToPay.size)
        assertNotNull(order.salesToPay.single().key)
    }

    @Test
    fun f024_as8_8_the_units_of_a_product_are_off_the_tablets_own_count() = offline(ready) {
        shop.container.cache.keep(Answer.Units, ApiResult.Ok(Stock(listOf(StockItem("laces", "New laces", "pair", 3, low = false, belowZero = false))), through = 0))

        add(ready.which(), laces)

        val units = shop.container.figures.units.first()!!
        assertEquals(1L to true, units.value.items.single().onHand to units.own)
    }

    @Test
    fun f024_as8_11_an_order_that_only_this_tablet_knows_is_added_to_by_the_key_of_its_sale() = offline {
        val deep = Entry.SaleMade.Line(Ref("deep", "Deep Cleaning"), ItemKind.Service, 2, DEEP, tracked = true)
        shop.container.record(Entry.SaleMade(SHIFT, Paid.Later, listOf(deep), number = 41))
        val sold = order()

        add(sold.which, sole, paid = Paid.Later, number = 41)

        val order = order()
        assertEquals(41L, order.order.number)
        assertEquals(2 * DEEP + SOLE, order.order.owedMinor)
        assertEquals(sold.order.key, order.order.salesToPay.first().key)
        val shift = shift().shift
        assertEquals("one order that is not paid", listOf(2 * DEEP + SOLE), shift.notPaid.map { it.totalMinor })
        assertEquals("both name the same order", 1, shift.sales.map { it.ofOrder?.id }.distinct().size)
        assertEquals(sold.order.key, shift.sales.first().addsTo?.saleId)
    }

    @Test
    fun f024_as8_11_a_payment_of_both_sales_is_shared_between_them() = offline {
        val deep = Entry.SaleMade.Line(Ref("deep", "Deep Cleaning"), ItemKind.Service, 2, DEEP, tracked = true)
        shop.container.record(Entry.SaleMade(SHIFT, Paid.Later, listOf(deep), number = 41))
        add(order().which, sole, paid = Paid.Later, number = 41)
        val order = order()

        shop.container.record(Entry.OrderPaid(order.which, 41, SHIFT, Paid.Cash, order.order.owedMinor!!, order.order.salesToPay))

        val shown = shift()
        assertEquals(listOf(SOLE, 2 * DEEP), shown.shift.sales.map { it.taken?.amountMinor })
        assertEquals(FLOAT + 2 * DEEP + SOLE, shown.expectedMinor)
        assertEquals(0, shown.shift.earlier.size + shown.shift.notPaid.size)
    }

    @Test
    fun f024_as8_11_once_the_server_has_it_nothing_is_there_twice() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(ready)
        shop.answerRecords(
            """{"id":"s90","key":"k90","ts_ms":9000,"payment":"later","paid":"not_paid","total_minor":15000,"state":"recorded","lines":[],"on_hand":{},
                "adds_to":{"id":"o33","number":33,"sale_id":"s33"},
                "add_ons":[{"line":1,"with":"Deep Cleaning","piece":2,"item_id":"sole","item_name":"Sole Unyellowing","item_kind":"service","quantity":1,"unit_price_minor":15000}]}""",
        )

        add(ready.which(), sole, paid = Paid.Later)

        val order = order().order
        assertEquals(1, order.items.single().addOns.size)
        assertEquals("s90", order.items.single().addOns.single().saleId)
        assertEquals(SOLE, order.owedMinor)
        assertEquals(listOf(Which(id = "s90")), order.salesToPay)
        assertEquals(9_000L, order.additions.single().tsMs)
        assertEquals(listOf("s90"), shift().shift.sales.map { it.id })
        assertEquals(listOf(SOLE), shift().shift.notPaid.map { it.totalMinor })
    }

    @Test
    fun f024_as8_9_a_void_asked_for_an_extra_sale_leaves_the_order_as_it_is() = offline(ready) {
        add(ready.which(), sole)
        val shown = shift()
        val extra = shown.shift.sales.single()

        shop.container.record(Entry.VoidAsked(shown.which(extra), "Wrong pair", shown.whichOrder(extra)))

        assertNull(order().order.void)
        assertEquals(SaleState.VoidPending, shift().shift.sales.single().state)
    }

    @Test
    fun f024_as8_9_a_void_asked_for_the_first_sale_frees_the_reference_of_what_was_added() = offline(ready) {
        val by = Paid.By(Ref("maya", "Maya"), "v3", PaymentReference("7012345", ReferenceSource.Typed))
        add(ready.which(), sole, paid = by)
        assertNotNull(shop.container.waitingSales.withReference("7012345"))

        shop.container.record(Entry.VoidAsked(Which(id = "s33"), "Cancelled", ready.which()))

        assertNull(shop.container.waitingSales.withReference("7012345"))
    }

    @Test
    fun f024_as8_6_an_order_with_its_sales_from_the_server_owes_what_is_not_paid_and_not_voided() {
        val sales = listOf(OrderSale("s1", "k1", 100, paid = true), OrderSale("s2", "k2", 20, paid = false), OrderSale("s3", "k3", 5, paid = false, voided = true))
        val order = ready.copy(sales = sales, owedMinor = 20)

        assertEquals(listOf(Which(id = "s2")), order.salesToPay)
        assertEquals("the first alone needs no list", emptyList<Which>(), ready.copy(owedMinor = 100).salesToPay)
    }

    private fun offline(vararg orders: Order, test: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.hasInQueue(*orders)
        shop.server.close()
        test()
    }

    private suspend fun add(order: Which, vararg addOns: AddOn, paid: Paid = Paid.Cash, number: Long = 33) =
        shop.container.record(Entry.AddedToOrder(SHIFT, paid, order, number, addOns.map { ToLine(1, "Deep Cleaning", it) }))

    private fun Order.which() = Which(id = id)

    private suspend fun order(): ShownOrder = shop.container.queue.orders.first { it.queue.isNotEmpty() }.queue.single()

    private suspend fun shift(): ShownShift = shop.container.figures.openShift("u1").first()!!

    private companion object {
        val SHIFT = Which(id = "shift1")
    }
}
