package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.sale.SellCard
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PictureShape
import app.wattlark.attendant.ui.theme.PillShape
import app.wattlark.attendant.ui.theme.picture
import app.wattlark.attendant.ui.theme.pressEffect
import java.util.Locale

/** A product or service, or one with variants: picture, name, price, the units on hand as stored, and how many are in the sale. [ownUnits] when only this tablet counted them. Not [enabled] when no more can be sold. */
@Composable
fun ItemCard(card: SellCard, currency: String, inSale: Long, ownUnits: Boolean, enabled: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val item = card.item
    val interactions = remember { MutableInteractionSource() }
    // Reads as one item, e.g. "Detergent, product, ₱ 15.00, 22 on hand, sachet, low stock".
    val spoken = listOfNotNull(
        item.name,
        stringResource(item.kind.spokenName),
        priceText(card.prices, currency, R.string.price_range_spoken),
        item.onHand?.let { spokenStock(it, item.unit.orEmpty(), item.low, item.belowZero, ownUnits) },
        spokenInSale(inSale),
    ).joinToString(", ")
    Column(
        modifier = modifier
            .fillMaxWidth()
            .pressEffect(interactions)
            .dimmedUnless(enabled)
            .clickable(interactions, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        Box {
            Picture(
                item.picture,
                Modifier.fillMaxWidth().clip(PictureShape).indication(interactions, ripple()),
            )
            CountBadge(inSale, Modifier.align(Alignment.TopEnd).padding(8.dp))
        }
        Column(modifier = Modifier.padding(top = 8.dp).clearAndSetSemantics {}) {
            Text(item.name, style = MaterialTheme.typography.titleSmall, maxLines = if (largeFont()) 2 else 1, overflow = TextOverflow.Ellipsis)
            Text(priceText(card.prices, currency), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
            item.onHand?.let { StockLine(it, item, ownUnits) }
        }
    }
}

/** The lowest and the highest, or the one price when all are the same. */
@Composable
fun priceText(prices: LongRange, currency: String, range: Int = R.string.price_range): String =
    if (prices.first == prices.last) formatMoney(prices.first, currency) else stringResource(range, formatMoney(prices.first, currency), formatMoney(prices.last, currency))

@Composable
fun StockLine(onHand: Long, item: CatalogueItem, ownUnits: Boolean) {
    val flag = stockFlag(item.low, item.belowZero)
    val text = when {
        onHand == 0L -> stringResource(R.string.pick_none_on_hand)
        flag == null -> stringResource(R.string.item_on_hand, onHand, item.unit.orEmpty())
        flag == StockFlag.Low -> stringResource(R.string.item_low_left, onHand)
        else -> stringResource(R.string.item_below_zero_by, formatUnits(onHand))
    }
    Text(
        unitsOf(text, ownUnits),
        style = MaterialTheme.typography.bodySmall,
        fontWeight = if (flag == null) FontWeight.Normal else FontWeight.SemiBold,
        color = flag?.color ?: AppColors.SecondaryText,
    )
}

/** Units in the sale, in the highlight colour; nothing at 0. */
@Composable
fun CountBadge(count: Long, modifier: Modifier = Modifier) {
    if (count == 0L) return
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
            .defaultMinSize(28.dp, 28.dp)
            .background(MaterialTheme.colorScheme.primary, PillShape)
            .padding(horizontal = 8.dp)
            .clearAndSetSemantics {},
    ) {
        Text(count.toString(), style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onPrimary)
    }
}

enum class StockFlag(val label: Int, val spoken: Int, val color: Color) {
    Low(R.string.item_low, R.string.item_low_spoken, AppColors.Warning),
    BelowZero(R.string.item_below_zero, R.string.item_below_zero_spoken, AppColors.Problem),
}

/** The server's flags; below zero counts first. */
fun stockFlag(low: Boolean?, belowZero: Boolean?): StockFlag? = when {
    belowZero == true -> StockFlag.BelowZero
    low == true -> StockFlag.Low
    else -> null
}

/** "22 on hand · sachet · this tablet" when the other tablets' and the owner's changes may be missing. */
@Composable
fun unitsOf(text: String, ownUnits: Boolean): String = if (ownUnits) stringResource(R.string.units_this_tablet, text) else text

/** "22 on hand, sachet, low stock, this tablet". */
@Composable
fun spokenStock(onHand: Long, unit: String, low: Boolean?, belowZero: Boolean?, ownUnits: Boolean): String = listOfNotNull(
    stringResource(R.string.item_on_hand_spoken, onHand, unit),
    stockFlag(low, belowZero)?.let { stringResource(it.spoken) },
    stringResource(R.string.units_this_tablet_spoken).takeIf { ownUnits },
).joinToString(", ")

@Composable
fun spokenInSale(count: Long): String? = count.takeIf { it > 0 }?.let { stringResource(R.string.item_in_sale, it) }

/** Units with a real minus sign, as in "−2". */
fun formatUnits(units: Long): String = String.format(Locale.getDefault(), "%d", units).replace('-', '−')

val ItemKind.spokenName: Int
    get() = when (this) {
        ItemKind.Washer -> R.string.kind_washer
        ItemKind.Dryer -> R.string.kind_dryer
        ItemKind.Product -> R.string.kind_product
        ItemKind.Service -> R.string.kind_service
        ItemKind.Package -> R.string.kind_package
    }
