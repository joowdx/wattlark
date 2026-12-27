package app.wattlark.attendant.ui.queue

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.queue.AddOnNames
import app.wattlark.attendant.queue.QueuePart
import app.wattlark.attendant.queue.READY
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Single
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.addOnNames
import app.wattlark.attendant.queue.firstStep
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.singles
import app.wattlark.attendant.queue.singlesOf
import app.wattlark.attendant.queue.stepAfter
import app.wattlark.attendant.queue.thingsAt
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.quantityOf

/** What a row says of its order: what it is about, how it is and since when, and in [tags] what of it went home. [spoken] also has how far it is, which the heading shows, and all add-ons. */
class OrderWords(val names: List<String>, val addOns: AddOnNames, val lines: List<Said>, val tags: List<String>, val spoken: List<String>) {
    constructor(stage: String, names: List<String>, addOns: AddOnNames, lines: List<Said>, tags: List<String>) :
        this(names, addOns, lines, tags, listOf(stage) + names + addOns.all + lines.map { it.spoken } + tags)
}

/** The name of a step of [queue] on the screens; null is that nothing is left. */
@Composable
fun stepName(queue: ShopQueue, step: String?): String = when (step) {
    null -> stringResource(R.string.stage_released)
    READY -> stringResource(R.string.stage_ready)
    else -> queue.nameOf(step)
}

/** What the button says that takes something on from [step] (028 AS3-2). */
@Composable
fun nextLabel(queue: ShopQueue, step: String): String {
    if (step == READY) return stringResource(R.string.order_release)
    val next = queue.stepAfter(step) ?: return stringResource(R.string.service_done)
    return if (step == queue.firstStep) stringResource(R.string.service_start) else next.name
}

/** "2 × Shoe Cleaning", each name once. */
@Composable
private fun counted(singles: List<Single>): List<String> = singles.groupBy { it.item.name }.map { (name, same) -> quantityOf(same.size.toLong(), name) }

/** "1 of 3: Shoe Cleaning 2" for some of [all]. */
@Composable
private fun someOf(here: List<Single>, all: Int): List<String> {
    if (here.size == all) return counted(here)
    val names = here.groupBy { it.item.name }.map { (name, same) -> (listOf(name) + same.mapNotNull { it.number }.joinToString()).filter { it.isNotEmpty() }.joinToString(" ") }
    return listOf(stringResource(R.string.queue_some_of, here.size, all, names.joinToString()))
}

private val List<Single>.addOnNames get() = AddOnNames(flatMap { it.addOns }.map { it.itemName }.distinct())

/** One that was sought is told by its laundry, or without any there by what is furthest behind. */
private fun ShownOrder.toldBy(listed: Listed): Listed {
    if (listed != Listed.Whole || now.laundry.let { it != null && it.stage != Stage.Released }) return if (listed == Listed.Whole) Listed.Laundry else listed
    return now.queues.filter { it.step != null }.minByOrNull(QueuePart::stage)?.let { Listed.In(it.queue.id, it.step) } ?: Listed.Laundry
}

@Composable
fun orderWords(order: ShownOrder, listed: Listed, shop: Shop, nowMs: Long): OrderWords {
    if (order.isOut(listed)) return releasedWords(order, listed, nowMs, shop.timeZone)
    val by = order.toldBy(listed)
    val beside = besides(order, by).map { Said(it) }
    val tags = releasedTags(order, by)
    val whole = stringResource(order.now.stage.label).lowercase()
    if (by !is Listed.In) {
        val stage = if (listed == Listed.Whole) whole else order.now.laundry?.let { stringResource(it.stage.label).lowercase() } ?: whole
        return OrderWords(stage, soldNames(order, order.now.unmarked), order.order.addOnNames, laundryLines(order, nowMs) + beside, tags)
    }
    val part = checkNotNull(order.now.partOf(by.queueId))
    val here = order.now.thingsAt(by.queueId, by.step.orEmpty()).ifEmpty { part.here }
    val singles = order.order.singlesOf(here.map { it.thing })
    val since = Said(stringResource(R.string.service_since, formatShopTimeSince(here.minOf { it.sinceMs }, nowMs, shop.timeZone)))
    val stage = if (listed == Listed.Whole) whole else stepName(part.queue, by.step)
    return OrderWords(stage, someOf(singles, part.things.size), singles.addOnNames, listOf(since) + beside, tags)
}

