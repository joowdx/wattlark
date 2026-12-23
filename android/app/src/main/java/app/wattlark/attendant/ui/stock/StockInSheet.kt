package app.wattlark.attendant.ui.stock

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R

/** A delivery: how many units arrived (AS4-1). The attendant cannot undo it; the owner can. */
@Composable
fun StockInSheet(sheet: StockSheet.StockIn, draft: StockDraft, busy: Boolean, problem: StockProblem?, viewModel: StockViewModel) {
    StockSheetFrame(sheet.item, R.string.stock_in_submit, draft, busy, problem, viewModel) {
        NoteField(draft.note, viewModel::noteChanged, stringResource(R.string.stock_note_optional), enabled = !busy)
    }
}
