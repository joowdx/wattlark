package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ExtraAddOn
import app.wattlark.attendant.api.ExtraSale
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PriceListPictures

// The sheet of a sale that added to an order, and of the one that it added to (024 US8).

/** What an extra sale sold, each under the single item that it is for. */
@Composable
internal fun AddedOnTop(addOns: List<ExtraAddOn>, currency: String, pictures: PriceListPictures) =
    addOns.groupBy { Triple(it.line, it.with, it.piece) }.forEach { (of, same) ->
        val (_, with, piece) = of
        Text(
            "$with $piece",
            style = MaterialTheme.typography.bodySmall,
            color = AppColors.SecondaryText,
            modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp),
        )
        same.forEach { AddedRow(it.sold, currency, pictures, Modifier.padding(horizontal = ScreenMargin)) }
    }

/** One add-on with how many, the price of one and the amount, as it was sold. */
@Composable
internal fun AddedRow(addOn: SaleAddOn, currency: String, pictures: PriceListPictures, modifier: Modifier = Modifier) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(vertical = 6.dp),
) {
    if (!largeFont()) Picture(pictures.of(addOn.itemId, addOn.itemKind), Modifier.size(36.dp))
    Column(modifier = Modifier.weight(1f)) {
        TextAndAmount(addOn.itemName, formatMoney(addOn.totalMinor, currency), Modifier.fillMaxWidth())
        Text(
            stringResource(R.string.sold_quantity, addOn.quantity, formatMoney(addOn.unitPriceMinor, currency)),
            style = MaterialTheme.typography.bodySmall,
            color = AppColors.SecondaryText,
        )
    }
}

/** When each was, and what it cost on top of this sale. */
@Composable
internal fun AddedLater(extras: List<ExtraSale>, nowMs: Long, shop: Shop) {
    if (extras.isEmpty()) return
    Column(modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
        Text(stringResource(R.string.sold_added_later), style = MaterialTheme.typography.titleSmall, modifier = Modifier.semantics { heading() })
        extras.forEach { extra ->
            val at = soldAt(extra.tsMs, certain = true, nowMs, shop.timeZone)
            val words = if (extra.voided) "$at · ${stringResource(R.string.sale_state_voided)}" else at
            TextAndAmount(words, formatMoney(extra.totalMinor, shop.currency), Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(vertical = 4.dp))
        }
    }
}
