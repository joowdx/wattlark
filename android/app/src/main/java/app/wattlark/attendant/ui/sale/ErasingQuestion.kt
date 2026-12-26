package app.wattlark.attendant.ui.sale

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ConfirmSheet

/** Asked before photos go with a change of the sale. */
@Composable
fun ErasingQuestion(erasing: Erasing, onGoOn: () -> Unit, onKeep: () -> Unit) = ConfirmSheet(
    title = pluralStringResource(R.plurals.photos_will_go, erasing.items.size, erasing.items.joinToString(", ")),
    confirmLabel = stringResource(R.string.photos_go_on),
    onConfirm = { onGoOn() },
    onDismiss = onKeep,
    cancelLabel = stringResource(R.string.photos_keep),
)
