package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What its steps make of an order, over the examples that the server's tests read too (014 research R17). */
class OrderReplayTest {
    @Serializable
    private data class Examples(val orders: List<Example>, val photos: List<PhotoExample> = emptyList())

    @Serializable
    private data class ThingSold(val thing: Thing, val queues: List<String>)

    @Serializable
    private data class Added(@SerialName("ts_ms") val tsMs: Long, val to: Thing, val queues: List<String>, val runs: List<Thing> = emptyList(), val run: Thing? = null)

    @Serializable
    private data class PhotoExample(
        val what: String,
        val washes: Int,
        val dries: Int,
        @SerialName("sold_ms") val soldMs: Long,
        @SerialName("shop_queues") val queues: List<ShopQueue>,
        val things: List<ThingSold>,
        val entries: List<Made>,
        val at: List<PhotosAt>,
    )

    /** Whether the photos of the laundry could change at a time, and those of which items. */
    @Serializable
    private data class PhotosAt(val ms: Long, val laundry: Boolean, val open: List<Thing>)

    /** The generated ones are from before a shop made queues: a [tracked] one has one item in the first queue. */
    @Serializable
    private data class Example(
        val what: String,
        val washes: Int,
        val dries: Int,
        val tracked: Boolean = false,
        @SerialName("sold_ms") val soldMs: Long,
        @SerialName("shop_queues") val shopQueues: List<ShopQueue> = listOf(ORIGINAL_QUEUE),
        val things: List<ThingSold> = if (tracked) listOf(ThingSold(Thing(line = 1, piece = 1), listOf(ORIGINAL_QUEUE.id))) else emptyList(),
        val additions: List<Added> = emptyList(),
        val entries: List<Made>,
        val runs: List<ExpectedRun>,
        val stage: String,
        @SerialName("since_ms") val sinceMs: Long,
        val laundry: ExpectedPart?,
        val services: ExpectedPart? = null,
        val queues: List<ExpectedQueue>? = null,
        val releases: List<ExpectedRelease>? = null,
        @SerialName("no_effect") val noEffect: List<Refused>,
        @SerialName("taken_back") val takenBack: List<String>,
        val handled: Boolean,
    )

    @Serializable
    private data class Made(
        val id: String,
        val submission: String,
        val position: Int,
        val step: QueueStep,
        val run: Run? = null,
        val machine: String? = null,
        val reason: String? = null,
        val undoes: String? = null,
        @SerialName("queue_id") val queueId: String? = null,
        @SerialName("from_step_id") val fromStepId: String? = null,
        @SerialName("to_step_id") val toStepId: String? = null,
        @SerialName("step_name") val stepName: String? = null,
        val things: List<Thing>? = null,
        @SerialName("ts_ms") val tsMs: Long,
        @SerialName("arrived_ms") val arrivedMs: Long,
    ) {
        fun entry() = OrderEntry(
            id = id,
            key = submission,
            step = step,
            run = run,
            machine = machine?.let { Ref(it, "Machine $it") },
            undoes = undoes,
            tsMs = tsMs,
            reason = reason,
            queueId = queueId,
            fromStepId = fromStepId,
            toStepId = toStepId,
            stepName = stepName,
            things = things,
        )
    }

    @Serializable
    private data class ExpectedPart(
        val stage: String,
        @SerialName("since_ms") val sinceMs: Long,
        @SerialName("undoes_next") val undoesNext: String?,
        val loads: List<ExpectedLoad>? = null,
    )

    @Serializable
    private data class ExpectedLoad(val no: Int, val things: List<Thing>, val released: String?)

    @Serializable
    private data class ExpectedQueue(@SerialName("queue_id") val queueId: String, val step: String, @SerialName("since_ms") val sinceMs: Long, val things: List<ExpectedThing>)

    @Serializable
    private data class ExpectedThing(
        val thing: Thing,
        val step: String,
        @SerialName("since_ms") val sinceMs: Long,
        val by: String?,
        @SerialName("step_name") val stepName: String,
        @SerialName("undoes_next") val undoesNext: String?,
        val released: String?,
    )

    @Serializable
    private data class ExpectedRelease(val id: String, val ms: Long, val early: Boolean, val things: List<Thing>)

    @Serializable
    private data class ExpectedRun(
        val kind: MachineKind,
        val no: Int,
        val state: String,
        val machine: String? = null,
        @SerialName("put_in_ms") val putInMs: Long? = null,
        val reason: String? = null,
    )

