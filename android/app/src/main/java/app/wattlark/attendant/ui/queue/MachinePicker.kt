package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.SheetRow
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.sale.MachineState
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.theme.AppColors

/** A machine to pick, with what it does and the orders that are in it. */
data class PickableMachine(val machine: Machine, val state: MachineState?, val holds: List<OrderLabel>) {
    val isTaken: Boolean get() = holds.isNotEmpty() || state == MachineState.Running
}

/** The shop's machines of [kind], the free ones first; a running one can still be picked (014 AS2-2, AS2-4). */
fun QueueScreenState.pickable(kind: MachineKind, of: QueueSheet, states: MachineStates): List<PickableMachine> = machines
    .filter { it.kind == kind }
    .map { PickableMachine(it, states.of(it.id).takeUnless { offline || states.offline }, othersIn(it, of.of)) }
    .sortedBy { it.isTaken }

@Composable
fun MachinePicker(
    sheet: QueueSheet.PickMachine,
    order: OrderLabel,
    state: QueueScreenState,
    states: MachineStates,
    problem: String?,
    viewModel: QueueViewModel,
) {
    if (sheet.taken != null) {
        Occupied(sheet.taken, state.busy, problem, viewModel, onBack = { viewModel.show(sheet.copy(taken = null)) })
        return
    }
    val washer = sheet.run.kind == MachineKind.Washer
    val title = when {
        sheet.wrong && washer -> R.string.machine_which_washer
        sheet.wrong -> R.string.machine_which_dryer
        washer -> R.string.order_put_in_washer
        else -> R.string.order_put_in_dryer
    }
    AppSheet(viewModel::close) {
        LazyColumn {
            item { SheetHead(stringResource(title), nameOf(order)) { Picture(ItemPicture(sheet.run.kind.item), it) } }
            problem?.let { item { ProblemText(it, Modifier.padding(horizontal = ScreenMargin)) } }
            machines(state, sheet.run.kind, sheet, states, viewModel::pick)
        }
    }
}

/** One row a machine; without the server a line says why no state is shown (014 AS6-2). */
fun LazyListScope.machines(
    state: QueueScreenState,
    kind: MachineKind,
    sheet: QueueSheet,
    states: MachineStates,
    onPick: (Machine) -> Unit,
) {
    val machines = state.pickable(kind, sheet, states)
    if (machines.isEmpty()) {
        item { Text(stringResource(R.string.machine_sheet_empty), modifier = Modifier.padding(ScreenMargin)) }
    } else if (state.offline) {
        item {
            Text(
                stringResource(R.string.machine_states_offline),
                style = MaterialTheme.typography.bodyMedium,
                color = AppColors.SecondaryText,
                modifier = Modifier.padding(horizontal = ScreenMargin).padding(bottom = 8.dp),
            )
        }
    }
    items(machines, key = { it.machine.id }) { MachineRow(it, enabled = !state.busy, onPick = { onPick(it.machine) }) }
}

@Composable
private fun MachineRow(row: PickableMachine, enabled: Boolean, onPick: () -> Unit) {
    val word = row.state?.let { stringResource(it.label) }
    val holds = row.holds.map { nameOf(it) }
    val spoken = (listOfNotNull(row.machine.name, word) + holds).joinToString(", ")
    SheetRow(
        onClick = onPick,
        enabled = enabled,
        modifier = Modifier.semantics { contentDescription = spoken },
        leading = { Picture(ItemPicture(row.machine.kind.item), Modifier.size(44.dp), running = row.state == MachineState.Running) },
    ) {
        Column(modifier = Modifier.clearAndSetSemantics {}) {
            FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth()) {
                Text(row.machine.name, style = MaterialTheme.typography.titleSmall)
                word?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
            }
            holds.forEach { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.Warning) }
        }
    }
}

/** Nothing is changed until it is said what happened to the clothes that are in there (014 AS2-7). */
@Composable
private fun Occupied(taken: Taken, busy: Boolean, problem: String?, viewModel: QueueViewModel, onBack: () -> Unit) {
    val others = taken.others
    val names = others.map { nameOf(it) }
    val said = when (names.size) {
        1 -> stringResource(R.string.occupied_one, names.single(), taken.machine.name)
        else -> stringResource(R.string.occupied_more, names.dropLast(1).joinToString(), names.last(), taken.machine.name)
    }
    val out = when {
        others.size > 1 -> stringResource(R.string.occupied_out_all)
        else -> others.single().run { name?.let { stringResource(R.string.occupied_out_name, it) } ?: stringResource(R.string.occupied_out_number, number) }
    }
    AppSheet(viewModel::close) {
        SheetHead(said, facts = null)
        Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin)) {
            problem?.let { ProblemText(it) }
            WideButton(out, { viewModel.others(Others.TakenOut) }, busy = busy)
            OutlinedPill(
                stringResource(if (others.size > 1) R.string.occupied_together_all else R.string.occupied_together),
                { viewModel.others(Others.Together) },
                Modifier.fillMaxWidth(),
                enabled = !busy,
            )
            OutlinedPill(stringResource(R.string.order_back), onBack, Modifier.fillMaxWidth(), enabled = !busy)
        }
    }
}

private val MachineKind.item: ItemKind
    get() = when (this) {
        MachineKind.Washer -> ItemKind.Washer
        MachineKind.Dryer -> ItemKind.Dryer
    }

private val MachineState.label: Int
    get() = when (this) {
        MachineState.Running -> R.string.machine_running
        MachineState.NoCycleSeen -> R.string.machine_no_cycle
        MachineState.NotKnown -> R.string.machine_state_unknown
    }
