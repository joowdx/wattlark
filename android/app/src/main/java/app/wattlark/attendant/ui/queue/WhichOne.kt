package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.nextByName
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.SheetRow
import app.wattlark.attendant.ui.theme.ItemPicture

/** Asks for the machine, and before that which one goes in it when they were not sold as the same; null with nothing to put in. */
fun ShownOrder.nextInMachine(): QueueSheet? = when {
    now.unmarked.isEmpty() -> null
    nextByName.size > 1 -> QueueSheet.WhichOne(which)
    else -> into(now.unmarked.first().run)
}

private fun ShownOrder.into(run: Run) = QueueSheet.PickMachine(which, run, wrong = false)

/** A row for each name; of those with the same name the first goes in. */
@Composable
fun WhichOne(order: ShownOrder, viewModel: QueueViewModel) {
    val kind = order.now.unmarked.firstOrNull()?.run?.kind ?: return
    AppSheet(viewModel::close) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            SheetHead(stringResource(if (kind == MachineKind.Washer) R.string.which_one_washer else R.string.which_one_dryer), nameOf(order.label))
            order.nextByName.forEach { named ->
                SheetRow(
                    onClick = { viewModel.show(order.into(named.runs.first())) },
                    leading = { Picture(ItemPicture(kind.item), Modifier.size(44.dp)) },
                ) { Text(countOf(named), style = MaterialTheme.typography.titleSmall) }
            }
        }
    }
}
