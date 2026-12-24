package app.wattlark.attendant.ui.shift

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.formatMoney

/** A void request needs a reason; the sale counts until the owner approves (AS1-8). */
@Composable
fun VoidRequestSheet(sale: Sale, currency: String, busy: Boolean, problem: String?, onSend: (String) -> Unit, onDismiss: () -> Unit) {
    ConfirmSheet(
        title = stringResource(R.string.void_title),
        message = stringResource(R.string.void_message, formatMoney(sale.totalMinor, currency)),
        confirmLabel = stringResource(R.string.void_confirm),
        reasonLabel = stringResource(R.string.void_reason),
        busy = busy,
        problem = problem,
        onConfirm = { reason -> reason?.let(onSend) },
        onDismiss = onDismiss,
    )
}
