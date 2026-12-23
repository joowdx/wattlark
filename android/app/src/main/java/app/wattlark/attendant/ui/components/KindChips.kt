package app.wattlark.attendant.ui.components

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.sale.KindFilter
import app.wattlark.attendant.ui.theme.PictureColors
import app.wattlark.attendant.ui.theme.PillShape

/** One selected at a time; filters the grid without a server call. Wraps rather than scrolls. */
@Composable
fun KindChips(selected: KindFilter, onSelect: (KindFilter) -> Unit, modifier: Modifier = Modifier) {
    FlowRow(modifier = modifier, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        KindFilter.entries.forEach { filter ->
            FilterChip(
                selected = filter == selected,
                onClick = { onSelect(filter) },
                label = { Text(stringResource(filter.label), style = MaterialTheme.typography.labelLarge) },
                shape = PillShape,
                colors = FilterChipDefaults.filterChipColors(
                    selectedContainerColor = MaterialTheme.colorScheme.primary,
                    selectedLabelColor = MaterialTheme.colorScheme.onPrimary,
                ),
                modifier = Modifier.heightIn(min = 48.dp),
            )
        }
    }
}

@get:StringRes
private val KindFilter.label: Int
    get() = when (this) {
        KindFilter.All -> R.string.kind_all
        KindFilter.Wash -> R.string.kind_wash
        KindFilter.Dry -> R.string.kind_dry
        KindFilter.Products -> R.string.kind_products
        KindFilter.Services -> R.string.kind_services
    }

/** A kind's tile colour, icon and name (contracts/app-ui.md); colour never carries meaning alone. */
data class KindStyle(val color: Color, @param:DrawableRes val icon: Int, @param:StringRes val name: Int)

val ItemKind.style: KindStyle
    get() = when (this) {
        ItemKind.Washer -> KindStyle(PictureColors.Washer.dark, R.drawable.ic_kind_washer, R.string.kind_washer)
        ItemKind.Dryer -> KindStyle(PictureColors.Dryer.dark, R.drawable.ic_kind_dryer, R.string.kind_dryer)
        ItemKind.Product -> KindStyle(PictureColors.Product0.dark, R.drawable.ic_kind_product, R.string.kind_product)
        ItemKind.Service -> KindStyle(PictureColors.Service.dark, R.drawable.ic_kind_service, R.string.kind_service)
    }
