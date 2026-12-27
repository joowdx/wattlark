package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.QueuePart
import app.wattlark.attendant.queue.READY
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Single
import app.wattlark.attendant.queue.ThingNow
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.ownSteps
import app.wattlark.attendant.queue.singles
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.RoundButton
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.quantityOf
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/** What the opened order has in one queue: how far it is, and each single item with who marked it, its next step and the way back (028 AS3-9). */
@Composable
internal fun QueueOfOrder(
    order: ShownOrder,
    part: QueuePart,
    enabled: Boolean,
    nowMs: Long,
    timeZone: String,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    viewModel: QueueViewModel,
) = Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
    Text(part.queue.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.semantics { heading() })
    StepTrack(part)
    val singles = order.order.singles
    part.things.forEach { thing ->
        val single = singles.find { it.thing == thing.thing } ?: return@forEach
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
            SoldPicture(listOf(single.pictured), pictures, photos, size = 48.dp)
            Column(modifier = Modifier.weight(1f)) {
                SingleName(single)
                Text(thingLine(order, part, thing, nowMs, timeZone), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
            }
            if (thing.isHere) ThingSteps(part, thing, single.label, enabled, viewModel)
        }
    }
}

/** With what is done to it as well. */
@Composable
internal fun SingleName(single: Single) {
    Text(single.label, style = MaterialTheme.typography.titleSmall)
    val with = single.addOns.groupBy { it.itemName }.map { (name, same) -> quantityOf(same.sumOf { it.quantity }, name) }
    if (with.isNotEmpty()) Text(with.joinToString(), style = MaterialTheme.typography.bodySmall)
}

/** The way back, then the next step, in one line. Several rows have the same buttons, so each says what it is for. */
@Composable
private fun ThingSteps(part: QueuePart, thing: ThingNow, label: String, enabled: Boolean, viewModel: QueueViewModel) =
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (thing.undoesNext != null) {
            val undo = stringResource(R.string.thing_undo, markedAs(part, thing))
            RoundButton(R.drawable.ic_undo, stringResource(R.string.order_for, undo, label), { viewModel.undoStep(thing) }, enabled = enabled)
        }
        if (thing.step != READY) {
            val next = nextLabel(part.queue, thing.step)
            val spoken = stringResource(R.string.order_for, next, label)
            PillButton(next, { viewModel.moveOn(part.queue.id, thing) }, Modifier.widthIn(min = 96.dp).semantics { contentDescription = spoken }, enabled)
        }
    }

/** As its step was called when it was marked. */
@Composable
private fun markedAs(part: QueuePart, thing: ThingNow): String =
    if (thing.step == READY) stringResource(R.string.stage_ready) else thing.stepName.ifEmpty { part.queue.nameOf(thing.step) }

@Composable
private fun thingLine(order: ShownOrder, part: QueuePart, thing: ThingNow, nowMs: Long, timeZone: String): String {
    val release = order.now.releases.find { it.entry.id == thing.released }?.entry
    if (release != null) {
        val at = releasedAt(release.tsMs, nowMs, timeZone)
        return release.by?.let { stringResource(R.string.queue_released_by, at, it) } ?: stringResource(R.string.queue_released, at)
    }
    val step = markedAs(part, thing)
    val mark = thing.by ?: return step
    val since = formatShopTimeSince(mark.tsMs, nowMs, timeZone)
    return mark.by?.let { stringResource(R.string.thing_since_by, step, since, it) } ?: stringResource(R.string.thing_since, step, since)
}

private const val MANY_STEPS = 5

/** All steps in a row, lit where something is; with many of them only those have their name. */
@Composable
private fun StepTrack(part: QueuePart) {
    val steps: List<String?> = part.queue.ownSteps.map { it.id } + READY + null
    val counts = steps.map { step -> part.things.count { if (step == null) !it.isHere else it.isHere && it.step == step } }
    val names = steps.map { stepName(part.queue, it) }
    val told = names.zip(counts).filter { it.second > 0 }.map { (name, count) -> if (part.things.size > 1) stringResource(R.string.track_count, name, count) else name }
    Row(
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        modifier = Modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = told.joinToString() },
    ) {
        names.forEachIndexed { at, name ->
            val isNow = counts[at] > 0
            Column(modifier = Modifier.weight(1f)) {
                Box(Modifier.fillMaxWidth().height(4.dp).background(if (isNow) MaterialTheme.colorScheme.primary else AppColors.Divider))
                if (isNow || names.size <= MANY_STEPS) {
                    Text(
                        if (isNow && part.things.size > 1) stringResource(R.string.track_count, name, counts[at]) else name,
                        style = MaterialTheme.typography.bodySmall,
                        fontWeight = if (isNow) FontWeight.Bold else null,
                        color = if (isNow) Color.White else AppColors.SecondaryText,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                }
            }
        }
    }
}
