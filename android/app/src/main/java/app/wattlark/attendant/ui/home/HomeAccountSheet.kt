package app.wattlark.attendant.ui.home

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.ui.components.AccountSheet
import app.wattlark.attendant.ui.components.ShopPicture

/** The account sheet with this phone's name, shop and lock. */
@Composable
fun HomeAccountSheet(
    container: AppContainer,
    icon: ShopPicture?,
    updateReady: Boolean,
    onSettings: () -> Unit,
    onSignOut: () -> Unit,
    onDismiss: () -> Unit,
) {
    val session by container.session.state.collectAsStateWithLifecycle()
    val phone by container.deviceStore.phone.collectAsStateWithLifecycle(null)
    val photosWaiting by container.photosWaiting.collectAsStateWithLifecycle(0)
    AccountSheet(
        name = (session as? SessionState.Active)?.user?.name.orEmpty(),
        place = phone?.let { stringResource(R.string.signin_phone, it.name, it.shop.name) }.orEmpty(),
        icon = icon,
        photosWaiting = photosWaiting,
        updateReady = updateReady,
        onSettings = onSettings,
        onLock = {
            onDismiss()
            container.lock.now()
        },
        onSignOut = onSignOut,
        onDismiss = onDismiss,
    )
}
