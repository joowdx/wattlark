package app.wattlark.attendant.ui.sale

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ConfirmSheet

/** Asked before photos or add-ons go with a change of the sale. */
@Composable
fun ErasingQuestion(erasing: Erasing, onGoOn: () -> Unit, onKeep: () -> Unit) = ConfirmSheet(
    title = (erasing.comingOff.map { comesOffText(it) } + photosText(erasing.items)).joinToString(" "),
    confirmLabel = stringResource(R.string.photos_go_on),
    onConfirm = { onGoOn() },
    onDismiss = onKeep,
    cancelLabel = stringResource(R.string.photos_keep),
)

@Composable
private fun comesOffText(addOn: ComesOff) = stringResource(R.string.add_on_comes_off, addOn.name, addOn.values.joinToString(", "))

@Composable
private fun photosText(items: List<String>) =
    if (items.isEmpty()) emptyList() else listOf(pluralStringResource(R.plurals.photos_will_go, items.size, items.joinToString(", ")))
