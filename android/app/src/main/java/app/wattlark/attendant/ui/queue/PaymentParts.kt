package app.wattlark.attendant.ui.queue

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.BigFigure
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.pay.PayActions
import app.wattlark.attendant.ui.pay.PayModel
import app.wattlark.attendant.ui.pay.PayScreen
import app.wattlark.attendant.ui.pay.TakePhoto
import app.wattlark.attendant.ui.pay.doubts
import app.wattlark.attendant.ui.pay.facts
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.TakenReceipt
import app.wattlark.attendant.ui.theme.AppColors

// What taking a payment for an order and adding to one have in common.

/** The page where the way to pay is picked, in place of the tabs; the [button] stays while the rest scrolls. */
@Composable
internal fun PaymentPage(title: String, onBack: () -> Unit, button: @Composable (Modifier) -> Unit, content: @Composable ColumnScope.() -> Unit) {
    BackHandler(onBack = onBack)
    Column(modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot).topInset()) {
        BackBar(title, stringResource(R.string.order_back), onBack)
        Column(
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin, vertical = 8.dp),
            content = content,
        )
        button(Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp))
    }
}

/** What [amount] is for; read as one. */
@Composable
internal fun AmountOf(label: String, amount: String) = Column(modifier = Modifier.semantics(mergeDescendants = true) {}) {
    Text(label, style = MaterialTheme.typography.titleMedium)
    BigFigure(amount, MaterialTheme.typography.displayMedium)
}

@Composable
internal fun OnlyCashYet() =
    Text(stringResource(R.string.sale_only_cash_yet), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)

/** The customer pays [minor] by [method], and [record] keeps it. */
@Composable
internal fun PayByMethod(
    payment: SalePayment,
    method: PaymentMethod,
    minor: Long,
    record: String,
    busy: Boolean,
    problem: String?,
    shop: Shop,
    icon: ShopPicture?,
    camera: TakePhoto,
    onChange: (SalePayment.() -> SalePayment) -> Unit,
    onReceipt: (TakenReceipt) -> Unit,
    onRecord: () -> Unit,
    changes: List<String> = emptyList(),
) = PayScreen(
    PayModel(
        shopName = shop.name,
        icon = icon,
        method = method,
        code = payment.code(minor),
        amount = formatMoney(minor, shop.currency),
        back = stringResource(R.string.order_back),
        record = record,
        reference = payment.reference,
        busy = busy,
        canRecord = !busy && payment.isComplete,
        problem = problem,
        receipt = payment.receipt,
        facts = payment.receipt?.facts(shop).orEmpty(),
        doubts = payment.receipt?.doubts(minor, method, shop).orEmpty(),
        changes = changes,
    ),
    PayActions(
        onBack = { onChange { cash() } },
        onCodeNotAccepted = { onChange { codeRefused() } },
        onReference = { onChange { copy(reference = it) } },
        onRecord = onRecord,
        onReceipt = onReceipt,
        onPick = { onChange { picking(it) } },
        onUseNumber = { onChange { compared() } },
        onDropReceipt = { onChange { withoutReceipt() } },
    ),
    camera,
)
