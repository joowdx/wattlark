package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.StepOfQueue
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
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The single items of an order go through the steps of their own queue (028 US3, US5). */
class OwnStepsTest {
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

    private val three = order("o22", 22, pairs(3))
    private val one = order("o23", 23, pairs(1))
    private val both = order("o24", 24, *washAndDry(1, 0).toTypedArray(), pairs(1, line = 2))

    @Test
    fun f028_as3_1_a_tab_for_each_queue_in_use_with_its_orders_by_its_steps() = test(both, one.at("cleaning")) {
        val state = queue.state.value
        assertEquals("the first queue is not in use", listOf("Shoes", "Ironing"), state.tabs.map { it.name })
        assertEquals(listOf(1, 2, 0), listOf(state.count(null), state.count(shoes), state.count(ironing)))

        queue.choose(shoes.id)

        assertEquals(listOf("To do" to listOf(24L), "Cleaning" to listOf(23L)), groups())
    }

    @Test
    fun f028_as3_2_one_item_goes_on_with_one_tap_through_the_owners_steps() = test(one) {
        val said = listOf("todo", "cleaning", "drying").map { step ->
            queue.serve(shown(one), shoes.id, step)
            queue.state.first { !it.busy && it.orders.single().now.queues.single().step != step }.done!!.to
        }

        assertEquals(listOf("Cleaning", "Drying", null), said)
        assertEquals(listOf("todo", "cleaning", "drying"), kept().map { (it as Entry.OrderMarked).steps.single().fromStepId })
        assertEquals(Mark(QueueStep.Finished, queueId = shoes.id, fromStepId = "drying", stepName = "Ready", things = listOf(shoe(1))), lastMark())
        assertEquals(Stage.Ready, shown(one).now.stage)
    }

    @Test
    fun f028_as3_3_the_last_step_of_one_item_is_taken_back() = test(three) {
        start(shoe(1), shoe(2))
        queue.show(QueueSheet.Steps(three.which))

        queue.undoStep(thing(three, 2))
        queue.state.first { !it.busy && step(three, 2) == "todo" }

        assertEquals(listOf(shoe(2)), (kept().last() as Entry.StepUndone).things)
        assertEquals(listOf("cleaning", "todo", "todo"), (1..3).map { step(three, it) })
        assertEquals("the order stays open", QueueSheet.Steps(three.which), queue.state.value.sheet)
    }

    @Test
    fun f028_as3_3_a_double_tap_in_the_opened_order_counts_once() = test(three) {
        suspend fun tap(does: QueueViewModel.() -> Unit) {
            queue.does()
            queue.state.first { !it.busy }
        }
        fun steps() = (1..3).map { step(three, it) }
        queue.show(QueueSheet.Steps(three.which))

        repeat(2) { tap { moveOn(shoes.id, thing(three, 1)) } }
        assertEquals(listOf("cleaning", "todo", "todo"), steps())

        tap { moveOn(shoes.id, thing(three, 2)) }
        assertEquals("another one goes on at once", listOf("cleaning", "cleaning", "todo"), steps())

        shop.tablet.elapsed += 500
        tap { moveOn(shoes.id, thing(three, 2)) }
        assertEquals("a later tap counts", listOf("cleaning", "drying", "todo"), steps())

        shop.tablet.elapsed += 500
        repeat(2) { tap { undoStep(thing(three, 2)) } }
        assertEquals(listOf("cleaning", "cleaning", "todo"), steps())
        assertEquals(4, kept().size)
    }

    @Test
    fun f028_as3_5_with_several_items_one_or_all_are_picked() = test(three) {
        queue.serve(shown(three), shoes.id, "todo")
        assertEquals(QueueSheet.WhichItem(three.which, shoes.id, "todo"), queue.state.value.sheet)
        assertEquals("asked first", emptyList<Entry>(), kept())

        queue.moveOn(listOf(shoe(2)))
        assertEquals("Shoe Cleaning 2" to "Cleaning", done().done!!.run { what to to })
        assertEquals(listOf("todo", "cleaning", "todo"), (1..3).map { step(three, it) })

        queue.serve(shown(three), shoes.id, "todo")
        queue.moveOn(listOf(shoe(1), shoe(3)))
        queue.state.first { !it.busy && step(three, 3) == "cleaning" }
        assertEquals(listOf(shoe(1), shoe(3)), lastMark().things)
    }

    @Test
    fun f028_as3_5_an_item_that_another_tablet_moved_is_not_moved_twice() = test(three) {
        queue.serve(shown(three), shoes.id, "todo")
        shop.hasInQueue(three.at("cleaning", shoe(1), shoe(2), shoe(3)), queues = ownQueues)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged, state.problem)
        assertEquals(QueueSheet.Steps(three.which), state.sheet)
        queue.moveOn(listOf(shoe(1)))
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f028_as3_7_what_is_marked_without_a_connection_shows_at_once_and_waits() = test(three) {
        start(shoe(3))

        assertEquals("cleaning", step(three, 3))
        assertEquals(1, shown(three).unsent.size)
    }

