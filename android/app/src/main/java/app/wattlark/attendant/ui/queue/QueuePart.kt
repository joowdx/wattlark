package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.queue.OrderNow
import app.wattlark.attendant.queue.PartNow
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage

/** The two lists of the queue: an order is in each that it has something for (021 FR-014). */
enum class QueuePart { Laundry, Services }

fun OrderNow.of(part: QueuePart): PartNow? = when (part) {
    QueuePart.Laundry -> laundry
    QueuePart.Services -> services
}

val ShownOrder.parts: List<QueuePart> get() = QueuePart.entries.filter { now.of(it) != null }

/** The one that a step of the whole order is told by. */
val ShownOrder.mainPart: QueuePart get() = if (now.laundry == null) QueuePart.Services else QueuePart.Laundry

/** What is done next about the services of an order, from its row and in the opened order. */
enum class ServiceAction { Start, Done, Release, ReleaseNow }

val ShownOrder.nextService: ServiceAction?
    get() = when (now.services?.stage) {
        Stage.ToDo -> ServiceAction.Start
        Stage.InProgress -> ServiceAction.Done
        Stage.Ready -> if (now.stage == Stage.Ready) ServiceAction.Release else ServiceAction.ReleaseNow
        else -> null
    }
