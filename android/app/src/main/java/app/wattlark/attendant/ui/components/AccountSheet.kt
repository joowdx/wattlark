package app.wattlark.attendant.ui.components

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.Highlight

/** Who is signed in and where, the phone's highlight colour, the PIN lock, and Sign out. */
@Composable
fun AccountSheet(
    name: String,
    place: String,
    icon: ShopPicture?,
    photosWaiting: Int,
    highlight: Highlight,
    onHighlight: (Highlight) -> Unit,
    onLock: () -> Unit,
    onChangePin: () -> Unit,
    onSignOut: () -> Unit,
    onDismiss: () -> Unit,
) {
    AppSheet(onDismiss) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            SheetHead(name, place, picture = icon?.let { { _ -> ShopMark(it) } })
            if (photosWaiting > 0) {
                Text(
                    pluralStringResource(R.plurals.photos_waiting, photosWaiting, photosWaiting),
                    style = MaterialTheme.typography.bodyMedium,
                    color = AppColors.SecondaryText,
                    modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 4.dp),
                )
            }
            Text(
                stringResource(R.string.account_highlight),
                style = MaterialTheme.typography.titleSmall,
                modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 4.dp).semantics { heading() },
            )
            Column(modifier = Modifier.selectableGroup()) {
                Highlight.entries.forEach { HighlightRow(it, it == highlight, onSelect = { onHighlight(it) }) }
            }
            Action(R.string.account_lock, onLock)
            Action(R.string.account_change_pin, onChangePin)
            Action(R.string.sign_out, onSignOut)
        }
    }
}

@Composable
private fun Action(@StringRes label: Int, onClick: () -> Unit) =
    OutlinedPill(stringResource(label), onClick, Modifier.fillMaxWidth().padding(horizontal = ScreenMargin).padding(top = 12.dp))

@Composable
private fun HighlightRow(highlight: Highlight, selected: Boolean, onSelect: () -> Unit) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .heightIn(min = 56.dp)
            .padding(horizontal = ScreenMargin),
    ) {
        Box(Modifier.size(24.dp).background(highlight.fill, CircleShape))
        Text(stringResource(highlight.label), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
        if (selected) Icon(painterResource(R.drawable.ic_tick), contentDescription = null)
    }
}

private val Highlight.label: Int
    get() = when (this) {
        Highlight.Green -> R.string.highlight_green
        Highlight.Amber -> R.string.highlight_amber
        Highlight.Sky -> R.string.highlight_sky
    }