    @Serializable
    private data class Refused(val id: String, val why: String)

    /** The ids there are numbers. */
    private val json = Json(ApiJson) { isLenient = true }

    private fun examples(file: String) = json.decodeFromString(Examples.serializer(), File("../../tests/fixtures/$file.json").readText())

    @Test
    fun f014_as2_10_each_order_is_in_the_stage_its_steps_say() {
        assertTrue(agreeing("queue_orders") > 150)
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

                val now = replay(Sold(example.washes, example.dries, example.things.sold(), example.queues, example.soldMs), emptyList(), byThen)

                assertEquals("${example.what}, laundry at ${at.ms}", at.laundry, now.laundryPhotosOpen)
                assertEquals("${example.what}, items at ${at.ms}", at.open, example.things.map { it.thing }.filter(now::photosOpen))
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
            val added = example.additions.map { extra -> Extra(extra.tsMs, extra.to, extra.queues, extra.runs.map(::run), extra.run?.let(::run)) }

            val now = replay(Sold(example.washes, example.dries, example.things.sold(), example.shopQueues, example.soldMs), added, sent)

            assertEquals("$what: stage", example.stage, now.stage.wire)
            assertEquals("$what: since", example.sinceMs, now.sinceMs)
            assertEquals("$what: runs", example.runs, now.runs.map { it.expected() })
            assertEquals("$what: laundry", example.laundry, now.laundry?.expected(now.loads.takeIf { example.laundry?.loads != null }))
            example.services?.let { assertEquals("$what: services", it.stage to it.sinceMs, now.queues.single().run { stage.wire to sinceMs }) }
            example.queues?.let { queues -> assertEquals("$what: queues", queues, now.queues.map { it.expected() }) }
            example.releases?.let { releases -> assertEquals("$what: releases", releases, now.releases.map { ExpectedRelease(it.entry.id, it.entry.tsMs, it.early, it.things) }) }
            assertEquals("$what: without effect", example.noEffect, now.outcomes.mapNotNull { (id, outcome) -> (outcome as? Outcome.NoEffect)?.let { Refused(id, it.why.wire) } })
            assertEquals("$what: taken back", example.takenBack, now.outcomes.filterValues { it == Outcome.TakenBack }.keys.toList())
            assertEquals("$what: handled", example.handled, now.handled)
        }
        return examples.size
    }

    @Test
    fun f014_replay_a_run_that_was_not_sold_is_no_run_of_the_order() {
        val dry = OrderEntry("1", "s1", QueueStep.PutIn, run = Run(MachineKind.Dryer, 2), machine = Ref("9", "Dryer 9"), tsMs = 10)

        val now = replay(Sold(washes = 1, dries = 1, things = emptyList(), queues = emptyList(), ms = 0), emptyList(), listOf(dry))

        assertEquals(Outcome.NoEffect(Why.NoSuchRun), now.outcomes["1"])
        assertTrue(now.runs.all { it.state == RunState.Waiting })
    }

    /** The examples of queues alone, and beside the laundry, are there and read. */
    @Test
    fun f021_as4_3_each_part_of_an_order_has_its_own_stage() {
        val withItems = examples("queue_orders").orders.filter { it.things.isNotEmpty() }

        assertTrue(withItems.any { it.washes + it.dries == 0 })
        assertTrue(withItems.any { it.laundry?.stage == "ready" && it.queues!!.any { queue -> queue.step !in setOf(READY, "released") } })
        assertTrue(withItems.any { it.queues!!.size > 1 })
    }

    private fun run(thing: Thing) = Run(thing.run!!, thing.no!!)

    private fun List<ThingSold>.sold() = map { SoldThing(it.thing, it.queues) }

    private fun PartNow.expected(loads: List<LoadNow>?) =
        ExpectedPart(stage.wire, sinceMs, undoesNext?.id, loads?.map { ExpectedLoad(it.no, it.things, it.released) })

    private fun QueuePart.expected() = ExpectedQueue(
        queue.id, step ?: "released", sinceMs,
        things.map { ExpectedThing(it.thing, it.step, it.sinceMs, it.by?.id, it.stepName, it.undoesNext?.id, it.released) },
    )

    private fun RunNow.expected() = ExpectedRun(run.kind, run.no, state.wire, machine?.id, putInMs, reason)

    private val Enum<*>.wire get() = name.replace(Regex("(?<!^)([A-Z])"), "_$1").lowercase()
}
