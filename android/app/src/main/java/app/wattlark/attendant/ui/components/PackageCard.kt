package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.picture
import app.wattlark.attendant.ui.theme.pressEffect

/** Its width for its height, above the words on a phone. */
private const val WIDE_PICTURE = 1.7f

/** A package with what is [in][parts] it as it comes. Only the contents may be cut, never the name or the price. Not [enabled] when no more can be sold. */
@Composable
fun PackageCard(item: CatalogueItem, parts: List<DraftPart>, currency: String, inSale: Long, enabled: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val interactions = remember { MutableInteractionSource() }
    val price = formatMoney(item.priceMinor, currency)
    val contents = contentsText(parts)
    // "Full, package, ₱ 180.00, Wash, Dry, Ariel, Downy, 1 in the sale"
    val spoken = listOfNotNull(item.name, stringResource(item.kind.spokenName), price, contents, spokenInSale(inSale)).joinToString(", ")
    Box(
        modifier = modifier
            .fillMaxWidth()
            .dimmedUnless(enabled)
            .pressEffect(interactions)
            .clip(MaterialTheme.shapes.medium)
            .background(AppColors.Sheet)
            .heightIn(min = 92.dp)
            .clickable(interactions, ripple(), enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        if (LocalTablet.current) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(10.dp)) {
                Picture(item.picture, Modifier.size(92.dp))
                Words(item.name, price, contents, Modifier.weight(1f).padding(end = 28.dp))
            }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(10.dp)) {
                Picture(item.picture, Modifier.fillMaxWidth(), frameRatio = WIDE_PICTURE)
                Words(item.name, price, contents)
            }
        }
        CountBadge(inSale, Modifier.align(Alignment.TopEnd).padding(8.dp))
    }
}

@Composable
private fun Words(name: String, price: String, contents: String, modifier: Modifier = Modifier) = Column(modifier = modifier.clearAndSetSemantics {}) {
    Text(name, style = MaterialTheme.typography.titleMedium)
    Text(price, style = MaterialTheme.typography.labelLarge)
    Text(contents, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText, maxLines = 2, overflow = TextOverflow.Ellipsis)
}

/** "2 × Wash, Dry, Ariel" */
@Composable
fun contentsText(parts: List<DraftPart>): String = parts.map { quantityOf(it.quantity, it.item?.name ?: it.name) }.joinToString(", ")

/** "2 × Wash", and only "Wash" for one. */
@Composable
fun quantityOf(quantity: Long, name: String): String = if (quantity == 1L) name else stringResource(R.string.sold_quantity, quantity, name)
