package app.wattlark.attendant.ui.components

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** A refusal or failure under a form, announced by TalkBack when it appears; [spoken] is false while it counts down. */
@Composable
fun ProblemText(text: String, modifier: Modifier = Modifier, spoken: Boolean = true) {
    Text(
        text,
        style = MaterialTheme.typography.bodyLarge,
        color = MaterialTheme.colorScheme.error,
        modifier = modifier.semantics { if (spoken) liveRegion = LiveRegionMode.Polite },
    )
}

/** The app is too old for its server: a tap [onUpdate] leads to the way out. */
@Composable
fun OutdatedText(onUpdate: () -> Unit) {
    Text(
        stringResource(R.string.problem_outdated),
        style = MaterialTheme.typography.bodyLarge,
        color = MaterialTheme.colorScheme.error,
        textDecoration = TextDecoration.Underline,
        modifier = Modifier
            .clickable(onClickLabel = stringResource(R.string.update_open), role = Role.Button, onClick = onUpdate)
            .heightIn(min = 48.dp)
            .wrapContentHeight()
            .semantics { liveRegion = LiveRegionMode.Polite },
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

/** Signing out or enrolling again never costs a record (013 US5). */
@Composable
fun StillKeptText(count: Int) = NoticeText(pluralStringResource(R.plurals.still_kept, count, count))

/** The tablet's own wait after too many wrong passwords. */
@Composable
fun waitText(seconds: Long): String = pluralStringResource(R.plurals.problem_wait, seconds.toInt(), seconds)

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
