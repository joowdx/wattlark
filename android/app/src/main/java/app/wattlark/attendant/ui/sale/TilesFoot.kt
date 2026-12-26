package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

/** The [amount] of what is picked, and Done. It stays while the tiles scroll. */
@Composable
internal fun TilesFoot(label: String, amount: String, onDone: () -> Unit, enabled: Boolean = true) {
    HorizontalDivider(color = AppColors.Divider)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier.fillMaxWidth().padding(horizontal = ScreenMargin).padding(top = 14.dp),
    ) {
        Column(modifier = Modifier.weight(1f).semantics(mergeDescendants = true) {}) {
            Text(label, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
            Text(amount, style = MaterialTheme.typography.titleLarge)
        }
        Button(onClick = onDone, enabled = enabled, shape = PillShape, modifier = Modifier.widthIn(min = 148.dp).heightIn(min = 48.dp)) {
            Text(stringResource(R.string.add_ons_done), style = MaterialTheme.typography.titleSmall)
        }
    }
}
