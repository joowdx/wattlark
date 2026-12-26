package app.wattlark.attendant.ui.queue

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.ui.components.PaymentChoice
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.pay.TakePhoto

/** Takes what the [order] owes, in place of the tabs: how it is paid, then as at a sale (014 US8). */
@Composable
fun TakePaymentScreen(
    order: ShownOrder,
    sheet: QueueSheet.Payment,
    state: QueueScreenState,
    viewModel: QueueViewModel,
    shop: Shop,
    icon: ShopPicture?,
    onOpenShift: () -> Unit,
    camera: TakePhoto,
) {
    val nowMs by viewModel.nowMs.collectAsStateWithLifecycle(order.order.soldMs)
    val payment = sheet.payment
    val amount = formatMoney(sheet.owedMinor, shop.currency)
    val take = stringResource(if (sheet.release == null) R.string.payment_take_amount else R.string.payment_take_and_release, amount)
    val problem = state.problem?.let { queueProblemText(it, nowMs, shop) }
    val method = payment.method
    if (state.shift != null && method != null) {
        PayByMethod(payment, method, sheet.owedMinor, take, state.busy, problem, shop, icon, camera, viewModel::pay, viewModel::photographed, viewModel::take)
        return
    }
    PaymentPage(
        stringResource(R.string.payment_take),
        onBack = { viewModel.show(QueueSheet.Steps(order.which)) },
        button = { modifier ->
            if (state.shift == null) {
                WideButton(stringResource(R.string.shift_open_button), onOpenShift, modifier)
            } else {
                WideButton(take, viewModel::take, modifier, busy = state.busy)
            }
        },
    ) {
        // Whose clothes, and what they still cost.
        AmountOf(listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name).joinToString(", "), amount)
        when {
            state.shift == null -> Text(stringResource(R.string.payment_needs_shift), style = MaterialTheme.typography.bodyLarge)
            payment.hasChoice -> PaymentChoice(payment, onCash = { viewModel.pay { cash() } }, onMethod = { viewModel.pay { by(it) } })
            !payment.isKnown -> OnlyCashYet()
        }
        problem?.let { ProblemText(it) }
    }
}
