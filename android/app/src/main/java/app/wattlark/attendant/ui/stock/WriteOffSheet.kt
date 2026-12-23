package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ChoiceChip

/** Units that left the shelf without a sale, with the reason (AS5-1); "Other" needs a note. */
@Composable
fun WriteOffSheet(sheet: StockSheet.WriteOff, draft: StockDraft, busy: Boolean, problem: StockProblem?, viewModel: StockViewModel) {
    StockSheetFrame(sheet.item, R.string.write_off_submit, draft, busy, problem, viewModel) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.selectableGroup()) {
            WriteOffReason.entries.forEach { reason ->
                ChoiceChip(stringResource(reason.label), draft.reason == reason, onSelect = { if (!busy) viewModel.reasonChosen(reason) })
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
