package app.wattlark.attendant.ui.sale

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ItemTile
import app.wattlark.attendant.ui.components.KindChips
import app.wattlark.attendant.ui.components.MachineSheet
import app.wattlark.attendant.ui.components.SaleBar
import app.wattlark.attendant.ui.components.SaleSheet
import app.wattlark.attendant.ui.components.SaleSheetActions
import app.wattlark.attendant.ui.components.SaleSheetModel
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.formatMoney

/** The Sell tab: kind chips over a two-column tile grid, the sale bar, and the sale sheet. */
@Composable
fun SaleScreen(viewModel: SaleViewModel, currency: String) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    UndoAndRecorded(state, viewModel, currency, snackbar)

    Box(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.fillMaxSize()) {
            state.banner?.let { StatusBanner(it) }
            Column(modifier = Modifier.padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(R.string.sale_title), style = MaterialTheme.typography.displaySmall, modifier = Modifier.padding(top = 16.dp))
                KindChips(state.filter, viewModel::filter)
            }
            Box(modifier = Modifier.weight(1f)) { Catalogue(state, viewModel, currency) }
            AnimatedVisibility(visible = state.lines.isNotEmpty(), enter = fadeIn(tween(200)), exit = fadeOut(tween(200))) {
                SaleBar(state.count, state.totalMinor, currency, viewModel::openSheet, viewModel::openSheet, Modifier.padding(8.dp))
            }
        }
        SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
    }

    state.choosingMachineFor?.let { item ->
        MachineSheet(item, state.machinesFor(item), viewModel::chooseMachine, viewModel::dismissMachines)
    }
    if (state.sheetOpen) SaleSheet(state.sheetModel(currency), viewModel.sheetActions())
}

@Composable
private fun Catalogue(state: SaleScreenState, viewModel: SaleViewModel, currency: String) {
    val grid = Modifier.fillMaxSize()
    val padding = PaddingValues(16.dp)
    val spacing = Arrangement.spacedBy(8.dp)
    when {
        state.loading -> {
            val loading = stringResource(R.string.loading)
            LazyVerticalGrid(GridCells.Fixed(2), grid.semantics { contentDescription = loading }, contentPadding = padding, verticalArrangement = spacing, horizontalArrangement = spacing) {
                items(6) { SkeletonTile() }
            }
        }
        state.catalogue == null -> Column(modifier = Modifier.padding(16.dp)) {
            TextButton(onClick = viewModel::loadCatalogue) { Text(stringResource(R.string.try_again)) }
        }
        state.items.isEmpty() -> Text(stringResource(R.string.sale_empty), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(16.dp))
        else -> LazyVerticalGrid(GridCells.Fixed(2), grid, contentPadding = padding, verticalArrangement = spacing, horizontalArrangement = spacing) {
            items(state.items, key = { it.id }) { item -> ItemTile(item, currency, onClick = { viewModel.tap(item) }) }
        }
    }
}

@Composable
private fun SkeletonTile() {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(96.dp)
            .background(MaterialTheme.colorScheme.surfaceContainerHigh, MaterialTheme.shapes.medium),
    )
}

/** The undo snackbar after a line is swiped away, and the confirmation after a sale is recorded. */
@Composable
private fun UndoAndRecorded(state: SaleScreenState, viewModel: SaleViewModel, currency: String, snackbar: SnackbarHostState) {
    val removedText = state.removed?.let { stringResource(R.string.sale_removed, it.item.name) }
    val undo = stringResource(R.string.sale_undo)
    LaunchedEffect(state.removed) {
        removedText ?: return@LaunchedEffect
        val result = snackbar.showSnackbar(removedText, actionLabel = undo, duration = SnackbarDuration.Short)
        if (result == SnackbarResult.ActionPerformed) viewModel.undoRemove() else viewModel.forgetRemoved()
    }
    val recordedText = state.recorded?.let { stringResource(R.string.sale_recorded, formatMoney(it.totalMinor, currency)) }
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
    gcashRef = gcashRef,
    totalMinor = totalMinor,
    currency = currency,
    busy = busy,
    canConfirm = canConfirm,
    problem = problem?.let {
        when (it) {
            SaleProblem.NoOpenShift -> stringResource(R.string.sale_problem_no_open_shift)
            is SaleProblem.Refused -> it.message ?: stringResource(R.string.problem_refused)
        }
    } ?: banner?.let {
        // The banner sits behind the sheet, so the sheet repeats it.
        when (it) {
            Status.Unreachable -> stringResource(R.string.status_unreachable)
            Status.PricesChanged -> stringResource(R.string.status_prices_changed)
        }
    },
)

private fun SaleViewModel.sheetActions() = SaleSheetActions(
    onQuantity = ::setQuantity,
    onRemove = ::remove,
    onPayment = ::pay,
    onGcashRef = ::gcashRefChanged,
    onConfirm = ::confirm,
    onDismiss = ::closeSheet,
)
