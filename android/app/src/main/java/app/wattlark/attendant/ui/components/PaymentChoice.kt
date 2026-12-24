package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.theme.AppColors

/**
 * Cash, then the methods, each of which opens its own screen, then to pay later where [onLater] says it can be;
 * two in a row, or one with large text.
 */
@Composable
fun PaymentChoice(payment: SalePayment, onCash: () -> Unit, onMethod: (String) -> Unit, onLater: (() -> Unit)? = null) {
    val columns = if (largeFont()) 1 else 2
    val choices = buildList {
        add(Choice(stringResource(R.string.sale_cash), payment.isCash, onCash))
        payment.methods.forEach { method -> add(Choice(method.name, method == payment.method) { onMethod(method.id) }) }
        onLater?.let { add(Choice(stringResource(R.string.pay_later), payment.isLater, it)) }
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.selectableGroup()) {
        choices.chunked(columns).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { PaymentOption(it.label, it.selected, Modifier.weight(1f), it.onSelect) }
                repeat(columns - row.size) { Spacer(modifier = Modifier.weight(1f)) }
            }
        }
    }
}

private class Choice(val label: String, val selected: Boolean, val onSelect: () -> Unit)

@Composable
private fun PaymentOption(label: String, selected: Boolean, modifier: Modifier = Modifier, onSelect: () -> Unit) {
    val highlight = MaterialTheme.colorScheme.primary
    val shape = MaterialTheme.shapes.medium
    Box(
        contentAlignment = Alignment.CenterStart,
        modifier = modifier
            .heightIn(min = 56.dp)
            .clip(shape)
            .background(AppColors.PaymentOption)
            .then(if (selected) Modifier.border(2.dp, highlight, shape) else Modifier)
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .padding(horizontal = 14.dp, vertical = 6.dp),
    ) {
        Text(
            label,
            style = MaterialTheme.typography.titleSmall,
            color = if (selected) highlight else AppColors.Text,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
