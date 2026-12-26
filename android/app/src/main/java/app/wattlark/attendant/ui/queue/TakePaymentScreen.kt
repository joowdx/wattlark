package app.wattlark.attendant.ui.queue

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.BigFigure
import app.wattlark.attendant.ui.components.PaymentChoice
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.pay.PayActions
import app.wattlark.attendant.ui.pay.PayModel
import app.wattlark.attendant.ui.pay.PayScreen
import app.wattlark.attendant.ui.pay.TakePhoto
import app.wattlark.attendant.ui.pay.doubts
import app.wattlark.attendant.ui.pay.facts
import app.wattlark.attendant.ui.theme.AppColors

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
    val owed = sheet.owedMinor
    val payment = sheet.payment
    val amount = formatMoney(owed, shop.currency)
    val take = stringResource(if (sheet.release == null) R.string.payment_take_amount else R.string.payment_take_and_release, amount)
    val problem = state.problem?.let { queueProblemText(it, nowMs, shop) }
    val method = payment.method
    if (state.shift == null || method == null) {
        BackHandler { viewModel.show(QueueSheet.Steps(order.which)) }
        Column(modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot).topInset()) {
            BackBar(stringResource(R.string.payment_take), stringResource(R.string.order_back)) { viewModel.show(QueueSheet.Steps(order.which)) }
            Column(
                verticalArrangement = Arrangement.spacedBy(16.dp),
                modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin, vertical = 8.dp),
            ) {
                Owed(order, amount)
                when {
                    state.shift == null -> Text(stringResource(R.string.payment_needs_shift), style = MaterialTheme.typography.bodyLarge)
                    payment.hasChoice -> PaymentChoice(payment, onCash = { viewModel.pay { cash() } }, onMethod = { viewModel.pay { by(it) } })
                    !payment.isKnown -> Text(stringResource(R.string.sale_only_cash_yet), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
                }
                problem?.let { ProblemText(it) }
            }
            val foot = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp)
            if (state.shift == null) {
                WideButton(stringResource(R.string.shift_open_button), onOpenShift, foot)
            } else {
                WideButton(take, viewModel::take, foot, busy = state.busy)
            }
        }
    } else {
        PayScreen(
            PayModel(
                shopName = shop.name,
                icon = icon,
                method = method,
                code = payment.code(owed),
                amount = amount,
                back = stringResource(R.string.order_back),
                record = take,
                reference = payment.reference,
                busy = state.busy,
                canRecord = !state.busy && payment.isComplete,
                problem = problem,
                receipt = payment.receipt,
                facts = payment.receipt?.facts(shop).orEmpty(),
                doubts = payment.receipt?.doubts(owed, method, shop).orEmpty(),
            ),
            PayActions(
                onBack = { viewModel.pay { cash() } },
                onCodeNotAccepted = { viewModel.pay { codeRefused() } },
                onReference = { viewModel.pay { copy(reference = it) } },
                onRecord = viewModel::take,
                onReceipt = viewModel::photographed,
                onPick = { viewModel.pay { picking(it) } },
                onUseNumber = { viewModel.pay { compared() } },
                onDropReceipt = { viewModel.pay { withoutReceipt() } },
            ),
            camera,
        )
    }
}

/** Whose clothes, and what they still cost; read as one. */
@Composable
private fun Owed(order: ShownOrder, amount: String) = Column(modifier = Modifier.semantics(mergeDescendants = true) {}) {
    val label = listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name).joinToString(", ")
    Text(label, style = MaterialTheme.typography.titleMedium)
    BigFigure(amount, MaterialTheme.typography.displayMedium)
}
