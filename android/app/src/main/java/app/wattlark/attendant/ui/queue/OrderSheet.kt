package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.FlowRowScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.Bag
import app.wattlark.attendant.queue.RunNow
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.bags
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.sale.LONGEST_NAME
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.usedReferenceText
import app.wattlark.attendant.ui.shift.VoidRequestSheet
import app.wattlark.attendant.ui.theme.AppColors

/** What is open over the queue; nothing when its order left. */
@Composable
fun QueueSheets(state: QueueScreenState, states: MachineStates, nowMs: Long, shop: Shop, viewModel: QueueViewModel) {
    val order = state.open ?: return
    val problem = state.problem?.let { queueProblemText(it, nowMs, shop) }
    val back = { viewModel.show(QueueSheet.Steps(order.which)) }
    when (val sheet = state.sheet) {
        is QueueSheet.Steps -> OrderSheet(order, state.mayAskVoid(order), state.busy, problem, nowMs, shop, viewModel)
        is QueueSheet.PickMachine -> MachinePicker(sheet, order.label, state, states, problem, viewModel)
        is QueueSheet.NotDone -> WhyNotDone(sheet.run.kind, state.busy, problem, viewModel::notDone, back)
        is QueueSheet.Packing -> PackedSheet(sheet, order, state, states, problem, viewModel)
        is QueueSheet.Rename -> NameSheet(order, state.busy, problem, viewModel::rename, back)
        is QueueSheet.Release -> ReleaseSheet(order, state.busy, problem, viewModel::releaseEarly, back)
        is QueueSheet.PutBack -> PutBackSheet(state.busy, problem, viewModel::putBack, back)
        is QueueSheet.Void -> VoidRequestSheet(stringResource(R.string.order_void_message), state.busy, problem, viewModel::requestVoid, back)
        // In place of the tabs, not over the queue.
        is QueueSheet.Payment, null -> Unit
    }
}

/** One order: where its clothes are and what can be done next, the next step first. */
@Composable
private fun OrderSheet(
    order: ShownOrder,
    mayAskVoid: Boolean,
    busy: Boolean,
    problem: String?,
    nowMs: Long,
    shop: Shop,
    viewModel: QueueViewModel,
) = AppSheet(viewModel::close) {
    val enabled = !busy
    val released = order.now.stage == Stage.Released
    Column(
        verticalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin),
    ) {
        Head(order, enabled, onRename = { viewModel.show(QueueSheet.Rename(order.which)) })
        problem?.let { ProblemText(it) }
        Column {
            Text(stringResource(order.now.stage.label), style = MaterialTheme.typography.titleSmall)
            if (!released) {
                statusLines(order, nowMs, shop.timeZone)
                    .forEach { Text(it.shown, style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText) }
            }
            moneyLines(order, shop.currency).forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
        }
        order.now.runs.filter { run -> run.state == RunState.In && order.machines.any { it.id == run.machine?.id && it.again } }
            .forEach { StartedAgain(it, enabled, viewModel) }
        if (released) {
            Released(order, nowMs, shop.timeZone, enabled, onNotReleased = { viewModel.show(QueueSheet.PutBack(order.which)) })
            Pills { SaleSteps(order, mayAskVoid, enabled, viewModel) }
        } else {
            Steps(order, mayAskVoid, enabled, viewModel)
        }
    }
}

/** The number as on the bag, and the name with its button. */
@Composable
private fun Head(order: ShownOrder, enabled: Boolean, onRename: () -> Unit) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth(),
) {
    val spoken = listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name).joinToString(", ")
    Column(
        modifier = Modifier.weight(1f).semantics(mergeDescendants = true) {
            heading()
            contentDescription = spoken
        },
    ) {
        Text(order.order.number.toString(), style = MaterialTheme.typography.displaySmall)
        order.order.name?.let { Text(it, style = MaterialTheme.typography.titleLarge) }
    }
    OutlinedPill(stringResource(if (order.order.name == null) R.string.order_add_name else R.string.order_change_name), onRename, enabled = enabled)
}

@Composable
private fun Steps(order: ShownOrder, mayAskVoid: Boolean, enabled: Boolean, viewModel: QueueViewModel) {
    val stage = order.now.stage
    val bags = order.now.bags
    val canPack = stage != Stage.Ready
    val packIsNext = stage == Stage.Drying || stage == Stage.ToFold
    if (packIsNext) WideButton(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
    if (stage == Stage.Ready) WideButton(stringResource(R.string.order_released), viewModel::release, enabled = enabled)
    if (canPack && bags.size == 1) BagSteps(order, bags.single(), main = !packIsNext, enabled, viewModel)
    if (canPack && bags.size > 1) {
        bags.forEach { bag ->
            HorizontalDivider(color = AppColors.Divider)
            Text(stringResource(R.string.order_load, bag.no, whereabouts(bag)), style = MaterialTheme.typography.titleSmall)
            BagSteps(order, bag, main = false, enabled, viewModel)
        }
        HorizontalDivider(color = AppColors.Divider)
    }
    Pills {
        if (canPack && !packIsNext) OutlinedPill(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
        if (canPack) OutlinedPill(stringResource(R.string.order_release_now), viewModel::release, enabled = enabled)
        if (order.now.undoesNext != null) OutlinedPill(stringResource(R.string.order_undo_last), viewModel::undoLast, enabled = enabled)
        SaleSteps(order, mayAskVoid, enabled, viewModel)
    }
}

@Composable
private fun Pills(content: @Composable FlowRowScope.() -> Unit) =
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp), content = content)

