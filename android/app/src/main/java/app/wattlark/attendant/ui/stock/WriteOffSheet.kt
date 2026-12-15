package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.PillShape

/** Units that left the shelf without a sale, with the reason (AS5-1); "Other" needs a note. */
@Composable
fun WriteOffSheet(sheet: StockSheet.WriteOff, draft: StockDraft, busy: Boolean, problem: StockProblem?, viewModel: StockViewModel) {
    StockSheetFrame(
        title = stringResource(R.string.write_off_title, sheet.item.name),
        submitLabel = stringResource(R.string.write_off_submit),
        canSubmit = draft.ready,
        busy = busy,
        problem = problem,
        onSubmit = viewModel::submit,
        onDismiss = viewModel::close,
    ) {
        WholeNumberField(draft.quantity, viewModel::quantityChanged, stringResource(R.string.stock_quantity, sheet.item.unit), enabled = !busy)
        Text(stringResource(R.string.write_off_reason), style = MaterialTheme.typography.bodyLarge)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            WriteOffReason.entries.forEach { reason ->
                FilterChip(
                    selected = draft.reason == reason,
                    onClick = { viewModel.reasonChosen(reason) },
                    enabled = !busy,
                    label = { Text(stringResource(reason.label), style = MaterialTheme.typography.labelLarge) },
                    shape = PillShape,
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = MaterialTheme.colorScheme.primary,
                        selectedLabelColor = MaterialTheme.colorScheme.onPrimary,
                    ),
                    modifier = Modifier.heightIn(min = 48.dp).semantics { role = Role.RadioButton },
                )
            }
        }
        if (draft.reason == WriteOffReason.Other) {
            NoteField(draft.note, viewModel::noteChanged, stringResource(R.string.write_off_note), enabled = !busy)
        }
    }
}

private val WriteOffReason.label: Int
    get() = when (this) {
        WriteOffReason.Damaged -> R.string.write_off_damaged
        WriteOffReason.Expired -> R.string.write_off_expired
        WriteOffReason.UsedInShop -> R.string.write_off_used_in_shop
        WriteOffReason.Other -> R.string.write_off_other
    }
