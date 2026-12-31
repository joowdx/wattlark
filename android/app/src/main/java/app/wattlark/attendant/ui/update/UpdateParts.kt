package app.wattlark.attendant.ui.update

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.progressSemantics
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.shopDay
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape
import java.time.ZoneId

@Composable
internal fun HeadTile(head: UpdateHead) {
    val colors = MaterialTheme.colorScheme
    val (ground, icon) = when (head.tone) {
        Tone.Highlight -> colors.primary to colors.onPrimary
        Tone.Quiet -> AppColors.Notice to colors.primary
        Tone.Warning -> AppColors.Warning to AppColors.OnBanner
    }
    Box(contentAlignment = Alignment.Center, modifier = Modifier.size(72.dp).background(ground, RoundedCornerShape(18.dp))) {
        Icon(painterResource(head.icon), contentDescription = null, tint = icon, modifier = Modifier.size(38.dp))
    }
}

@Composable
internal fun Part(@StringRes title: Int) = Text(
    stringResource(title),
    style = MaterialTheme.typography.titleSmall,
    modifier = Modifier.padding(top = 20.dp, bottom = 6.dp).semantics { heading() },
)

@Composable
internal fun Point(text: String) = Row(
    horizontalArrangement = Arrangement.spacedBy(10.dp),
    modifier = Modifier.padding(vertical = 2.dp).semantics(mergeDescendants = true) {},
) {
    Text("•", style = MaterialTheme.typography.bodyLarge)
    Text(text, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
}

@Composable
internal fun VersionTable(newApp: String, server: String, thisDevice: String) = Column(
    modifier = Modifier
        .padding(vertical = 18.dp)
        .fillMaxWidth()
        .background(AppColors.Sheet, RoundedCornerShape(12.dp))
        .padding(horizontal = 14.dp, vertical = 4.dp),
) {
    VersionRow(R.string.update_new_app, newApp)
    VersionRow(R.string.update_server, server)
    VersionRow(R.string.update_this_device, thisDevice)
}

@Composable
private fun VersionRow(@StringRes what: Int, version: String) = Row(
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().padding(vertical = 9.dp).semantics(mergeDescendants = true) {},
) {
    Text(stringResource(what), style = MaterialTheme.typography.bodyLarge, color = AppColors.SecondaryText, modifier = Modifier.weight(1f))
    Text(version, style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.End)
}

@Composable
internal fun DownloadBar(bytes: Long, size: Long) {
    val part = bytes.toFloat() / size
    Box(
        Modifier
            .padding(top = 22.dp, bottom = 8.dp)
            .progressSemantics(part)
            .fillMaxWidth()
            .height(6.dp)
            .clip(PillShape)
            .background(AppColors.Divider),
    ) {
        Box(Modifier.fillMaxWidth(part.coerceIn(0f, 1f)).fillMaxHeight().background(MaterialTheme.colorScheme.primary))
    }
    Quiet(stringResource(R.string.update_so_far, bytes.wholeMegabytes(), size.megabytes()))
}

/** By the clock of the device: nobody has to be signed in to a shop here. */
@Composable
internal fun checkedText(version: String, atMs: Long): String {
    val zone = ZoneId.systemDefault().id
    val isToday = shopDay(atMs, zone) == shopDay(System.currentTimeMillis(), zone)
    val time = formatShopTime(atMs, zone, withDate = !isToday)
    return stringResource(if (isToday) R.string.update_checked_today else R.string.update_checked, version, time)
}
