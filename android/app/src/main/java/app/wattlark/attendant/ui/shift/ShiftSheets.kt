package app.wattlark.attendant.ui.shift

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.ConfirmSheet

/** The confirmations, over any tab: the account sheet on Sell and Stock signs out too. */
@Composable
fun ShiftSheets(state: ShiftScreenState, shop: Shop, viewModel: ShiftViewModel) {
    val problem = state.problem?.let { shiftProblemText(it) }
    when (val sheet = state.sheet) {
        null -> Unit
        ShiftSheet.Close -> ConfirmSheet(
            title = stringResource(R.string.shift_close),
            message = stringResource(R.string.shift_close_message),
            confirmLabel = stringResource(R.string.shift_close_confirm),
            reasonLabel = stringResource(R.string.shift_counted),
            reasonKeyboard = KeyboardType.Decimal,
            busy = state.busy,
            problem = problem,
            onConfirm = { counted -> viewModel.closeShift(counted.orEmpty()) },
            onDismiss = viewModel::dismissSheet,
        )
        ShiftSheet.SignOut -> ConfirmSheet(
            title = stringResource(R.string.sign_out),
            message = stringResource(if (state.view is ShiftView.Open) R.string.sign_out_message else R.string.sign_out_message_no_shift),
            confirmLabel = stringResource(R.string.sign_out),
            busy = state.busy,
            onConfirm = { viewModel.signOut() },
            onDismiss = viewModel::dismissSheet,
        )
        is ShiftSheet.Void -> VoidRequestSheet(
            sale = sheet.sale,
            currency = shop.currency,
            busy = state.busy,
            problem = problem,
            onSend = { reason -> viewModel.requestVoid(sheet.sale, reason) },
            onDismiss = viewModel::dismissSheet,
        )
        is ShiftSheet.Photo -> ReceiptPhotoSheet(sheet, shop, onDismiss = viewModel::dismissSheet)
    }
}

@Composable
fun shiftProblemText(problem: ShiftProblem): String = when (problem) {
    ShiftProblem.BadAmount -> stringResource(R.string.shift_problem_amount)
    ShiftProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
    is ShiftProblem.OthersShift -> stringResource(R.string.shift_problem_others, problem.name)
    is ShiftProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}
