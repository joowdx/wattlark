package app.wattlark.attendant.ui.components

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** A refusal or failure under a form, announced by TalkBack when it appears. */
@Composable
fun ProblemText(text: String, modifier: Modifier = Modifier) {
    Text(
        text,
        style = MaterialTheme.typography.bodyLarge,
        color = MaterialTheme.colorScheme.error,
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
    )
}

/** A neutral note above a form, such as why the attendant was sent back to it. */
@Composable
fun NoticeText(text: String, modifier: Modifier = Modifier) {
    Text(
        text,
        style = MaterialTheme.typography.bodyLarge,
        color = AppColors.Warning,
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
    )
}

/** The throttle message, with the server's Retry-After when it sent one. */
@Composable
fun throttledText(retryAfterSeconds: Long?): String = when (retryAfterSeconds) {
    null -> stringResource(R.string.problem_throttled_unknown)
    else -> pluralStringResource(
        R.plurals.problem_throttled,
        retryAfterSeconds.coerceAtMost(Int.MAX_VALUE.toLong()).toInt(),
        retryAfterSeconds,
    )
}
