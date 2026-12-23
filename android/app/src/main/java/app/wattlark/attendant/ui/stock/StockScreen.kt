package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

/** The Stock tab: each product's units on hand, with stock in, write-off and count (US4, US5). */
@Composable
fun StockScreen(viewModel: StockViewModel, timeZone: String) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    SavedSnackbar(state.saved, snackbar, viewModel::dismissSaved)

    Box(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.fillMaxSize()) {
            state.banner?.let { StatusBanner(it) }
            Products(state, viewModel, timeZone)
        }
        SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
    }
    StockSheets(state, viewModel)
}

@Composable
private fun Products(state: StockScreenState, viewModel: StockViewModel, timeZone: String) {
    val items = state.items
    LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        item {
            Text(stringResource(R.string.stock_title), style = MaterialTheme.typography.displaySmall, modifier = Modifier.padding(bottom = 8.dp))
        }
        when {
            state.loading -> items(4) { SkeletonRow() }
            items == null -> item {
                Column {
                    if (state.banner == null) state.problem?.let { ProblemText(stockProblemText(it)) }
                    TextButton(onClick = viewModel::load, modifier = Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.try_again)) }
                }
            }
            items.isEmpty() -> item { Text(stringResource(R.string.stock_empty), style = MaterialTheme.typography.bodyLarge) }
            else -> {
                item {
                    OutlinedButton(
                        onClick = { viewModel.open(StockSheet.Count(focus = null)) },
                        shape = PillShape,
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                    ) { Text(stringResource(R.string.count_shelf)) }
                }
                items(items, key = { it.id }) { item -> StockRow(item, timeZone, viewModel::open) }
            }
        }
    }
}

/** Name, units on hand as stored, Low / Below zero as words, the last count, and the three actions. */
@Composable
fun StockRow(item: StockItem, timeZone: String, onAction: (StockSheet) -> Unit) {
    val stock = stringResource(R.string.stock_on_hand, item.onHand, item.unit)
    val counted = item.lastCountMs?.let { stringResource(R.string.stock_last_count, formatShopTime(it, timeZone, withDate = true)) }
        ?: stringResource(R.string.stock_never_counted)
    Surface(color = MaterialTheme.colorScheme.surfaceContainerHigh, shape = MaterialTheme.shapes.medium) {
        Column(modifier = Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Column(modifier = Modifier.semantics(mergeDescendants = true) {}) {
                Text(item.name, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Bold)
                Text(stock, style = MaterialTheme.typography.bodyLarge)
                StockFlag(item)
                Text(counted, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                RowAction(stringResource(R.string.stock_in), stringResource(R.string.stock_in_for, item.name)) { onAction(StockSheet.StockIn(item)) }
                RowAction(stringResource(R.string.write_off), stringResource(R.string.write_off_for, item.name)) { onAction(StockSheet.WriteOff(item)) }
                RowAction(stringResource(R.string.count), stringResource(R.string.count_for, item.name)) { onAction(StockSheet.Count(item.id)) }
            }
        }
    }
}

@Composable
private fun StockFlag(item: StockItem) {
    val (text, color) = when {
        item.belowZero -> stringResource(R.string.item_below_zero) to MaterialTheme.colorScheme.error
        item.low -> stringResource(R.string.item_low) to AppColors.Warning
        else -> return
    }
    Text(text, style = MaterialTheme.typography.labelLarge, color = color)
}

@Composable
private fun RowAction(label: String, spoken: String, onClick: () -> Unit) {
    TextButton(onClick = onClick, modifier = Modifier.heightIn(min = 48.dp).semantics { contentDescription = spoken }) {
        Text(label, style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
private fun SkeletonRow() {
    val loading = stringResource(R.string.loading)
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(112.dp)
            .background(MaterialTheme.colorScheme.surfaceContainerHigh, MaterialTheme.shapes.medium)
            .semantics { contentDescription = loading },
    )
}

@Composable
private fun StockSheets(state: StockScreenState, viewModel: StockViewModel) {
    val draft = state.draft?.takeIf { state.open } ?: return
    when (val sheet = draft.sheet) {
        is StockSheet.StockIn -> StockInSheet(sheet, draft, state.busy, state.problem, viewModel)
        is StockSheet.WriteOff -> WriteOffSheet(sheet, draft, state.busy, state.problem, viewModel)
        is StockSheet.Count -> CountScreen(sheet, state.items.orEmpty(), draft, state.busy, state.problem, viewModel)
    }
}

@Composable
private fun SavedSnackbar(saved: StockEntryType?, snackbar: SnackbarHostState, onShown: () -> Unit) {
    val text = saved?.let {
        stringResource(
            when (it) {
                StockEntryType.StockIn -> R.string.stock_in_saved
                StockEntryType.WriteOff -> R.string.write_off_saved
                StockEntryType.Count -> R.string.count_saved
            },
        )
    }
    LaunchedEffect(saved) {
        text ?: return@LaunchedEffect
        snackbar.showSnackbar(text, duration = SnackbarDuration.Short)
        onShown()
    }
}
