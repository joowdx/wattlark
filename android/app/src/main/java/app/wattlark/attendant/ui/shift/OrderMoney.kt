package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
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
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.ui.components.ActionSheet
import app.wattlark.attendant.ui.components.RoundButton
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetAction
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.theme.AppColors

/** Names a list of the shift: the orders of earlier shifts that were paid in it, or its own that are not paid. */
@Composable
fun ListHead(title: String) = Text(
    title,
    style = MaterialTheme.typography.titleMedium,
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 16.dp, bottom = 4.dp).semantics { heading() },
)

/** "Order 28 · Ana"; only the number when the tablet has no name. */
@Composable
internal fun orderText(order: OrderRef, customer: String?, separator: String = " · ") =
    listOfNotNull(stringResource(R.string.order_spoken, order.number), customer).joinToString(separator)

/** Money taken in this shift for an order that an earlier one sold; [waiting] while the tablet still has to send it. */
@Composable
fun PaymentRow(payment: LaterPayment, customer: String?, waiting: Boolean, shop: Shop, onOpen: () -> Unit, onMenu: () -> Unit) {
    val state = listOfNotNull(R.string.sale_state_waiting.takeIf { waiting }, payment.undo?.label).map { stringResource(it) }
    MoneyRow(
        payment.order,
        customer,
        formatMoney(payment.amountMinor, shop.currency),
        onOpen,
        "${formatShopTime(payment.tsMs, shop.timeZone)} · ${paidBy(payment.method, payment.reference)}",
        state.joinToString(" · ").ifEmpty { null },
        onMenu.takeIf { payment.canBeTakenBack || payment.photo.canBeShown },
    )
}

@Composable
fun UnpaidRow(unpaid: UnpaidOrder, customer: String?, shop: Shop, onOpen: () -> Unit) =
    MoneyRow(unpaid.order, customer, formatMoney(unpaid.totalMinor, shop.currency), onOpen)

@Composable
private fun MoneyRow(
    order: OrderRef,
    customer: String?,
    amount: String,
    onOpen: () -> Unit,
    facts: String? = null,
    state: String? = null,
    onMenu: (() -> Unit)? = null,
) = Row(
    verticalAlignment = Alignment.CenterVertically,
    modifier = Modifier.fillMaxWidth().padding(end = 8.dp),
) {
    val spoken = listOfNotNull(orderText(order, customer, ", "), facts, amount, state).joinToString(", ")
    Column(
        verticalArrangement = Arrangement.Center,
        modifier = Modifier
            .weight(1f)
            .opensSold(spoken, onOpen)
            .heightIn(min = 56.dp)
            .padding(start = ScreenMargin, end = if (onMenu == null) 48.dp else 0.dp, top = 6.dp, bottom = 6.dp),
    ) {
        FlowRow(horizontalArrangement = Arrangement.SpaceBetween, modifier = Modifier.fillMaxWidth()) {
            Text(orderText(order, customer), style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(end = 12.dp))
            Text(amount, style = MaterialTheme.typography.titleSmall)
        }
        facts?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        state?.let { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
    }
    onMenu?.let { RoundButton(R.drawable.ic_dots, stringResource(R.string.payment_more, order.number), it, filled = false) }
}

/** What the payment's menu button opens. */
@Composable
fun PaymentActions(payment: LaterPayment, shop: Shop, onPhoto: () -> Unit, onUndo: () -> Unit, onDismiss: () -> Unit) {
    val photo = SheetAction(R.drawable.ic_photo, stringResource(R.string.sale_photo), onPhoto)
    val undo = SheetAction(R.drawable.ic_void, stringResource(R.string.payment_undo), onUndo)
    ActionSheet(
        title = stringResource(R.string.order_spoken, payment.order.number),
        facts = paymentFacts(payment, shop),
        actions = listOfNotNull(photo.takeIf { payment.photo.canBeShown }, undo.takeIf { payment.canBeTakenBack }),
        onDismiss = onDismiss,
    )
}

internal fun paymentFacts(payment: LaterPayment, shop: Shop) =
    "${formatShopTime(payment.tsMs, shop.timeZone)} · ${formatMoney(payment.amountMinor, shop.currency)}"

internal val UndoState.label: Int
    get() = when (this) {
        UndoState.Requested -> R.string.payment_undo_requested
        UndoState.Undone -> R.string.payment_undone
        UndoState.Rejected -> R.string.payment_undo_rejected
    }
