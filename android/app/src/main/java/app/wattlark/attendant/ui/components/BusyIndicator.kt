package app.wattlark.attendant.ui.components

import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import app.wattlark.attendant.R

/** A spinner TalkBack can name, so a button that shows one while busy still has a label. */
@Composable
fun BusyIndicator(modifier: Modifier = Modifier) {
    val waiting = stringResource(R.string.busy)
    CircularProgressIndicator(modifier = modifier.semantics { contentDescription = waiting })
}
