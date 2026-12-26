package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Addition
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run

// What its steps have made of an order (014 research R2 to R4, 021 research R13). The server works out the same from the
// same entries, and both are tested over tests/fixtures/queue_orders.json.

/** What the first sale of an order sold: how many washes and dries, whether a [tracked] service, and when. */
data class Sold(val washes: Int, val dries: Int, val tracked: Boolean, val ms: Long)

enum class RunState { Waiting, In, Out, NotDone }

/** Those of the laundry, those of the services, and then those that both have. */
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

/** [putInMs] is when it was first put in a machine. */
data class RunNow(val run: Run, val state: RunState, val machine: Ref? = null, val putInMs: Long? = null, val reason: String? = null)

/** How far the laundry or the services of an order are. An undo takes back everything recorded with [undoesNext]. */
data class PartNow(val stage: Stage, val sinceMs: Long, val undoesNext: OrderEntry?)

/**
 * [laundry] is null when no wash and no dry was sold, [services] when no tracked service was (021 research R13).
 * [stage] is that of the part with the most left to do. [runs] are the washes first, by number.
 * [handled] says that a run was put in, the order was packed or its services were started, and that was not taken back.
 * [outcomes] says by its id what came of each entry, in the order they were made.
 */
data class OrderNow(
    val laundry: PartNow?,
    val services: PartNow?,
    val stage: Stage,
    val sinceMs: Long,
    val runs: List<RunNow>,
    val handled: Boolean,
    val outcomes: Map<String, Outcome>,
)

/** A part of an order whose work starts on its own; [Services] are the tracked ones. */
enum class OrderPart { Laundry, Services }

/** Whether the photos of what is in [part] can still be changed: until its work starts (021 AS4-15). */
fun OrderNow.photosOpen(part: OrderPart): Boolean = when (part) {
    OrderPart.Laundry -> laundry != null && laundry.stage != Stage.Released && runs.all { it.putInMs == null }
    OrderPart.Services -> services?.stage == Stage.ToDo
}

val Order.now: OrderNow
    get() {
        val sold = Sold(items.runNames(MachineKind.Washer).size, items.runNames(MachineKind.Dryer).size, items.any { it.hadService }, soldMs)
        return replay(sold, additions, entries)
    }

/**
 * Of two made at the same time, the one that comes first in [entries] arrived first. What was [added] after the sale
 * gives the services more to do, and does nothing to washes and dries (024 research R7).
 */
fun replay(sold: Sold, added: List<Addition>, entries: List<OrderEntry>): OrderNow {
    val sorted = entries.sortedBy { it.tsMs }
    var standing = emptyList<OrderEntry>()
    val undos = mutableMapOf<String, Outcome>()
    for (entry in sorted) {
        if (entry.step != QueueStep.Undo) {
            standing = standing + entry
            continue
        }
        val named = standing.firstOrNull { it.id == entry.undoes }?.key
        if (named != null && Replay(sold, added, standing).parts.any { it.undoesNext?.key == named }) {
            standing = standing.filterNot { it.key == named }
            undos[entry.id] = Outcome.Stands
        } else {
            undos[entry.id] = Outcome.NoEffect(Why.NotLast)
        }
    }
    val replayed = Replay(sold, added, standing)
    return OrderNow(
        laundry = replayed.laundry,
        services = replayed.services,
        stage = replayed.stage,
        sinceMs = replayed.sinceMs,
        runs = replayed.runs,
        handled = replayed.handled,
        outcomes = sorted.associate { it.id to (undos[it.id] ?: replayed.outcomes[it.id] ?: Outcome.TakenBack) },
    )
}

/** The parts of an order while its standing steps are applied one after the other. */
private class Replay(sold: Sold, added: List<Addition>, standing: List<OrderEntry>) {
    var runs = waiting(MachineKind.Washer, sold.washes) + waiting(MachineKind.Dryer, sold.dries)
        private set
    var sinceMs = sold.ms
        private set
    var handled = false
        private set
    val outcomes = mutableMapOf<String, Outcome>()
    private var packed = false
    private var released = false
    var laundry = if (runs.isEmpty()) null else PartNow(laundryStage(), sold.ms, undoesNext = null)
        private set
    var services = if (sold.tracked) PartNow(Stage.ToDo, sold.ms, undoesNext = null) else null
        private set
    val parts get() = listOfNotNull(laundry, services)

    /** An order is ready when each of its parts is. */
    val stage get() = parts.minOfOrNull { it.stage } ?: Stage.Ready

    init {
        val times = added.filter { it.tracked }.map { it.tsMs }.sorted()
        var from = Long.MIN_VALUE
        for (entry in standing) {
            times.filter { it in from..<entry.tsMs }.forEach(::add)
            from = maxOf(from, entry.tsMs)
            take(entry)
        }
        times.filter { it >= from }.forEach(::add)
    }

    /** The services have more to do from [ms] on: those that were done go on, and an order without any gets them. */
    private fun add(ms: Long) {
        val before = stage
        if (before == Stage.Released) return
        val now = services
        services = when (now?.stage) {
            null -> PartNow(Stage.ToDo, ms, undoesNext = null)
            Stage.Ready -> now.copy(stage = Stage.InProgress, sinceMs = ms)
            else -> now
        }
        if (stage != before) sinceMs = ms
    }

