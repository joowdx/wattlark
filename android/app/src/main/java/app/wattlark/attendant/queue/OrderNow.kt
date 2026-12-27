package app.wattlark.attendant.queue

import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing

enum class RunState { Waiting, In, Out, NotDone }

/** Those of the laundry, those of the queues, and then those that both have. */
enum class Stage { ToWash, Washing, ToDry, Drying, ToFold, ToDo, InProgress, Ready, Released }

/** Why a step changed nothing. */
enum class Why {
    AlreadyPutIn, NotPutIn, NotInMachine, NotWaiting, RunsWaiting, Packed, Released, NotLast, NoSuchRun,
    NoService, AlreadyStarted, NotStarted, AlreadyFinished,
}

sealed interface Outcome {
    data object Stands : Outcome

    data object TakenBack : Outcome

    data class NoEffect(val why: Why) : Outcome
}

/** [putInMs] is when it was first put in a machine, [released] the id of the release that took it. */
data class RunNow(
    val run: Run,
    val state: RunState,
    val machine: Ref? = null,
    val putInMs: Long? = null,
    val reason: String? = null,
    val released: String? = null,
)

/** How far the laundry of an order is. An undo takes back everything recorded with [undoesNext]. */
data class PartNow(val stage: Stage, val sinceMs: Long, val undoesNext: OrderEntry?)

/**
 * A thing in one queue. [step] is where it is, or was when it was released, and [stepName] what that was called when it was
 * marked. [by] brought it there; [undoesNext] is what an undo takes back, null when it is out. [released] is the id of the
 * release that took it.
 */
data class ThingNow(
    val thing: Thing,
    val step: String,
    val stepName: String,
    val sinceMs: Long,
    val by: OrderEntry?,
    val undoesNext: OrderEntry?,
    val released: String?,
) {
    val isHere: Boolean get() = released == null
}

/** What an order has in one queue. [step] is the lowest of those in the shop, null once all are out. */
data class QueuePart(val queue: ShopQueue, val step: String?, val sinceMs: Long, val things: List<ThingNow>) {
    val here: List<ThingNow> get() = things.filter { it.isHere }

    val stage: Stage get() = queue.stageAt(step)
}

/** A release that stands; [early] when something of it was not ready. */
data class ReleaseNow(val entry: OrderEntry, val early: Boolean, val things: List<Thing>)

/** A wash with its dry. [released] is the id of the release that took the last of it. */
data class LoadNow(val no: Int, val runs: List<RunNow>, val released: String?) {
    val things: List<Thing> get() = runs.map { Thing(it.run) }
}

/**
 * [laundry] is null when no wash and no dry was sold; [queues] has one part for each queue that something was sold for, in
 * the order of the queues (028 research R5). [stage] is that of the part with the most left to do. [releases] are those that
 * stand, the first one made first. [runs] are the washes first, by number. [handled] says that a run was put in, the order
 * was packed or something left its first step, and that was not taken back. [outcomes] says by its id what came of each
 * entry, in the order they were made.
 */
data class OrderNow(
    val laundry: PartNow?,
    val queues: List<QueuePart>,
    val releases: List<ReleaseNow>,
    val stage: Stage,
    val sinceMs: Long,
    val runs: List<RunNow>,
    val handled: Boolean,
    val outcomes: Map<String, Outcome>,
) {
    /** The release that took the last thing; null while something is in the shop. */
    val release: ReleaseNow? get() = releases.lastOrNull()?.takeIf { stage == Stage.Released }

    /** Washes first, then each single item once. */
    val things: List<Thing> get() = runs.map { Thing(it.run) } + queues.flatMap { it.things }.map { it.thing }.distinct()

    /** Those that are still in the shop. */
    val left: List<Thing>
        get() = runs.filter { it.released == null }.map { Thing(it.run) } + queues.flatMap { it.here }.map { it.thing }.distinct()

    /** Paired by number: the last dry takes the washes that are left, the last wash the dries. */
    val loads: List<LoadNow>
        get() {
            val (washes, dries) = runs.partition { it.run.kind == MachineKind.Washer }
            val count = if (washes.isEmpty() || dries.isEmpty()) runs.size else minOf(washes.size, dries.size)
            return (1..count).map { no ->
                val of = runs.filter { minOf(it.run.no, count) == no }
                val out = of.mapNotNull { it.released }
                LoadNow(no, of, if (out.size < of.size) null else releases.lastOrNull { it.entry.id in out }?.entry?.id)
            }
        }

    fun partOf(queueId: String): QueuePart? = queues.find { it.queue.id == queueId }

    /** Whether it can go home without a reason: ready in each queue that it is in. */
    fun isReady(thing: Thing): Boolean =
        if (thing.isRun) laundry?.stage == Stage.Ready else queues.flatMap { it.things }.filter { it.thing == thing }.all { it.step == READY }

    /** Whether the photos of the laundry can still be changed: until its work starts (021 AS4-15). */
    val laundryPhotosOpen: Boolean get() = laundry != null && laundry.stage != Stage.Released && runs.all { it.putInMs == null }

    /** The same of one single item: while it is at the first step of each queue that it is in (028 research R5). */
    fun photosOpen(thing: Thing): Boolean =
        queues.flatMap { part -> part.things.filter { it.thing == thing }.map { it.isHere && it.step == part.queue.firstStep } }
            .let { open -> open.isNotEmpty() && open.all { it } }
}
