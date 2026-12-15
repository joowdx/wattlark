package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.ShiftClosing
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.theme.PillShape

/** No own open shift: open one with a float (AS1-1). The server stamps the time. */
@Composable
fun OpenShiftScreen(state: ShiftScreenState, viewModel: ShiftViewModel) {
    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(stringResource(R.string.shift_open_title), style = MaterialTheme.typography.displaySmall)
        Text(stringResource(R.string.shift_open_hint), style = MaterialTheme.typography.bodyLarge)
        OutlinedTextField(
            value = state.floatText,
            onValueChange = viewModel::floatChanged,
            label = { Text(stringResource(R.string.shift_float)) },
            singleLine = true,
            enabled = !state.busy,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            modifier = Modifier.fillMaxWidth(),
        )
        state.problem?.let { ProblemText(shiftProblemText(it)) }
        Button(
            onClick = viewModel::openShift,
            enabled = !state.busy && state.floatText.isNotBlank(),
            shape = PillShape,
            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
        ) {
            Text(stringResource(R.string.shift_open_button))
        }
    }
}

/** The Shift tab: own sales with their state, void request, close shift and sign out. */
@Composable
fun ShiftScreen(shift: Shift, state: ShiftScreenState, viewModel: ShiftViewModel) {
    val shop = state.shop ?: return
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item { ShiftHeader(shift, shop) }
        if (shift.sales.isEmpty()) {
            item { Text(stringResource(R.string.shift_no_sales), style = MaterialTheme.typography.bodyLarge) }
        }
        items(shift.sales, key = { it.id }) { sale -> SaleRow(sale, shop, onVoid = { viewModel.show(ShiftSheet.Void(sale)) }) }
        item { ShiftActions(viewModel) }
    }
    ShiftSheets(state, shop, viewModel)
}

@Composable
private fun ShiftHeader(shift: Shift, shop: Shop) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(bottom = 8.dp)) {
        Text(stringResource(R.string.shift_title), style = MaterialTheme.typography.displaySmall)
        Text(
            stringResource(R.string.shift_opened, timeOf(shift.openedMs, shop), shift.openedBy.name, formatMoney(shift.floatMinor, shop.currency)),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun SaleRow(sale: Sale, shop: Shop, onVoid: () -> Unit) {
    Surface(color = MaterialTheme.colorScheme.surfaceContainerHigh, shape = MaterialTheme.shapes.medium) {
        Column(modifier = Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    "${timeOf(sale.tsMs, shop)} · ${stringResource(if (sale.payment == Payment.Cash) R.string.sale_cash else R.string.sale_gcash)}",
                    style = MaterialTheme.typography.bodyLarge,
                    modifier = Modifier.weight(1f),
                )
                Text(formatMoney(sale.totalMinor, shop.currency), style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Bold)
            }
            Text(sale.lines.joinToString { line -> listOfNotNull(line.itemName, line.machine?.name).joinToString(" · ") + " ×${line.quantity}" }, style = MaterialTheme.typography.labelMedium)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(sale.state.label), style = MaterialTheme.typography.labelLarge, modifier = Modifier.weight(1f))
                if (sale.state == SaleState.Recorded || sale.state == SaleState.VoidRejected) {
                    TextButton(onClick = onVoid, modifier = Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.void_request)) }
                }
            }
        }
    }
}

@Composable
private fun ShiftActions(viewModel: ShiftViewModel) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 16.dp)) {
        Button(onClick = { viewModel.show(ShiftSheet.Close) }, shape = PillShape, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) {
            Text(stringResource(R.string.shift_close))
        }
        OutlinedButton(onClick = { viewModel.show(ShiftSheet.SignOut) }, shape = PillShape, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) {
            Text(stringResource(R.string.sign_out))
        }
    }
}

@Composable
private fun ShiftSheets(state: ShiftScreenState, shop: Shop, viewModel: ShiftViewModel) {
    val problem = state.problem?.let { shiftProblemText(it) }
    when (val sheet = state.sheet) {
        null -> Unit
        ShiftSheet.Close -> ConfirmSheet(
            title = stringResource(R.string.shift_close),
            message = stringResource(R.string.shift_close_message),
            confirmLabel = stringResource(R.string.shift_close_confirm),
            reasonLabel = stringResource(R.string.shift_counted),
            reasonKeyboard = KeyboardType.Decimal,
            busy = state.busy,
            problem = problem,
            onConfirm = { counted -> viewModel.closeShift(counted.orEmpty()) },
            onDismiss = viewModel::dismissSheet,
        )
        ShiftSheet.SignOut -> ConfirmSheet(
            title = stringResource(R.string.sign_out),
            message = stringResource(R.string.sign_out_message),
            confirmLabel = stringResource(R.string.sign_out),
            busy = state.busy,
            onConfirm = { viewModel.signOut() },
            onDismiss = viewModel::dismissSheet,
        )
        is ShiftSheet.Void -> VoidRequestSheet(
            sale = sheet.sale,
            currency = shop.currency,
            busy = state.busy,
            problem = problem,
            onSend = { reason -> viewModel.requestVoid(sheet.sale, reason) },
            onDismiss = viewModel::dismissSheet,
        )
    }
}

/** The server's closing figures (AS1-7); Done returns to sign-in. */
@Composable
fun ShiftClosedScreen(closing: ShiftClosing, shop: Shop, onDone: () -> Unit) {
    val summary = closing.summary
    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(stringResource(R.string.shift_closed_title), style = MaterialTheme.typography.displaySmall)
        Figure(R.string.shift_expected, formatMoney(summary.expectedMinor, shop.currency))
        closing.shift.countedMinor?.let { Figure(R.string.shift_counted, formatMoney(it, shop.currency)) }
        Figure(R.string.shift_difference, formatMoney(summary.differenceMinor, shop.currency))
        Figure(R.string.shift_gcash, formatMoney(summary.gcashMinor, shop.currency))
        Figure(R.string.shift_pending_voids, pluralStringResource(R.plurals.shift_pending_voids_count, summary.pendingVoids.size, summary.pendingVoids.size))
        Button(onClick = onDone, shape = PillShape, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) {
            Text(stringResource(R.string.shift_closed_done))
        }
    }
}

@Composable
private fun Figure(label: Int, value: String) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(stringResource(label), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
        Text(value, style = MaterialTheme.typography.titleLarge)
    }
}

@Composable
fun shiftProblemText(problem: ShiftProblem): String = when (problem) {
    ShiftProblem.BadAmount -> stringResource(R.string.shift_problem_amount)
    ShiftProblem.Unreachable -> stringResource(R.string.problem_unreachable)
    is ShiftProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}

private val SaleState.label: Int
    get() = when (this) {
        SaleState.Recorded -> R.string.sale_state_recorded
        SaleState.VoidPending -> R.string.sale_state_void_pending
        SaleState.Voided -> R.string.sale_state_voided
        SaleState.VoidRejected -> R.string.sale_state_void_rejected
    }

private fun timeOf(ms: Long, shop: Shop): String = formatShopTime(ms, shop.timeZone)