    private fun waiting(kind: MachineKind, count: Int) = (1..count).map { RunNow(Run(kind, it), RunState.Waiting) }

    private fun take(entry: OrderEntry) {
        val before = stage
        val why = whyNot(entry)
        if (why == null) {
            apply(entry)
            follow(entry)
        }
        if (stage != before) sinceMs = entry.tsMs
        outcomes[entry.id] = why?.let { Outcome.NoEffect(it) } ?: Outcome.Stands
    }

    /** Null when [entry] does something. */
    private fun whyNot(entry: OrderEntry): Why? {
        val step = entry.step
        return when {
            step == QueueStep.Named -> null
            step == QueueStep.Undo -> Why.NotLast
            released -> Why.Released
            step == QueueStep.Released -> null
            step == QueueStep.Started || step == QueueStep.Finished -> whyNotServed(step)
            step == QueueStep.Packed && runs.isEmpty() -> Why.NoSuchRun
            packed && (step == QueueStep.Packed || step == QueueStep.PutIn) -> Why.Packed
            step == QueueStep.Packed -> Why.RunsWaiting.takeIf { runs.any { it.state == RunState.Waiting } }
            else -> {
                val now = runs.firstOrNull { it.run == entry.run }
                if (now == null) Why.NoSuchRun else now.whyNot(step)
            }
        }
    }

    private fun whyNotServed(step: QueueStep): Why? = when (services?.stage) {
        null -> Why.NoService
        Stage.ToDo -> Why.NotStarted.takeIf { step == QueueStep.Finished }
        Stage.InProgress -> Why.AlreadyStarted.takeIf { step == QueueStep.Started }
        else -> if (step == QueueStep.Started) Why.AlreadyStarted else Why.AlreadyFinished
    }

    private fun apply(entry: OrderEntry) {
        runs = runs.map { if (it.run == entry.run) it.after(entry) else it }
        when (entry.step) {
            QueueStep.PutIn -> {
                handled = true
                entry.run?.let(::takeOutWashesBefore)
            }
            QueueStep.Packed -> {
                packed = true
                handled = true
                takeOut { true }
            }
            QueueStep.Released -> {
                released = true
                runs = runs.map { if (it.state == RunState.Waiting) it.copy(state = RunState.NotDone, reason = entry.reason) else it }
                takeOut { true }
            }
            QueueStep.Started -> handled = true
            else -> Unit
        }
    }

    /** Moves the parts that [entry] did something to: a release is of both. */
    private fun follow(entry: OrderEntry) {
        when (entry.step) {
            QueueStep.Named -> Unit
            QueueStep.Started -> services = services?.moved(entry, Stage.InProgress)
            QueueStep.Finished -> services = services?.moved(entry, Stage.Ready)
            QueueStep.Released -> {
                laundry = laundry?.moved(entry, Stage.Released)
                services = services?.moved(entry, Stage.Released)
            }
            else -> laundry = laundry?.moved(entry, laundryStage())
        }
    }

    private fun PartNow.moved(entry: OrderEntry, to: Stage) = PartNow(to, if (to == stage) sinceMs else entry.tsMs, undoesNext = entry)

    /** A dry follows the wash of its number; the last one also follows every wash after that (R3). */
    private fun takeOutWashesBefore(dry: Run) {
        if (dry.kind != MachineKind.Dryer) return
        val last = runs.count { it.run.kind == MachineKind.Dryer }
        takeOut { it.kind == MachineKind.Washer && (it.no == dry.no || dry.no == last && it.no > dry.no) }
    }

    private fun takeOut(which: (Run) -> Boolean) {
        runs = runs.map { if (it.state == RunState.In && which(it.run)) it.copy(state = RunState.Out) else it }
    }

    /** The earliest stage with something to do. */
    private fun laundryStage() = when {
        packed -> Stage.Ready
        has(MachineKind.Washer, RunState.Waiting) -> Stage.ToWash
        has(MachineKind.Washer, RunState.In) -> Stage.Washing
        has(MachineKind.Dryer, RunState.Waiting) -> Stage.ToDry
        has(MachineKind.Dryer, RunState.In) -> Stage.Drying
        else -> Stage.ToFold
    }

    private fun has(kind: MachineKind, state: RunState) = runs.any { it.run.kind == kind && it.state == state }
}

private fun RunNow.whyNot(step: QueueStep): Why? = when (step) {
    QueueStep.PutIn -> Why.AlreadyPutIn.takeUnless { state == RunState.Waiting || state == RunState.NotDone }
    QueueStep.Move -> Why.NotPutIn.takeIf { putInMs == null }
    QueueStep.TakeOut, QueueStep.StillIn -> Why.NotInMachine.takeUnless { state == RunState.In }
    QueueStep.NotDone -> Why.NotWaiting.takeUnless { state == RunState.Waiting }
    else -> null
}

private fun RunNow.after(entry: OrderEntry): RunNow = when (entry.step) {
    QueueStep.PutIn -> RunNow(run, RunState.In, entry.machine, putInMs = entry.tsMs)
    QueueStep.Move -> copy(machine = entry.machine)
    QueueStep.TakeOut -> copy(state = RunState.Out)
    QueueStep.NotDone -> copy(state = RunState.NotDone, reason = entry.reason)
    else -> this
}
