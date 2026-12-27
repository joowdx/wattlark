package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.queue.READY
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.ownSteps
import app.wattlark.attendant.queue.thingsAt

/** What of an order a row is about. */
sealed interface Listed {
    /** All of it, as of one that was sought. */
    data object Whole : Listed

    data object Laundry : Listed

    /** What it has at [step] of a queue, or everything there without one. */
    data class In(val queueId: String, val step: String?) : Listed
}

/** A step that the owner named; [at] counts from 0 in its queue. */
data class StepName(val name: String, val at: Int)

/** Orders that are listed together, the longest there first; without a [step] it is called as its [stage]. */
data class QueueGroup(val listed: Listed, val stage: Stage, val step: StepName?, val orders: List<ShownOrder>) {
    /** An order can be in several groups of a queue. */
    val key: String get() = step?.let { "$listed" } ?: stage.name
}

/** One group for each step where something is, by the owner's names, and then Ready (028 AS3-1, AS3-8). */
internal fun List<ShownOrder>.byStepOf(queue: ShopQueue): List<QueueGroup> {
    val steps = queue.ownSteps.mapIndexed { at, step -> Triple(step.id, if (at == 0) Stage.ToDo else Stage.InProgress, StepName(step.name, at)) }
    return (steps + Triple(READY, Stage.Ready, null)).map { (id, stage, name) ->
        val here = associateWith { it.now.thingsAt(queue.id, id) }.filterValues { it.isNotEmpty() }
        QueueGroup(Listed.In(queue.id, id), stage, name, here.entries.sortedBy { (_, things) -> things.minOf { it.sinceMs } }.map { it.key })
    }.filter { it.orders.isNotEmpty() }
}

internal fun List<ShownOrder>.byStage(listed: Listed, stageOf: (ShownOrder) -> Stage): List<QueueGroup> =
    groupBy(stageOf).map { (stage, orders) -> QueueGroup(listed, stage, step = null, orders) }

/** Whether all that is listed of it went home, with or without the rest. */
internal fun ShownOrder.isOut(listed: Listed): Boolean = when (listed) {
    Listed.Whole -> now.stage == Stage.Released
    Listed.Laundry -> now.laundry?.stage == Stage.Released
    is Listed.In -> now.partOf(listed.queueId).let { it != null && it.step == null }
}