/** "Shoes · Cleaning", for each other part that has something in the shop. */
@Composable
private fun besides(order: ShownOrder, told: Listed): List<String> {
    val laundry = order.now.laundry?.takeIf { told != Listed.Laundry && it.stage != Stage.Released }
    val queues = order.now.queues.filter { it.step != null && it.queue.id != (told as? Listed.In)?.queueId }
    return listOfNotNull(laundry?.let { stringResource(R.string.queue_beside, stringResource(R.string.part_laundry), stringResource(it.stage.label)) }) +
        queues.map { stringResource(R.string.queue_beside, it.queue.name, stepName(it.queue, it.step)) }
}

/** "1 of 3 released" of what the row is about, and "Shoes released" for all of another part (028 AS4-4, AS4-6). */
@Composable
internal fun releasedTags(order: ShownOrder, told: Listed): List<String> {
    if (order.now.stage == Stage.Released) return emptyList()
    val released = when (told) {
        is Listed.In -> order.now.partOf(told.queueId)?.things.orEmpty().map { !it.isHere }
        else -> order.now.loads.map { it.released != null }
    }
    val out = released.count { it }
    val some = if (out in 1 until released.size) stringResource(R.string.queue_some_released, out, released.size) else null
    val laundry = if (told != Listed.Laundry && order.isOut(Listed.Laundry)) stringResource(R.string.queue_all_released, stringResource(R.string.part_laundry)) else null
    val queues = order.now.queues.filter { it.step == null && it.queue.id != (told as? Listed.In)?.queueId }
    return listOfNotNull(some, laundry) + queues.map { stringResource(R.string.queue_all_released, it.queue.name) }
}

@Composable
private fun releasedWords(order: ShownOrder, listed: Listed, nowMs: Long, timeZone: String): OrderWords {
    val part = (listed as? Listed.In)?.let { order.now.partOf(it.queueId) }
    val singles = if (part == null) order.order.singlesOf(order.now.things) else order.order.singlesOf(part.things.map { it.thing })
    val runs = if (part == null) order.now.runs else emptyList()
    val things = part?.things?.map { it.thing }
    val release = order.now.releases.lastOrNull { release -> things == null && listed == Listed.Whole || release.things.any { if (things == null) it.isRun else it in things } }?.entry
    val at = releasedAt(release?.tsMs ?: order.now.sinceMs, nowMs, timeZone)
    val released = release?.by?.let { stringResource(R.string.queue_released_by, at, it) } ?: stringResource(R.string.queue_released, at)
    val names = soldNames(order, runs) + if (listed == Listed.Laundry) emptyList() else counted(singles)
    val addOns = if (part == null) order.order.addOnNames else singles.addOnNames
    val tags = releasedTags(order, listed)
    return OrderWords(names, addOns, listOf(Said(released)), tags, spoken = listOf(released) + names + addOns.all + tags)
}

/** What each of [things] is called: "Load 2", "Shoe Cleaning 1". */
@Composable
internal fun namesOf(order: ShownOrder, things: List<Thing>): List<String> {
    val loads = order.now.loads
    return loads.filter { load -> load.things.any { it in things } }.map { loadName(it.no.takeIf { loads.size > 1 }) } + order.order.singles.filter { it.thing in things }.map { it.label }
}

@Composable
internal fun loadName(no: Int?): String = if (no == null) stringResource(R.string.load_only) else stringResource(R.string.load_number, no)
