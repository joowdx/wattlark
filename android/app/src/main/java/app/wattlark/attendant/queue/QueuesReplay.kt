package app.wattlark.attendant.queue

import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing

/** What the mark of an app before 028 called its step. */
private const val IN_PROGRESS = "In progress"

/** The things of an order in each of its queues, while its standing steps are applied one after the other. */
internal class QueuesReplay(private val sold: Sold) {
    private data class Place(val step: String, val name: String? = null, val by: OrderEntry? = null)

    /** [last] is its last mark, and [whole] that this one named no things. [before] is where it was before Ready. */
    private data class Follow(
        val thing: Thing,
        val place: Place,
        val sinceMs: Long,
        val last: OrderEntry? = null,
        val whole: Boolean = false,
        val before: Place? = null,
        val released: String? = null,
    ) {
        val isHere get() = released == null

        fun goesTo(to: Place, ms: Long, whole: Boolean) = copy(place = to, sinceMs = ms, last = to.by, whole = whole, before = place)

        /** Back from Ready to where it was before. */
        fun goesBack(ms: Long) = if (before == null) this else copy(place = before, sinceMs = ms, before = null)
    }

    private data class Part(val queue: ShopQueue, val sinceMs: Long, val things: List<Follow>) {
        val here get() = things.filter { it.isHere }

        /** The step of those in the shop as it was at [ms]. */
        fun lowest(ms: Long): String? = here.map { queue.then(it.place.step, ms) }.minByOrNull(queue::placeOf)

        fun changing(which: (Follow) -> Boolean, change: (Follow) -> Follow) = copy(things = things.map { if (which(it)) change(it) else it })
    }

    private var parts = emptyList<Part>()

    /** What each mark moved. */
    val moved = mutableMapOf<String, List<Thing>>()

    val stages: List<Stage> get() = parts.map { it.queue.stageAt(it.lowest(Long.MAX_VALUE)) }

    val left: List<Thing> get() = parts.flatMap { it.here }.map { it.thing }.distinct()

    init {
        sold.things.forEach { (thing, queues) -> queues.forEach { enter(it, thing, sold.ms) } }
    }

    private fun replace(part: Part) {
        parts = parts.map { if (it.queue.id == part.queue.id) part else it }
    }

    /** [thing] is in [queueId] from [ms] on. It joins those that a mark without things moved together. */
    private fun enter(queueId: String, thing: Thing, ms: Long) {
        val queue = sold.queues.find { it.id == queueId } ?: return
        val new = Follow(thing, Place(queue.firstStep), ms)
        val part = parts.find { it.queue.id == queueId }
        if (part == null) {
            parts = (parts + Part(queue, ms, listOf(new))).sortedBy { sold.queues.indexOf(it.queue) }
        } else {
            replace(part.copy(things = part.things + (part.here.find { it.whole }?.copy(thing = thing) ?: new)))
        }
    }

    /** There is more to do for a single item: where it was ready, it is in the step before that again. */
    fun add(extra: Extra) {
        if (extra.to.isRun) return
        for (queueId in extra.queues) {
            val part = parts.find { it.queue.id == queueId }
            val known = part?.things?.find { it.thing == extra.to }
            val ready = (known ?: part?.here?.find { it.whole })?.takeIf { it.place.step == READY }
            if (part != null && ready != null) {
                fun isWith(it: Follow) = it.thing == ready.thing || ready.whole && it.whole && it.last == ready.last
                replace(part.changing({ it.isHere && it.place.step == READY && isWith(it) }) { it.goesBack(extra.ms) })
            }
            if (known == null) enter(queueId, extra.to, extra.ms)
        }
    }

    /** Moves what the mark names and that is at the step it comes from; says why when nothing is. */
    fun serve(each: Standing): Why? {
        val entry = each.entry
        val finishes = entry.step == QueueStep.Finished
        val part = parts.find { if (entry.queueId == null) it.queue.original else it.queue.id == entry.queueId } ?: return Why.NoService
        val queue = part.queue
        // In progress of the first queue has its id.
        val from = queue.then(entry.fromStepId ?: if (finishes) queue.id else queue.firstStep, entry.tsMs)
        val named = part.things.filter { (entry.things == null || it.thing in entry.things) && it.thing !in each.without }
        if (named.isEmpty()) return Why.NoService
        val here = named.filter { it.isHere }.associate { it.thing to queue.then(it.place.step, entry.tsMs) }
        val lowest = here.values.minOfOrNull(queue::placeOf) ?: return Why.Released
        val going = here.filterValues { it == from }.keys
        if (going.isEmpty()) {
            return when {
                lowest < queue.placeOf(from) -> Why.NotStarted
                finishes -> Why.AlreadyFinished
                else -> Why.AlreadyStarted
            }
        }
        val to = if (finishes) {
            Place(READY, entry.stepName ?: queue.nameOf(READY), entry)
        } else {
            Place(entry.toStepId ?: queue.id, entry.stepName ?: IN_PROGRESS, entry)
        }
        replace(part.changing({ it.thing in going }) { it.goesTo(to, entry.tsMs, whole = entry.things == null) })
        moved[entry.id] = going.toList()
        return null
    }

    fun release(id: String, taken: List<Thing>) {
        parts = parts.map { part -> part.changing({ it.isHere && it.thing in taken }) { it.copy(released = id) } }
    }

    fun releaseOf(thing: Thing): String? = of(thing).firstNotNullOfOrNull { it.released }

    fun isReady(thing: Thing): Boolean = of(thing).all { it.place.step == READY }

    private fun of(thing: Thing) = parts.mapNotNull { part -> part.things.find { it.thing == thing } }

    /** Those in the shop whose last step was recorded with [key]. */
    fun lastMovedBy(key: String): List<Thing> = parts.flatMap { it.here }.filter { it.last?.key == key }.map { it.thing }

    /** Does [what], and sees since when each queue is where it is then. */
    fun <T> at(ms: Long, what: () -> T): T {
        val before = parts.associate { it.queue.id to it.lowest(ms) }
        val done = what()
        parts = parts.map { if (it.queue.id in before && before[it.queue.id] != it.lowest(ms)) it.copy(sinceMs = ms) else it }
        return done
    }

    /** As they are read at the end, with the steps of now. */
    fun finished(): List<QueuePart> = parts.map { part ->
        QueuePart(part.queue, part.lowest(Long.MAX_VALUE), part.sinceMs, part.things.map { it.now(part.queue) })
    }

    private fun Follow.now(queue: ShopQueue): ThingNow {
        val step = queue.now(place.step)
        val name = place.name?.takeIf { step == place.step } ?: queue.nameOf(step)
        return ThingNow(thing, step, name, sinceMs, place.by, last.takeIf { isHere }, released)
    }
}
