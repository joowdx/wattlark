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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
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
    /** Offline nobody knows what any of them does, so there they are all alike. */
    val place: Place get() = when {
        state == null -> Place.NotKnown
        state == MachineState.Running -> Place.Running
        holds.isNotEmpty() -> Place.Used
        state == MachineState.NoCycleSeen -> Place.Free
        else -> Place.NotKnown
    }
}

/** Where a machine is in the list, from the first ones to the last. */
enum class Place { Free, NotKnown, Used, Running }

/** The shop's machines of [kind], the free ones first and the running ones last; every one can be picked (017 AS1-1). */
fun QueueScreenState.pickable(kind: MachineKind, of: QueueSheet, states: MachineStates): List<PickableMachine> = machines
    .filter { it.kind == kind }
    .map { PickableMachine(it, states.of(it.id).takeUnless { offline || states.offline }, othersIn(it.id, of.of)) }
    .sortedBy { it.place }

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
        InUse(sheet.taken, state.busy, problem, viewModel, onBack = { viewModel.show(sheet.copy(taken = null)) })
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
            if (state.pickable(sheet.run.kind, sheet, states).run { isNotEmpty() && all { it.place >= Place.Used } }) {
                item { ListNote(stringResource(if (washer) R.string.machine_no_washer_free else R.string.machine_no_dryer_free)) }
            }
            machines(state, sheet.run.kind, sheet, states, viewModel::pick)
        }
    }
}

/** One row a machine, the running ones under a heading; without the server a line says why no state is shown (014 AS6-2). */
fun LazyListScope.machines(
    state: QueueScreenState,
    kind: MachineKind,
    sheet: QueueSheet,
    states: MachineStates,
    onPick: (PickableMachine) -> Unit,
) {
    val machines = state.pickable(kind, sheet, states)
    if (machines.isEmpty()) {
        item { Text(stringResource(R.string.machine_sheet_empty), modifier = Modifier.padding(ScreenMargin)) }
    } else if (state.offline) {
        item { ListNote(stringResource(R.string.machine_states_offline)) }
    }
    val (running, still) = machines.partition { it.place == Place.Running }
    val rows = { of: List<PickableMachine> -> items(of, key = { it.machine.id }) { MachineRow(it, enabled = !state.busy, onPick = { onPick(it) }) } }
    rows(still)
    if (running.isNotEmpty()) item { RunningHead() }
    rows(running)
}

@Composable
private fun ListNote(text: String) = Text(
    text,
    style = MaterialTheme.typography.bodyMedium,
    color = AppColors.SecondaryText,
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(bottom = 8.dp),
)

@Composable
private fun RunningHead() = Text(
    stringResource(R.string.machine_running),
    style = MaterialTheme.typography.titleMedium,
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 16.dp, bottom = 4.dp).semantics { heading() },
)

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

/** Nothing is changed until it is said what became of what is in there (014 AS2-7), or if the clothes are in it (017 AS1-3). */
@Composable
private fun InUse(taken: Taken, busy: Boolean, problem: String?, viewModel: QueueViewModel, onBack: () -> Unit) {
    val (said, allIn, wasDone) = if (taken.runs) aboutRunning(taken) else aboutOthers(taken)
    AppSheet(viewModel::close) {
        SheetHead(said, facts = null)
        Column(
            verticalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin),
        ) {
            problem?.let { ProblemText(it) }
            // The likely answer is first: clothes go in a machine that has just been started, or in one that is done.
            if (taken.runs) {
                WideButton(allIn, viewModel::allIn, busy = busy)
                OutlinedPill(wasDone, viewModel::wasDone, Modifier.fillMaxWidth(), enabled = !busy)
            } else {
                WideButton(wasDone, viewModel::wasDone, busy = busy)
                OutlinedPill(allIn, viewModel::allIn, Modifier.fillMaxWidth(), enabled = !busy)
            }
            OutlinedPill(stringResource(R.string.order_back), onBack, Modifier.fillMaxWidth(), enabled = !busy)
        }
    }
}

private data class Question(val said: String, val allIn: String, val wasDone: String)

@Composable
private fun aboutRunning(taken: Taken): Question {
    val machine = taken.machine.name
    val only = taken.others.singleOrNull()
    val names = taken.others.map { if (it.name == null) stringResource(R.string.order_by_number, it.number) else nameOf(it) }
    return when {
        names.isEmpty() -> Question(stringResource(R.string.runs, machine), stringResource(R.string.runs_in_it), stringResource(R.string.runs_stopped))
        only == null -> Question(
            stringResource(R.string.runs_with_more, machine, names.dropLast(1).joinToString(), names.last()),
            stringResource(R.string.occupied_together_all),
            stringResource(R.string.runs_stopped_all),
        )
        else -> Question(
            stringResource(R.string.runs_with, machine, names.single()),
            stringResource(R.string.occupied_together),
            only.name?.let { stringResource(R.string.runs_stopped_name, it) } ?: stringResource(R.string.runs_stopped_number, only.number),
        )
    }
}

@Composable
private fun aboutOthers(taken: Taken): Question {
    val machine = taken.machine.name
    val only = taken.others.singleOrNull()
    val names = taken.others.map { nameOf(it) }
    return if (only == null) {
        Question(
            stringResource(R.string.occupied_more, names.dropLast(1).joinToString(), names.last(), machine),
            stringResource(R.string.occupied_together_all),
            stringResource(R.string.occupied_out_all),
        )
    } else {
        Question(
            stringResource(R.string.occupied_one, names.single(), machine),
            stringResource(R.string.occupied_together),
            only.name?.let { stringResource(R.string.occupied_out_name, it) } ?: stringResource(R.string.occupied_out_number, only.number),
        )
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
