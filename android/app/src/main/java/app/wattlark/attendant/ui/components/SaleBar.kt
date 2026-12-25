package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.picture

/** Like a mini-player, in the colour of the last line. The bar and Pay both open the sale. */
@Composable
fun SaleBar(lines: List<DraftLine>, count: Long, totalMinor: Long, currency: String, onOpen: () -> Unit, modifier: Modifier = Modifier) {
    val last = lines.lastOrNull()?.item ?: return
    Surface(
        onClick = onOpen,
        color = LocalPictureSet.current.colors(last.picture).dark,
        contentColor = AppColors.Text,
        shape = MaterialTheme.shapes.medium,
        modifier = modifier.fillMaxWidth(),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            modifier = Modifier.padding(8.dp),
        ) {
            Picture(last.picture, Modifier.size(44.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    pluralStringResource(
                        R.plurals.sale_bar_summary,
                        count.coerceAtMost(Int.MAX_VALUE.toLong()).toInt(),
                        count,
                        formatMoney(totalMinor, currency),
                    ),
                    style = MaterialTheme.typography.titleSmall,
                )
                Text(
                    lines.map { it.item.name }.distinct().joinToString(),
                    style = MaterialTheme.typography.bodySmall,
                    color = AppColors.SecondaryOnColor,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            PillButton(stringResource(R.string.sale_pay), onOpen)
        }
    }
}
