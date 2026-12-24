package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ShiftClosing
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.ui.components.BigFigure
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** The closing figures (AS1-7), the server's or while they are [kept] the tablet's own; the button returns to sign-in. */
@Composable
fun ShiftClosedScreen(closing: ShiftClosing, kept: Boolean, shop: Shop, onDone: () -> Unit) {
    val summary = closing.summary
    val voids = summary.pendingVoids.size
    FormScreen(HeaderColors.Closed, foot = { WideButton(stringResource(if (kept) R.string.sign_out else R.string.shift_closed_done), onDone) }) {
        Text(
            stringResource(R.string.shift_closed_title),
            style = MaterialTheme.typography.headlineLarge,
            modifier = Modifier.semantics { heading() },
        )
        Text(
            stringResource(R.string.shift_difference),
            style = MaterialTheme.typography.bodySmall,
            color = AppColors.SecondaryOnColor,
            modifier = Modifier.padding(top = 28.dp),
        )
        BigFigure(formatMoney(summary.differenceMinor, shop.currency), MaterialTheme.typography.displayMedium, Modifier.padding(bottom = 24.dp))
        Figure(stringResource(R.string.shift_expected), formatMoney(summary.expectedMinor, shop.currency))
        closing.shift.countedMinor?.let { Figure(stringResource(R.string.shift_counted), formatMoney(it, shop.currency)) }
        summary.methods.forEach { Figure(it.name, formatMoney(it.totalMinor, shop.currency)) }
        Figure(stringResource(R.string.shift_pending_voids), pluralStringResource(R.plurals.shift_pending_voids_count, voids, voids))
        OrderFigures(stringResource(R.string.shift_earlier), summary.earlier.filter { it.undo != UndoState.Undone }) {
            Figure("${stringResource(R.string.order_spoken, it.order.number)} · ${paidBy(it.method, reference = null)}", formatMoney(it.amountMinor, shop.currency))
        }
        OrderFigures(stringResource(R.string.shift_not_paid), summary.notPaid) {
            Figure(stringResource(R.string.order_spoken, it.order.number), formatMoney(it.totalMinor, shop.currency))
        }
        if (kept) {
            Text(
                stringResource(R.string.shift_can_still_change),
                style = MaterialTheme.typography.bodyLarge,
                color = AppColors.SecondaryOnColor,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
    }
}

/** One figure for each of [orders] under its [title], which shows only when there are any. */
@Composable
private fun <T> OrderFigures(title: String, orders: List<T>, figure: @Composable (T) -> Unit) {
    if (orders.isEmpty()) return
    Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(top = 16.dp).semantics { heading() })
    orders.forEach { figure(it) }
}

@Composable
private fun Figure(label: String, value: String) {
    FlowRow(
        horizontalArrangement = Arrangement.SpaceBetween,
        modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp).semantics(mergeDescendants = true) {},
    ) {
        Text(label, style = MaterialTheme.typography.bodyLarge, color = AppColors.SecondaryText)
        Text(value, style = MaterialTheme.typography.titleMedium)
    }
}
