package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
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

/** Giving the clothes back, and finding an order again (014 US3). */
class ReleaseTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    private val wash = Run(MachineKind.Washer, 1)
    private val washer1 = Ref("w1", "Washer 1")

    private val packed = order("o31", 31, "Ana", QueueStep.PutIn to 2_000, QueueStep.Packed to 3_000)
    private val washing = order("o32", 32, "Ben Santos", QueueStep.PutIn to 2_000).copy(items = washAndDry(1, 1))
    private val gone = order("o33", 33, "Santiago", QueueStep.PutIn to 2_000, QueueStep.Packed to 3_000, QueueStep.Released to 4_000).copy(machines = null)

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f014_as3_1_a_ready_order_is_released_with_one_tap_and_can_come_back() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(packed.which))

        queue.release()
        val state = recorded()

        assertEquals(listOf(Mark(QueueStep.Released)), (kept().single() as Entry.OrderMarked).steps)
        assertNull(state.orders.find { it.order.number == 31L })
        assertEquals(31L, state.released.first().order.number)

        queue.undo(state.done!!)
        queue.state.first { it.orders.any { shown -> shown.order.number == 31L } }
        assertEquals("Tapped by mistake", (kept().last() as Entry.StepUndone).reason)
    }

    @Test
    fun f014_as3_2_a_released_order_is_found_by_its_number_or_name() = test {
        queue.search("33")
        assertEquals(listOf(33L), found())
        queue.search("sant")
        assertEquals("the queue first", listOf(32L, 33L), found())
        queue.search("")
        assertEquals("only the queue without a search", listOf(32L, 31L), found())
        assertEquals(Stage.Released, queue.state.value.find(gone.which)?.now?.stage)
    }

    @Test
    fun f014_as3_3_an_order_that_is_not_ready_needs_a_reason() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))

        queue.release()
        assertEquals(QueueSheet.Release(washing.which), queue.state.value.sheet)
        assertEquals(emptyList<Entry>(), kept())

        queue.releaseEarly("Customer in a hurry")
        val state = recorded()

        assertEquals(listOf(Mark(QueueStep.Released, reason = "Customer in a hurry")), (kept().single() as Entry.OrderMarked).steps)
        assertEquals(Stage.Released, state.find(washing.which)?.now?.stage)
    }

    @Test
    fun f014_as3_4_a_dry_that_was_not_done_is_kept_with_the_reason() = test {
        shop.server.close()
        queue.show(QueueSheet.Release(washing.which))

        queue.releaseEarly("Customer in a hurry")

        val dry = recorded().find(washing.which)!!.now.runs.single { it.run.kind == MachineKind.Dryer }
        assertEquals(RunState.NotDone to "Customer in a hurry", dry.state to dry.reason)
    }

    @Test
    fun f014_as3_5_a_released_order_goes_back_where_it_was_for_a_reason() = test {
        shop.server.close()
        queue.show(QueueSheet.PutBack(gone.which, "o33-4000"))

        queue.putBack("Wrong bag")
        val state = queue.state.first { !it.busy && it.sheet == null }

        assertEquals(Entry.StepUndone(gone.which, after = "o33-4000", Which(id = "o33-4000"), "Wrong bag"), kept().single())
        assertEquals(Stage.Ready, state.orders.single { it.order.number == 33L }.now.stage)
    }

    @Test
    fun f014_as3_6_an_order_that_was_released_already_says_when() = test {
        shop.answerRecords("""{"message":"Released.","code":"already_released","released":{"ts_ms":9000,"by":"Carla"}}""", outcome = "refused")
        queue.show(QueueSheet.Steps(packed.which))

        queue.release()
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.AlreadyReleased(9_000, "Carla"), state.problem)
        assertEquals(emptyList<Entry>(), kept())
    }

    /** One wash, with these steps at their times. */
    private fun order(id: String, number: Long, name: String, vararg steps: Pair<QueueStep, Int>) = Order(
        id, number = number, name = name, soldMs = 1_000, items = washAndDry(1, 0),
        entries = steps.map { (step, ms) ->
            val putIn = step == QueueStep.PutIn
            OrderEntry("$id-$ms", "$id-$ms", step, wash.takeIf { putIn }, washer1.takeIf { putIn }, tsMs = ms.toLong())
        },
        machines = emptyList(),
    )

    private val Order.which get() = Which(id = id)

    private fun found() = queue.state.value.groups.flatMap { it.orders }.map { it.order.number }

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** After the step is on the tablet or the server. */
    private suspend fun recorded(): QueueScreenState = queue.state.first { !it.busy && it.done != null }

    private fun test(body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.hasInQueue(packed, washing)
        shop.hasReleased(gone)
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == 2 && it.released.size == 1 }
        body()
    }
}
