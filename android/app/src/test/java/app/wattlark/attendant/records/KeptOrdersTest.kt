package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.washAndDry
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/** The kept queue, released orders, numbers and shift after the server answered a record. */
@OptIn(ExperimentalCoroutinesApi::class)
class KeptOrdersTest {
    private val disk = MemoryRecordStore.Disk()
    private val store = MemoryRecordStore(disk)
    private val tablet = FakeTablet()
    private val cache = cache(store)
    private val ana = Ref("u1", "Ana")
    private lateinit var enrolment: TabletEnrolment

    private val wash = Run(MachineKind.Washer, 1)
    private val putIn = OrderEntry("e1", "k1", QueueStep.PutIn, wash, Ref("w2", "Washer 2"), tsMs = 2_000)
    private val inWasher2 = Order("o1", key = "sale-key", number = 27, soldMs = 1_000, items = washAndDry(1, 0), owedMinor = 7_000, entries = listOf(putIn), machines = listOf(Load(Run(MachineKind.Washer, 1), "w2", sinceMs = 2_000, again = false)))
    private val released = inWasher2.copy(
        entries = listOf(putIn, OrderEntry("e2", "k2", QueueStep.Packed, tsMs = 3_000), OrderEntry("e3", "k3", QueueStep.Released, tsMs = 4_000, by = "Ana")),
        machines = null,
    )
    private val shift = Shift("shift1", openedMs = 1, openedBy = ana, floatMinor = 50_000)
    private val unpaid = Sale("sale1", 1_000, Payment.Later, totalMinor = 7_000, state = SaleState.Recorded, lines = emptyList(), order = OrderRef("o1", 27), paid = PaidWhen.NotPaid)

