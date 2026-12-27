package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.StepOfQueue
import app.wattlark.attendant.api.Thing

/** A shop whose owner made queues for shoes and for ironing (028). */
val shoes = ShopQueue(
    "shoes", "Shoes", place = 2, hasServices = true,
    steps = listOf(StepOfQueue("todo", "To do", 0), StepOfQueue("cleaning", "Cleaning", 1), StepOfQueue("drying", "Drying", 2)),
)
val ironing = ShopQueue("ironing", "Ironing", place = 3, hasServices = true, steps = listOf(StepOfQueue("iron", "To iron", 0)))
val ownQueues = listOf(ORIGINAL_QUEUE.copy(place = 1), shoes, ironing)

fun pairs(quantity: Long, line: Int = 1) = SoldItem(ItemKind.Service, "Shoe Cleaning", quantity, tracked = true, line = line, queueId = shoes.id)

fun shoe(piece: Int, line: Int = 1) = Thing(line = line, piece = piece)

fun load(no: Int) = Thing(Run(MachineKind.Washer, no))

/** What a mark that moved [things] on to [to] of the shoes is, null for Ready. */
fun moved(id: String, ms: Long, from: String, to: String?, vararg things: Thing, by: String? = null) = OrderEntry(
    id, id, if (to == null) QueueStep.Finished else QueueStep.Started, tsMs = ms, by = by,
    queueId = shoes.id, fromStepId = from, toStepId = to, stepName = shoes.nameOf(to ?: READY), things = things.toList(),
)
