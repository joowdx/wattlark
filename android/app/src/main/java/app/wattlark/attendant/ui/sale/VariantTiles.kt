package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.WhyNot
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.Fact
import app.wattlark.attendant.ui.components.Mark
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.TileMark
import app.wattlark.attendant.ui.components.TileRows
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.priceText
import app.wattlark.attendant.ui.components.unitsOf
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture

class VariantActions(
    /** The value with this id, of the option at this place. */
    val onPick: (Int, String) -> Unit,
    val onDone: () -> Unit,
    val onDismiss: () -> Unit,
)

/** The variants that are open, over Sell or over the sale. */
@Composable
fun OpenVariants(state: SaleScreenState, viewModel: SaleViewModel, currency: String) {
    state.variantSheet?.let { VariantTiles(it, currency, state.unitsAreOwn, viewModel.variants.actions()) }
}

private fun SaleVariants.actions() = VariantActions(onPick = ::pick, onDone = ::done, onDismiss = ::close)

/** One large tile for each value of each option. The last pick closes it, or Done where a line can change more than one. */
@Composable
fun VariantTiles(sheet: VariantSheet, currency: String, ownUnits: Boolean, actions: VariantActions) = AppSheet(actions.onDismiss) {
    val options = sheet.family.options
    val facts = options.singleOrNull()?.name ?: priceText(sheet.prices, currency)
    SheetHead(sheet.family.name, facts) { Picture(sheet.variants.first().picture, it) }
    Column(modifier = Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin, vertical = 8.dp)) {
        sheet.options.forEachIndexed { at, tiles ->
            if (options.size > 1) OptionName(options[at].name, isFirst = at == 0)
            Values(tiles, currency, ownUnits, onPick = { actions.onPick(at, it) })
        }
    }
    if (sheet.waitsForDone) {
        val price = sheet.pickedVariant?.priceMinor
        TilesFoot(stringResource(R.string.variant_price), price?.let { formatMoney(it, currency) }.orEmpty(), stringResource(R.string.add_ons_done), actions.onDone, enabled = price != null)
    }
}

@Composable
private fun OptionName(name: String, isFirst: Boolean) =
    Text(name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = if (isFirst) 0.dp else 18.dp, bottom = 10.dp).semantics { heading() })

@Composable
private fun Values(tiles: List<VariantTile>, currency: String, ownUnits: Boolean, onPick: (String) -> Unit) {
    val large = largeFont()
    BoxWithConstraints(modifier = Modifier.fillMaxWidth().selectableGroup()) {
        val columns = columnsFor(tiles.size, maxWidth, large)
        val hasMark = maxWidth / columns >= RoomForMark
        TileRows(tiles, columns, down = 12.dp, Modifier.height(IntrinsicSize.Max)) { tile, modifier ->
            ValueTile(tile, currency, ownUnits, hasMark, onTap = { onPick(tile.of.value.id) }, modifier.fillMaxHeight())
        }
    }
}

/** Full rows where it can be, and more in a row on a wide sheet. */
private fun columnsFor(values: Int, width: Dp, large: Boolean) = when {
    large -> 2
    width >= 560.dp -> values.coerceIn(2, 4)
    values % 3 == 0 -> 3
    else -> 2
}

private val ValueShape = RoundedCornerShape(10.dp)

/** In a narrower tile only the ring says that it is picked. */
private val RoomForMark = 150.dp

/** It reads as one: "Deep, from ₱ 299.00", or "200 ml, ₱ 200.00, 3 on hand". */
@Composable
private fun ValueTile(tile: VariantTile, currency: String, ownUnits: Boolean, hasMark: Boolean, onTap: () -> Unit, modifier: Modifier) {
    val value = tile.of
    val reason = reasonText(tile)
    val price = value.priceMinor?.let { formatMoney(it, currency) }?.let { if (value.exact) it else stringResource(R.string.price_from, it) }
    val onHand = value.onHand?.let { stringResource(R.string.tile_on_hand, it) }
    val spokenOwn = stringResource(R.string.units_this_tablet_spoken).takeIf { ownUnits && onHand != null }
    val spoken = (if (reason == null) listOfNotNull(value.value.name, price, onHand, spokenOwn) else listOf(value.value.name, reason)).joinToString(", ")
    val picked = stringResource(R.string.tile_picked)
    val ring = if (tile.isPicked) Modifier.border(3.dp, MaterialTheme.colorScheme.primary, ValueShape) else Modifier
    Box(
        modifier = modifier
            .clip(ValueShape)
            .background(AppColors.PaymentOption)
            .then(ring)
            .clickable(enabled = tile.canTap, role = Role.RadioButton, onClick = onTap)
            .semantics {
                contentDescription = spoken
                selected = tile.isPicked
                if (tile.isPicked) stateDescription = picked
            }
            .heightIn(min = 84.dp),
    ) {
        Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 12.dp).clearAndSetSemantics {}) {
            Text(
                value.value.name,
                style = MaterialTheme.typography.titleMedium,
                color = if (reason == null) AppColors.Text else AppColors.SecondaryText,
                modifier = Modifier.padding(end = if (hasMark) 32.dp else 0.dp),
            )
            price?.let { Fact(it, if (value.exact && reason == null) AppColors.Text else AppColors.SecondaryText) }
            when {
                reason != null -> Fact(reason, AppColors.Warning)
                onHand != null -> Fact(unitsOf(onHand, ownUnits))
            }
        }
        if (tile.isPicked && hasMark) Mark(TileMark.Picked, Modifier.align(Alignment.TopEnd).padding(8.dp))
    }
}

/** Null when it can be tapped. */
@Composable
private fun reasonText(tile: VariantTile): String? = when (val why = tile.of.why) {
    WhyNot.NotSold -> stringResource(R.string.variant_not_sold)
    is WhyNot.NotWith -> stringResource(R.string.not_with, why.values.joinToString(", "))
    WhyNot.NoneOnHand -> stringResource(R.string.pick_none_on_hand)
    null -> if (tile.short) tooFewText(tile.of.onHand ?: 0) else null
}
