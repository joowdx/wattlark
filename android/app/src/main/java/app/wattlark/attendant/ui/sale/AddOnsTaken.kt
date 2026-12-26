package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.sale.TakenAddOn
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.quantityOf
import app.wattlark.attendant.ui.theme.picture

/** What one single item has on top, with what it costs. */
@Composable
fun AddOnsTaken(taken: List<TakenAddOn>, currency: String, modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        taken.forEach { addOn ->
            val name = quantityOf(addOn.quantity, addOn.item.name)
            val amount = formatMoney(addOn.amountMinor, currency)
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).clearAndSetSemantics { contentDescription = "$name, $amount" },
            ) {
                Picture(addOn.item.picture, Modifier.size(36.dp))
                Text(name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
                Text(amount, style = MaterialTheme.typography.titleSmall, softWrap = false)
            }
        }
    }
}
