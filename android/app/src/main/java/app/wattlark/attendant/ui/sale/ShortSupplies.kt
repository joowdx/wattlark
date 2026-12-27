package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.ShortSupply
import app.wattlark.attendant.ui.theme.AppColors

private val Corners = RoundedCornerShape(10.dp)

/** Too little of what the sale uses, one line for each product. It only warns (027 FR-013). */
@Composable
fun ShortSupplies(short: List<ShortSupply>, modifier: Modifier = Modifier) {
    if (short.isEmpty()) return
    Row(
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        modifier = modifier
            .fillMaxWidth()
            .background(AppColors.Warning.copy(alpha = 0.12f), Corners)
            .border(1.dp, AppColors.Warning.copy(alpha = 0.5f), Corners)
            .padding(horizontal = 12.dp, vertical = 10.dp)
            .semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
    ) {
        Icon(painterResource(R.drawable.ic_warning), contentDescription = null, tint = AppColors.Warning, modifier = Modifier.size(20.dp))
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            short.forEach { Text(shortText(it), style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold, color = AppColors.Warning) }
        }
    }
}

@Composable
private fun shortText(short: ShortSupply): String =
    short.leftText?.let { stringResource(R.string.supply_only_left, short.name, it) } ?: stringResource(R.string.supply_none_left, short.name)
