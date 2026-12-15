package app.wattlark.attendant.ui.stock

import androidx.compose.material3.Text
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R

/** A delivery: how many units arrived (AS4-1). The attendant cannot undo it; the owner can. */
@Composable
fun StockInSheet(sheet: StockSheet.StockIn, draft: StockDraft, busy: Boolean, problem: StockProblem?, viewModel: StockViewModel) {
    StockSheetFrame(
        title = stringResource(R.string.stock_in_title, sheet.item.name),
        submitLabel = stringResource(R.string.stock_in_submit),
        canSubmit = draft.ready,
        busy = busy,
        problem = problem,
        onSubmit = viewModel::submit,
        onDismiss = viewModel::close,
    ) {
        Text(stringResource(R.string.stock_on_hand, sheet.item.onHand, sheet.item.unit), style = MaterialTheme.typography.bodyLarge)
        WholeNumberField(draft.quantity, viewModel::quantityChanged, stringResource(R.string.stock_quantity, sheet.item.unit), enabled = !busy)
        NoteField(draft.note, viewModel::noteChanged, stringResource(R.string.stock_note_optional), enabled = !busy)
    }
}
