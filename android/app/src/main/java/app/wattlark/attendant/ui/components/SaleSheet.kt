package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.ui.sale.DraftLine
import app.wattlark.attendant.ui.theme.PillShape

/** What the sale sheet needs; the view model owns all of it. */
data class SaleSheetModel(
    val lines: List<DraftLine>,
    val payment: Payment,
    val gcashRef: String,
    val totalMinor: Long,
    val currency: String,
    val busy: Boolean,
    val canConfirm: Boolean,
    val problem: String?,
)

class SaleSheetActions(
    val onQuantity: (DraftLine, Long) -> Unit,
    val onRemove: (DraftLine) -> Unit,
    val onPayment: (Payment) -> Unit,
    val onGcashRef: (String) -> Unit,
    val onConfirm: () -> Unit,
    val onDismiss: () -> Unit,
)

/** Full-height sheet: lines with steppers (swipe to remove), payment, total and Confirm. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SaleSheet(model: SaleSheetModel, actions: SaleSheetActions) {
    ModalBottomSheet(
        onDismissRequest = actions.onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = MaterialTheme.shapes.large,
    ) {
        Column(
            modifier = Modifier.fillMaxSize().navigationBarsPadding().padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(stringResource(R.string.sale_sheet_title), style = MaterialTheme.typography.titleLarge)
            LazyColumn(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items(model.lines, key = { it.key }) { line -> SwipeableLine(line, model.currency, actions) }
            }
            PaymentChoice(model, actions)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(R.string.sale_total), style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f))
                Text(formatMoney(model.totalMinor, model.currency), style = MaterialTheme.typography.titleLarge)
            }
            model.problem?.let { ProblemText(it) }
            Button(
                onClick = actions.onConfirm,
                enabled = model.canConfirm,
                shape = PillShape,
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
            ) {
                if (model.busy) {
                    BusyIndicator(modifier = Modifier.sizeIn(maxWidth = 24.dp, maxHeight = 24.dp))
                } else {
                    Text(stringResource(R.string.sale_confirm))
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SwipeableLine(line: DraftLine, currency: String, actions: SaleSheetActions) {
    val dismiss = rememberSwipeToDismissBoxState()
    SwipeToDismissBox(
        state = dismiss,
        enableDismissFromStartToEnd = false,
        onDismiss = { if (it == SwipeToDismissBoxValue.EndToStart) actions.onRemove(line) },
        backgroundContent = {
            Row(
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.error).padding(horizontal = 16.dp),
            ) {
                Text(stringResource(R.string.sale_remove), color = MaterialTheme.colorScheme.onError)
            }
        },
    ) {
        LineRow(line, currency, actions)
    }
}

@Composable
private fun LineRow(line: DraftLine, currency: String, actions: SaleSheetActions) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier
            .fillMaxWidth()
            .background(MaterialTheme.colorScheme.surfaceContainerHigh, MaterialTheme.shapes.medium)
            .padding(start = 12.dp),
    ) {
        Column(modifier = Modifier.weight(1f).padding(vertical = 8.dp)) {
            Text(line.item.name, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Bold)
            line.machine?.let { Text(it.name, style = MaterialTheme.typography.labelMedium) }
            Text(formatMoney(line.totalMinor, currency), style = MaterialTheme.typography.labelLarge)
        }
        val less = stringResource(R.string.sale_quantity_less, line.item.name)
        val more = stringResource(R.string.sale_quantity_more, line.item.name)
        TextButton(onClick = { actions.onQuantity(line, line.quantity - 1) }, modifier = Modifier.semantics { contentDescription = less }) {
            Text("−", style = MaterialTheme.typography.titleLarge, modifier = Modifier.clearAndSetSemantics {})
        }
        Text(line.quantity.toString(), style = MaterialTheme.typography.titleLarge)
        TextButton(onClick = { actions.onQuantity(line, line.quantity + 1) }, modifier = Modifier.semantics { contentDescription = more }) {
            Text("+", style = MaterialTheme.typography.titleLarge, modifier = Modifier.clearAndSetSemantics {})
        }
    }
}

@Composable
private fun PaymentChoice(model: SaleSheetModel, actions: SaleSheetActions) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf(Payment.Cash to R.string.sale_cash, Payment.Gcash to R.string.sale_gcash).forEach { (payment, label) ->
            FilterChip(
                selected = model.payment == payment,
                onClick = { actions.onPayment(payment) },
                label = { Text(stringResource(label), style = MaterialTheme.typography.labelLarge) },
                shape = PillShape,
                colors = FilterChipDefaults.filterChipColors(
                    selectedContainerColor = MaterialTheme.colorScheme.primary,
                    selectedLabelColor = MaterialTheme.colorScheme.onPrimary,
                ),
                modifier = Modifier.heightIn(min = 48.dp),
            )
        }
    }
    if (model.payment == Payment.Gcash) {
        OutlinedTextField(
            value = model.gcashRef,
            onValueChange = actions.onGcashRef,
            label = { Text(stringResource(R.string.sale_gcash_ref)) },
            singleLine = true,
            enabled = !model.busy,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}