/** What can be done about the order's sale, at any stage. */
@Composable
private fun SaleSteps(order: ShownOrder, mayAskVoid: Boolean, enabled: Boolean, viewModel: QueueViewModel) {
    if (order.order.owedMinor != null) OutlinedPill(stringResource(R.string.payment_take), viewModel::takePayment, enabled = enabled)
    if (mayAskVoid) OutlinedPill(stringResource(R.string.void_request), { viewModel.show(QueueSheet.Void(order.which)) }, enabled = enabled)
}

/** The steps of one bag; [main] when it is the only one and its next step is the order's. */
@Composable
private fun BagSteps(order: ShownOrder, bag: Bag, main: Boolean, enabled: Boolean, viewModel: QueueViewModel) {
    val inside = bag.inside
    val waiting = bag.waiting
    val again = inside != null && order.machines.any { it.id == inside.machine?.id && it.again }
    // Several bags have the same buttons, so each says which bag it is for.
    val forBag = @Composable { label: String ->
        val spoken = stringResource(R.string.order_for_load, label, bag.no)
        if (main) Modifier else Modifier.semantics { contentDescription = spoken }
    }
    val next = @Composable { label: String, onClick: () -> Unit ->
        if (main) WideButton(label, onClick, enabled = enabled) else OutlinedPill(label, onClick, forBag(label), enabled)
    }
    val other = @Composable { label: String, onClick: () -> Unit -> OutlinedPill(label, onClick, forBag(label), enabled) }
    waiting?.let { run ->
        val label = stringResource(if (run.isWash) R.string.order_put_in_washer else R.string.order_put_in_dryer)
        next(label) { viewModel.show(QueueSheet.PickMachine(order.which, run.run, wrong = false)) }
    }
    if (inside != null && waiting == null && !again) {
        next(stringResource(R.string.order_taken_out)) { viewModel.mark(QueueStep.TakeOut, inside.run) }
    }
    Pills {
        if (inside != null && waiting != null && !again) {
            other(stringResource(R.string.order_taken_out)) { viewModel.mark(QueueStep.TakeOut, inside.run) }
        }
        inside?.let { run ->
            other(stringResource(if (run.isWash) R.string.order_wrong_washer else R.string.order_wrong_dryer)) {
                viewModel.show(QueueSheet.PickMachine(order.which, run.run, wrong = true))
            }
        }
        if (waiting != null && inside == null) {
            other(stringResource(R.string.order_not_done)) { viewModel.show(QueueSheet.NotDone(order.which, waiting.run)) }
        }
    }
}

/** Its machine works again and nobody marked the clothes as taken out, so they may be out (014 AS2-12). */
@Composable
private fun StartedAgain(run: RunNow, enabled: Boolean, viewModel: QueueViewModel) = Column {
    val machine = run.machine?.name.orEmpty()
    Text(stringResource(R.string.queue_again, machine), style = MaterialTheme.typography.titleSmall)
    Pills {
        OutlinedPill(stringResource(R.string.order_taken_out), { viewModel.mark(QueueStep.TakeOut, run.run) }, enabled = enabled)
        OutlinedPill(stringResource(R.string.order_still_in), { viewModel.mark(QueueStep.StillIn, run.run) }, enabled = enabled)
    }
}

@Composable
private fun whereabouts(bag: Bag): String {
    val inside = bag.inside ?: bag.dry?.takeIf { bag.waiting == null && it.state == RunState.In }
    return when {
        inside != null -> inside.machine?.name.orEmpty()
        bag.waiting != null -> stringResource(R.string.load_waiting)
        listOfNotNull(bag.wash, bag.dry).any { it.state == RunState.Out } -> stringResource(R.string.load_done)
        else -> stringResource(R.string.load_not_done)
    }
}

@Composable
private fun NameSheet(order: ShownOrder, busy: Boolean, problem: String?, onSave: (String) -> Unit, onBack: () -> Unit) = AppSheet(onBack) {
    var name by rememberSaveable { mutableStateOf(order.order.name.orEmpty()) }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(horizontal = ScreenMargin)) {
        FormField(
            value = name,
            onValueChange = { name = it.take(LONGEST_NAME) },
            label = stringResource(R.string.order_name_of, order.order.number),
            enabled = !busy,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done),
        )
        problem?.let { ProblemText(it) }
        WideButton(stringResource(R.string.order_save), { onSave(name) }, enabled = name.isNotBlank(), busy = busy)
        OutlinedPill(stringResource(R.string.order_back), onBack, Modifier.fillMaxWidth(), enabled = !busy)
    }
}

@Composable
fun queueProblemText(problem: QueueProblem, nowMs: Long, shop: Shop): String = when (problem) {
    QueueProblem.OrderChanged -> stringResource(R.string.queue_order_changed)
    QueueProblem.AlreadyPaid -> stringResource(R.string.payment_already)
    QueueProblem.PhotoLost -> stringResource(R.string.photo_not_saved)
    is QueueProblem.AndPhotoLost -> "${queueProblemText(problem.problem, nowMs, shop)} ${stringResource(R.string.photo_not_saved)}"
    is QueueProblem.ReferenceUsed -> usedReferenceText(problem.used, shop)
    QueueProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
    is QueueProblem.AlreadyReleased -> releasedText(problem.ms, problem.by, nowMs, shop.timeZone)
    is QueueProblem.Refused -> problem.message ?: stringResource(R.string.queue_not_recorded)
}

private val RunNow.isWash get() = run.kind == MachineKind.Washer
