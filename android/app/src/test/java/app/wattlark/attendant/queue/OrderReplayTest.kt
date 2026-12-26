package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Addition
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What its steps make of an order, over the examples that the server's tests read too (014 research R17). */
class OrderReplayTest {
    @Serializable
    private data class Examples(val orders: List<Example>, val photos: List<PhotoExample> = emptyList())

    @Serializable
    private data class PhotoExample(
        val what: String,
        val washes: Int,
        val dries: Int,
        val tracked: Boolean,
        @SerialName("sold_ms") val soldMs: Long,
        val entries: List<Made>,
        val at: List<PhotosAt>,
    )

    /** Whether the photos of each part could change at a time. */
    @Serializable
    private data class PhotosAt(val ms: Long, val laundry: Boolean, val services: Boolean)

    @Serializable
    private data class Example(
        val what: String,
        val washes: Int,
        val dries: Int,
        val tracked: Boolean = false,
        @SerialName("sold_ms") val soldMs: Long,
        val additions: List<Addition> = emptyList(),
        val entries: List<Made>,
        val runs: List<ExpectedRun>,
        val stage: String,
        @SerialName("since_ms") val sinceMs: Long,
        val laundry: ExpectedPart?,
        val services: ExpectedPart?,
        @SerialName("no_effect") val noEffect: List<Refused>,
        @SerialName("taken_back") val takenBack: List<Int>,
        val handled: Boolean,
    )

    @Serializable
    private data class Made(
        val id: Int,
        val submission: String,
        val position: Int,
        val step: QueueStep,
        val run: Run? = null,
        val machine: Int? = null,
        val reason: String? = null,
        val undoes: Int? = null,
        @SerialName("ts_ms") val tsMs: Long,
        @SerialName("arrived_ms") val arrivedMs: Long,
    ) {
        fun entry() = OrderEntry(
            id = "$id",
            key = submission,
            step = step,
            run = run,
            machine = machine?.let { Ref("$it", "Machine $it") },
            undoes = undoes?.toString(),
            tsMs = tsMs,
            reason = reason,
        )
    }

    @Serializable
    private data class ExpectedPart(
        val stage: String,
        @SerialName("since_ms") val sinceMs: Long,
        @SerialName("undoes_next") val undoesNext: Int?,
    )

    @Serializable
    private data class ExpectedRun(
        val kind: MachineKind,
        val no: Int,
        val state: String,
        val machine: Int? = null,
        @SerialName("put_in_ms") val putInMs: Long? = null,
        val reason: String? = null,
    )

    @Serializable
    private data class Refused(val id: Int, val why: String)

    private fun examples(file: String) = ApiJson.decodeFromString(Examples.serializer(), File("../../tests/fixtures/$file.json").readText())

    @Test
    fun f014_as2_10_each_order_is_in_the_stage_its_steps_say() {
        assertTrue(agreeing("queue_orders") > 50)
    }

    @Test
    fun f024_as8_7_what_is_added_makes_a_ready_service_go_on_and_nothing_else() {
        assertTrue(examples("queue_orders").orders.count { it.additions.isNotEmpty() } > 15)
        agreeing("queue_orders")
    }

    /** Made by the server's own test, tests/f021_generated.rs. */
    @Test
    fun f021_as4_3_generated_orders_with_both_parts_are_as_the_server_reads_them() {
        assertEquals(200, agreeing("queue_generated"))
    }

    @Test
    fun f021_as4_15_photos_can_change_until_the_work_of_their_part_starts() {
        val examples = examples("queue_orders").photos
        assertTrue(examples.size > 20)
        for (example in examples) {
            for (at in example.at) {
                val byThen = example.entries.filter { it.tsMs <= at.ms }.sortedBy { it.arrivedMs }.map { it.entry() }

                val now = replay(Sold(example.washes, example.dries, example.tracked, example.soldMs), emptyList(), byThen)

                assertEquals("${example.what}, laundry at ${at.ms}", at.laundry, now.photosOpen(OrderPart.Laundry))
                assertEquals("${example.what}, services at ${at.ms}", at.services, now.photosOpen(OrderPart.Services))
            }
        }
    }

    /** How many orders the file has, whose steps all make of them what it says. */
    private fun agreeing(file: String): Int {
        val examples = examples(file).orders
        for (example in examples) {
            val what = example.what
            // The server sends them in its own order; the app adds its own at the end.
            val sent = example.entries.sortedWith(compareBy({ it.arrivedMs }, { it.submission }, { it.position })).map { it.entry() }

            val now = replay(Sold(example.washes, example.dries, example.tracked, example.soldMs), example.additions, sent)

            assertEquals("$what: stage", example.stage, now.stage.wire)
            assertEquals("$what: since", example.sinceMs, now.sinceMs)
            assertEquals("$what: runs", example.runs, now.runs.map { it.expected() })
            assertEquals("$what: laundry", example.laundry, now.laundry?.expected())
            assertEquals("$what: services", example.services, now.services?.expected())
            assertEquals("$what: without effect", example.noEffect, now.outcomes.mapNotNull { (id, outcome) -> (outcome as? Outcome.NoEffect)?.let { Refused(id.toInt(), it.why.wire) } })
            assertEquals("$what: taken back", example.takenBack, now.outcomes.filterValues { it == Outcome.TakenBack }.keys.map { it.toInt() })
            assertEquals("$what: handled", example.handled, now.handled)
        }
        return examples.size
    }

    @Test
    fun f014_replay_a_run_that_was_not_sold_is_no_run_of_the_order() {
        val dry = OrderEntry("1", "s1", QueueStep.PutIn, run = Run(MachineKind.Dryer, 2), machine = Ref("9", "Dryer 9"), tsMs = 10)

        val now = replay(Sold(washes = 1, dries = 1, tracked = false, ms = 0), emptyList(), listOf(dry))

        assertEquals(Outcome.NoEffect(Why.NoSuchRun), now.outcomes["1"])
        assertTrue(now.runs.all { it.state == RunState.Waiting })
    }

    /** The examples of services alone, and of both parts, are there and read. */
    @Test
    fun f021_as4_3_each_part_of_an_order_has_its_own_stage() {
        val services = examples("queue_orders").orders.filter { it.tracked }

        assertTrue(services.any { it.washes + it.dries == 0 })
        assertTrue(services.any { it.laundry != null && it.laundry.stage != it.services?.stage })
        assertTrue(services.all { it.services != null })
    }

    private fun PartNow.expected() = ExpectedPart(stage.wire, sinceMs, undoesNext?.id?.toInt())

    private fun RunNow.expected() = ExpectedRun(run.kind, run.no, state.wire, machine?.id?.toInt(), putInMs, reason)

    private val Enum<*>.wire get() = name.replace(Regex("(?<!^)([A-Z])"), "_$1").lowercase()
}
