package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.singlesOf
import app.wattlark.attendant.queue.stepAfter
import app.wattlark.attendant.queue.thingsAt
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.SheetRow
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.theme.PriceListPictures

/** One of several items goes on with a tap, or all of them (028 AS3-5). */
@Composable
internal fun WhichItem(
    sheet: QueueSheet.WhichItem,
    order: ShownOrder,
    busy: Boolean,
    problem: String?,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    viewModel: QueueViewModel,
) {
    val queue = order.now.partOf(sheet.queueId)?.queue ?: return
    val here = order.now.thingsAt(sheet.queueId, sheet.step).map { it.thing }
    val next = queue.stepAfter(sheet.step)
    AppSheet(viewModel::close) {
        SheetHead(next?.let { stringResource(R.string.which_item_to, it.name) } ?: stringResource(R.string.which_item_ready), nameOf(order.label))
        Column(modifier = Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
            order.order.singlesOf(here).forEach { single ->
                SheetRow(
                    onClick = { viewModel.moveOn(listOf(single.thing)) },
                    enabled = !busy,
                    leading = { SoldPicture(listOf(single.pictured), pictures, photos, size = 56.dp) },
                ) { Column { SingleName(single) } }
            }
        }
        Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp)) {
            problem?.let { ProblemText(it) }
            WideButton(stringResource(R.string.which_item_all, here.size), { viewModel.moveOn(here) }, enabled = !busy)
            OutlinedPill(stringResource(R.string.order_back), viewModel::close, Modifier.fillMaxWidth(), enabled = !busy)
        }
    }
}
