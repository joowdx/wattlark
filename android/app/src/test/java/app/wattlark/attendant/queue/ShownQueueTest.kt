package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.LoadState
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Cached
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.TabletEnrolment
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.madeBy
import app.wattlark.attendant.washAndDry
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ShownQueueTest {
    private val store = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
    private val cache = ShopCache(store, clock)
    private val away = MutableStateFlow(false)
    private val shown = ShownQueue(cache, store, clock, away)
    private lateinit var enrolment: TabletEnrolment

    private val wash = Run(MachineKind.Washer, 1)
    private val dry = Run(MachineKind.Dryer, 1)
    private val washer1 = Ref("w1", "Washer 1")
    private val washer2 = Ref("w2", "Washer 2")

    private val toWash = Order("o1", number = 27, name = "Ana Cruz", soldMs = 900_000, items = washAndDry(1, 1), machines = emptyList())
    private val washing = Order(
        "o2", number = 28, soldMs = 910_000, items = washAndDry(1, 0), owedMinor = 7_000,
        entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, wash, washer2, tsMs = 920_000)),
        machines = listOf(Load(wash, "w2", LoadState.Running, sinceMs = 920_000, again = false)),
    )
    private val released = Order(
        "o3", number = 127, soldMs = 800_000, items = washAndDry(0, 1),
        entries = listOf(OrderEntry("e2", "k2", QueueStep.Released, tsMs = 850_000, by = "Ben")),
    )

    @Before
    fun setUp() = runTest {
        enrolment = store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        clock.heard(1_000_000)
        given(through = 0)
    }

    @Test
    fun f014_as2_1_the_queue_is_by_stage_and_the_released_ones_are_apart() = runTest {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(washing, toWash.copy(id = "o4", soldMs = 905_000), toWash)), through = 0))

        val orders = shown.orders.first()

        assertEquals(listOf("o1", "o4", "o2"), orders.queue.map { it.order.id })
        assertEquals(listOf(Stage.ToWash, Stage.ToWash, Stage.Washing), orders.queue.map { it.now.stage })
        assertEquals(listOf("o3"), orders.released.map { it.order.id })
        assertEquals("e1", orders.queue.last().after)
        assertTrue(orders.queue.all { it.unsent.isEmpty() })
    }

    @Test
    fun f014_as6_1_a_day_without_the_server_from_sale_to_release() = runTest {
        away.value = true
        val sale = made(sold(number = 30, name = "Carla", paid = Paid.Later))
        val order = Which(key = sale)

        assertEquals(Stage.ToWash, order(30).now.stage)
        assertEquals(6_000L, order(30).order.owedMinor)
        assertEquals("Carla" to order, order(30).order.name to order(30).which)

        made(marked(order, Mark(QueueStep.PutIn, wash, washer1)))
        assertEquals(Stage.Washing, order(30).now.stage)
        made(marked(order, Mark(QueueStep.Packed)))
        made(Entry.OrderPaid(order, 30, Which(id = "shift1"), Paid.Cash, 6_000))
        assertNull(order(30).order.owedMinor)
        made(marked(order, Mark(QueueStep.Released)))

        val gone = shown.orders.first().released.first()
        assertEquals(30L, gone.order.number)
        assertEquals("Ana", gone.now.laundry?.undoesNext?.by)
        assertEquals("each record waits once", 5, gone.unsent.size)
    }

    @Test
    fun f014_as6_1_a_step_not_sent_is_undone_by_its_record() = runTest {
        val order = Which(id = "o1")
        val key = made(marked(order, Mark(QueueStep.PutIn, wash, washer1)))
        val last = order(27).now.laundry?.undoesNext!!

        assertEquals(Which(key = key), order(27).which(last))
        assertNull("the server gave no step yet", order(27).after)
        made(Entry.StepUndone(order, after = null, undoes = Which(key = key)))

        assertEquals(Stage.ToWash, order(27).now.stage)
    }

    @Test
    fun f014_as3_5_a_released_order_comes_back_when_the_release_is_undone() = runTest {
        val shownReleased = shown.orders.first().released.single()
        val release = shownReleased.which(shownReleased.now.laundry?.undoesNext!!)

        made(Entry.StepUndone(shownReleased.which, shownReleased.after, release, "Wrong order"))

        assertEquals(Which(id = "e2"), release)
        assertEquals(Stage.ToDry, order(127).now.stage)
        assertEquals(emptyList<ShownOrder>(), shown.orders.first().released)
    }

    @Test
    fun f014_an_order_that_leaves_the_queue_is_never_in_neither_list() = runTest(UnconfinedTestDispatcher()) {
        val slow = object : RecordStore by store {
            override suspend fun keep(name: String, answer: Cached) = store.keep(name, answer).also { delay(100) }
        }
        val cache = ShopCache(slow, clock)
        val seen = mutableListOf<List<String>>()
        backgroundScope.launch { ShownQueue(cache, slow, clock, away).orders.collect { all -> seen += (all.queue + all.released).map { it.order.id }.sorted() } }
        val gone = toWash.copy(entries = listOf(OrderEntry("e9", "k9", QueueStep.Released, tsMs = 990_000, by = "Ana")), machines = null)

        val sent = record(marked(Which(id = "o1"), Mark(QueueStep.Released)), RecordState.Waiting)
        cache.include(sent, ApiJson.encodeToJsonElement(gone).jsonObject)
        store.sent(sent)
        val undone = record(Entry.StepUndone(Which(id = "o1"), "e9", Which(id = "e9")), RecordState.Waiting)
        cache.include(undone, ApiJson.encodeToJsonElement(toWash).jsonObject)
        store.sent(undone)

        assertEquals(setOf(listOf("o1", "o2", "o3")), seen.toSet())
    }

    @Test
    fun f017_as1_6_of_two_washes_in_one_machine_the_one_that_was_moved_has_nothing_of_it() = runTest {
        val second = Run(MachineKind.Washer, 2)
        val both = washing.copy(
            items = washAndDry(2, 0),
            entries = washing.entries + OrderEntry("e5", "k5", QueueStep.PutIn, second, washer2, tsMs = 930_000),
            machines = listOf(
                Load(wash, "w2", LoadState.Running, sinceMs = 925_000, again = true),
                Load(second, "w2", LoadState.Running, sinceMs = 925_000, again = false),
            ),
        )
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(both)), through = 0))
        made(marked(Which(id = "o2"), Mark(QueueStep.Move, wash, washer1)))

        assertEquals(both.machines!!.takeLast(1), order(28).machines)
    }

    @Test
    fun f014_as2_7_the_other_order_is_taken_out_of_the_machine() = runTest {
        made(marked(Which(id = "o1"), Mark(QueueStep.PutIn, wash, washer2, others = Others.TakenOut)))

        assertEquals(Stage.Washing, order(27).now.stage)
        assertEquals(Stage.ToFold to 1, order(28).now.stage to order(28).unsent.size)
        assertEquals("it holds no run any more", emptyList<Load>(), order(28).machines)

        made(marked(Which(id = "o4"), Mark(QueueStep.PutIn, wash, washer2, others = Others.Together)))
        assertEquals(Stage.Washing, order(27).now.stage)
    }

    @Test
    fun f018_as7_5_without_the_server_an_order_has_what_was_sold() = runTest {
        away.value = true
        val hot = SoldItem(ItemKind.Washer, "Hot wash", 1)
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(toWash.copy(items = listOf(hot)))), through = 0))
        made(sold(number = 30))

        assertEquals(listOf(hot), order(27).order.items)
        assertEquals(listOf(SoldItem(ItemKind.Washer, "Wash", 1, itemId = "wash", line = 1)), order(30).order.items)
    }

    @Test
    fun f018_sc009_an_order_has_the_same_names_with_and_without_the_server() = runTest {
        val items = listOf(SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Washer, "Wash", 1), SoldItem(ItemKind.Dryer, "Dry", 1))
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(washing.copy(items = items))), through = 0))
        val names = suspend { order(28).let { shown -> shown.now.runs.map { shown.order.nameOf(it.run) } } }

        val withServer = names()
        away.value = true

        assertEquals(listOf("Hot wash", "Wash", "Dry"), withServer)
        assertEquals(withServer, names())
    }

    @Test
    fun f014_a_name_and_an_asked_void_show_at_once() = runTest {
        made(Entry.OrderNamed(Which(id = "o2"), "Dina"))
        made(Entry.VoidAsked(Which(id = "sale2"), "Wrong item", Which(id = "o2")))

        assertEquals("Dina" to OrderVoid.Requested, order(28).order.name to order(28).order.void)
    }

    @Test
    fun f014_a_step_that_was_refused_leaves_the_order_as_the_server_has_it() = runTest {
        val step = record(marked(Which(id = "o1"), Mark(QueueStep.PutIn, wash, washer1)), RecordState.Asking)
        assertEquals(Stage.Washing, order(27).now.stage)

        store.takeBack(step)

        assertEquals(Stage.ToWash to emptySet<String>(), order(27).now.stage to order(27).unsent)
    }

    @Test
    fun f014_what_the_server_already_included_counts_once() = runTest {
        made(sold(number = 30))
        made(marked(Which(id = "o1"), Mark(QueueStep.PutIn, wash, washer1)))
        val stored = toWash.copy(entries = listOf(OrderEntry("e5", "k5", QueueStep.PutIn, wash, washer1, tsMs = 1_000_000)))
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(stored, washing, toWash.copy(id = "o5", number = 30))), through = 2))

        val orders = shown.orders.first()

        assertEquals(listOf(27L, 28L, 30L), orders.queue.map { it.order.number }.sorted())
        assertEquals(1, order(27).order.entries.size)
        assertTrue(orders.queue.all { it.unsent.isEmpty() })
    }

    @Test
    fun f014_a_sale_that_came_back_only_among_the_released_ones_counts_once() = runTest {
        val sale = made(sold(number = 30))
        val gone = released.copy(id = "o6", key = sale, number = 30)
        cache.keep(Answer.Released, ApiResult.Ok(ReleasedOrders(2, listOf(gone)), through = 1))

        val orders = shown.orders.first()

        assertEquals(listOf(27L, 28L), orders.queue.map { it.order.number }.sorted())
        assertEquals(listOf("o6"), orders.released.map { it.order.id })
    }

    @Test
    fun f014_without_the_server_nothing_is_said_of_the_machines() = runTest {
        assertEquals(LoadState.Running, order(28).machines.single().state)

        away.value = true

        assertEquals(emptyList<Load>(), order(28).machines)
        assertEquals("where it was put stays", washer2, order(28).now.runs.single().machine)
    }

    @Test
    fun f014_as3_2_an_order_is_found_by_its_number_or_a_part_of_its_name() = runTest {
        val orders = shown.orders.first().let { it.queue + it.released }
        fun found(query: String) = orders.filter { it.isFound(query) }.map { it.order.id }

        assertEquals(listOf("o1", "o2"), found("2"))
        assertEquals(listOf("o1"), found(" cruz"))
        assertEquals(listOf("o3"), found("127"))
        assertEquals(emptyList<String>(), found("ben"))
    }

    @Test
    fun f021_as4_1_a_sale_of_only_a_tracked_service_is_an_order_to_do() = runTest {
        away.value = true
        made(sold(number = 30, name = "Rico", lines = listOf(shoes, ironing)))

        val order = order(30)

        assertEquals(Stage.ToDo to Stage.ToDo, order.now.stage to order.now.queues.single().stage)
        assertNull("it has no laundry", order.now.laundry)
        assertEquals("Rico", order.order.name)
    }

    @Test
    fun f021_as4_2_its_steps_go_on_and_back_without_the_server() = runTest {
        away.value = true
        val order = Which(key = made(sold(number = 30, lines = listOf(shoes))))

        made(marked(order, Mark(QueueStep.Started)))
        assertEquals(Stage.InProgress, order(30).now.stage)
        val finished = made(marked(order, Mark(QueueStep.Finished)))
        assertEquals(Stage.Ready, order(30).now.stage)

        made(Entry.StepUndone(order, after = null, undoes = Which(key = finished)))
        assertEquals(Stage.InProgress, order(30).now.stage)
        made(marked(order, Mark(QueueStep.Finished)))
        made(marked(order, Mark(QueueStep.Released)))

        assertEquals("Ana", shown.orders.first().released.first().release?.by)
    }

    @Test
    fun f021_as4_3_a_wash_and_shoes_are_one_order_with_a_stage_for_each() = runTest {
        away.value = true
        val order = Which(key = made(sold(number = 30, lines = listOf(washed, shoes))))

        made(marked(order, Mark(QueueStep.PutIn, wash, washer1)))
        made(marked(order, Mark(QueueStep.Started)))
        made(marked(order, Mark(QueueStep.Finished)))

        val now = order(30).now
        assertEquals(Stage.Washing to Stage.Ready, now.laundry?.stage to now.queues.single().stage)
        assertEquals("the part with the most left to do", Stage.Washing, now.stage)
    }

    @Test
    fun f021_as4_3_the_last_step_of_each_part_can_be_taken_back() = runTest {
        away.value = true
        val order = Which(key = made(sold(number = 30, lines = listOf(washed, shoes))))
        made(marked(order, Mark(QueueStep.Started)))
        val putIn = made(marked(order, Mark(QueueStep.PutIn, wash, washer1)))
        val started = order(30).now.queues.single().things.single().undoesNext?.key!!
        assertEquals(putIn, order(30).now.laundry?.undoesNext?.key)

        made(Entry.StepUndone(order, after = null, undoes = Which(key = started)))

        val now = order(30).now
        assertEquals(Stage.Washing to Stage.ToDo, now.laundry?.stage to now.queues.single().stage)
    }

    @Test
    fun f021_as4_4_an_order_is_ready_when_both_of_its_parts_are() = runTest {
        away.value = true
        val order = Which(key = made(sold(number = 30, lines = listOf(washed, shoes))))
        made(marked(order, Mark(QueueStep.PutIn, wash, washer1)))
        made(marked(order, Mark(QueueStep.Packed)))
        assertEquals(Stage.ToDo, order(30).now.stage)

        made(marked(order, Mark(QueueStep.Released, reason = "In a hurry")))

        val gone = shown.orders.first().released.first()
        assertEquals(listOf(Stage.Released, Stage.Released), listOf(gone.now.laundry?.stage, gone.now.queues.single().stage))
        assertEquals("In a hurry", gone.release?.reason)
    }

    @Test
    fun f021_as4_5_a_sale_on_this_tablet_has_its_photos_and_pictures_at_once() = runTest {
        away.value = true
        made(sold(number = 30, lines = listOf(shoes.copy(photos = listOf(SoldPhoto(1, "left", 5_000), SoldPhoto(2, "right", 3_000))))))

        val item = order(30).order.items.single()

        assertEquals(listOf(ItemPhoto(null, "left", PhotoState.Waiting), ItemPhoto(null, "right", PhotoState.Waiting, piece = 2)), item.photos)
        assertEquals("the price list has its picture", "shoes", item.itemId)
    }

    @Test
    fun f021_as4_12_a_release_of_only_services_is_taken_back() = runTest {
        away.value = true
        val order = Which(key = made(sold(number = 30, lines = listOf(shoes))))
        listOf(QueueStep.Started, QueueStep.Finished, QueueStep.Released).forEach { made(marked(order, Mark(it))) }
        val gone = shown.orders.first().released.first()

        made(Entry.StepUndone(order, gone.after, gone.which(gone.release!!), "Wrong pair"))

        assertEquals(Stage.Ready, order(30).now.stage)
    }

    @Test
    fun f021_as4_10_an_order_released_on_another_tablet_moves() = runTest {
        val order = Order("o9", number = 31, soldMs = 900_000, items = listOf(SoldItem(ItemKind.Service, "Shoe cleaning", 1, tracked = true)), machines = emptyList())
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(order)), through = 0))
        assertEquals(Stage.ToDo, order(31).now.stage)

        val gone = order.copy(entries = listOf(OrderEntry("e9", "k9", QueueStep.Released, tsMs = 990_000, reason = "Rain", by = "Ben")), machines = null)
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(3, emptyList()), through = 0))
        cache.keep(Answer.Released, ApiResult.Ok(ReleasedOrders(2, listOf(released, gone)), through = 0))

        val orders = shown.orders.first()
        assertEquals(emptyList<Long>(), orders.queue.map { it.order.number })
        assertEquals("the last released first", listOf(31L, 127L), orders.released.map { it.order.number })
        assertEquals("Ben", orders.released.first().release?.by)
    }

    @Test
    fun f028_as2_4_a_sale_that_waits_is_in_the_queue_it_was_sold_for() = runTest {
        away.value = true
        made(sold(number = 30, lines = listOf(shoes.copy(queueId = "shoes"))))
        assertEquals("shoes", order(30).now.queues.single().queue.id)

        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(2, listOf(toWash), ownQueues), through = 0))

        val part = order(30).now.queues.single()
        assertEquals("Shoes" to "todo", part.queue.name to part.step)
    }

    private suspend fun given(through: Long) {
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(1, listOf(toWash, washing)), through))
        cache.keep(Answer.Released, ApiResult.Ok(ReleasedOrders(1, listOf(released)), through))
    }

    private suspend fun order(number: Long) = shown.orders.first().queue.single { it.order.number == number }

    private fun marked(order: Which, mark: Mark) = Entry.OrderMarked(order, after = null, steps = listOf(mark))

    private val washed = Entry.SaleMade.Line(Ref("wash", "Wash"), ItemKind.Washer, 1, 6_000)
    private val shoes = Entry.SaleMade.Line(Ref("shoes", "Shoe cleaning"), ItemKind.Service, 1, 15_000, tracked = true)
    private val ironing = Entry.SaleMade.Line(Ref("iron", "Ironing"), ItemKind.Service, 1, 5_000)

    private fun sold(number: Long, name: String? = null, paid: Paid = Paid.Cash, lines: List<Entry.SaleMade.Line> = listOf(washed)) =
        Entry.SaleMade(Which(id = "shift1"), paid, lines, number, name)

    private suspend fun record(entry: Entry, state: RecordState): KeptRecord {
        tablet.elapsed += 1_000
        return store.add(enrolment, entry.madeBy(Seller("sign-in-1", Ref("u1", "Ana")), tablet), state)
    }

    private suspend fun made(entry: Entry): String = record(entry, RecordState.Waiting).made.key
}
