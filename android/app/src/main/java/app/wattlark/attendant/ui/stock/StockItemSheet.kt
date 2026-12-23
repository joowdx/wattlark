package app.wattlark.attendant.ui.stock

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.components.ActionSheet
import app.wattlark.attendant.ui.components.SheetAction
import app.wattlark.attendant.ui.components.formatUnits

/** What a stock row opens: the three things an attendant can record for one product. */
@Composable
fun StockItemSheet(item: StockItem, onAction: (StockSheet) -> Unit, onDismiss: () -> Unit) {
    ActionSheet(
        title = item.name,
        facts = stringResource(R.string.stock_on_hand, formatUnits(item.onHand), item.unit),
        actions = listOf(
            SheetAction(R.drawable.ic_stock_in, stringResource(R.string.stock_in)) { onAction(StockSheet.StockIn(item)) },
            SheetAction(R.drawable.ic_write_off, stringResource(R.string.write_off)) { onAction(StockSheet.WriteOff(item)) },
            SheetAction(R.drawable.ic_count, stringResource(R.string.count)) { onAction(StockSheet.Count(item.id)) },
        ),
        onDismiss = onDismiss,
    ) { StockPicture(item, it) }
}
