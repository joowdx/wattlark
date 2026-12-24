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
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.ScreenHeader
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** The Queue tab: every order that is not released, by its stage, the longest there first (014 AS2-1). */
@Composable
fun QueueScreen(state: QueueScreenState, viewModel: QueueViewModel, shop: Shop, account: Account, list: LazyListState, snackbar: SnackbarHostState) {
    val states by viewModel.machineStates.collectAsStateWithLifecycle(MachineStates.NotKnown)
    val nowMs by viewModel.nowMs.collectAsStateWithLifecycle(null)
    StepRecorded(state.done, viewModel, snackbar)
    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(state = list, contentPadding = PaddingValues(bottom = ScreenMargin), modifier = Modifier.fillMaxSize()) {
            item(key = "head") { Head(state, account, viewModel::search) }
            nowMs?.let { now -> state.found.groupBy { it.now.stage }.forEach { (stage, orders) -> group(stage, orders, shop, now, viewModel) } }
        }
        SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
    }
    nowMs?.let { QueueSheets(state, states, it, shop, viewModel) }
}

@Composable
private fun Head(state: QueueScreenState, account: Account, onSearch: (String) -> Unit) = Column(
    verticalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().headerFade(HeaderColors.Queue).topInset().padding(horizontal = ScreenMargin).padding(bottom = 10.dp),
) {
    ScreenHeader(stringResource(R.string.queue_title), account = account)
    if (state.offline) {
        Text(stringResource(R.string.queue_offline), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryOnColor)
    }
    FormField(
        value = state.search,
        onValueChange = onSearch,
        label = null,
        spoken = stringResource(R.string.queue_search),
        hint = stringResource(R.string.queue_search),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Search),
    )
    if (state.found.isEmpty()) Text(stringResource(if (state.search.isBlank()) R.string.queue_empty else R.string.queue_none_found), style = MaterialTheme.typography.bodyLarge)
}

private fun LazyListScope.group(stage: Stage, orders: List<ShownOrder>, shop: Shop, nowMs: Long, viewModel: QueueViewModel) {
    item(key = stage) { StageHead(stage, orders.size) }
    items(orders, key = { it.order.number }) { OrderRow(it, shop, nowMs, onOpen = { viewModel.show(QueueSheet.Steps(it.which)) }) }
}

@Composable
private fun StageHead(stage: Stage, count: Int) {
    val name = stringResource(stage.label)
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
        StageSign(stage)
        Text(name, style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f, fill = false))
        Text(count.toString(), style = MaterialTheme.typography.titleLarge, color = AppColors.SecondaryText)
    }
}

/** What was just marked, with its way back. */
@Composable
private fun StepRecorded(done: StepDone?, viewModel: QueueViewModel, snackbar: SnackbarHostState) {
    val text = done?.let {
        if (it.photoLost) "${stepText(it)}. ${stringResource(R.string.photo_not_saved)}" else stepText(it)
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
        QueueStep.Released -> stringResource(R.string.step_released, done.number)
        QueueStep.Named, QueueStep.Undo -> stringResource(R.string.step_changed, done.number)
    }
}
