package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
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
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.ui.sale.MachineState
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.theme.AppColors

/** The shop's machines of the item's kind; choosing one adds the line. The state is information only (AS8-9). */
@Composable
fun MachineSheet(item: CatalogueItem, machines: List<Machine>, states: MachineStates, onChoose: (Machine) -> Unit, onDismiss: () -> Unit) {
    val choose = stringResource(if (item.kind == ItemKind.Washer) R.string.machine_choose_washer else R.string.machine_choose_dryer)
    AppSheet(onDismiss) {
        LazyColumn {
            item { SheetHead(item.name, choose) { Picture(item.kind, pictureColors(item.kind, item.id), it) } }
            if (machines.isEmpty()) {
                item { Text(stringResource(R.string.machine_sheet_empty), modifier = Modifier.padding(ScreenMargin)) }
            }
            items(machines, key = { it.id }) { MachineRow(it, item.kind, states.of(it.id), onChoose = { onChoose(it) }) }
        }
    }
}

@Composable
private fun MachineRow(machine: Machine, kind: ItemKind, state: MachineState, onChoose: () -> Unit) {
    val word = stringResource(state.label)
    val spoken = "${machine.name}, $word"
    SheetRow(
        onClick = onChoose,
        modifier = Modifier.semantics { contentDescription = spoken },
        leading = { Picture(kind, pictureColors(kind, machine.id), Modifier.size(44.dp), running = state == MachineState.Running) },
    ) {
        FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth().clearAndSetSemantics {}) {
            Text(machine.name, style = MaterialTheme.typography.titleSmall)
            Text(word, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
        }
    }
}

private val MachineState.label: Int
    get() = when (this) {
        MachineState.Running -> R.string.machine_running
        MachineState.NoCycleSeen -> R.string.machine_no_cycle
        MachineState.NotKnown -> R.string.machine_state_unknown
    }
