package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** Who is signed in and where, Settings, the PIN lock, and Sign out. */
@Composable
fun AccountSheet(
    name: String,
    place: String,
    icon: ShopPicture?,
    photosWaiting: Int,
    updateReady: Boolean,
    onSettings: () -> Unit,
    onLock: () -> Unit,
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
            MenuRow(R.drawable.ic_settings, stringResource(R.string.account_settings), updateReady = updateReady, onClick = onSettings)
            MenuRow(R.drawable.ic_lock, stringResource(R.string.account_lock), onClick = onLock)
            MenuRow(R.drawable.ic_sign_out, stringResource(R.string.sign_out), onClick = onSignOut)
        }
    }
}
