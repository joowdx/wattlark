package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.triStateToggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TriStateCheckbox
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.QueuePart
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.parcels
import app.wattlark.attendant.queue.singles
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.PriceListPictures

/** Picks what goes home now, by queue (028 AS4-2, AS4-3). */
@Composable
internal fun ReleaseSome(
    sheet: QueueSheet.ReleaseSome,
    order: ShownOrder,
    busy: Boolean,
    problem: String?,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    viewModel: QueueViewModel,
    onBack: () -> Unit,
) = AppSheet(viewModel::close) {
    val parcels = order.now.parcels
    val picked = parcels.count { sheet.ticked.containsAll(it.things) }
    SheetHead(stringResource(R.string.release_what, order.order.number), order.order.name)
    Column(modifier = Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
        LoadsToRelease(order, sheet, busy, viewModel)
        order.now.queues.filter { it.step != null }.forEach { ItemsToRelease(order, it, sheet, busy, pictures, photos, viewModel) }
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp)) {
        problem?.let { ProblemText(it) }
        val label = when (picked) {
            0 -> stringResource(R.string.order_release)
            parcels.size -> stringResource(R.string.release_all)
            else -> stringResource(R.string.release_count, picked, parcels.size)
        }
        WideButton(label, viewModel::releaseTicked, enabled = picked > 0, busy = busy)
        OutlinedPill(stringResource(R.string.order_back), onBack, Modifier.fillMaxWidth(), enabled = !busy)
    }
}

@Composable
private fun LoadsToRelease(order: ShownOrder, sheet: QueueSheet.ReleaseSome, busy: Boolean, viewModel: QueueViewModel) {
    val all = order.now.loads
    val here = all.map { load -> load.copy(runs = load.runs.filter { it.released == null }) }.filter { it.runs.isNotEmpty() }
    if (here.isEmpty()) return
    PartRow(stringResource(R.string.part_laundry), here.flatMap { it.things }, sheet, busy, viewModel)
    here.forEach { load ->
        val isReady = order.now.laundry?.stage == Stage.Ready
        TickRow(load.things, sheet, busy, viewModel, step = stringResource(loadStage(order, load).label), isReady = isReady) {
            Picture(ItemPicture(load.runs.first().run.kind.item), Modifier.size(48.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(loadName(load.no.takeIf { all.size > 1 }), style = MaterialTheme.typography.titleSmall)
                Text(load.runs.map { order.order.nameOf(it.run) }.joinToString(), style = MaterialTheme.typography.bodySmall)
            }
        }
    }
}

@Composable
private fun ItemsToRelease(
    order: ShownOrder,
    part: QueuePart,
    sheet: QueueSheet.ReleaseSome,
    busy: Boolean,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    viewModel: QueueViewModel,
) {
    PartRow(part.queue.name, part.here.map { it.thing }, sheet, busy, viewModel)
    val singles = order.order.singles
    part.here.forEach { thing ->
        val single = singles.find { it.thing == thing.thing } ?: return@forEach
        TickRow(listOf(thing.thing), sheet, busy, viewModel, stepName(part.queue, thing.step), order.now.isReady(thing.thing)) {
            SoldPicture(listOf(single.pictured), pictures, photos, size = 48.dp)
            Column(modifier = Modifier.weight(1f)) { SingleName(single) }
        }
    }
}

/** All that is left of one queue at once. */
@Composable
private fun PartRow(name: String, things: List<Thing>, sheet: QueueSheet.ReleaseSome, busy: Boolean, viewModel: QueueViewModel) =
    TickRow(things, sheet, busy, viewModel) { Text(name, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f)) }

@Composable
private fun TickRow(
    things: List<Thing>,
    sheet: QueueSheet.ReleaseSome,
    busy: Boolean,
    viewModel: QueueViewModel,
    step: String? = null,
    isReady: Boolean = false,
    what: @Composable RowScope.() -> Unit,
) {
    val ticked = things.count { it in sheet.ticked }
    val state = when (ticked) {
        0 -> ToggleableState.Off
        things.size -> ToggleableState.On
        else -> ToggleableState.Indeterminate
    }
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier
            .fillMaxWidth()
            .triStateToggleable(state, enabled = !busy, role = Role.Checkbox) { viewModel.tick(things) }
            .heightIn(min = if (step == null) 48.dp else 60.dp)
            .padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        TriStateCheckbox(state, onClick = null)
        what()
        step?.let {
            Text(it, style = MaterialTheme.typography.bodySmall, color = if (isReady) MaterialTheme.colorScheme.primary else AppColors.SecondaryText)
        }
    }
}
