package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderSale
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.AddedToOrder.ToLine
import app.wattlark.attendant.records.Entry.SaleMade.AddOn
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.sale.AddOnShop
import app.wattlark.attendant.sale.pricesAre
import app.wattlark.attendant.ui.queue.QueueProblem
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.queue.draftOf
import app.wattlark.attendant.ui.queue.shortSupplies
import app.wattlark.attendant.waitUntil
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private const val SOLE = 15_000L

/** Selling add-ons for an order that is still in the shop (024 US8). */
class AddToOrderTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    private val soleBefore = SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1)
    private val waiting = Order(
        id = "o33", saleId = "s33", number = 33, soldMs = 1_000, machines = emptyList(), entries = emptyList(),
        items = listOf(SoldItem(ItemKind.Service, "Deep Cleaning", 2, itemId = "deep", tracked = true, line = 1, addOns = listOf(soleBefore))),
    )
    private val released = waiting.copy(entries = listOf(OrderEntry("e1", "k1", QueueStep.Released, tsMs = 2_000, by = "Ben")))
    private val cleaning = Extended(ItemKind.Service, "Deep Cleaning")

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f024_as8_1_an_order_in_the_shop_can_be_added_to_with_an_open_shift() = test {
        val state = queue.state.value
        val order = state.find(waiting.which)!!

        assertNotNull(state.draftOf(order, cleaning))
        assertNull("no shift", state.copy(shift = null).draftOf(order, cleaning))
        assertNull("released", state.draftOf(order.copy(now = order.now.copy(stage = Stage.Released)), cleaning))
        assertNull("voided", state.draftOf(order.copy(order = waiting.copy(void = OrderVoid.Voided)), cleaning))
    }

    @Test
    fun f024_as8_2_what_it_has_cannot_be_taken_off() = test {
        open(piece = 1)

        queue.adding.tap(offered("sole"))
        queue.adding.goOn()

        assertTrue("nothing new, nothing to pay", queue.state.value.sheet is QueueSheet.AddOns)
        assertTrue(taking().draft.isEmpty)
    }

    @Test
    fun f024_as8_3_only_the_new_ones_are_paid() = test {
        shop.server.close()
        open(piece = 2)

        queue.adding.tap(offered("sole"))
        queue.payAddOns()
        assertEquals(SOLE, paying().from.draft.totalMinor)
        assertTrue("until another way is chosen", paying().payment.isCash)
        queue.add()
        val state = settled()

        val sole = AddOn(2, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, SOLE)
        assertEquals(Entry.AddedToOrder(SHIFT, Paid.Cash, waiting.which, 33, listOf(ToLine(1, "Deep Cleaning", sole))), kept().single())
        assertEquals("the order is shown with it", QueueSheet.Steps(waiting.which), state.sheet)
        assertEquals(listOf(1, 2), state.find(waiting.which)!!.order.items.single().addOns.map { it.piece })
    }

    @Test
    fun f024_as8_3_or_later_with_the_rest_of_the_order() = test {
        shop.server.close()
        open(piece = 2)
        queue.adding.tap(offered("sole"))
        queue.payAddOns()

        queue.pay { later() }
        queue.add()
        val state = settled()

        assertEquals(Paid.Later, (kept().single() as Entry.AddedToOrder).paid)
        assertEquals(SOLE, state.find(waiting.which)!!.order.owedMinor)
    }

    @Test
    fun f024_as8_3_back_from_the_payment_what_was_taken_is_still_there() = test {
        open(piece = null)
        queue.adding.tap(offered("water"))
        queue.payAddOns()

        queue.adding.back()

        assertEquals(listOf(1L, 1L), taking().draft.each(offered("water")).counts)
        assertNull(taking().piece)
    }

    @Test
    fun f031_as1_5_new_add_ons_are_unfinished_until_they_are_recorded() = test {
        shop.server.close()
        open(piece = 2)
        assertFalse(shop.container.hasUnfinished)
        queue.adding.tap(offered("sole"))
        waitUntil { shop.container.hasUnfinished }
        queue.payAddOns()
        assertTrue(shop.container.hasUnfinished)

        queue.add()
        settled()
        waitUntil { !shop.container.hasUnfinished }
    }

    @Test
    fun f024_as8_6_one_payment_names_all_the_sales_it_pays() = test(
        waiting.copy(owedMinor = 45_000, sales = listOf(OrderSale("s33", "k33", 30_000, paid = false), OrderSale("s90", "k90", SOLE, paid = false))),
    ) {
        shop.server.close()
        queue.show(QueueSheet.Steps(waiting.which))

        queue.takePayment()
        queue.take()
        val state = settled()

        val paid = kept().single() as Entry.OrderPaid
        assertEquals(45_000L to listOf(Which(id = "s33"), Which(id = "s90")), paid.amountMinor to paid.sales)
        assertNull(state.find(waiting.which)!!.order.owedMinor)
    }

    @Test
    fun f024_as8_9_a_void_is_asked_for_a_first_sale_that_is_not_paid_or_paid_here() = test(
        waiting.copy(owedMinor = SOLE, sales = listOf(OrderSale("s33", "k33", 30_000, paid = true), OrderSale("s90", "k90", SOLE, paid = false))),
    ) {
        val state = queue.state.value
        val order = state.find(waiting.which)!!

        assertEquals("only what was added is owed", false, state.mayAskVoid(order))
        assertEquals("what goes with it", SOLE, order.order.laterMinor)
    }

    @Test
    fun f024_as8_10_nothing_asks_for_a_photo_or_a_name() = test {
        shop.server.close()
        open(piece = 1)
        queue.adding.tap(offered("water"))
        queue.adding.tap(offered("rush"))

        queue.payAddOns()
        queue.add()
        settled()

        assertEquals(listOf(null, null), (kept().single() as Entry.AddedToOrder).addOns.map { it.addOn.noPhoto })
    }

    @Test
    fun f027_as2_7_too_little_of_what_add_ons_use_warns_and_they_are_recorded() = test {
        shop.server.close()
        shop.pricesAre(WITH_USES)
        queue.state.first { state -> state.catalogue?.items?.any { it.id == "spray" } == true }
        open(piece = 1)
        queue.adding.tap(offered("water"))
        queue.payAddOns()
        assertTrue("enough for one", queue.state.value.shortSupplies.isEmpty())

        queue.adding.back()
        queue.adding.lookAt(null)
        queue.adding.tap(offered("water"))
        queue.payAddOns()
        assertEquals(listOf("Repellent Spray" to "20 ml"), queue.state.value.shortSupplies.map { it.name to it.leftText })
        queue.add()
        settled()

        assertEquals(2, (kept().single() as Entry.AddedToOrder).addOns.size)
    }

    @Test
    fun f024_an_order_released_by_another_tablet_is_shown_as_it_is() = test {
        open(piece = 2)
        queue.adding.tap(offered("sole"))
        queue.payAddOns()

        shop.hasInQueue()
        shop.hasReleased(released)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.AlreadyReleased(2_000, "Ben"), state.problem)
        assertEquals(QueueSheet.Steps(waiting.which), state.sheet)
    }

    @Test
    fun f024_the_server_says_that_the_order_was_voided() = test {
        open(piece = 2)
        queue.adding.tap(offered("sole"))
        queue.payAddOns()
        shop.answerRecords("""{"message":"The sale of this order was voided.","code":"voided"}""", outcome = "refused")

        queue.add()
        val state = queue.state.first { !it.busy && it.problem != null }

        assertEquals(QueueProblem.Voided, state.problem)
        assertEquals(QueueSheet.Steps(waiting.which), state.sheet)
    }

    @Test
    fun f024_a_new_price_is_in_sight_before_it_is_paid() = test {
        open(piece = 2)
        queue.adding.tap(offered("sole"))
        queue.adding.tap(offered("water"))
        queue.payAddOns()
        shop.answerRecords("""{"message":"Prices changed.","code":"price_changed"}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, AddOnShop.CHANGED))

        queue.add()
        val state = queue.state.first { !it.busy && it.problem != null }

        assertEquals(QueueProblem.Refused("Prices changed."), state.problem)
        assertEquals(16_000L, paying().from.draft.totalMinor)
        assertEquals(2, paying().from.draft.addOns.changes.size)
    }

    @Test
    fun f024_when_the_owner_changes_a_price_the_amount_a_customer_pays_by_a_method_stays() = test {
        open(piece = 2)
        queue.adding.tap(offered("sole"))
        queue.payAddOns()
        queue.pay { by("card") }

        shop.pricesAre(AddOnShop.CHANGED)
        queue.state.first { state -> state.catalogue?.items?.any { it.priceMinor == 16_000L } == true }
        assertEquals(SOLE, paying().from.draft.totalMinor)

        queue.pay { cash() }
        assertEquals(16_000L, paying().from.draft.totalMinor)
    }

    private val Order.which get() = Which(id = id)

    private fun open(piece: Int?) {
        queue.show(QueueSheet.Steps(waiting.which))
        queue.adding.open(queue.state.value.open!!, cleaning, piece)
    }

    private fun offered(id: String): CatalogueItem = queue.state.value.catalogue!!.items.first { it.id == id }

    private fun taking() = queue.state.value.sheet as QueueSheet.AddOns

    private fun paying() = queue.state.value.sheet as QueueSheet.PayAddOns

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    private suspend fun settled(): QueueScreenState = queue.state.first { !it.busy && it.sheet is QueueSheet.Steps }

    private fun test(order: Order = waiting, body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.methods = METHODS
        shop.hasInQueue(order)
        shop.hasOpenShift()
        shop.pricesAre(AddOnShop.CATALOGUE)
        shop.container.paymentMethods.refresh()
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.isNotEmpty() && it.methods != null && it.shift != null && it.catalogue != null }
        body()
    }

    private companion object {
        val SHIFT = Which(id = "shift1")

        /** Water Repellent uses 15 ml, and there are 20. */
        val WITH_USES = AddOnShop.CATALOGUE
            .replace(""""id":"water",""", """"id":"water","uses":[{"item_id":"spray","amount":15}],""")
            .replace("""],"machines"""", """,{"id":"spray","name":"Repellent Spray","kind":"product","sold":"not_sold","price_minor":null,"unit":"ml","on_hand":20}],"machines"""")
        const val METHODS = """{"revision":2,"methods":[{"id":"card","version_id":"v2","name":"Card","asks_reference":false}]}"""
    }
}