    @Test
    fun f028_as3_8_an_order_is_at_each_step_where_it_has_items() = test(three.at("cleaning", shoe(2))) {
        queue.choose(shoes.id)

        assertEquals(listOf("To do" to listOf(22L), "Cleaning" to listOf(22L)), groups())
        assertEquals(2, shown(three).now.thingsAt(shoes.id, "todo").size)
        assertEquals("one order", 1, queue.state.value.count(shoes))
    }

    @Test
    fun f028_as3_9_the_opened_order_says_of_each_item_its_step_who_and_when() = test(three.at("cleaning", shoe(2))) {
        val (first, second) = shown(three).now.queues.single().things
        assertEquals(listOf("todo", "cleaning"), listOf(first.step, second.step))
        assertEquals(listOf<Any?>("Cleaning", "Ben", 2_000L), listOf(second.stepName, second.by?.by, second.sinceMs))
        assertNull("nothing to take back", first.undoesNext)

        queue.show(QueueSheet.Steps(three.which))
        queue.moveOn(shoes.id, first)
        queue.state.first { !it.busy && step(three, 1) == "cleaning" }

        assertEquals("it stays open", QueueSheet.Steps(three.which), queue.state.value.sheet)
    }

    @Test
    fun f028_as5_1_items_of_a_removed_step_are_at_the_one_before_it() = test(three.at("drying", shoe(2)), queues = ownQueues.with(shoes.without("drying"))) {
        assertEquals("cleaning", step(three, 2))
        assertEquals("Cleaning", thing(three, 2).stepName)
    }

    @Test
    fun f028_as5_1_a_mark_made_before_the_step_was_removed_still_counts() = test(one.at("cleaning")) {
        queue.serve(shown(one), shoes.id, "cleaning")
        assertEquals("Drying", done().done!!.to)

        shop.hasInQueue(one.at("cleaning"), queues = ownQueues.with(shoes.without("drying")))
        queue.state.first { step(one, 1) == "cleaning" }

        queue.serve(shown(one), shoes.id, "cleaning")
        queue.state.first { !it.busy && step(one, 1) == READY }
    }

    @Test
    fun f028_as5_2_items_stay_where_they_are_when_steps_are_renamed_added_and_moved() {
        val other = shoes.copy(steps = listOf(StepOfQueue("todo", "To do", 0), StepOfQueue("drying", "Air", 1), StepOfQueue("cleaning", "Brushing", 2), StepOfQueue("lace", "Lacing", 3)))
        test(one.at("cleaning"), queues = ownQueues.with(other)) {
            queue.choose(shoes.id)
            assertEquals(listOf("Brushing" to listOf(23L)), groups())

            queue.serve(shown(one), shoes.id, "cleaning")

            assertEquals("Lacing", done().done!!.to)
        }
    }

    @Test
    fun f028_as5_4_an_old_order_of_a_removed_queue_still_says_its_name_and_steps() =
        test(one, queues = ownQueues.with(shoes.copy(hasServices = false, removedMs = 900_000))) {
            shop.hasReleased(three.at("cleaning", shoe(2)).let { it.copy(entries = it.entries + OrderEntry("gone", "gone", QueueStep.Released, tsMs = 3_000), machines = null) })
            queue.state.first { it.released.isNotEmpty() }

            queue.search("22")

            val part = queue.state.value.groups.single().orders.single().now.queues.single()
            assertEquals("Shoes", part.queue.name)
            assertEquals("Cleaning", part.things[1].stepName)
        }

    private fun List<ShopQueue>.with(queue: ShopQueue) = map { if (it.id == queue.id) queue else it }

    private fun ShopQueue.without(step: String) = copy(
        steps = steps.map { if (it.id == step) it.copy(removedMs = 900_000, beforeId = steps[steps.indexOf(it) - 1].id) else it },
    )

    private fun order(id: String, number: Long, vararg items: SoldItem) = Order(id, number = number, soldMs = 1_000, items = items.toList(), machines = emptyList())

    /** After Ben moved [things] there. */
    private fun Order.at(step: String, vararg things: Thing = arrayOf(shoe(1))) = copy(entries = listOf(moved("m1", 2_000, "todo", step, *things, by = "Ben")))

    private suspend fun start(vararg things: Thing) {
        queue.serve(shown(three), shoes.id, "todo")
        queue.moveOn(things.toList())
        done()
    }

    private fun thing(order: Order, piece: Int) = shown(order).now.queues.single { it.queue.id == shoes.id }.things[piece - 1]

    private fun step(order: Order, piece: Int) = thing(order, piece).step

    private fun groups() = queue.state.value.groups.map { group -> (group.step?.name ?: group.stage.name) to group.orders.map { it.order.number } }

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
