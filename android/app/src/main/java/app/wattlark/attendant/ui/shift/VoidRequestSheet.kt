package app.wattlark.attendant.ui.shift

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ConfirmSheet

/** A void request needs a reason; [message] says what stays as it is until it is approved (AS1-8). */
@Composable
fun VoidRequestSheet(message: String, busy: Boolean, problem: String?, onSend: (String) -> Unit, onDismiss: () -> Unit) {
    ConfirmSheet(
        title = stringResource(R.string.void_title),
        message = message,
        confirmLabel = stringResource(R.string.void_confirm),
        reasonLabel = stringResource(R.string.void_reason),
        busy = busy,
        problem = problem,
        onConfirm = { reason -> reason?.let(onSend) },
        onDismiss = onDismiss,
    )
}
