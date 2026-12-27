package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SalePart
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.sale.PartPrice
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.ones
import app.wattlark.attendant.sale.partPrices
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.RowAddOns
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SoldPhotos
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PartFact
import app.wattlark.attendant.ui.theme.PartName
import app.wattlark.attendant.ui.theme.PriceListPictures

/** Of all that is under a line: the items of a package, photos and add-ons. */
private val PartIndent = 36.dp

/** What was sold, only to read: the lines at the prices of the sale, the total and how it was paid. */
@Composable
fun SoldSheet(sheet: ShiftSheet.Sold, shop: Shop, pictures: PriceListPictures, photos: ShownPhotos, onOrder: (Which) -> Unit, onDismiss: () -> Unit) = AppSheet(onDismiss) {
    val sold = sheet.sold
    Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
        SoldHead(sold, sheet.nowMs, shop)
        sold.lines?.forEach { line ->
            SoldLine(line, shop.currency, pictures)
            val prices = line.partPrices
            line.parts.forEachIndexed { i, part ->
                SoldPart(part, line.quantity * part.quantity, prices?.get(i), shop.currency, pictures)
                OnesUnder(part.ones(packages = line.quantity), photos, shop.currency, pictures, start = PartIndent + ScreenMargin)
            }
            OnesUnder(line.ones, photos, shop.currency, pictures, start = PartIndent)
        }
            ?: Text(stringResource(R.string.sold_needs_connection), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(ScreenMargin))
        AddedOnTop(sold.addOns, shop.currency, pictures)
        HorizontalDivider(color = AppColors.Divider, modifier = Modifier.padding(vertical = 8.dp))
        TextAndAmount(stringResource(R.string.sale_total), formatMoney(sold.totalMinor, shop.currency), Modifier.fillMaxWidth().padding(horizontal = ScreenMargin))
        Column(modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
            Text(howPaidText(sold.paid), style = MaterialTheme.typography.bodyLarge, color = if (sold.paid == HowPaid.NotPaid) AppColors.Warning else Color.Unspecified)
            (sold.order?.let { orderText(it, sold.bagName) } ?: sold.bagName)?.let { Fact(it) }
            sold.owner?.let { Fact(stringResource(R.string.sold_by_owner, it)) }
        }
        AddedLater(sold.addedLater, sheet.nowMs, shop)
        sold.openOrder?.let { order ->
            OutlinedPill(stringResource(R.string.sold_show_order), { onOrder(order) }, Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 8.dp))
        }
    }
}

@Composable
private fun SoldHead(sold: SoldSale, nowMs: Long, shop: Shop) = Column(modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
    val title = sold.addsTo?.let { stringResource(R.string.sold_added_to, it.number) } ?: stringResource(R.string.sale_sheet_title)
    Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
    sold.soldMs?.let { Fact(soldAt(it, sold.timeCertain, nowMs, shop.timeZone)) }
    val states = listOfNotNull(
        R.string.sale_state_waiting.takeIf { sold.waiting },
        sold.state.label.takeIf { sold.state != SaleState.Recorded },
        sold.undo?.label,
    )
    if (states.isNotEmpty()) {
        Text(states.map { stringResource(it) }.joinToString(" · "), style = MaterialTheme.typography.labelLarge, color = AppColors.Warning)
    }
}

/** "Today, 2:41 PM", or with the date of another day. */
@Composable
internal fun soldAt(ms: Long, certain: Boolean, nowMs: Long, timeZone: String): String {
    val at = formatShopTimeSince(ms, nowMs, timeZone)
    val time = if (certain) at else stringResource(R.string.time_about, at)
    return if (at == formatShopTime(ms, timeZone)) stringResource(R.string.sold_today, time) else time
}

@Composable
private fun SoldLine(line: SaleLine, currency: String, pictures: PriceListPictures) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(horizontal = ScreenMargin, vertical = 6.dp),
) {
    if (!largeFont()) Picture(pictures.of(line.itemId, line.itemKind), Modifier.size(52.dp))
    Column(modifier = Modifier.weight(1f)) {
        TextAndAmount(line.itemName, formatMoney(line.lineTotalMinor, currency), Modifier.fillMaxWidth())
        Fact(stringResource(R.string.sold_quantity, line.quantity, formatMoney(line.unitPriceMinor, currency)))
    }
}

/** A row for each of [ones] with its add-ons and photos, under the line or the part. */
@Composable
private fun OnesUnder(ones: List<SoldOne>, from: ShownPhotos, currency: String, pictures: PriceListPictures, start: Dp) {
    if (ones.isEmpty()) return
    Column(
        verticalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier.padding(start = if (largeFont()) ScreenMargin else start, end = ScreenMargin, bottom = 8.dp),
    ) {
        ones.forEach { one ->
            val addOns = RowAddOns(onOpen = null) { Column { one.addOns.forEach { AddedRow(it, currency, pictures) } } }
            SoldPhotos(one, from, addOns = addOns.takeIf { one.addOns.isNotEmpty() })
        }
    }
}

/** An item of the package above it; its amount is a share of the package's, so it is grey and not one more to add up. */
@Composable
private fun SoldPart(part: SalePart, quantity: Long, price: PartPrice?, currency: String, pictures: PriceListPictures) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(start = PartIndent, end = ScreenMargin).padding(vertical = 4.dp),
) {
    if (!largeFont()) Picture(pictures.of(part.itemId, part.itemKind), Modifier.size(32.dp))
    Column(modifier = Modifier.weight(1f)) {
        FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth()) {
            Text(part.itemName, style = PartName, modifier = Modifier.padding(end = 12.dp).weight(1f, fill = !largeFont()))
            price?.let { Text(formatMoney(it.amountMinor, currency), style = PartName, fontWeight = FontWeight.Normal, color = AppColors.SecondaryText) }
        }
        if (price == null) Text(stringResource(R.string.times, quantity), style = PartFact, color = AppColors.SecondaryText) else PriceInPackage(price, currency)
    }
}

/** With the item's own price struck out before it when that is higher. */
@Composable
private fun PriceInPackage(price: PartPrice, currency: String) {
    val own = formatMoney(price.ownMinor, currency)
    val inPackage = formatMoney(price.inPackageMinor, currency)
    if (!price.lower) {
        Text(stringResource(R.string.sold_quantity, price.quantity, inPackage), style = PartFact, color = AppColors.SecondaryText)
        return
    }
    val text = stringResource(R.string.sold_quantity, price.quantity, "$own $inPackage")
    val spoken = stringResource(R.string.sold_quantity_lower, price.quantity, inPackage, own)
    val struck = buildAnnotatedString {
        append(text)
        val at = text.indexOf(own)
        addStyle(SpanStyle(color = AppColors.SecondaryText.copy(alpha = 0.7f), textDecoration = TextDecoration.LineThrough), at, at + own.length)
    }
    Text(struck, style = PartFact, color = AppColors.SecondaryText, modifier = Modifier.semantics { contentDescription = spoken })
}

/** The amount goes under the text when both do not fit on one line. */
@Composable
internal fun TextAndAmount(text: String, amount: String, modifier: Modifier) = FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = modifier) {
    Text(text, style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(end = 12.dp).weight(1f, fill = !largeFont()))
    Text(amount, style = MaterialTheme.typography.titleSmall)
}

@Composable
private fun Fact(text: String) = Text(text, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
