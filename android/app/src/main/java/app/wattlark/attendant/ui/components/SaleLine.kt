package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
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
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.sale.PackageChange
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.sale.rows
import app.wattlark.attendant.sale.singleItems
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture
import kotlin.math.roundToInt

const val LINE_PICTURE_TAG = "line-picture"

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
            val inParts = line.singleItems.filter { it.place.part != null }
            when {
                line.parts.isEmpty() -> Unit
                inParts.isEmpty() -> InPackage(line, onChoice = { actions.onChoice(line, it) })
                else -> InPackageWithPhotos(line, inParts, photos, onChoice = { actions.onChoice(line, it) })
            }
            val addOns = LineRowAddOns(currency, actions.onAddOns).takeIf { !line.addOns.isEmpty }
            if (line.rows.isNotEmpty()) ItemRows(line.rows, photos, Modifier.underLine(), addOns)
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
    val total = formatMoney(line.ownMinor, currency)
    Row(
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        if (!largeFont()) Picture(item.picture, Modifier.size(52.dp).testTag(LINE_PICTURE_TAG))
        Column(modifier = Modifier.weight(1f).semantics(mergeDescendants = true) { contentDescription = "${item.name}, $total" }) {
            Text(line.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.clearAndSetSemantics {})
            line.values?.let { VariantButton(it, line, onClick = { actions.onVariant(line) }) }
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

/** The [values] of the variant, or an ask for them; under the name, without an indent of its own. */
@Composable
private fun VariantButton(values: String, line: DraftLine, onClick: () -> Unit) {
    val mustPick = values.isEmpty()
    val color = if (mustPick) AppColors.Warning else AppColors.SecondaryOnColor
    val spoken = if (mustPick) stringResource(R.string.variant_pick_spoken, line.name) else stringResource(R.string.variant_change, line.item.name)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        modifier = Modifier
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 48.dp),
    ) {
        Text(
            values.ifEmpty { stringResource(R.string.variant_pick) },
            style = MaterialTheme.typography.bodyMedium,
            color = color,
            modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {},
        )
        Icon(painterResource(R.drawable.ic_down), contentDescription = null, tint = color, modifier = Modifier.size(18.dp))
    }
}

/** The one indent of all that is under a line; large text needs the width. */
@Composable
private fun Modifier.underLine() = fillMaxWidth().padding(start = if (largeFont()) ScreenMargin else 40.dp, end = ScreenMargin, bottom = 10.dp)

/** What is in one: the fixed parts to read, and a button for each choice. */
@Composable
private fun InPackage(line: DraftLine, onChoice: (Int) -> Unit) {
    val fixed = line.parts.filter { it.choice == null }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underLine()) {
        if (fixed.isNotEmpty()) Text(contentsText(fixed), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            line.parts.forEachIndexed { place, part -> if (part.choice != null) ChoiceButton(part, onClick = { onChoice(place) }) }
        }
    }
}

/** Each part in a row of its own, with the photos of what is [asked] below it. */
@Composable
private fun InPackageWithPhotos(line: DraftLine, asked: List<SingleItem>, photos: LinePhotos, onChoice: (Int) -> Unit) {
    line.parts.forEachIndexed { place, part ->
        if (part.choice != null) {
            Box(modifier = Modifier.underLine()) { ChoiceButton(part, onClick = { onChoice(place) }) }
        } else {
            FixedPart(part, line.quantity)
        }
        val items = asked.filter { it.place.part == place }
        if (items.isNotEmpty()) ItemRows(items, photos, Modifier.underLine())
    }
}

@Composable
private fun FixedPart(part: DraftPart, packages: Long) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.underLine()) {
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
    Column(modifier = Modifier.underLine()) {
        changes.forEach { Text(changeText(it, currency), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning) }
    }
}

@Composable
fun changeText(change: PackageChange, currency: String): String = when (change) {
    is PackageChange.Price -> stringResource(R.string.package_now_price, formatMoney(change.nowMinor, currency), formatMoney(change.wasMinor, currency))
    is PackageChange.NowWith -> stringResource(R.string.package_now_with, quantityOf(change.quantity, change.name))
    is PackageChange.NoLongerWith -> stringResource(R.string.package_no_longer_with, change.name)
    is PackageChange.AddOnPrice -> stringResource(R.string.add_on_now_price, change.name, formatMoney(change.nowMinor, currency), formatMoney(change.wasMinor, currency))
    is PackageChange.AddOnGone -> stringResource(R.string.add_on_gone, change.name)
    is PackageChange.AddOnOnlyOne -> stringResource(R.string.add_on_only_one, change.name)
    PackageChange.NoLongerSold -> stringResource(R.string.item_no_longer_sold)
    is PackageChange.NowInVariants -> stringResource(R.string.item_now_in_variants)
    is PackageChange.NowSoMany -> stringResource(R.string.package_now_so_many, change.quantity, change.name)
}
