package app.wattlark.attendant.ui.queue

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.AddOnNames
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.addOnNames
import app.wattlark.attendant.queue.unmarked

/** What a row says of its order: what it is about, how it is and since when. [spoken] also has how far it is, which the heading shows, and all add-ons. */
class OrderWords(val names: List<String>, val addOns: AddOnNames, val lines: List<Said>, val spoken: List<String>) {
    constructor(stage: String, names: List<String>, addOns: AddOnNames, lines: List<Said>) :
        this(names, addOns, lines, listOf(stage) + names + addOns.all + lines.map { it.spoken })
}

/** Of [part], with how the other one is, or of all of it. */
@Composable
fun orderWords(order: ShownOrder, part: QueuePart?, shop: Shop, nowMs: Long): OrderWords {
    if (order.now.stage == Stage.Released) return releasedWords(order, part, nowMs, shop.timeZone)
    val addOns = order.order.addOnNames
    val laundry = order.now.laundry
    val services = order.now.services
    val stage = stringResource((part?.let(order.now::of)?.stage ?: order.now.stage).label).lowercase()
    if (services != null && (part == QueuePart.Services || laundry == null)) {
        val beside = laundry?.let { Said(stringResource(if (it.stage == Stage.Ready) R.string.queue_laundry_ready else R.string.queue_laundry_not_ready)) }
        return OrderWords(stage, serviceNames(order), addOns, listOfNotNull(serviceLine(services, nowMs, shop.timeZone), beside))
    }
    val beside = services?.let { Said(servicesBeside(order, it)) }
    return OrderWords(stage, soldNames(order, order.now.unmarked), addOns, laundryLines(order, nowMs) + listOfNotNull(beside))
}

@Composable
private fun releasedWords(order: ShownOrder, part: QueuePart?, nowMs: Long, timeZone: String): OrderWords {
    val at = releasedAt(order.now.sinceMs, nowMs, timeZone)
    val released = order.release?.by?.let { stringResource(R.string.queue_released_by, at, it) } ?: stringResource(R.string.queue_released, at)
    val laundry = if (part == QueuePart.Services) emptyList() else soldNames(order, order.now.runs)
    val services = if (part == QueuePart.Laundry) emptyList() else serviceNames(order)
    val addOns = order.order.addOnNames
    return OrderWords(laundry + services, addOns, listOf(Said(released)), spoken = listOf(released) + laundry + services + addOns.all)
}
