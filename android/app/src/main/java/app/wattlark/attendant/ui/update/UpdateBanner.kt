package app.wattlark.attendant.ui.update

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.update.AppUpdate

/** On top of Sell, in its own room. It is away while a sale is open, and for a day after Later. */
@Composable
fun UpdateBanner(update: AppUpdate) {
    val offer by update.banner.collectAsStateWithLifecycle(null)
    offer?.let { Banner(it.version.name, onLater = update::later, onUpdate = { update.open() }) }
}

@Composable
private fun Banner(version: String, onLater: () -> Unit, onUpdate: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(AppColors.Notice, RoundedCornerShape(12.dp))
            .padding(start = 14.dp, top = 14.dp, end = 8.dp, bottom = 6.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.semantics(mergeDescendants = true) {},
        ) {
            Icon(painterResource(R.drawable.ic_download), contentDescription = null, modifier = Modifier.size(24.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(stringResource(R.string.update_banner_title), style = MaterialTheme.typography.titleSmall)
                Text(
                    stringResource(R.string.update_banner_version, version),
                    style = MaterialTheme.typography.bodySmall,
                    color = AppColors.SecondaryText,
                )
            }
        }
        FlowRow(horizontalArrangement = Arrangement.End, modifier = Modifier.fillMaxWidth()) {
            WordButton(stringResource(R.string.update_later), AppColors.SecondaryText, onLater)
            WordButton(stringResource(R.string.update_now), MaterialTheme.colorScheme.primary, onUpdate)
        }
    }
}

@Composable
private fun WordButton(label: String, color: Color, onClick: () -> Unit) =
    TextButton(onClick, colors = ButtonDefaults.textButtonColors(contentColor = color), modifier = Modifier.heightIn(min = 48.dp)) {
        Text(label, style = MaterialTheme.typography.titleSmall)
    }
