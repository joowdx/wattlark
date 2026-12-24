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
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.picture

/**
 * The shop's machines of the item's kind; choosing one adds the line. The state is information only (AS8-9);
 * without the server one line says that it is not known (013 AS1-5).
 */
@Composable
fun MachineSheet(item: CatalogueItem, machines: List<Machine>, states: MachineStates, onChoose: (Machine) -> Unit, onDismiss: () -> Unit) {
    val choose = stringResource(if (item.kind == ItemKind.Washer) R.string.machine_choose_washer else R.string.machine_choose_dryer)
    AppSheet(onDismiss) {
        LazyColumn {
            item { SheetHead(item.name, choose) { Picture(item.picture, it) } }
            if (states.offline && machines.isNotEmpty()) {
                item {
                    Text(
                        stringResource(R.string.machine_states_offline),
                        style = MaterialTheme.typography.bodyMedium,
                        color = AppColors.SecondaryText,
                        modifier = Modifier.padding(horizontal = ScreenMargin).padding(bottom = 8.dp),
                    )
                }
            }
            if (machines.isEmpty()) {
                item { Text(stringResource(R.string.machine_sheet_empty), modifier = Modifier.padding(ScreenMargin)) }
            }
            items(machines, key = { it.id }) { MachineRow(it, item.kind, states.of(it.id).takeUnless { states.offline }, onChoose = { onChoose(it) }) }
        }
    }
}

@Composable
private fun MachineRow(machine: Machine, kind: ItemKind, state: MachineState?, onChoose: () -> Unit) {
    val word = state?.let { stringResource(it.label) }
    val spoken = listOfNotNull(machine.name, word).joinToString(", ")
    SheetRow(
        onClick = onChoose,
        modifier = Modifier.semantics { contentDescription = spoken },
        leading = { Picture(ItemPicture(kind), Modifier.size(44.dp), running = state == MachineState.Running) },
    ) {
        FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth().clearAndSetSemantics {}) {
            Text(machine.name, style = MaterialTheme.typography.titleSmall)
            word?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        }
    }
}

private val MachineState.label: Int
    get() = when (this) {
        MachineState.Running -> R.string.machine_running
        MachineState.NoCycleSeen -> R.string.machine_no_cycle
        MachineState.NotKnown -> R.string.machine_state_unknown
    }
