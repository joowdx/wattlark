package app.wattlark.attendant.ui.sale

import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.SaleSheet
import app.wattlark.attendant.ui.components.SaleSheetActions
import app.wattlark.attendant.ui.components.SaleSheetModel
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.formatMoney

/** The sale in full screen, in place of the tabs. */
@Composable
fun SaleOverScreen(state: SaleScreenState, viewModel: SaleViewModel, currency: String, snackbar: SnackbarHostState) {
    SaleSheet(state.sheetModel(currency), viewModel.sheetActions(), snackbar)
}

/** The undo message after a line is removed, and the confirmation after a sale is recorded. */
@Composable
fun UndoAndRecorded(state: SaleScreenState, viewModel: SaleViewModel, currency: String, snackbar: SnackbarHostState) {
    val removedText = state.removed?.let { stringResource(R.string.sale_removed, it.item.name) }
    val undo = stringResource(R.string.sale_undo)
    LaunchedEffect(state.removed) {
        removedText ?: return@LaunchedEffect
        val result = snackbar.showSnackbar(removedText, actionLabel = undo, duration = SnackbarDuration.Short)
        if (result == SnackbarResult.ActionPerformed) viewModel.undoRemove() else viewModel.forgetRemoved()
    }
    val recordedText = state.recorded?.let {
        val recorded = if (it.kept) stringResource(R.string.saved_on_tablet) else stringResource(R.string.sale_recorded, formatMoney(it.totalMinor, currency))
        if (it.photoLost) "$recorded. ${stringResource(R.string.photo_not_saved)}" else recorded
    }
    LaunchedEffect(state.recorded) {
        recordedText ?: return@LaunchedEffect
        snackbar.showSnackbar(recordedText, duration = SnackbarDuration.Short)
        viewModel.dismissRecorded()
    }
}

@Composable
private fun SaleScreenState.sheetModel(currency: String) = SaleSheetModel(
    lines = lines,
    payment = payment,
    totalMinor = totalMinor,
    currency = currency,
    busy = busy,
    canConfirm = canConfirm,
    problem = problem?.let {
        when (it) {
            SaleProblem.NoOpenShift -> stringResource(R.string.sale_problem_no_open_shift)
            SaleProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
            is SaleProblem.Refused -> it.message ?: stringResource(R.string.problem_refused)
        }
    } ?: banner?.let {
        // The banner is on Sell, so the sale repeats it.
        when (it) {
            Status.Unreachable -> stringResource(R.string.status_unreachable)
            Status.PricesChanged -> stringResource(R.string.status_prices_changed)
        }
    },
)

private fun SaleViewModel.sheetActions() = SaleSheetActions(
    onQuantity = ::setQuantity,
    onRemove = ::remove,
    onCash = ::payCash,
    onMethod = ::payBy,
    onReference = ::referenceChanged,
    onConfirm = ::confirm,
    onDismiss = ::closeSheet,
)
