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
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SoldPhotos
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/** What was sold, only to read: the lines at the prices of the sale, the total and how it was paid. */
@Composable
fun SoldSheet(sheet: ShiftSheet.Sold, shop: Shop, pictures: PriceListPictures, photos: ShownPhotos, onDismiss: () -> Unit) = AppSheet(onDismiss) {
    val sold = sheet.sold
    Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
        SoldHead(sold, sheet.nowMs, shop)
        sold.lines?.forEach {
            SoldLine(it, shop.currency, pictures)
            PhotosOfLine(it, photos)
        }
            ?: Text(stringResource(R.string.sold_needs_connection), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(ScreenMargin))
        HorizontalDivider(color = AppColors.Divider, modifier = Modifier.padding(vertical = 8.dp))
        TextAndAmount(stringResource(R.string.sale_total), formatMoney(sold.totalMinor, shop.currency), Modifier.fillMaxWidth().padding(horizontal = ScreenMargin))
        Column(modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
            Text(howPaidText(sold.paid), style = MaterialTheme.typography.bodyLarge, color = if (sold.paid == HowPaid.NotPaid) AppColors.Warning else Color.Unspecified)
            (sold.order?.let { orderText(it, sold.bagName) } ?: sold.bagName)?.let { Fact(it) }
            sold.owner?.let { Fact(stringResource(R.string.sold_by_owner, it)) }
        }
    }
}

@Composable
private fun SoldHead(sold: SoldSale, nowMs: Long, shop: Shop) = Column(modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp)) {
    Text(stringResource(R.string.sale_sheet_title), style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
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
private fun soldAt(ms: Long, certain: Boolean, nowMs: Long, timeZone: String): String {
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
        line.parts.forEach { Fact(stringResource(R.string.sold_quantity, it.quantity, it.itemName)) }
    }
}

/** Under the text of [line]; in a package each under the name of its service. */
@Composable
private fun PhotosOfLine(line: SaleLine, photos: ShownPhotos) {
    val parts = line.parts.filter { it.photos.isNotEmpty() || it.noPhoto != null }
    if (line.photos.isEmpty() && line.noPhoto == null && parts.isEmpty()) return
    val start = if (largeFont()) ScreenMargin else ScreenMargin + 64.dp
    Column(verticalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.fillMaxWidth().padding(start = start, end = ScreenMargin, bottom = 8.dp)) {
        SoldPhotos(line.itemName, line.photos, photos, line.noPhoto)
        parts.forEach {
            Fact(it.itemName)
            SoldPhotos(it.itemName, it.photos, photos, it.noPhoto)
        }
    }
}

/** The amount goes under the text when both do not fit on one line. */
@Composable
private fun TextAndAmount(text: String, amount: String, modifier: Modifier) = FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = modifier) {
    Text(text, style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(end = 12.dp).weight(1f, fill = !largeFont()))
    Text(amount, style = MaterialTheme.typography.titleSmall)
}

@Composable
private fun Fact(text: String) = Text(text, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
