package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.sale.KindFilter

/** One selected at a time; filters the cards without a server call. Wraps rather than scrolls. */
@Composable
fun KindChips(filters: List<KindFilter>, selected: KindFilter, onSelect: (KindFilter) -> Unit, modifier: Modifier = Modifier) {
    FlowRow(modifier = modifier.selectableGroup(), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        filters.forEach { filter ->
            ChoiceChip(stringResource(filter.label), selected = filter == selected, onSelect = { onSelect(filter) })
        }
    }
}

private val KindFilter.label: Int
    get() = when (this) {
        KindFilter.All -> R.string.kind_all
        KindFilter.Packages -> R.string.kind_packages
        KindFilter.Wash -> R.string.kind_wash
        KindFilter.Dry -> R.string.kind_dry
        KindFilter.Products -> R.string.kind_products
        KindFilter.Services -> R.string.kind_services
    }
