package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.sale.PackageChange
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.sale.singleItems
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PillShape
import app.wattlark.attendant.ui.theme.picture
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SwipeableLine(line: DraftLine, currency: String, canAdd: Boolean, photos: LinePhotos, actions: SaleSheetActions) {
    val threshold = SwipeToDismissBoxDefaults.positionalThreshold
    // Not saved, so a line that Undo brings back is not still swiped away.
    val swipe = remember { SwipeToDismissBoxState(SwipeToDismissBoxValue.Settled, threshold) }
    SwipeToDismissBox(
        state = swipe,
        enableDismissFromStartToEnd = false,
        onDismiss = { if (it == SwipeToDismissBoxValue.EndToStart) actions.onRemove(line) },
        backgroundContent = { if (swipe.dismissDirection == SwipeToDismissBoxValue.EndToStart) Uncovered(swipe) },
    ) {
        Column {
            LineRow(line, currency, canAdd, actions)
            val asked = line.singleItems
            when {
                line.parts.isEmpty() -> if (asked.isNotEmpty()) PhotoRows(asked, photos, Modifier.underLine(36.dp))
                asked.isEmpty() -> InPackage(line, onChoice = { actions.onChoice(line, it) })
                else -> InPackageWithPhotos(line, asked, photos, onChoice = { actions.onChoice(line, it) })
            }
            if (line.changes.isNotEmpty()) Changes(line.changes, currency)
        }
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
private fun LineRow(line: DraftLine, currency: String, canAdd: Boolean, actions: SaleSheetActions) {
    val item = line.item
    val total = formatMoney(line.totalMinor, currency)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        if (!largeFont()) Picture(item.picture, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f).semantics(mergeDescendants = true) { contentDescription = "${item.name}, $total" }) {
            Text(item.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.clearAndSetSemantics {})
            Text(
                total,
                style = MaterialTheme.typography.bodySmall,
                color = AppColors.SecondaryOnColor,
                modifier = Modifier.clearAndSetSemantics {},
            )
        }
        QuantityStepper(
            item.name,
            onLess = { actions.onLess(line) },
            onMore = { actions.onMore(line) },
            canAdd = canAdd,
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

/** Large text needs the width. */
@Composable
private fun Modifier.underLine(start: Dp) = fillMaxWidth().padding(start = if (largeFont()) ScreenMargin else start, end = ScreenMargin, bottom = 10.dp)

/** What is in one: the fixed parts to read, and a chip for each choice. */
@Composable
private fun InPackage(line: DraftLine, onChoice: (Int) -> Unit) {
    val fixed = line.parts.filter { it.choice == null }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underLine(80.dp)) {
        if (fixed.isNotEmpty()) Text(contentsText(fixed), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            line.parts.forEachIndexed { place, part -> if (part.choice != null) PickChip(part, onClick = { onChoice(place) }) }
        }
    }
}

/** Each part in a row of its own, with the photos of what is [asked] below it. */
@Composable
private fun InPackageWithPhotos(line: DraftLine, asked: List<SingleItem>, photos: LinePhotos, onChoice: (Int) -> Unit) {
    line.parts.forEachIndexed { place, part ->
        if (part.choice != null) {
            Box(modifier = Modifier.underLine(36.dp)) { PickChip(part, onClick = { onChoice(place) }) }
        } else {
            FixedPart(part, line.quantity)
        }
        val items = asked.filter { it.place.part == place }
        if (items.isNotEmpty()) PhotoRows(items, photos, Modifier.underLine(if (LocalTablet.current) 80.dp else 36.dp))
    }
}

@Composable
private fun FixedPart(part: DraftPart, packages: Long) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.underLine(36.dp)) {
        part.item?.let { Picture(it.picture, Modifier.size(32.dp)) }
        Column(modifier = Modifier.weight(1f).semantics(mergeDescendants = true) {}) {
            Text(part.name, style = MaterialTheme.typography.bodyMedium)
            Text(stringResource(R.string.times, part.countIn(packages)), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        }
    }
}

/** What the owner changed in the package meanwhile. */
@Composable
private fun Changes(changes: List<PackageChange>, currency: String) {
    Column(modifier = Modifier.underLine(80.dp)) {
        changes.forEach { Text(changeText(it, currency), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning) }
    }
}

/** The picked product, or an outline that asks for one when there is none. */
@Composable
private fun PickChip(choice: DraftPart, onClick: () -> Unit) {
    val picked = choice.item?.let { quantityOf(choice.quantity, it.name) }
    val label = picked ?: stringResource(R.string.pick_choose, choice.name.lowercase())
    val spoken = picked?.let { stringResource(R.string.pick_change, choice.name, it) } ?: label
    val color = if (picked == null) AppColors.Warning else AppColors.Text
    val shape = if (picked == null) Modifier.border(2.dp, AppColors.Warning, PillShape) else Modifier.background(PickedChip)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        modifier = Modifier
            .clip(PillShape)
            .then(shape)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 48.dp)
            .padding(start = 16.dp, end = 14.dp),
    ) {
        Text(label, style = MaterialTheme.typography.titleSmall, color = color, modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {})
        Icon(painterResource(R.drawable.ic_down), contentDescription = null, tint = color, modifier = Modifier.size(18.dp))
    }
}

private val PickedChip = Color.White.copy(alpha = 0.14f)

@Composable
fun changeText(change: PackageChange, currency: String): String = when (change) {
    is PackageChange.Price -> stringResource(R.string.package_now_price, formatMoney(change.nowMinor, currency), formatMoney(change.wasMinor, currency))
    is PackageChange.NowWith -> stringResource(R.string.package_now_with, quantityOf(change.quantity, change.name))
    is PackageChange.NoLongerWith -> stringResource(R.string.package_no_longer_with, change.name)
    is PackageChange.NowSoMany -> stringResource(R.string.package_now_so_many, change.quantity, change.name)
}
