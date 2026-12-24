package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.ActionSheet
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.RoundButton
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetAction
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/**
 * One sale: what was sold, when and how it was paid, the owner's name when they sold it (011 AS1-6),
 * and its state when it is not simply recorded; [waiting] while the tablet still has to send it.
 */
@Composable
fun SaleRow(sale: Sale, waiting: Boolean, shop: Shop, pictures: PriceListPictures, onMenu: () -> Unit) {
    val time = saleTime(sale, shop)
    val payment = listOfNotNull(sale.method?.name ?: stringResource(R.string.sale_cash), sale.reference).joinToString(" · ")
    val amount = formatMoney(sale.totalMinor, shop.currency)
    val state = listOfNotNull(
        R.string.sale_state_waiting.takeIf { waiting },
        sale.state.label.takeIf { !waiting || sale.state != SaleState.Recorded },
    ).map { stringResource(it) }.joinToString(" · ")
    val owner = sale.ownerName?.let { stringResource(R.string.sale_by_owner, it) }
    val spoken = listOfNotNull(sale.words, "$time, $payment", owner, amount, state).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(start = ScreenMargin, end = 8.dp, top = 6.dp, bottom = 6.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.weight(1f).clearAndSetSemantics { contentDescription = spoken },
        ) {
            if (!largeFont()) SalePicture(sale, pictures, Modifier.size(52.dp))
            Column(modifier = Modifier.weight(1f)) {
                FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth()) {
                    Text(sale.words, style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(end = 12.dp).weight(1f, fill = !largeFont()))
                    Text(amount, style = MaterialTheme.typography.titleSmall)
                }
                Text("$time · $payment", style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
                owner?.let { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.SecondaryText) }
                if (waiting || sale.state != SaleState.Recorded) {
                    Text(state, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning)
                }
            }
        }
        if (sale.canAskVoid || sale.hasPhoto) {
            RoundButton(R.drawable.ic_dots, stringResource(R.string.sale_more, time), onMenu, filled = false)
        } else {
            Spacer(Modifier.width(48.dp))
        }
    }
}

/** What the row's menu button opens. */
@Composable
fun SaleActions(sale: Sale, shop: Shop, pictures: PriceListPictures, onPhoto: () -> Unit, onVoid: () -> Unit, onDismiss: () -> Unit) {
    val photo = SheetAction(R.drawable.ic_photo, stringResource(R.string.sale_photo), onPhoto)
    val void = SheetAction(R.drawable.ic_void, stringResource(R.string.void_request), onVoid)
    ActionSheet(
        title = sale.words,
        facts = saleFacts(sale, shop),
        actions = listOfNotNull(photo.takeIf { sale.hasPhoto }, void.takeIf { sale.canAskVoid }),
        onDismiss = onDismiss,
    ) { SalePicture(sale, pictures, it) }
}

@Composable
internal fun saleFacts(sale: Sale, shop: Shop) = "${saleTime(sale, shop)} · ${formatMoney(sale.totalMinor, shop.currency)}"

/** "about 14:20" when the tablet could not be sure of the time. */
@Composable
private fun saleTime(sale: Sale, shop: Shop): String {
    val time = formatShopTime(sale.tsMs, shop.timeZone)
    return if (sale.timeCertain) time else stringResource(R.string.time_about, time)
}

@Composable
private fun SalePicture(sale: Sale, pictures: PriceListPictures, modifier: Modifier) {
    sale.lines.firstOrNull()?.let { Picture(pictures.of(it.itemId, it.itemKind), modifier) }
}

/** "Wash · Washer 2, Dry · Dryer 1, Detergent ×2" */
private val Sale.words: String
    get() = lines.joinToString { line ->
        listOfNotNull(line.itemName, line.machine?.name).joinToString(" · ") + if (line.quantity > 1) " ×${line.quantity}" else ""
    }

/** Who sold it when that is the owner. */
internal val Sale.ownerName: String? get() = recordedBy.takeIf { byOwner }

/** Only the owner voids the owner's sales (011 AS1-7). */
internal val Sale.canAskVoid: Boolean get() = !byOwner && (state == SaleState.Recorded || state == SaleState.VoidRejected)

/** Its photo is with the server, or on its way there. */
private val Sale.hasPhoto: Boolean get() = photo == PhotoState.Here || photo == PhotoState.Waiting

private val SaleState.label: Int
    get() = when (this) {
        SaleState.Recorded -> R.string.sale_state_recorded
        SaleState.VoidPending -> R.string.sale_state_void_pending
        SaleState.Voided -> R.string.sale_state_voided
        SaleState.VoidRejected -> R.string.sale_state_void_rejected
    }
