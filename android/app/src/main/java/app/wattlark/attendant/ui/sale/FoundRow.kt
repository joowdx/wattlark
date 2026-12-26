package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.ui.components.CountBadge
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.StockLine
import app.wattlark.attendant.ui.components.dimmedUnless
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.spokenInSale
import app.wattlark.attendant.ui.components.spokenStock
import app.wattlark.attendant.ui.theme.picture

/** One item that the search found, by its full name: a tap adds one. */
@Composable
internal fun FoundRow(item: CatalogueItem, currency: String, inSale: Long, ownUnits: Boolean, enabled: Boolean, onClick: () -> Unit) {
    val price = formatMoney(item.priceMinor, currency)
    val spoken = listOfNotNull(
        item.name,
        price,
        item.onHand?.let { spokenStock(it, item.unit.orEmpty(), item.low, item.belowZero, ownUnits) },
        spokenInSale(inSale),
    ).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier
            .fillMaxWidth()
            .dimmedUnless(enabled)
            .clickable(enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 64.dp)
            .padding(vertical = 6.dp),
    ) {
        if (!largeFont()) Picture(item.picture, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f).clearAndSetSemantics {}) {
            Text(item.name, style = MaterialTheme.typography.titleSmall)
            item.onHand?.let { StockLine(it, item, ownUnits) }
            if (largeFont()) Text(price, style = MaterialTheme.typography.titleSmall)
        }
        CountBadge(inSale)
        if (!largeFont()) Text(price, style = MaterialTheme.typography.titleSmall, modifier = Modifier.clearAndSetSemantics {})
    }
}

@Composable
internal fun NothingFound(typed: String) = Text(
    stringResource(R.string.search_nothing, typed.trim()),
    style = MaterialTheme.typography.bodyLarge,
    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
)
