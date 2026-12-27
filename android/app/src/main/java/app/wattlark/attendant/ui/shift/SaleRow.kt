package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.clickable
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Ref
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
 * and its state when it is not simply recorded; [waiting] while the tablet still has to send it. [customer] is the
 * name of its order.
 */
@Composable
fun SaleRow(sale: Sale, customer: String?, waiting: Boolean, shop: Shop, pictures: PriceListPictures, onOpen: () -> Unit, onMenu: () -> Unit) {
    val time = saleTime(sale, shop)
    val payment = howPaidText(sale.howPaid)
    val amount = formatMoney(sale.totalMinor, shop.currency)
    val state = listOfNotNull(
        R.string.sale_state_waiting.takeIf { waiting },
        sale.state.label.takeIf { !waiting || sale.state != SaleState.Recorded },
        sale.taken?.undo?.label,
    ).map { stringResource(it) }.joinToString(" · ")
    val owner = sale.ownerName?.let { stringResource(R.string.sale_by_owner, it) }
    val spoken = listOfNotNull(sale.words, sale.ofOrder?.let { orderText(it, customer, ", ") }, "$time, $payment", owner, amount, state).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.fillMaxWidth().padding(end = 8.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.weight(1f).opensSold(spoken, onOpen).heightIn(min = 64.dp).padding(start = ScreenMargin, top = 6.dp, bottom = 6.dp),
        ) {
            if (!largeFont()) SalePicture(sale, pictures, Modifier.size(52.dp))
            Column(modifier = Modifier.weight(1f)) {
                FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth()) {
                    Text(sale.words, style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(end = 12.dp).weight(1f, fill = !largeFont()))
                    Text(amount, style = MaterialTheme.typography.titleSmall)
                }
                sale.ofOrder?.let { Text(orderText(it, customer), style = MaterialTheme.typography.bodyMedium) }
                Text("$time · $payment", style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
                owner?.let { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.SecondaryText) }
                if (waiting || sale.state != SaleState.Recorded || sale.taken?.undo != null) {
                    Text(state, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning)
                }
            }
        }
        if (sale.canAskVoid || sale.hasPhoto || sale.canUndoPayment) {
            RoundButton(R.drawable.ic_dots, stringResource(R.string.sale_more, time), onMenu, filled = false)
        } else {
            Spacer(Modifier.width(48.dp))
        }
    }
}

/** The part of a row that is one button, read as [spoken]; the menu is a button of its own beside it. */
@Composable
internal fun Modifier.opensSold(spoken: String, onOpen: () -> Unit) =
    clickable(onClickLabel = stringResource(R.string.sold_show), role = Role.Button, onClick = onOpen).clearAndSetSemantics { contentDescription = spoken }

/** What the row's menu button opens; for money taken later, [onUndo] takes it back. */
@Composable
fun SaleActions(
    sale: Sale,
    shop: Shop,
    pictures: PriceListPictures,
    onPhoto: () -> Unit,
    onUndo: () -> Unit,
    onVoid: () -> Unit,
    onDismiss: () -> Unit,
) {
    val photo = SheetAction(R.drawable.ic_photo, stringResource(R.string.sale_photo), onPhoto)
    val undo = SheetAction(R.drawable.ic_void, stringResource(R.string.payment_undo), onUndo)
    val void = SheetAction(R.drawable.ic_void, stringResource(R.string.void_request), onVoid)
    ActionSheet(
        title = sale.words,
        facts = saleFacts(sale, shop),
        actions = listOfNotNull(photo.takeIf { sale.hasPhoto }, undo.takeIf { sale.canUndoPayment }, void.takeIf { sale.canAskVoid }),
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
    sale.things.firstOrNull()?.let { Picture(pictures.of(it.itemId, it.itemKind), modifier) }
}

/** One thing that a sale is of. */
internal data class Thing(val itemId: String, val itemName: String, val itemKind: ItemKind, val quantity: Long)

/** What it sold; for one that added to an order, that. */
internal val Sale.things: List<Thing>
    get() = lines.map { Thing(it.itemId, it.itemName, it.itemKind, it.quantity) } + addOns.map { Thing(it.itemId, it.itemName, it.itemKind, it.quantity) }

/** "Wash, Dry, Detergent ×2"; packages with different things picked are told apart in the sheet. */
internal val Sale.words: String
    get() = things.groupBy { it.itemName }.map { (name, same) -> name to same.sumOf { it.quantity } }
        .joinToString { (name, count) -> if (count > 1) "$name ×$count" else name }

/** Who sold it when that is the owner. */
internal val Sale.ownerName: String? get() = recordedBy.takeIf { byOwner }

/** Only the owner voids the owner's sales (011 AS1-7), and only the shift that took an order's money asks for it (014 FR-037). */
internal val Sale.canAskVoid: Boolean
    get() = !byOwner && (state == SaleState.Recorded || state == SaleState.VoidRejected) && !isPaidElsewhere

/** A voided sale's money has left the shift already. */
internal val Sale.canUndoPayment: Boolean get() = taken?.canBeTakenBack == true && state != SaleState.Voided

private val Sale.isPaidElsewhere: Boolean get() = paid == PaidWhen.Later && taken == null

private val Sale.hasPhoto: Boolean get() = (taken?.photo ?: photo).canBeShown

/** The photo is with the server, or on its way there. */
internal val PhotoState.canBeShown: Boolean get() = this == PhotoState.Here || this == PhotoState.Waiting

/** "Cash", "Maya · 7012", or that an order is not paid, or was paid in another shift. */
@Composable
internal fun howPaidText(paid: HowPaid): String = when (paid) {
    is HowPaid.By -> paidBy(paid.method, paid.reference)
    HowPaid.NotPaid -> stringResource(R.string.shift_not_paid)
    HowPaid.Later -> stringResource(R.string.payment_later)
}

@Composable
internal fun paidBy(method: Ref?, reference: String?): String =
    listOfNotNull(method?.name ?: stringResource(R.string.sale_cash), reference).joinToString(" · ")

internal val SaleState.label: Int
    get() = when (this) {
        SaleState.Recorded -> R.string.sale_state_recorded
        SaleState.VoidPending -> R.string.sale_state_void_pending
        SaleState.Voided -> R.string.sale_state_voided
        SaleState.VoidRejected -> R.string.sale_state_void_rejected
    }
