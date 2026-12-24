package app.wattlark.attendant.ui.sale

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTimeSince

/** The number is on money that is still on this tablet (015 AS2-8); the server says the same of its own. */
data class UsedReference(val totalMinor: Long, val madeMs: Long, val nowMs: Long)

suspend fun AppContainer.usedReference(payment: SalePayment): UsedReference? {
    val number = payment.number?.takeIf { payment.method?.asksReference == true } ?: return null
    return waitingSales.withReference(number)?.let { UsedReference(it.totalMinor, it.madeMs, clock.now().ms) }
}

@Composable
fun usedReferenceText(used: UsedReference, shop: Shop): String = stringResource(
    R.string.pay_reference_used,
    formatMoney(used.totalMinor, shop.currency),
    formatShopTimeSince(used.madeMs, used.nowMs, shop.timeZone),
)
