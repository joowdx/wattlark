package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** The top-of-screen states from contracts/app-ui.md. The text always carries the meaning. */
enum class Status { Unreachable, PricesChanged, NoNumbers }

@Composable
fun StatusBanner(status: Status, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val (container, content, text) = when (status) {
        Status.Unreachable -> Triple(colors.error, colors.onError, R.string.status_unreachable)
        Status.PricesChanged -> Triple(AppColors.Warning, AppColors.OnBanner, R.string.status_prices_changed)
        Status.NoNumbers -> Triple(AppColors.Warning, AppColors.OnBanner, R.string.status_no_numbers)
    }
    Surface(
        color = container,
        contentColor = content,
        shape = MaterialTheme.shapes.small,
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .semantics { liveRegion = LiveRegionMode.Polite },
    ) {
        Text(
            stringResource(text),
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
        )
    }
}
