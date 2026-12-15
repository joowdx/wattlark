package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.StockItem

/**
 * A shelf count: units counted per product, sent as one submission (AS5-2, AS5-4). Products left
 * blank are not counted; the server works out the variance.
 */
@Composable
fun CountScreen(sheet: StockSheet.Count, items: List<StockItem>, draft: StockDraft, busy: Boolean, problem: StockProblem?, viewModel: StockViewModel) {
    val ordered = items.sortedByDescending { it.id == sheet.focus }
    StockSheetFrame(
        title = stringResource(R.string.count_title),
        submitLabel = stringResource(R.string.count_submit),
        canSubmit = draft.ready,
        busy = busy,
        problem = problem,
        onSubmit = viewModel::submit,
        onDismiss = viewModel::close,
    ) {
        Text(stringResource(R.string.count_hint), style = MaterialTheme.typography.bodyLarge)
        ordered.forEach { item ->
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(item.name, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Bold)
                WholeNumberField(
                    value = draft.counts[item.id].orEmpty(),
                    onChange = { viewModel.countChanged(item.id, it) },
                    label = stringResource(R.string.count_counted, item.unit),
                    enabled = !busy,
                )
            }
        }
    }
}
