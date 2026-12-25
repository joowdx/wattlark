package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.sale.MachineStates

/** Before an order is packed: where was each wash and dry that nobody marked, or why was it not done? */
@Composable
fun PackedSheet(
    sheet: QueueSheet.Packing,
    order: ShownOrder,
    state: QueueScreenState,
    states: MachineStates,
    problem: String?,
    viewModel: QueueViewModel,
) {
    if (sheet.notDone) {
        WhyNotDone(sheet.asked.kind, state.busy, problem, onSave = { viewModel.wasNotDone(sheet.asked, it) }, onBack = { viewModel.show(sheet.copy(notDone = false)) })
        return
    }
    val washer = sheet.asked.kind == MachineKind.Washer
    val alone = order.now.runs.count { it.run.kind == sheet.asked.kind } == 1
    val what = if (alone) stringResource(R.string.packed_order, order.order.number) else stringResource(R.string.packed_load, sheet.asked.no)
    AppSheet(viewModel::close) {
        LazyColumn {
            item { SheetHead(stringResource(if (washer) R.string.packed_which_washer else R.string.packed_which_dryer, what), nameOf(order.label)) }
            problem?.let { item { ProblemText(it, Modifier.padding(horizontal = ScreenMargin)) } }
            machines(state, sheet.asked.kind, sheet, states) { viewModel.wasIn(sheet.asked, it.machine) }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
                    OutlinedPill(
                        stringResource(if (washer) R.string.packed_not_washed else R.string.packed_not_dried),
                        { viewModel.show(sheet.copy(notDone = true)) },
                        Modifier.fillMaxWidth(),
                        enabled = !state.busy,
                    )
                    OutlinedPill(
                        stringResource(R.string.order_back),
                        { viewModel.show(if (sheet.answers.isEmpty()) QueueSheet.Steps(sheet.of) else sheet.copy(answers = sheet.answers.dropLast(1))) },
                        Modifier.fillMaxWidth(),
                        enabled = !state.busy,
                    )
                }
            }
        }
    }
}

@Composable
fun WhyNotDone(kind: MachineKind, busy: Boolean, problem: String?, onSave: (String) -> Unit, onBack: () -> Unit) = ConfirmSheet(
    title = stringResource(if (kind == MachineKind.Washer) R.string.not_done_why_wash else R.string.not_done_why_dry),
    confirmLabel = stringResource(R.string.order_save),
    cancelLabel = stringResource(R.string.order_back),
    reasonLabel = stringResource(R.string.void_reason),
    busy = busy,
    problem = problem,
    onConfirm = { reason -> reason?.let(onSave) },
    onDismiss = onBack,
)
