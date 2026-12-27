package app.wattlark.attendant.queue

import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Thing

// What its steps have made of an order (014 research R2 to R4, 028 research R3 to R7). The server works out the same from
// the same entries, and both are tested over tests/fixtures/queue_orders.json.

/** An entry that counts, but for the things that were taken back. */
internal data class Standing(val entry: OrderEntry, val without: Set<Thing> = emptySet())

/** Of two made at the same time, the one that comes first in [entries] arrived first. */
fun replay(sold: Sold, added: List<Extra>, entries: List<OrderEntry>): OrderNow {
    val sorted = entries.sortedBy { it.tsMs }
    var standing = emptyList<Standing>()
    val undos = mutableMapOf<String, Outcome>()
    for (entry in sorted) {
        if (entry.step != QueueStep.Undo) {
            standing = standing + Standing(entry)
            continue
        }
        val left = Replay(sold, added, standing).without(entry)
        undos[entry.id] = if (left == null) Outcome.NoEffect(Why.NotLast) else Outcome.Stands
        standing = left ?: standing
    }
    val replayed = Replay(sold, added, standing)
    return OrderNow(
        laundry = replayed.laundry,
        queues = replayed.queues.finished(),
        releases = replayed.releases,
        stage = replayed.stage,
        sinceMs = replayed.sinceMs,
        runs = replayed.runs,
        handled = replayed.handled,
        outcomes = sorted.associate { it.id to (undos[it.id] ?: replayed.outcomes[it.id] ?: Outcome.TakenBack) },
    )
}

/** The parts of an order while its standing steps are applied one after the other. */
private class Replay(sold: Sold, private val added: List<Extra>, private val standing: List<Standing>) {
    var runs = waiting(MachineKind.Washer, sold.washes) + waiting(MachineKind.Dryer, sold.dries)
        private set
    var sinceMs = sold.ms
        private set
    var handled = false
        private set
    val outcomes = mutableMapOf<String, Outcome>()
    var releases = emptyList<ReleaseNow>()
        private set
    val queues = QueuesReplay(sold)
    private var packed = false
    var laundry = if (runs.isEmpty()) null else PartNow(laundryStage(), sold.ms, undoesNext = null)
        private set

    /** An order is ready when each of its parts is. */
    val stage get() = (listOfNotNull(laundry?.let { laundryStage() }) + queues.stages).minOrNull() ?: Stage.Ready

    init {
        val extras = ArrayDeque(added.sortedBy { it.ms })
        for (each in standing) {
            while (extras.isNotEmpty() && extras.first().ms < each.entry.tsMs) add(extras.removeAt(0))
            take(each)
        }
        extras.forEach(::add)
    }

    private fun waiting(kind: MachineKind, count: Int) = (1..count).map { RunNow(Run(kind, it), RunState.Waiting) }

    /** What stands without what [undo] takes back: a release, or the last step of the laundry or of a thing in the shop. */
    fun without(undo: OrderEntry): List<Standing>? {
        val named = standing.find { it.entry.id == undo.undoes }?.entry?.key ?: return null
        if (releases.any { it.entry.key == named }) return standing.filterNot { it.entry.key == named }
        val ofLaundry = undo.things == null && laundry?.undoesNext?.key == named
        val last = queues.lastMovedBy(named).filter { undo.things == null || it in undo.things }
        if (!ofLaundry && last.isEmpty()) return null
        return standing.mapNotNull { each ->
            val entry = each.entry
            when {
                entry.key != named -> each
                entry.step != QueueStep.Started && entry.step != QueueStep.Finished -> each.takeIf { undo.things != null }
                else -> {
                    val less = each.copy(without = each.without + last)
                    val of = entry.things.takeIf { undo.things != null } ?: queues.moved[entry.id].orEmpty()
                    less.takeIf { of.any { it !in less.without } }
                }
            }
        }
    }

    private fun take(each: Standing) {
        val entry = each.entry
        val why = at(entry.tsMs) { whyNot(each).also { if (it == null) follow(entry) } }
        outcomes[entry.id] = why?.let { Outcome.NoEffect(it) } ?: Outcome.Stands
    }

    private fun add(extra: Extra) = at(extra.ms) { if (!isGone(extra)) queues.add(extra) }

    /** Whether what [extra] was added to is out, or all that the order had. */
    private fun isGone(extra: Extra): Boolean {
        val own = if (extra.to.isRun) null else queues.releaseOf(extra.to)
        return own != null || runs.any { it.released != null && extra.isWith(Thing(it.run)) } || releases.isNotEmpty() && left().isEmpty()
    }