    @Before
    fun setUp() = runTest {
        enrolment = store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(5, emptyList()), through = 0))
        cache.keep(Answer.Released, ApiResult.Ok(ReleasedOrders(5, emptyList()), through = 0))
        cache.keep(Answer.OrderNumbers, ApiResult.Ok(OrderNumberList(listOf(27, 28, 31)), through = 0))
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
    }

    @Test
    fun f014_as6_1_the_queue_and_the_numbers_are_there_after_the_app_was_stopped() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(6, listOf(inWasher2)), through = 0))

        val opened = cache(MemoryRecordStore(disk))

        assertEquals(Queue(6, listOf(inWasher2)), opened.last(Answer.InQueue)?.value)
        assertEquals(ReleasedOrders(5, emptyList()), opened.last(Answer.Released)?.value)
        assertEquals(listOf(27L, 28L, 31L), numbers(opened))
    }

    @Test
    fun f014_as1_4_a_stored_sale_is_an_order_in_the_queue_and_its_number_is_used() = runTest {
        val sold = Entry.SaleMade(
            Which(id = "shift1"),
            Paid.Later,
            listOf(line(ItemKind.Washer, 2, 3_000), line(ItemKind.Dryer, 2, 500), line(ItemKind.Product, 1, 0)),
            number = 27,
            name = "Ana",
        )

        val record = include(sold, unpaid)

        val bought = listOf(ItemKind.Washer to 2L, ItemKind.Dryer to 2L, ItemKind.Product to 1L)
            .mapIndexed { at, (kind, quantity) -> SoldItem(kind, "$kind", quantity, itemId = "i-$kind", line = at + 1) }
        assertEquals(
            Order("o1", key = record.made.key, number = 27, name = "Ana", soldMs = 1_000, items = bought, owedMinor = 7_000, machines = emptyList()),
            queue().single(),
        )
        assertEquals(listOf(28L, 31L), numbers(cache))
        assertEquals(listOf(UnpaidOrder(OrderRef("o1", 27), 7_000)), shift().notPaid)
    }

    @Test
    fun f014_a_sale_of_products_makes_no_order() = runTest {
        include(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(line(ItemKind.Product, 1, 7_000))), unpaid.copy(order = null, paid = PaidWhen.AtOnce))

        assertTrue(queue().isEmpty())
        assertEquals(3, numbers(cache).size)
    }

    @Test
    fun f014_as6_6_the_number_of_a_held_sale_is_not_used_again() = runTest {
        cache.held(record(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(line(ItemKind.Washer, 1, 7_000)), number = 27)))

        assertEquals(listOf(28L, 31L), numbers(cache))
    }

    /** Only the copy of before the rebuild has that sale, so the server says no more than that it came. */
    @Test
    fun f017_as3_3_the_number_of_a_sale_from_before_a_rebuild_is_not_used_again() = runTest {
        include(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(line(ItemKind.Washer, 1, 7_000)), number = 27), JsonObject(emptyMap()))

        assertEquals(listOf(28L, 31L), numbers(cache))
    }

    @Test
    fun f014_as3_2_an_order_goes_from_the_queue_to_the_released_ones_and_back() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(6, listOf(inWasher2)), through = 0))
        val mark = Entry.OrderMarked(Which(id = "o1"), "e2", listOf(Entry.OrderMarked.Mark(QueueStep.Released)))

        include(mark, released)
        assertEquals(emptyList<Order>() to listOf(released), queue() to released())

        include(Entry.StepUndone(Which(id = "o1"), "e3", Which(id = "e3")), inWasher2)
        assertEquals(listOf(inWasher2) to emptyList<Order>(), queue() to released())
    }

    @Test
    fun f014_a_voided_order_that_left_the_queue_was_not_released() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(6, listOf(inWasher2)), through = 0))

        include(Entry.OrderNamed(Which(id = "o1"), "Ana"), inWasher2.copy(void = OrderVoid.Voided, machines = null))

        assertEquals(emptyList<Order>() to emptyList<Order>(), queue() to released())
    }

    @Test
    fun f014_as8_3_a_stored_payment_is_in_the_shift_and_nothing_is_owed() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(6, listOf(inWasher2)), through = 0))
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift.copy(sales = listOf(unpaid), notPaid = listOf(UnpaidOrder(OrderRef("o1", 27), 7_000))), through = 0))
        val payment = LaterPayment("p1", "k9", OrderRef("o1", 27), tsMs = 5_000, amountMinor = 7_000)

        include(Entry.OrderPaid(Which(id = "o1"), 27, Which(id = "shift1"), Paid.Cash, 7_000), payment)

        assertNull(queue().single().owedMinor)
        assertEquals(payment to emptyList<UnpaidOrder>(), shift().sales.single().taken to shift().notPaid)

        include(Entry.UndoAsked(Which(key = "k9"), "Wrong order"), JsonObject(emptyMap()))
        assertEquals(UndoState.Requested, shift().sales.single().taken?.undo)
    }

    @Test
    fun f014_an_asked_void_shows_on_the_order() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(6, listOf(inWasher2)), through = 0))

        include(Entry.VoidAsked(Which(id = "sale1"), "Wrong item", Which(id = "o1")), JsonObject(emptyMap()))

        assertEquals(OrderVoid.Requested, queue().single().void)
    }

    private fun line(kind: ItemKind, quantity: Long, minor: Long) = Entry.SaleMade.Line(Ref("i-$kind", "$kind"), kind, quantity, minor)

    private suspend fun record(entry: Entry) = store.add(enrolment, entry.madeBy(Seller("sign-in-1", ana), tablet), RecordState.Waiting)

    private suspend inline fun <reified T> include(entry: Entry, body: T) =
        record(entry).also { cache.include(it, ApiJson.encodeToJsonElement(body).jsonObject) }

    private suspend fun queue() = cache.last(Answer.InQueue)!!.value.orders

    private suspend fun released() = cache.last(Answer.Released)!!.value.orders

    private suspend fun shift() = cache.last(Answer.OpenShift("u1"))!!.value

    private suspend fun numbers(cache: ShopCache) = cache.last(Answer.OrderNumbers)!!.value.numbers

    private fun cache(store: RecordStore): ShopCache {
        val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
        clock.heard(1_000_000)
        return ShopCache(store, clock)
    }
}
