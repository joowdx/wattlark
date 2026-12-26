package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R

/** Round − and + with the [number] between them, read as "One less *name*" and "One more *name*". */
@Composable
fun QuantityStepper(
    name: String,
    onLess: () -> Unit,
    onMore: () -> Unit,
    modifier: Modifier = Modifier,
    drawn: Dp = 44.dp,
    gap: Dp = 4.dp,
    enabled: Boolean = true,
    canLessen: Boolean = true,
    canAdd: Boolean = true,
    number: @Composable () -> Unit,
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(gap, Alignment.CenterHorizontally),
        modifier = modifier,
    ) {
        RoundButton(R.drawable.ic_less, stringResource(R.string.sale_quantity_less, name), onLess, drawn = drawn, enabled = enabled && canLessen)
        number()
        RoundButton(R.drawable.ic_more, stringResource(R.string.sale_quantity_more, name), onMore, Modifier.dimmedUnless(canAdd), drawn = drawn, enabled = enabled && canAdd)
    }
}
