package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.ScreenHeader
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** The Queue tab: the orders of the chosen part by their stage, the longest there first, and below them the released ones (014 AS2-1, 021 FR-014, FR-020). */
@Composable
fun QueueScreen(state: QueueScreenState, viewModel: QueueViewModel, shop: Shop, account: Account, list: LazyListState, snackbar: SnackbarHostState) {
    val states by viewModel.machineStates.collectAsStateWithLifecycle(MachineStates.NotKnown)
    val nowMs by viewModel.nowMs.collectAsStateWithLifecycle(null)
    StepRecorded(state.done, viewModel, snackbar)
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(state = list, contentPadding = PaddingValues(bottom = ScreenMargin), modifier = Modifier.fillMaxSize()) {
            item(key = "head") { Head(state, account, viewModel) }
            nowMs?.let { now ->
                val row = @Composable { order: ShownOrder, listed: Listed -> RowOf(order, listed, state, shop, now, viewModel) }
                state.groups.forEach { group(it, row) }
                if (!state.seeks) releasedGroup(state, now, shop.timeZone, viewModel::showEarlier) { row(it, state.releasedOf) }
            }
        }
        SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
    }
    nowMs?.let { QueueSheets(state, states, it, shop, viewModel) }
}

@Composable
private fun Head(state: QueueScreenState, account: Account, viewModel: QueueViewModel) = Column(
    verticalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().headerFade(HeaderColors.Queue).topInset().padding(horizontal = ScreenMargin).padding(bottom = 10.dp),
) {
    ScreenHeader(stringResource(R.string.queue_title), account = account)
    if (state.offline) {
        Text(stringResource(R.string.queue_offline), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryOnColor)
    }
    FormField(
        value = state.search,
        onValueChange = viewModel::search,
        label = null,
        spoken = stringResource(R.string.queue_search),
        hint = stringResource(R.string.queue_search),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Search),
    )
    if (state.hasChoice) QueueParts(state.tabs, state.tab, state::count, viewModel::choose)
    if (state.groups.isEmpty()) Text(emptyText(state), style = MaterialTheme.typography.bodyLarge)
}

@Composable
private fun emptyText(state: QueueScreenState): String {
    val tab = state.tab
    return when {
        state.seeks -> stringResource(R.string.queue_none_found)
        !state.hasChoice -> stringResource(R.string.queue_empty)
        tab == null -> stringResource(R.string.queue_no_laundry)
        else -> stringResource(R.string.queue_none_in, tab.name)
    }
}

private fun LazyListScope.group(group: QueueGroup, row: @Composable (ShownOrder, Listed) -> Unit) {
    val step = group.step
    item(key = group.key) {
        val sign = @Composable { if (step == null || step.at == 0) StageSign(group.stage) else StairSign(step.at) }
        StageHead(sign, step?.name ?: stringResource(group.stage.label), group.orders.size)
    }
    items(group.orders, key = { "${group.key} ${it.rowKey}" }) { row(it, group.listed) }
}

@Composable
private fun RowOf(order: ShownOrder, listed: Listed, state: QueueScreenState, shop: Shop, nowMs: Long, viewModel: QueueViewModel) = OrderRow(
    order,
    listed,
    shop,
    nowMs,
    state.pictures,
    viewModel.photos.shown,
    saysWhere = state.seeks && state.hasChoice,
    onOpen = { viewModel.show(QueueSheet.Steps(order.which)) },
    onServe = { queueId, step -> viewModel.serve(order, queueId, step) },
)

@Composable
fun StageHead(sign: @Composable () -> Unit, name: String, count: Int) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = ScreenMargin)
            .padding(top = 20.dp, bottom = 4.dp)
            .semantics(mergeDescendants = true) {
                heading()
                contentDescription = "$name, $count"
            },
    ) {
        sign()
        Text(name, style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f, fill = false))
        Text(count.toString(), style = MaterialTheme.typography.titleLarge, color = AppColors.SecondaryText)
    }
}

/** What was just marked, with its way back. */
@Composable
private fun StepRecorded(done: StepDone?, viewModel: QueueViewModel, snackbar: SnackbarHostState) {
    val text = done?.let {
        when {
            it.photoLost -> "${stepText(it)}. ${stringResource(R.string.photo_not_saved)}"
            it.closedPhotos -> "${stepText(it)}. ${stringResource(R.string.order_photos_closed)}"
            else -> stepText(it)
        }
    }
    val undo = stringResource(R.string.sale_undo)
    LaunchedEffect(done) {
        text ?: return@LaunchedEffect
        try {
            val result = snackbar.showSnackbar(text, actionLabel = undo.takeIf { done.undo != null }, duration = SnackbarDuration.Long)
            if (result == SnackbarResult.ActionPerformed) viewModel.undo(done)
        } finally {
            // Also when another tab is opened: later the step may not be the last one.
            viewModel.forgetDone(done)
        }
    }
}

@Composable
private fun stepText(done: StepDone): String {
    val machine = done.machine.orEmpty()
    return when (done.step) {
        QueueStep.PutIn, QueueStep.Move, QueueStep.StillIn -> stringResource(R.string.step_put_in, done.number, machine)
        QueueStep.TakeOut -> stringResource(R.string.step_taken_out, done.number, machine)
        QueueStep.NotDone -> stringResource(R.string.step_not_done, done.number)
        QueueStep.Packed -> stringResource(R.string.step_packed, done.number)
        QueueStep.Started, QueueStep.Finished -> movedText(done)
        QueueStep.Released -> done.count?.let { stringResource(R.string.step_released_some, done.number, it) } ?: stringResource(R.string.step_released, done.number)
        QueueStep.Named, QueueStep.Undo -> stringResource(R.string.step_changed, done.number)
    }
}

/** "Order 22: Shoe Cleaning 2 is in Cleaning". */
@Composable
private fun movedText(done: StepDone): String {
    val count = done.count ?: 1
    val what = done.what ?: stringResource(R.string.order_spoken, done.number)
    return when (done.to) {
        null -> if (count > 1) stringResource(R.string.step_all_ready, done.number, count) else stringResource(R.string.step_one_ready, done.number, what)
        else -> if (count > 1) stringResource(R.string.step_all_in, done.number, count, done.to) else stringResource(R.string.step_one_in, done.number, what, done.to)
    }
}
