package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.queue.ORIGINAL_QUEUE
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.parcels
import app.wattlark.attendant.queue.singlesOf
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark

private const val BY_MISTAKE = "Tapped by mistake"

/** Takes back [entry] with everything that was recorded with it, or only for [things]. A release needs a [reason], also right after it. */
internal fun ShownOrder.undo(
    entry: OrderEntry,
    things: List<Thing>? = null,
    reason: String? = BY_MISTAKE.takeIf { entry.step == QueueStep.Released },
) = Entry.StepUndone(which, after, which(entry), reason, things)

/** The last step of its laundry; a release is taken back where it is told. */
internal val ShownOrder.laundryUndo: OrderEntry? get() = now.laundry?.undoesNext?.takeUnless { it.step == QueueStep.Released }

/** What takes back [mark], which was just recorded. */
internal fun ShownOrder.undoOf(mark: Mark): Entry.StepUndone? = when (mark.step) {
    QueueStep.Started, QueueStep.Finished -> now.partOf(mark.queueId.orEmpty())?.things?.find { it.thing in mark.things.orEmpty() }?.undoesNext
    QueueStep.Released -> now.releases.lastOrNull()?.entry
    else -> laundryUndo
}?.let { undo(it) }

internal fun ShownOrder.marked(marks: List<Mark>) = Entry.OrderMarked(which, after, marks.map { it.known })

/** Until the server has told its queues, a step has no names that it would know, as before 028. */
private val Mark.known: Mark
    get() = if (queueId == ORIGINAL_QUEUE.id) copy(queueId = null, fromStepId = null, toStepId = null, stepName = null, things = null) else this

internal fun ShownOrder.done(marks: List<Mark>): StepDone {
    val last = marks.last()
    val things = last.things
    return StepDone(
        order.number,
        last.step,
        (last.machine ?: machineOf(last.run))?.name,
        what = things?.singleOrNull()?.let { order.singlesOf(listOf(it)).firstOrNull()?.label },
        count = things?.let { some -> if (last.step == QueueStep.Released) now.parcels.count { it.things.all(some::contains) } else some.size },
        to = last.stepName.takeIf { last.toStepId != null },
    )
}

private fun ShownOrder.machineOf(run: Run?) = now.runs.find { it.run == run }?.machine
