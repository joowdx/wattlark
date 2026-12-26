package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors

/** The variants of one item, or a product without variants on its own. */
data class StockGroup(val family: Ref?, val items: List<StockItem>)

/** In their order; that with the id [first] comes before all others, with its item. */
fun List<StockItem>.grouped(first: String? = null): List<StockGroup> =
    sortedByDescending { it.id == first }.groupBy { it.family?.id ?: it.id }.values.map { StockGroup(it.first().family, it) }

/** Of a variant, which is under the name of its item, only its values. */
val StockItem.label: String get() = if (family == null) name else values.joinToString(", ")

/** How far a variant is in from the edge: under the name of its item, past the picture. */
internal val StockItem.indent: Dp
    @Composable get() = when {
        family == null -> 0.dp
        largeFont() -> 16.dp
        else -> 64.dp
    }

/** The name of an item with variants, and what they differ in. */
@Composable
internal fun FamilyHead(group: StockGroup, state: StockScreenState, modifier: Modifier = Modifier) {
    val family = group.family ?: return
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = modifier.fillMaxWidth(),
    ) {
        if (!largeFont()) StockPicture(group.items.first(), state.pictures, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(family.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.semantics { heading() })
            state.options[family.id]?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        }
    }
}