    /** The washes and dries that are added after [ms] to something of [taken], or once nothing else is left: they are out with it. */
    private fun laterRuns(ms: Long, taken: List<Thing>, left: List<Thing>): List<Thing> {
        val later = added.filter { it.ms >= ms }
        val noneLeft = later.flatMap { it.runs }.map { Thing(it) }.containsAll(left)
        return later.filter { extra -> noneLeft || taken.any { extra.isWith(it) } }.flatMap { it.runs }.map { Thing(it) }.filter { it in left }
    }

    /** Does [what], and sees since when the order and its queues are where they are then. */
    private fun <T> at(ms: Long, what: () -> T): T {
        val before = stage
        val done = queues.at(ms, what)
        if (stage != before) sinceMs = ms
        return done
    }

    /** Does what [each] says, or says why that does nothing. */
    private fun whyNot(each: Standing): Why? {
        val entry = each.entry
        return when {
            entry.step == QueueStep.Named -> null
            entry.step == QueueStep.Undo -> Why.NotLast
            stage == Stage.Released -> Why.Released
            entry.step == QueueStep.Released -> release(entry)
            entry.step == QueueStep.Started || entry.step == QueueStep.Finished -> queues.serve(each).also { if (it == null) handled = true }
            else -> whyNotWashed(entry).also { if (it == null) wash(entry) }
        }
    }

    private fun whyNotWashed(entry: OrderEntry): Why? {
        val step = entry.step
        val now = runs.find { it.run == entry.run }
        return when {
            step == QueueStep.Packed && runs.isEmpty() -> Why.NoSuchRun
            packed && (step == QueueStep.Packed || step == QueueStep.PutIn) -> Why.Packed
            step == QueueStep.Packed -> Why.RunsWaiting.takeIf { runs.any { it.state == RunState.Waiting } }
            now == null -> Why.NoSuchRun
            now.released != null -> Why.Released
            else -> now.whyNot(step)
        }
    }

    private fun wash(entry: OrderEntry) {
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
            else -> Unit
        }
    }

    private fun left(): List<Thing> = runs.filter { it.released == null }.map { Thing(it.run) } + queues.left

    /** Takes the things of [entry] out, or all that is left. */
    private fun release(entry: OrderEntry): Why? {
        val (named, left) = left().partition { entry.things == null || it in entry.things }
        if (named.isEmpty()) return Why.Released
        val early = !named.all { if (it.isRun) laundryStage() == Stage.Ready else queues.isReady(it) }
        val taken = named + laterRuns(entry.tsMs, named, left)
        takeOut { Thing(it) in taken }
        runs = runs.map { now ->
            when {
                Thing(now.run) !in taken -> now
                now.state == RunState.Waiting -> now.copy(state = RunState.NotDone, reason = entry.reason, released = entry.id)
                else -> now.copy(released = entry.id)
            }
        }
        queues.release(entry.id, taken)
        releases = releases + ReleaseNow(entry, early, taken)
        return null
    }

    /** [entry] did something to the laundry, unless it is about something else. */
    private fun follow(entry: OrderEntry) {
        val now = laundry ?: return
        val stage = laundryStage()
        val undoesNext = when (entry.step) {
            QueueStep.Named, QueueStep.Undo, QueueStep.Started, QueueStep.Finished -> return
            QueueStep.Released -> if (stage == Stage.Released && now.stage != stage) entry else now.undoesNext
            else -> entry
        }
        laundry = PartNow(stage, if (stage == now.stage) now.sinceMs else entry.tsMs, undoesNext)
    }

    /** A dry follows the wash of its number; the last one also follows every wash after that (R3). */
    private fun takeOutWashesBefore(dry: Run) {
        if (dry.kind != MachineKind.Dryer) return
        val last = runs.count { it.run.kind == MachineKind.Dryer }
        takeOut { it.kind == MachineKind.Washer && (it.no == dry.no || dry.no == last && it.no > dry.no) }
    }

    private fun takeOut(which: (Run) -> Boolean) {
        runs = runs.map { if (it.state == RunState.In && which(it.run)) it.copy(state = RunState.Out) else it }
    }

    /** The earliest stage with something to do, of what is still in the shop. */
    private fun laundryStage() = when {
        runs.none { it.released == null } -> Stage.Released
        packed -> Stage.Ready
        has(MachineKind.Washer, RunState.Waiting) -> Stage.ToWash
        has(MachineKind.Washer, RunState.In) -> Stage.Washing
        has(MachineKind.Dryer, RunState.Waiting) -> Stage.ToDry
        has(MachineKind.Dryer, RunState.In) -> Stage.Drying
        else -> Stage.ToFold
    }

    private fun has(kind: MachineKind, state: RunState) = runs.any { it.released == null && it.run.kind == kind && it.state == state }
}

/** Whether it was added to [thing], or to the single item that is this wash or dry. */
private fun Extra.isWith(thing: Thing) = to == thing || run?.let { Thing(it) } == thing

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
