package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark

/**
 * Takes back everything that was recorded with the last step of [part]; null when there is nothing to take back.
 * A release needs a [reason], also right after it.
 */
internal fun ShownOrder.undo(part: QueuePart, reason: String? = BY_MISTAKE.takeIf { now.stage == Stage.Released }): Entry.StepUndone? =
    now.of(part)?.undoesNext?.let { Entry.StepUndone(which, after, which(it), reason) }

/** The one that [step] did something to; a release is of all that it has. */
internal fun ShownOrder.partOf(step: QueueStep): QueuePart =
    if (step == QueueStep.Started || step == QueueStep.Finished) QueuePart.Services else mainPart

private const val BY_MISTAKE = "Tapped by mistake"

internal fun ShownOrder.marked(marks: List<Mark>) = Entry.OrderMarked(which, after, marks)

internal fun ShownOrder.done(marks: List<Mark>): StepDone {
    val last = marks.last()
    return StepDone(order.number, last.step, (last.machine ?: machineOf(last.run))?.name)
}

private fun ShownOrder.machineOf(run: Run?) = now.runs.find { it.run == run }?.machine
