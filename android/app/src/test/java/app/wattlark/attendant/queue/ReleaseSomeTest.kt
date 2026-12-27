package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.queue.QueueProblem
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.washAndDry
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Some of an order goes home while the rest stays (028 US4). */
class ReleaseSomeTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    /** Two loads that are packed, and three pairs of which the first is ready. */
    private val packed = listOf(
        *listOf(1, 2).map { OrderEntry("in$it", "in$it", QueueStep.PutIn, Run(MachineKind.Washer, it), Ref("w$it", "Washer $it"), tsMs = 1_100L + it) }.toTypedArray(),
        OrderEntry("packed", "packed", QueueStep.Packed, tsMs = 1_500),
    )
    private val cleaned = Order(
        "o22", number = 22, soldMs = 1_000, items = listOf(pairs(3)), machines = emptyList(),
        entries = listOf(moved("ready1", 2_000, "todo", null, shoe(1))),
    )
    private val mixed = Order(
        "o24", number = 24, soldMs = 1_000, items = washAndDry(2, 0).map { it.copy(line = 1) } + pairs(2, line = 2), machines = emptyList(),
        entries = packed.take(2) + moved("ready", 2_000, "todo", null, shoe(1, 2), shoe(2, 2)),
    )

    @Test
    fun f028_as4_1_an_order_that_is_all_ready_is_released_with_one_tap() = test(mixed.copy(entries = mixed.entries + packed.last())) {
        queue.show(QueueSheet.Steps(mixed.which))
        queue.release()
        done()

        assertEquals(Mark(QueueStep.Released), lastMark())
        assertEquals(Stage.Released, shown(mixed).now.stage)
    }

    @Test
    fun f028_as4_2_release_some_lists_the_loads_and_the_items() = test(mixed) {
        queue.show(QueueSheet.Steps(mixed.which))
        queue.releaseSome()

        assertEquals(QueueSheet.ReleaseSome(mixed.which), queue.state.value.sheet)
        assertEquals(listOf(listOf(load(1)), listOf(load(2)), listOf(shoe(1, 2)), listOf(shoe(2, 2))), shown(mixed).now.parcels.map { it.things })
        assertEquals(listOf(false, false, true, true), shown(mixed).now.parcels.map { it.isReady })
    }

    @Test
    fun f028_as4_3_what_is_ready_is_ticked() = test(cleaned) {
        queue.show(QueueSheet.Steps(cleaned.which))
        queue.release()

        assertEquals(QueueSheet.ReleaseSome(cleaned.which, setOf(shoe(1))), queue.state.value.sheet)
    }

    @Test
    fun f028_as4_4_one_pair_goes_home_and_the_others_stay() = test(cleaned) {
        release(shoe(1))
        done()

        val now = shown(cleaned).now
        assertEquals(listOf(shoe(2), shoe(3)), now.left)
        assertEquals(listOf(false, true, true), now.queues.single().things.map { it.isHere })
        assertEquals("the order is still in the queue", Stage.ToDo, now.stage)
        assertEquals("the first pair is done with", emptyList<ThingNow>(), now.thingsAt(shoes.id, READY))
    }

    @Test
    fun f028_as4_5_one_load_goes_home_out_of_its_machine_and_the_other_stays() = test(mixed) {
        release(load(1))
        queue.releaseEarly("Customer in a hurry")
        done()

        val now = shown(mixed).now
        assertEquals(listOf(RunState.Out, RunState.In), now.runs.map { it.state })
        assertEquals(listOf(true, false), now.loads.map { it.released != null })
        assertEquals(Stage.Washing, now.laundry?.stage)
        assertTrue("its machine is free", queue.state.value.othersIn("w1", Which(id = "other")).isEmpty())
        assertEquals(1, queue.state.value.othersIn("w2", Which(id = "other")).size)
    }

    @Test
    fun f028_as4_6_with_all_shoes_home_the_order_is_released_there_and_still_in_laundry() = test(mixed) {
        release(shoe(1, 2), shoe(2, 2))
        done()

        val state = queue.state.value
        assertEquals(1 to 0, state.count(null) to state.count(shoes))
        queue.choose(shoes.id)
        assertEquals(listOf(24L), queue.state.value.releasedByDay(1_000_000, "UTC").flatMap { it.second }.map { it.order.number })
        queue.choose(null)
        assertEquals(emptyList<Long>(), queue.state.value.releasedByDay(1_000_000, "UTC").flatMap { it.second }.map { it.order.number })
    }

    @Test
    fun f028_as4_7_a_picked_one_that_is_not_ready_needs_a_reason() = test(cleaned) {
        release(shoe(1), shoe(2))
        val picked = QueueSheet.ReleaseSome(cleaned.which, setOf(shoe(1), shoe(2)))
        assertEquals(QueueSheet.Release(cleaned.which, picked), queue.state.value.sheet)
        assertEquals("asked first", emptyList<Entry>(), kept())

        queue.releaseEarly("Customer in a hurry")
        done()

        assertEquals(Mark(QueueStep.Released, reason = "Customer in a hurry", things = listOf(shoe(1), shoe(2))), lastMark())
        assertTrue(shown(cleaned).now.releases.single().early)
    }

    @Test
    fun f028_as4_7_no_reason_is_asked_for_what_another_tablet_released() = test(cleaned) {
        release(shoe(2))
        assertTrue(queue.state.value.sheet is QueueSheet.Release)

        val gone = OrderEntry("gone", "gone", QueueStep.Released, tsMs = 3_000, things = listOf(shoe(2)))
        shop.hasInQueue(cleaned.copy(entries = cleaned.entries + gone), queues = ownQueues)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged, state.problem)
        assertEquals(QueueSheet.Steps(cleaned.which), state.sheet)
        assertEquals(listOf(shoe(1), shoe(3)), shown(cleaned).now.left)
        queue.releaseEarly("Customer in a hurry")
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f028_as4_8_the_whole_order_is_paid_at_its_first_release() = test(cleaned.copy(owedMinor = 45_000)) {
        release(shoe(1))

        val payment = queue.state.value.sheet as QueueSheet.Payment
        assertEquals(45_000L, payment.owedMinor)
        assertEquals(Mark(QueueStep.Released, things = listOf(shoe(1))), payment.release)
        assertEquals("asked first", emptyList<Entry>(), kept())
    }

    @Test
    fun f028_as4_9_a_release_put_back_brings_only_its_own_things() = test(cleaned) {
        release(shoe(1))
        val first = queue.state.first { !it.busy && it.orders.single().now.releases.size == 1 }.orders.single().now.releases.single()
        release(shoe(2))
        queue.releaseEarly("Customer in a hurry")
        queue.state.first { !it.busy && it.orders.single().now.releases.size == 2 }

        queue.show(QueueSheet.PutBack(cleaned.which, first.entry.key))
        queue.putBack("Wrong pair")
        val now = queue.state.first { !it.busy && it.orders.single().now.releases.size == 1 }.orders.single().now

        assertEquals(listOf(shoe(1), shoe(3)), now.left)
        assertEquals("as it was", READY, now.queues.single().things.first().step)
        assertEquals("Wrong pair", (kept().last() as Entry.StepUndone).reason)
    }

    @Test
    fun f028_as4_10_a_ready_one_goes_home_without_a_reason() = test(cleaned) {
        release(shoe(1))
        done()

        assertEquals(Mark(QueueStep.Released, things = listOf(shoe(1))), lastMark())
        assertFalse(shown(cleaned).now.releases.single().early)
    }

    @Test
    fun f028_as4_11_a_single_thing_is_released_as_before() {
        val single = cleaned.copy(items = listOf(pairs(1)), entries = emptyList())
        test(single) {
            queue.show(QueueSheet.Steps(single.which))
            queue.release()

            assertEquals("no list", QueueSheet.Release(single.which), queue.state.value.sheet)
        }
    }

    private fun release(vararg things: Thing) {
        val of = queue.state.value.orders.single().which
        queue.show(QueueSheet.Steps(of))
        queue.releaseSome()
        things.forEach { queue.tick(listOf(it)) }
        queue.releaseTicked()
    }

    private val Order.which get() = Which(id = id)

    private fun shown(order: Order) = queue.state.value.find(order.which)!!

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    private suspend fun lastMark(): Mark = (kept().last() as Entry.OrderMarked).steps.single()

    private suspend fun done(): QueueScreenState = queue.state.first { !it.busy && it.done != null }

    /** Without a connection, as a shop often is. */
    private fun test(vararg orders: Order, queues: List<ShopQueue> = ownQueues, body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.hasInQueue(*orders, queues = queues)
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == orders.size }
        shop.server.close()
        body()
    }
}
