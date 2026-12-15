package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.ui.theme.KindColors

/** Kind colour, icon, name, price and, for products, the units on hand as stored, plus flags. */
@Composable
fun ItemTile(item: CatalogueItem, currency: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val style = item.kind.style
    val kindName = stringResource(style.name)
    val price = formatMoney(item.priceMinor, currency)
    val stock = item.onHand?.let { stringResource(R.string.item_on_hand, it, item.unit.orEmpty()) }
    val spokenStock = item.onHand?.let { stringResource(R.string.item_on_hand_spoken, it, item.unit.orEmpty()) }
    val (flag, spokenFlag) = when {
        item.belowZero == true -> stringResource(R.string.item_below_zero) to stringResource(R.string.item_below_zero_spoken)
        item.low == true -> stringResource(R.string.item_low) to stringResource(R.string.item_low_spoken)
        else -> null to null
    }
    // Reads as one item, e.g. "Detergent, product, ₱ 15.00, 22 on hand, sachet, low stock".
    val spoken = listOfNotNull(item.name, kindName.lowercase(), price, spokenStock, spokenFlag).joinToString(", ")
    Surface(
        onClick = onClick,
        color = style.color,
        contentColor = KindColors.OnKindTile,
        shape = MaterialTheme.shapes.medium,
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 72.dp)
            .clearAndSetSemantics {
                contentDescription = spoken
                role = Role.Button
                onClick { onClick(); true }
            },
    ) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                Icon(painterResource(style.icon), contentDescription = null, modifier = Modifier.size(18.dp))
                Text(kindName, style = MaterialTheme.typography.labelMedium)
            }
            Text(item.name, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.Bold)
            Text(price, style = MaterialTheme.typography.labelLarge)
            stock?.let { Text(it, style = MaterialTheme.typography.labelMedium) }
            flag?.let { FlagBadge(it) }
        }
    }
}

@Composable
private fun FlagBadge(text: String) {
    Surface(color = MaterialTheme.colorScheme.background, contentColor = MaterialTheme.colorScheme.onSurface, shape = MaterialTheme.shapes.small) {
        Text(text, style = MaterialTheme.typography.labelMedium, modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp))
    }
}
