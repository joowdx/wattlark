package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.StepOfQueue

// The steps of a queue as they are now, and as they were at the time of a mark (028 research R3).

/** Stands for the id of a step where things are ready. */
const val READY = "ready"

/** What a shop has before the server says which: a mark or a service without a queue is of this one (028 research R4). */
val ORIGINAL_QUEUE = ShopQueue(
    id = "original",
    name = "Services",
    original = true,
    steps = listOf(StepOfQueue("original:first", "To do", place = 0), StepOfQueue("original", "In progress", place = 1)),
)

val List<ShopQueue>.original: ShopQueue get() = find { it.original } ?: ORIGINAL_QUEUE

/** One that the shop does not know has only its first step. */
fun List<ShopQueue>.named(id: String?): ShopQueue = if (id == null) original else find { it.id == id } ?: ShopQueue(id, name = "")

val ShopQueue.firstStep: String get() = steps.find { it.place == 0 }?.id ?: id

/** Those in use, the first one first. */
val ShopQueue.ownSteps: List<StepOfQueue> get() = steps.filter { it.removedMs == null }.sortedBy { it.place }.ifEmpty { listOf(StepOfQueue(firstStep, name = "")) }

/** [step] with the steps in use at [ms]: a removed one stands for the one before it. */
fun ShopQueue.then(step: String, ms: Long): String {
    var at = step
    // Each step goes back at most once, whatever the rows say.
    repeat(steps.size) {
        val gone = steps.find { it.id == at && it.removedMs != null && it.removedMs <= ms } ?: return at
        at = gone.beforeId ?: firstStep
    }
    return at
}

fun ShopQueue.now(step: String): String = then(step, Long.MAX_VALUE)

/** Among its steps, [READY] last. */
fun ShopQueue.placeOf(step: String): Int = if (step == READY) Int.MAX_VALUE else steps.find { it.id == step }?.place ?: 0

fun ShopQueue.nameOf(step: String): String = if (step == READY) "Ready" else steps.find { it.id == step }?.name.orEmpty()

/** Where a thing at [step] goes next; null when that is Ready. */
fun ShopQueue.stepAfter(step: String): StepOfQueue? = ownSteps.find { it.place > placeOf(now(step)) }

/** Null for [step] is that nothing is left. */
internal fun ShopQueue.stageAt(step: String?): Stage = when (step) {
    null -> Stage.Released
    READY -> Stage.Ready
    firstStep -> Stage.ToDo
    else -> Stage.InProgress
}
