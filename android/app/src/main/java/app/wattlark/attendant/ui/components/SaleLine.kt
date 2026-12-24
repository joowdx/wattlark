package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxDefaults
import androidx.compose.material3.SwipeToDismissBoxState
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.layout.layout
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.sale.DraftLine
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SwipeableLine(line: DraftLine, currency: String, actions: SaleSheetActions) {
    val threshold = SwipeToDismissBoxDefaults.positionalThreshold
    // Not saved, so a line that Undo brings back is not still swiped away.
    val swipe = remember { SwipeToDismissBoxState(SwipeToDismissBoxValue.Settled, threshold) }
    SwipeToDismissBox(
        state = swipe,
        enableDismissFromStartToEnd = false,
        onDismiss = { if (it == SwipeToDismissBoxValue.EndToStart) actions.onRemove(line) },
        backgroundContent = { if (swipe.dismissDirection == SwipeToDismissBoxValue.EndToStart) Uncovered(swipe) },
    ) {
        LineRow(line, currency, actions)
    }
}

/** Only the part the line has left: the line itself has no background to hide the rest. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun RowScope.Uncovered(swipe: SwipeToDismissBoxState) {
    Box(contentAlignment = Alignment.CenterEnd, modifier = Modifier.fillMaxSize()) {
        Box(
            contentAlignment = Alignment.CenterEnd,
            modifier = Modifier
                .layout { measurable, constraints ->
                    val width = (-swipe.requireOffset()).roundToInt().coerceIn(0, constraints.maxWidth)
                    val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width, minHeight = constraints.maxHeight))
                    layout(width, placeable.height) { placeable.place(0, 0) }
                }
                .clipToBounds()
                .background(MaterialTheme.colorScheme.error)
                .padding(horizontal = 16.dp),
        ) {
            Text(stringResource(R.string.sale_remove), color = MaterialTheme.colorScheme.onError, softWrap = false)
        }
    }
}

@Composable
private fun LineRow(line: DraftLine, currency: String, actions: SaleSheetActions) {
    val item = line.item
    val detail = listOfNotNull(line.machine?.name, formatMoney(line.totalMinor, currency))
    val spoken = (listOf(item.name) + detail).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        if (!largeFont()) Picture(item.picture, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f).semantics(mergeDescendants = true) { contentDescription = spoken }) {
            Text(item.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.clearAndSetSemantics {})
            Text(
                detail.joinToString(" · "),
                style = MaterialTheme.typography.bodySmall,
                color = AppColors.SecondaryOnColor,
                modifier = Modifier.clearAndSetSemantics {},
            )
        }
        QuantityStepper(
            item.name,
            onLess = { actions.onQuantity(line, line.quantity - 1) },
            onMore = { actions.onQuantity(line, line.quantity + 1) },
        ) {
            Text(
                line.quantity.toString(),
                style = MaterialTheme.typography.titleMedium,
                textAlign = TextAlign.Center,
                modifier = Modifier.widthIn(min = 28.dp),
            )
        }
    }
}
