package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.StockLine
import app.wattlark.attendant.ui.components.dimmedUnless
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.spokenStock
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture

/** The products of one choice. A tap picks and closes; the price of the package stays, so no prices here. */
@Composable
fun PickSheet(choice: DraftPart, packageName: String, ownUnits: Boolean, canPick: (String) -> Boolean, onPick: (String) -> Unit, onDismiss: () -> Unit) = AppSheet(onDismiss) {
    SheetHead(choice.name, stringResource(R.string.order_in_package, packageName))
    Column(modifier = Modifier.verticalScroll(rememberScrollState()).selectableGroup()) {
        choice.options.forEach { product -> ProductRow(product, picked = product == choice.item, ownUnits, canPick(product.id), onPick = { onPick(product.id) }) }
    }
}

@Composable
private fun ProductRow(product: CatalogueItem, picked: Boolean, ownUnits: Boolean, enabled: Boolean, onPick: () -> Unit) {
    val none = stringResource(R.string.pick_none_on_hand)
    val stock = product.onHand?.let { if (it == 0L) none else spokenStock(it, product.unit.orEmpty(), product.low, product.belowZero, ownUnits) }
    val spoken = listOfNotNull(product.name, stock).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier
            .fillMaxWidth()
            .dimmedUnless(enabled)
            .selectable(picked, enabled = enabled, role = Role.RadioButton, onClick = onPick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 64.dp)
            .padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        if (!largeFont()) Picture(product.picture, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f).clearAndSetSemantics {}) {
            Text(product.name, style = MaterialTheme.typography.titleSmall)
            if (product.onHand == 0L) {
                Text(none, style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
            } else {
                product.onHand?.let { StockLine(it, product, ownUnits) }
            }
        }
        if (picked) Icon(painterResource(R.drawable.ic_tick), contentDescription = null, tint = MaterialTheme.colorScheme.primary, modifier = Modifier.size(24.dp))
    }
}
